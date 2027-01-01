//! Flow, head loss and pressure in a branched pipe network (see
//! [`cc_geom::hydraulics`]).

use crate::error::{EngineError, Result};
use crate::refs::{self, Point, finite, point};
use crate::registry::{Command, CommandKind};
use crate::session::Session;
use cc_core::{Category, ElementId, ElementKind, Project};
use cc_geom::hydraulics::{DENSITY, Demand, Emitters, Friction, GRAVITY, HydraulicError, solve};
use cc_geom::mep_net::MepNetwork;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// A place on the network: a fixture or device on it, or a point.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NetworkPlace {
    /// A component connected to the network, or a pipe (its end nearest `point`, else its start).
    #[serde(default)]
    pub element: Option<u64>,
    /// A plan point at a pipe's end or joint.
    #[serde(default)]
    pub point: Option<Point>,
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

/// Work out a branched pressure network (irrigation, process water, a
/// building's supply) from what its outlets take: the flow, speed and head
/// loss of each pipe, the pressure at each outlet, and the worst path from
/// the source. Flows come from `outlets`, from `drip_lines` (emitters all
/// along pipes) and from the number parameter `flow_param` (m³/h) of the
/// components connected to the network. Give the `source_pressure`, or the
/// `outlet_pressure` every outlet needs to get the source pressure
/// `required`. Friction takes the inside diameter of the pipe series (or
/// the type's) and the material's roughness; fittings and valves are
/// counted by loss coefficients. Networks with loops are refused.
/// Pressures in kPa, flows in m³/h, lengths and heads in m, diameters in mm.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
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

fn node_at(p: &Project, net: &MepNetwork, element: Option<u64>, at: Option<Point>) -> Result<usize> {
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
        let mut pipes = (0..net.nodes.len()).filter(|n| net.nodes[*n].category == Category::Pipe);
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

impl Command for PipeHydraulics {
    const NAME: &'static str = "pipe_hydraulics";
    const KIND: CommandKind = CommandKind::Query;
    fn run(self, s: &mut Session) -> Result<Value> {
        let friction = match self.method.as_deref().map(str::trim) {
            None | Some("hazen_williams") => Friction::HazenWilliams(self.c.map(|c| positive(c, "c")).transpose()?),
            Some("darcy_weisbach") => Friction::DarcyWeisbach(
                self.roughness.map(|v| finite(v, "roughness").map(|v| v.max(0.0) / 1000.0)).transpose()?,
            ),
            Some(_) => return Err(EngineError::invalid("method: hazen_williams or darcy_weisbach")),
        };
        let max_speed = self.max_speed.map_or(Ok(3.0), |v| positive(v, "max_speed"))?;
        let wanted = finite(self.outlet_pressure.unwrap_or(0.0), "outlet_pressure")?;
        let (p, geom) = s.project_and_geometry();
        let net = &geom.mep;
        let source = node_at(p, net, self.source.element, self.source.point)?;
        let mut outlets: BTreeMap<usize, f64> = BTreeMap::new();
        let mut names: BTreeMap<usize, Vec<u64>> = BTreeMap::new();
        for o in &self.outlets {
            let node = node_at(p, net, o.element, o.point)?;
            *outlets.entry(node).or_default() += positive(o.flow, "flow")? / 3600.0;
            names.entry(node).or_default().extend(o.element);
        }
        if let Some(name) = &self.flow_param {
            // The components on the source's own network.
            let adjacency = net.adjacency();
            let mut reached = std::collections::BTreeSet::from([source]);
            let mut pending = vec![source];
            while let Some(n) = pending.pop() {
                pending.extend(adjacency.get(n).into_iter().flatten().map(|x| x.1).filter(|m| reached.insert(*m)));
            }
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
        let demand = Demand { source, outlets, emitters, friction, fittings };
        let at = |n: usize| net.nodes.get(n).map_or([0.0; 3], |x| x.point.to_array().map(|v| r(v, 3)));
        let result = solve(p, net, &demand).map_err(|e| match e {
            HydraulicError::Loop(n) => EngineError::invalid(format!("the network has a loop at {:?}", at(n))),
            HydraulicError::Unreached(n) => {
                EngineError::invalid(format!("the outlet at {:?} is not on the source's network", at(n)))
            }
        })?;
        let z = |n: usize| net.nodes.get(n).map_or(0.0, |x| x.point.z);
        // Pressure lost from the source to a node: friction, fittings and the climb.
        let drop = |n: usize| {
            let head = result.lost.get(&n).copied().unwrap_or(0.0) + z(n) - z(source);
            DENSITY * GRAVITY * head / 1000.0
        };
        // Where water leaves: the outlets, and both ends of the drip lines.
        let mut places: std::collections::BTreeSet<usize> = demand.outlets.keys().copied().collect();
        for x in result.pipes.iter().filter(|x| demand.emitters.contains_key(&x.run)) {
            places.extend([x.from, x.to]);
        }
        let worst = places.iter().copied().max_by(|a, b| drop(*a).total_cmp(&drop(*b)));
        let required = worst.map_or(0.0, |n| (wanted + drop(n)).max(0.0));
        let pressure = self.source_pressure.map(|v| finite(v, "source_pressure")).transpose()?.unwrap_or(required);
        let mut path = Vec::new();
        let mut node = worst;
        while let Some(x) = node.and_then(|n| result.pipes.iter().find(|x| x.to == n)) {
            path.push(x.run.0);
            node = Some(x.from);
        }
        path.reverse();
        path.dedup();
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
        Ok(json!({
            "flow_m3_h": r(total * 3600.0, 4),
            "source_pressure_kpa": r(pressure, 3),
            "required_kpa": r(required, 3),
            "ok": pressure >= required - 1e-6 && result.pipes.iter().all(|x| x.speed <= max_speed + 1e-9),
            "pipes": pipes,
            "outlets": outlets,
            "drip_lines": lines,
            "worst": worst.map(|n| json!({"point": at(n), "path": path})),
        }))
    }
}
