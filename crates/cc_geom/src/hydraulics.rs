//! Steady flow in a branched pressure network (issue #689): the flow in
//! each pipe from what its outlets take, the head lost in it by friction
//! and at its fittings and valves, and the pressure left at every node.
//! SI units throughout: m³/s, meters of water column, Pa.

use crate::mep_net::{FittingKind, MepNetwork};
use cc_core::{ElementId, PipeMaterial, Project, TypeData, ValveKind};
use std::collections::{BTreeMap, VecDeque};

/// Water at 20 °C: density (kg/m³) and kinematic viscosity (m²/s).
pub const DENSITY: f64 = 998.2;
pub const VISCOSITY: f64 = 1.004e-6;
pub const GRAVITY: f64 = 9.806_65;

/// Most emitters worked out one by one along a pipe; more are spread evenly over this many.
const MAX_EMITTERS: usize = 2_000;

/// How friction is worked out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Friction {
    /// By each material's roughness coefficient C, or this one for all.
    HazenWilliams(Option<f64>),
    /// By each material's absolute roughness in meters, or this one for all.
    DarcyWeisbach(Option<f64>),
}

/// The usual Hazen-Williams C of a material (plastic when unknown).
pub fn hazen_c(m: Option<PipeMaterial>) -> f64 {
    match m {
        Some(PipeMaterial::Copper) => 140.0,
        Some(PipeMaterial::Steel) => 120.0,
        Some(PipeMaterial::CastIron) => 100.0,
        _ => 150.0,
    }
}

/// The usual absolute roughness of a material, meters (plastic when unknown).
pub fn roughness(m: Option<PipeMaterial>) -> f64 {
    match m {
        Some(PipeMaterial::Steel) => 4.5e-5,
        Some(PipeMaterial::CastIron) => 2.6e-4,
        _ => 1.5e-6,
    }
}

/// Mean speed of `flow` in a pipe `d` inside, m/s.
pub fn speed(flow: f64, d: f64) -> f64 {
    flow / (std::f64::consts::PI * d * d / 4.0)
}

/// Head lost per meter of pipe `d` inside carrying `flow`, m/m.
pub fn friction_slope(friction: Friction, material: Option<PipeMaterial>, flow: f64, d: f64) -> f64 {
    if flow <= 0.0 || d <= 0.0 {
        return 0.0;
    }
    match friction {
        Friction::HazenWilliams(c) => {
            let c = c.unwrap_or_else(|| hazen_c(material));
            10.67 * flow.powf(1.852) / (c.powf(1.852) * d.powf(4.8704))
        }
        Friction::DarcyWeisbach(e) => {
            let e = e.unwrap_or_else(|| roughness(material));
            let v = speed(flow, d);
            let re = v * d / VISCOSITY;
            let f = if re < 2300.0 {
                64.0 / re
            } else {
                // Swamee and Jain's explicit form of Colebrook's equation.
                0.25 / (e / (3.7 * d) + 5.74 / re.powf(0.9)).log10().powi(2)
            };
            f / d * v * v / (2.0 * GRAVITY)
        }
    }
}

/// Loss coefficient K of an open valve.
fn valve_k(kind: ValveKind) -> f64 {
    match kind {
        ValveKind::Gate => 0.2,
        ValveKind::Ball => 0.05,
        ValveKind::Check => 2.5,
        ValveKind::Globe => 10.0,
    }
}

/// Loss coefficient K of a fitting for water going on through it (`straight`) or turning.
fn fitting_k(kind: FittingKind, straight: bool) -> f64 {
    match kind {
        FittingKind::Elbow { angle } => 0.9 * (angle / 90.0).clamp(0.0, 2.0),
        FittingKind::Coupling => 0.0,
        FittingKind::Reducer => 0.15,
        FittingKind::Tee | FittingKind::Cross => {
            if straight {
                0.6
            } else {
                1.8
            }
        }
        FittingKind::Wye => {
            if straight {
                0.4
            } else {
                1.0
            }
        }
    }
}

/// Outlets at even spacing along a pipe (a drip line).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Emitters {
    pub spacing: f64,
    /// Each one's flow, m³/s.
    pub flow: f64,
}

/// What the network is worked out with.
#[derive(Debug, Clone)]
pub struct Demand {
    /// The node the water comes in at.
    pub source: usize,
    /// Flow taken at nodes, m³/s.
    pub outlets: BTreeMap<usize, f64>,
    /// Pipes with outlets all along.
    pub emitters: BTreeMap<ElementId, Emitters>,
    pub friction: Friction,
    /// Count the losses at fittings and valves.
    pub fittings: bool,
}

/// One pipe (a piece between two nodes), in the direction of the flow.
#[derive(Debug, Clone, PartialEq)]
pub struct PipeFlow {
    pub run: ElementId,
    pub from: usize,
    pub to: usize,
    pub length: f64,
    pub inside: f64,
    /// Flow coming in, m³/s (what emitters along it take is in it).
    pub flow: f64,
    pub speed: f64,
    /// Head lost by friction, and at the fitting or valve it starts from, meters.
    pub friction: f64,
    pub local: f64,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Hydraulics {
    /// The pipes the water reaches, from the source on.
    pub pipes: Vec<PipeFlow>,
    /// Head lost from the source to each node reached, meters.
    pub lost: BTreeMap<usize, f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HydraulicError {
    /// The network closes on itself at this node: its flows are not set by the outlets alone.
    Loop(usize),
    /// An outlet the water does not reach.
    Unreached(usize),
}

/// The inside diameter and the material of pipe `run`.
pub fn bore(project: &Project, run: ElementId) -> Option<(f64, Option<PipeMaterial>)> {
    let t = project.element_type(project.element(run)?.type_id)?;
    if let Some((series, row)) = project.pipe_row(&t.data) {
        return (row.di > 0.0).then_some((row.di, Some(series.material)));
    }
    let TypeData::Pipe { diameter, inside, .. } = &t.data else { return None };
    let d = inside.unwrap_or(*diameter);
    (d > 0.0).then_some((d, None))
}

/// Work out the network from `demand.source`.
pub fn solve(project: &Project, net: &MepNetwork, demand: &Demand) -> Result<Hydraulics, HydraulicError> {
    let adjacency = net.adjacency();
    // The tree of pipes from the source: (edge, from, to) in the order reached.
    let mut order: Vec<(usize, usize, usize)> = Vec::new();
    let mut came: BTreeMap<usize, Option<usize>> = BTreeMap::from([(demand.source, None)]);
    let mut queue = VecDeque::from([demand.source]);
    while let Some(n) = queue.pop_front() {
        let by = came.get(&n).copied().flatten();
        for &(edge, to) in adjacency.get(n).into_iter().flatten() {
            if Some(edge) == by {
                continue;
            }
            if came.contains_key(&to) {
                return Err(HydraulicError::Loop(to));
            }
            came.insert(to, Some(edge));
            order.push((edge, n, to));
            queue.push_back(to);
        }
    }
    if let Some(n) = demand.outlets.keys().find(|n| !came.contains_key(n)) {
        return Err(HydraulicError::Unreached(*n));
    }
    // Flows add up from the ends back to the source.
    let along = |edge: usize| {
        let e = net.edges.get(edge)?;
        let m = demand.emitters.get(&e.run)?;
        let count = (e.length / m.spacing + 1e-6).floor().max(0.0);
        (count > 0.0).then_some((count, m.flow))
    };
    let mut past: BTreeMap<usize, f64> = demand.outlets.clone();
    let mut flows = BTreeMap::new();
    for &(edge, from, to) in order.iter().rev() {
        let out = past.get(&to).copied().unwrap_or(0.0);
        let flow = out + along(edge).map_or(0.0, |(n, q)| n * q);
        flows.insert(edge, (flow, out));
        *past.entry(from).or_default() += flow;
    }
    // Losses add up from the source on.
    let mut out = Hydraulics { pipes: Vec::new(), lost: BTreeMap::from([(demand.source, 0.0)]) };
    for (edge, from, to) in order {
        let Some(e) = net.edges.get(edge) else { continue };
        let Some((d, material)) = bore(project, e.run) else { continue };
        let (flow, leaves) = flows.get(&edge).copied().unwrap_or_default();
        let slope = |q: f64| friction_slope(demand.friction, material, q, d);
        let friction = match along(edge) {
            None => slope(flow) * e.length,
            Some((count, q)) => {
                // From one emitter to the next with what is left; past the last, what goes on.
                let steps = (count as usize).min(MAX_EMITTERS);
                let (step, each) = (count * demand.emitters[&e.run].spacing / steps as f64, count * q / steps as f64);
                let lines: f64 = (0..steps).map(|i| slope(flow - i as f64 * each) * step).sum();
                lines + slope(leaves) * (e.length - step * steps as f64).max(0.0)
            }
        };
        let v = speed(flow, d);
        let k =
            if demand.fittings { local_k(project, net, came.get(&from).copied().flatten(), edge, from) } else { 0.0 };
        let local = k * v * v / (2.0 * GRAVITY);
        let before = out.lost.get(&from).copied().unwrap_or(0.0);
        out.lost.insert(to, before + friction + local);
        out.pipes.push(PipeFlow { run: e.run, from, to, length: e.length, inside: d, flow, speed: v, friction, local });
    }
    Ok(out)
}

/// The loss coefficient at node `at` for water coming by `from` and leaving by `edge`.
fn local_k(project: &Project, net: &MepNetwork, from: Option<usize>, edge: usize, at: usize) -> f64 {
    let valves: f64 = net
        .valves
        .iter()
        .filter(|(_, n)| *n == at)
        .filter_map(|(v, _)| project.element_type(project.element(*v)?.type_id)?.valve_kind())
        .map(valve_k)
        .sum();
    let away = |edge: usize| {
        let e = net.edges.get(edge)?;
        let other = if e.a == at { e.b } else { e.a };
        (net.nodes.get(other)?.point - net.nodes.get(at)?.point).try_normalize()
    };
    let Some(from) = from else { return valves };
    let straight = match (away(from), away(edge)) {
        (Some(a), Some(b)) => a.dot(b) < -0.9,
        _ => true,
    };
    let fittings: f64 = net.fittings.iter().filter(|f| f.node == at).map(|f| fitting_k(f.kind, straight)).sum();
    valves + fittings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn friction_matches_worked_values() {
        // 10 l/s in 100 mm, C 100: 10.67 · 0.01^1.852 / (100^1.852 · 0.1^4.8704) = 0.0309 m/m.
        let hw = friction_slope(Friction::HazenWilliams(Some(100.0)), None, 0.01, 0.1);
        assert!((hw - 0.030_9).abs() < 2e-4, "{hw}");
        // Laminar: 32 ν v / (g d²).
        let v = 0.05;
        let flow = v * std::f64::consts::PI * 0.02_f64.powi(2) / 4.0;
        let laminar = friction_slope(Friction::DarcyWeisbach(None), None, flow, 0.02);
        let exact = 32.0 * VISCOSITY * v / (GRAVITY * 0.02 * 0.02);
        assert!((laminar - exact).abs() < 1e-9 * exact.max(1.0), "{laminar} {exact}");
        // Turbulent, Re ≈ 1.27e5, smooth: f ≈ 0.0171 (Moody chart).
        let v = speed(0.01, 0.1);
        let s = friction_slope(Friction::DarcyWeisbach(Some(0.0)), None, 0.01, 0.1);
        let f = s * 0.1 * 2.0 * GRAVITY / (v * v);
        assert!((f - 0.0171).abs() < 3e-4, "{f}");
        assert_eq!(friction_slope(Friction::HazenWilliams(None), None, 0.0, 0.1), 0.0);
    }
}
