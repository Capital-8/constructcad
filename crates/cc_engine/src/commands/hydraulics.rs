//! Flow, head loss and pressure in a pipe network, the pipe sizes that keep
//! them within limits, and the places water can leave it (see
//! [`cc_geom::hydraulics`]).

use super::mep::{Target, set_pipe_types};
use crate::error::{EngineError, Result};
use crate::refs::{self, Point, finite, point};
use crate::registry::{Command, CommandKind};
use crate::session::Session;
use cc_core::{Category, ElementId, ElementKind, Project, TypeData};
use cc_geom::hydraulics::{
    DENSITY, Demand, Emitters, Friction, GRAVITY, HydraulicError, Hydraulics, MAX_LOOPS, PipeFlow, solve, speed,
};
use cc_geom::mep_net::MepNetwork;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// A place on the network: a fixture or device on it, or a point.
#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NetworkPlace {
    /// A component connected to the network, or a pipe (its end nearest `point`, else its start).
    #[serde(default)]
    pub element: Option<u64>,
    /// A plan point at a pipe's end or joint.
    #[serde(default)]
    pub point: Option<Point>,
    /// The height of `point`, meters, where pipes end or join one above another.
    #[serde(default)]
    pub height: Option<f64>,
}

/// An outlet and what it takes.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Outlet {
    /// A component connected to the network, or a pipe (its end nearest `point`, else its start).
    #[serde(default)]
    pub element: Option<u64>,
    /// A plan point at a pipe's end or joint.
    #[serde(default)]
    pub point: Option<Point>,
    /// The height of `point`, meters, where pipes end or join one above another.
    #[serde(default)]
    pub height: Option<f64>,
    /// Flow, m³/h.
    pub flow: f64,
}

/// Outlets at even spacing along pipes.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DripLine {
    /// Pipe element ids.
    pub pipes: Vec<u64>,
    /// Distance between emitters, meters.
    pub spacing: f64,
    /// Flow of each emitter, l/h.
    pub flow: f64,
}

/// Work out a pressure network (irrigation, process water, a building's
/// supply), branched or with loops, from what its outlets take: the flow, speed and head
/// loss of each pipe, the pressure at each outlet, and the worst path from
/// the source. Flows come from `outlets`, from `drip_lines` (emitters all
/// along pipes) and from the number parameter `flow_param` (m³/h) of the
/// components connected to the network. Give the `source_pressure`, or the
/// `outlet_pressure` every outlet needs to get the source pressure
/// `required`. Friction takes the inside diameter of the pipe series (or
/// the type's) and the material's roughness; fittings and valves are
/// counted by loss coefficients. Around a loop the flows share out so that
/// the head lost is the same either way.
/// Pressures in kPa, flows in m³/h, lengths and heads in m, diameters in mm.
#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PipeHydraulics {
    /// Where the water comes in.
    pub source: NetworkPlace,
    /// Pressure at the source, kPa.
    #[serde(default)]
    pub source_pressure: Option<f64>,
    /// Least pressure wanted at every outlet, kPa (default 0).
    #[serde(default)]
    pub outlet_pressure: Option<f64>,
    /// The outlets and their flows.
    #[serde(default)]
    pub outlets: Vec<Outlet>,
    /// Pipes with emitters all along.
    #[serde(default)]
    pub drip_lines: Vec<DripLine>,
    /// Name of a number parameter of components: their flow, m³/h.
    #[serde(default)]
    pub flow_param: Option<String>,
    /// `hazen_williams` (default) or `darcy_weisbach`.
    #[serde(default)]
    pub method: Option<String>,
    /// Hazen-Williams C for every pipe (default: by material; plastic 150,
    /// copper 140, steel 120, cast iron 100).
    #[serde(default)]
    pub c: Option<f64>,
    /// Darcy-Weisbach roughness for every pipe, mm (default: by material;
    /// plastic and copper 0.0015, steel 0.045, cast iron 0.26).
    #[serde(default)]
    pub roughness: Option<f64>,
    /// Count the losses at fittings and valves (default yes).
    #[serde(default)]
    pub fittings: Option<bool>,
    /// Highest speed wanted, m/s (default 3): faster pipes are not `ok`.
    #[serde(default)]
    pub max_speed: Option<f64>,
}

/// How far from a pipe's end or joint a point finds it, meters.
const REACH: f64 = 0.1;

fn node_at(
    p: &Project,
    net: &MepNetwork,
    element: Option<u64>,
    at: Option<Point>,
    height: Option<f64>,
) -> Result<usize> {
    let level = |n: usize| height.is_none_or(|h| net.nodes.get(n).is_some_and(|x| (x.point.z - h).abs() <= REACH));
    let at = at.map(point).transpose()?;
    let nearest = |nodes: &mut dyn Iterator<Item = usize>, reach: f64| {
        let at = at?;
        nodes
            .filter_map(|n| Some((n, net.nodes.get(n)?.point.truncate().distance(at))))
            .filter(|(_, d)| *d <= reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(n, _)| n)
    };
    let Some(element) = element else {
        let mut pipes = (0..net.nodes.len()).filter(|n| net.nodes[*n].category == Category::Pipe && level(*n));
        return nearest(&mut pipes, REACH)
            .ok_or_else(|| EngineError::invalid("give an `element` of the network, or a `point` at a pipe's end"));
    };
    let id = refs::element(p, element)?;
    if let Some((_, n)) = net.attached.iter().find(|(c, _)| *c == id) {
        return Ok(*n);
    }
    if let Some(ElementKind::Pipe(s)) = p.element(id).map(|e| &e.kind) {
        let mut ends: Vec<usize> = net.edges.iter().filter(|e| e.run == id).flat_map(|e| [e.a, e.b]).collect();
        ends.sort_unstable();
        ends.dedup();
        let near = |q: glam::DVec2| {
            ends.iter()
                .copied()
                .filter_map(|n| Some((n, net.nodes.get(n)?.point.truncate().distance(q))))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(n, _)| n)
        };
        if let Some(n) = nearest(&mut ends.iter().copied(), f64::INFINITY).or_else(|| near(s.start)) {
            return Ok(n);
        }
    }
    Err(EngineError::invalid(format!("element {element} is not connected to a pipe network")))
}

/// The nodes joined to `start` by pipes.
fn reached(adjacency: &[Vec<(usize, usize)>], start: usize) -> BTreeSet<usize> {
    let mut reached = BTreeSet::from([start]);
    let mut pending = vec![start];
    while let Some(n) = pending.pop() {
        pending.extend(adjacency.get(n).into_iter().flatten().map(|x| x.1).filter(|m| reached.insert(*m)));
    }
    reached
}

fn positive(v: f64, name: &str) -> Result<f64> {
    let v = finite(v, name)?;
    if v > 0.0 { Ok(v) } else { Err(EngineError::invalid(format!("{name}: must be positive"))) }
}

/// The value of number parameter `name` of component `id`.
fn param_value(p: &Project, id: ElementId, name: &str) -> Option<f64> {
    let e = p.element(id)?;
    let ElementKind::Component(c) = &e.kind else { return None };
    let cc_core::TypeData::Component { def, .. } = &p.element_type(e.type_id)?.data else { return None };
    def.values(&c.overrides).get(name).copied()
}

/// `v` rounded to `digits` decimals, for reading.
fn r(v: f64, digits: i32) -> f64 {
    let k = 10_f64.powi(digits);
    (v * k).round() / k
}

/// The network's work as asked for, read and checked.
struct Problem {
    demand: Demand,
    /// The components given at each outlet.
    names: BTreeMap<usize, Vec<u64>>,
    /// Least pressure at the outlets, kPa.
    wanted: f64,
    max_speed: f64,
    /// Pressure at the source, kPa.
    given: Option<f64>,
}

/// A node's place, for messages and results.
fn place(net: &MepNetwork, n: usize) -> [f64; 3] {
    net.nodes.get(n).map_or([0.0; 3], |x| x.point.to_array().map(|v| r(v, 3)))
}

impl Problem {
    fn solve(&self, p: &Project, net: &MepNetwork) -> Result<Hydraulics> {
        solve(p, net, &self.demand).map_err(|e| match e {
            HydraulicError::Loops(n) => {
                EngineError::invalid(format!("the network has {n} loops (at most {MAX_LOOPS})"))
            }
            HydraulicError::Unsettled => EngineError::invalid("the flows around the network's loops did not settle"),
            HydraulicError::Unreached(n) => {
                EngineError::invalid(format!("the outlet at {:?} is not on the source's network", place(net, n)))
            }
        })
    }

    /// Pressure lost from the source to node `n`: friction, fittings and the climb, kPa.
    fn drop(&self, net: &MepNetwork, result: &Hydraulics, n: usize) -> f64 {
        let z = |n: usize| net.nodes.get(n).map_or(0.0, |x| x.point.z);
        let head = result.lost.get(&n).copied().unwrap_or(0.0) + z(n) - z(self.demand.source);
        DENSITY * GRAVITY * head / 1000.0
    }

    /// Where water leaves: the outlets, and both ends of the drip lines.
    fn places(&self, result: &Hydraulics) -> BTreeSet<usize> {
        let mut places: BTreeSet<usize> = self.demand.outlets.keys().copied().collect();
        for x in result.pipes.iter().filter(|x| self.demand.emitters.contains_key(&x.run)) {
            places.extend([x.from, x.to]);
        }
        places
    }

    /// The place left with the least pressure.
    fn worst(&self, net: &MepNetwork, result: &Hydraulics) -> Option<usize> {
        let drop = |n: &usize| self.drop(net, result, *n);
        self.places(result).into_iter().max_by(|a, b| drop(a).total_cmp(&drop(b)))
    }

    /// The pipes the water takes from the source to node `n`: where two meet, the one bringing more.
    fn path(&self, result: &Hydraulics, n: usize) -> Vec<ElementId> {
        let mut path = Vec::new();
        let mut seen = BTreeSet::from([n]);
        let mut node = n;
        while let Some(x) = result.pipes.iter().filter(|x| x.to == node).max_by(|a, b| a.flow.total_cmp(&b.flow)) {
            path.push(x.run);
            if !seen.insert(x.from) {
                break;
            }
            node = x.from;
        }
        path.reverse();
        path.dedup();
        path
    }

    /// The results as the commands give them.
    fn report(&self, net: &MepNetwork, result: &Hydraulics) -> Value {
        let (demand, names, wanted, max_speed) = (&self.demand, &self.names, self.wanted, self.max_speed);
        let source = demand.source;
        let at = |n: usize| place(net, n);
        let drop = |n: usize| self.drop(net, result, n);
        let places = self.places(result);
        let worst = self.worst(net, result);
        let required = worst.map_or(0.0, |n| (wanted + drop(n)).max(0.0));
        let pressure = self.given.unwrap_or(required);
        let pipes: Vec<Value> = result
            .pipes
            .iter()
            .map(|x| {
                json!({
                    "id": x.run.0,
                    "from": at(x.from),
                    "to": at(x.to),
                    "length_m": r(x.length, 3),
                    "inside_mm": r(x.inside * 1000.0, 1),
                    "flow_m3_h": r(x.flow * 3600.0, 4),
                    "speed_m_s": r(x.speed, 3),
                    "friction_m": r(x.friction, 4),
                    "fittings_m": r(x.local, 4),
                    "ok": x.speed <= max_speed + 1e-9,
                })
            })
            .collect();
        let outlets: Vec<Value> = places
            .iter()
            .map(|n| {
                let left = pressure - drop(*n);
                json!({
                    "elements": names.get(n).cloned().unwrap_or_default(),
                    "point": at(*n),
                    "flow_m3_h": r(demand.outlets.get(n).copied().unwrap_or(0.0) * 3600.0, 4),
                    "pressure_kpa": r(left, 3),
                    "ok": left >= wanted - 1e-6,
                })
            })
            .collect();
        // The pressure at both ends of each drip line, and how much it varies along it.
        let mut lines: BTreeMap<ElementId, (f64, f64)> = BTreeMap::new();
        for x in result.pipes.iter().filter(|x| demand.emitters.contains_key(&x.run)) {
            let (a, b) = (pressure - drop(x.from), pressure - drop(x.to));
            lines.entry(x.run).and_modify(|l| l.1 = b).or_insert((a, b));
        }
        let lines: Vec<Value> = lines
            .into_iter()
            .map(|(id, (first, last))| {
                let variation = (first > 0.0).then(|| r((first - last).abs() / first * 100.0, 2));
                json!({
                    "id": id.0,
                    "first_kpa": r(first, 3),
                    "last_kpa": r(last, 3),
                    "variation_pct": variation,
                })
            })
            .collect();
        let total: f64 = result.pipes.iter().filter(|x| x.from == source).map(|x| x.flow).sum::<f64>()
            + demand.outlets.get(&source).copied().unwrap_or(0.0);
        json!({
            "flow_m3_h": r(total * 3600.0, 4),
            "source_pressure_kpa": r(pressure, 3),
            "required_kpa": r(required, 3),
            "ok": pressure >= required - 1e-6 && result.pipes.iter().all(|x| x.speed <= max_speed + 1e-9),
            "pipes": pipes,
            "outlets": outlets,
            "drip_lines": lines,
            "worst": worst.map(|n| json!({"point": at(n), "path": super::ids_json(&self.path(result, n))})),
        })
    }
}

impl PipeHydraulics {
    fn problem(&self, p: &Project, net: &MepNetwork) -> Result<Problem> {
        let friction = match self.method.as_deref().map(str::trim) {
            None | Some("hazen_williams") => Friction::HazenWilliams(self.c.map(|c| positive(c, "c")).transpose()?),
            Some("darcy_weisbach") => Friction::DarcyWeisbach(
                self.roughness.map(|v| finite(v, "roughness").map(|v| v.max(0.0) / 1000.0)).transpose()?,
            ),
            Some(_) => return Err(EngineError::invalid("method: hazen_williams or darcy_weisbach")),
        };
        let max_speed = self.max_speed.map_or(Ok(3.0), |v| positive(v, "max_speed"))?;
        let wanted = finite(self.outlet_pressure.unwrap_or(0.0), "outlet_pressure")?;
        let source = node_at(p, net, self.source.element, self.source.point, self.source.height)?;
        let mut outlets: BTreeMap<usize, f64> = BTreeMap::new();
        let mut names: BTreeMap<usize, Vec<u64>> = BTreeMap::new();
        for o in &self.outlets {
            let node = node_at(p, net, o.element, o.point, o.height)?;
            *outlets.entry(node).or_default() += positive(o.flow, "flow")? / 3600.0;
            names.entry(node).or_default().extend(o.element);
        }
        if let Some(name) = &self.flow_param {
            // The components on the source's own network.
            let reached = reached(&net.adjacency(), source);
            for (id, node) in &net.attached {
                let given = names.get(node).is_some_and(|n| n.contains(&id.0));
                let flow = param_value(p, *id, name).filter(|v| v.is_finite() && *v > 0.0);
                if let (true, false, Some(flow)) = (reached.contains(node), given, flow) {
                    *outlets.entry(*node).or_default() += flow / 3600.0;
                    names.entry(*node).or_default().push(id.0);
                }
            }
        }
        let mut emitters = BTreeMap::new();
        for line in &self.drip_lines {
            let m = Emitters {
                spacing: positive(line.spacing, "spacing")?,
                flow: positive(line.flow, "flow")? / 1000.0 / 3600.0,
            };
            for id in refs::elements(p, &line.pipes)? {
                if !matches!(p.element(id).map(|e| &e.kind), Some(ElementKind::Pipe(_))) {
                    return Err(EngineError::invalid(format!("element {} is not a pipe", id.0)));
                }
                emitters.insert(id, m);
            }
        }
        if outlets.is_empty() && emitters.is_empty() {
            return Err(EngineError::invalid("no outlet takes water: give `outlets`, `drip_lines` or `flow_param`"));
        }
        let fittings = self.fittings.unwrap_or(true);
        let demand = Demand { source, outlets, emitters, friction, fittings, bores: BTreeMap::new() };
        let given = self.source_pressure.map(|v| finite(v, "source_pressure")).transpose()?;
        Ok(Problem { demand, names, wanted, max_speed, given })
    }
}

impl Command for PipeHydraulics {
    const NAME: &'static str = "pipe_hydraulics";
    const KIND: CommandKind = CommandKind::Query;
    fn run(self, s: &mut Session) -> Result<Value> {
        let (p, geom) = s.project_and_geometry();
        let problem = self.problem(p, &geom.mep)?;
        let result = problem.solve(p, &geom.mep)?;
        Ok(problem.report(&geom.mep, &result))
    }
}

/// A size a pipe may take.
#[derive(Clone)]
struct Size {
    name: String,
    inside: f64,
    target: Target,
}

/// The sizes pipe `run` may take, narrowest first, and the place of its own
/// among them: the rows of its series, or the pipe types of no series.
fn sizes(p: &Project, run: ElementId) -> Option<(Vec<Size>, usize)> {
    let type_id = p.element(run)?.type_id;
    let own = p.element_type(type_id)?;
    let mut sizes: Vec<(Size, bool)> = match p.pipe_row(&own.data) {
        Some((series, row)) => series
            .pipes
            .iter()
            .filter(|x| x.di > 0.0)
            .map(|x| {
                let target = Target::Row(series.id, x.size.clone());
                (Size { name: x.size.clone(), inside: x.di, target }, x.size == row.size)
            })
            .collect(),
        None => p
            .types_of(Category::Pipe)
            .filter_map(|t| match &t.data {
                TypeData::Pipe { series: None, diameter, inside, .. } => {
                    let size =
                        Size { name: t.name.clone(), inside: inside.unwrap_or(*diameter), target: Target::Type(t.id) };
                    Some((size, t.id == type_id))
                }
                _ => None,
            })
            .filter(|(x, _)| x.inside > 0.0)
            .collect(),
    };
    sizes.sort_by(|a, b| a.0.inside.total_cmp(&b.0.inside));
    let at = sizes.iter().position(|x| x.1)?;
    Some((sizes.into_iter().map(|x| x.0).collect(), at))
}

/// Most times the network is worked out while choosing sizes.
const MAX_TRIALS: usize = 3_000;

/// Give the pipes of a pressure network the smallest sizes of their series
/// (pipes of no series: of the project's other pipe types of none) that keep
/// every pipe under `max_speed` and, with a `source_pressure`, leave every
/// outlet its `outlet_pressure`: the pipes too fast are widened first, then,
/// while an outlet falls short, the pipe on its path that loses most per
/// meter. Pipes wide enough keep their size unless `downsize` is set.
/// Returns the `changes` (pipe `id`, `from` and `to` size, its new
/// `inside_mm`), the types `created` and the network's `result` with them, as
/// `pipe_hydraulics` gives it (`ok` false when no size is enough).
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PipeHydraulicsApply {
    /// The network, its outlets and its limits, as for `pipe_hydraulics`.
    pub network: PipeHydraulics,
    /// Also narrow pipes wider than needed.
    #[serde(default)]
    pub downsize: bool,
    /// Only return what would change (default false).
    #[serde(default)]
    pub preview: bool,
}

impl Command for PipeHydraulicsApply {
    const NAME: &'static str = "pipe_hydraulics_apply";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let (p, geom) = s.project_and_geometry();
        let net = &geom.mep;
        let mut problem = self.network.problem(p, net)?;
        let mut result = problem.solve(p, net)?;
        // What each pipe may be, what it is and what it becomes.
        let mut choices: BTreeMap<ElementId, (Vec<Size>, usize, usize)> = BTreeMap::new();
        for x in &result.pipes {
            if let Some((sizes, own)) = sizes(p, x.run) {
                let start = if self.downsize && x.flow > 0.0 { 0 } else { own };
                choices.entry(x.run).or_insert((sizes, own, start));
            }
        }
        for _ in 0..MAX_TRIALS {
            problem.demand.bores =
                choices.iter().filter_map(|(id, (sizes, _, now))| Some((*id, sizes.get(*now)?.inside))).collect();
            result = problem.solve(p, net)?;
            let mut wider = false;
            for x in result.pipes.iter().filter(|x| x.speed > problem.max_speed + 1e-9) {
                let Some((sizes, _, now)) = choices.get_mut(&x.run) else { continue };
                let fits = |d: f64| speed(x.flow, d) <= problem.max_speed + 1e-9;
                let next = sizes.iter().position(|z| fits(z.inside)).unwrap_or(sizes.len().saturating_sub(1));
                if next > *now {
                    *now = next;
                    wider = true;
                }
            }
            if wider {
                continue;
            }
            let (Some(given), Some(worst)) = (problem.given, problem.worst(net, &result)) else { break };
            if given - problem.drop(net, &result, worst) >= problem.wanted - 1e-6 {
                break;
            }
            let path = problem.path(&result, worst);
            let steepest = result
                .pipes
                .iter()
                .filter(|x| path.contains(&x.run) && x.length > 0.0 && x.friction + x.local > 0.0)
                .filter(|x| choices.get(&x.run).is_some_and(|(sizes, _, now)| now + 1 < sizes.len()))
                .max_by(|a, b| {
                    let slope = |x: &PipeFlow| (x.friction + x.local) / x.length;
                    slope(a).total_cmp(&slope(b))
                });
            let Some(x) = steepest else { break };
            if let Some((_, _, now)) = choices.get_mut(&x.run) {
                *now += 1;
            }
        }
        let report = problem.report(net, &result);
        let mut shown = Vec::new();
        let mut changes = Vec::new();
        for (id, (sizes, own, now)) in &choices {
            let (Some(from), Some(to)) = (sizes.get(*own), sizes.get(*now)) else { continue };
            // The size worked out with, should the trials have run out.
            let used = problem.demand.bores.get(id).is_some_and(|d| *d == to.inside);
            if own == now || !used {
                continue;
            }
            shown.push(json!({"id": id.0, "from": from.name, "to": to.name, "inside_mm": r(to.inside * 1000.0, 1)}));
            changes.push((*id, to.target.clone()));
        }
        let created = if self.preview || changes.is_empty() { Vec::new() } else { set_pipe_types(s, changes)? };
        Ok(json!({"changes": shown, "created": created, "result": report}))
    }
}

/// The places of a pipe network where water can come in or go out: the
/// components connected to it and its open ends, each with its `element`
/// (for a component), `name`, `point` `[x, y, z]` and whether it is an open
/// `end`. For choosing the source and outlets of `pipe_hydraulics`.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PipeNetworkPlaces {
    /// A pipe of the network, or a component connected to it.
    pub element: u64,
}

impl Command for PipeNetworkPlaces {
    const NAME: &'static str = "pipe_network_places";
    const KIND: CommandKind = CommandKind::Query;
    fn run(self, s: &mut Session) -> Result<Value> {
        let (p, geom) = s.project_and_geometry();
        let net = &geom.mep;
        let start = node_at(p, net, Some(self.element), None, None)?;
        if net.nodes.get(start).is_none_or(|n| n.category != Category::Pipe) {
            return Err(EngineError::invalid(format!("element {} is not connected to a pipe network", self.element)));
        }
        let adjacency = net.adjacency();
        let reached = reached(&adjacency, start);
        let components = net.attached.iter().filter(|(_, n)| reached.contains(n)).map(|(id, n)| {
            let name = p.element(*id).and_then(|e| p.element_type(e.type_id)).map(|t| t.name.clone());
            json!({"element": id.0, "name": name.unwrap_or_default(), "point": place(net, *n), "end": false})
        });
        let taken: BTreeSet<usize> = net.attached.iter().map(|a| a.1).collect();
        let ends = reached
            .iter()
            .filter(|n| adjacency.get(**n).is_some_and(|a| a.len() == 1) && !taken.contains(n))
            .map(|n| json!({"element": null, "name": "", "point": place(net, *n), "end": true}));
        Ok(components.chain(ends).collect())
    }
}
