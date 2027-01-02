//! Steady flow in a pressure network, branched or with loops (issue #689):
//! the flow in each pipe from what its outlets take, the head lost in it by friction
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

/// The Reynolds numbers where laminar flow ends and turbulent flow is full.
const TRANSITION: (f64, f64) = (2000.0, 4000.0);

/// Most loops worked out.
pub const MAX_LOOPS: usize = 300;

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
            // Swamee and Jain's explicit form of Colebrook's equation.
            let turbulent = |re: f64| 0.25 / (e / (3.7 * d) + 5.74 / re.powf(0.9)).log10().powi(2);
            let (low, high) = TRANSITION;
            let f = if re < low {
                64.0 / re
            } else if re < high {
                // Between laminar and turbulent, from one to the other without a step.
                let (a, b) = (64.0 / low, turbulent(high));
                a + (b - a) * (re - low) / (high - low)
            } else {
                turbulent(re)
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
    /// Inside diameters to work with instead of the pipes' own, meters.
    pub bores: BTreeMap<ElementId, f64>,
}

/// One pipe (a piece between two nodes), in the direction of the flow.
#[derive(Debug, Clone, PartialEq)]
pub struct PipeFlow {
    pub run: ElementId,
    pub from: usize,
    pub to: usize,
    pub length: f64,
    pub inside: f64,
    /// Flow coming in, m³/s (what emitters along it take is in it; the
    /// greater one when they are fed from both ends).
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
    /// More than [`MAX_LOOPS`] loops.
    Loops(usize),
    /// The flows around the loops did not settle.
    Unsettled,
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

/// A pipe reached from the source, `from` → `to` as it was reached.
struct Reach {
    edge: usize,
    run: ElementId,
    from: usize,
    to: usize,
    length: f64,
    /// Inside diameter and material; `None` for a pipe without one, which loses nothing.
    bore: Option<(f64, Option<PipeMaterial>)>,
    /// How many emitters are along it, their spacing and each one's flow.
    emitters: Option<(f64, Emitters)>,
}

impl Reach {
    /// What the emitters along it take.
    fn taken(&self) -> f64 {
        self.emitters.map_or(0.0, |(n, m)| n * m.flow)
    }

    /// Head lost by friction from `from` to `to` when `flow` comes in at
    /// `from` (negative: it leaves there).
    fn friction(&self, by: Friction, flow: f64) -> f64 {
        let Some((d, material)) = self.bore else { return 0.0 };
        let slope = |q: f64| friction_slope(by, material, q.abs(), d).copysign(q);
        let Some((count, m)) = self.emitters else { return slope(flow) * self.length };
        // From one emitter to the next with what is left; past the last, what goes on.
        let steps = (count as usize).clamp(1, MAX_EMITTERS);
        let (step, each) = (count * m.spacing / steps as f64, count * m.flow / steps as f64);
        let lines: f64 = (0..steps).map(|i| slope(flow - i as f64 * each) * step).sum();
        lines + slope(flow - self.taken()) * (self.length - step * steps as f64).max(0.0)
    }

    /// Head lost from `from` to `to` at the fittings and valves (`k`) where water comes in.
    fn local(&self, k: f64, flow: f64) -> f64 {
        let Some((d, _)) = self.bore else { return 0.0 };
        let head = |q: f64| k * speed(q.max(0.0), d).powi(2) / (2.0 * GRAVITY);
        head(flow) - head(self.taken() - flow)
    }

    /// Water comes in at `from` (or at both ends, more there).
    fn forward(&self, flow: f64) -> bool {
        flow >= self.taken() - flow
    }
}

/// Work out the network from `demand.source`. Around each loop the flows
/// share out so that the head lost is the same either way.
pub fn solve(project: &Project, net: &MepNetwork, demand: &Demand) -> Result<Hydraulics, HydraulicError> {
    let adjacency = net.adjacency();
    // The tree of pipes from the source in the order reached, then those that close a loop.
    let mut reached: Vec<(usize, usize, usize)> = Vec::new();
    let mut closing: Vec<(usize, usize, usize)> = Vec::new();
    let mut came: BTreeMap<usize, Option<usize>> = BTreeMap::from([(demand.source, None)]);
    let mut used = std::collections::BTreeSet::new();
    let mut queue = VecDeque::from([demand.source]);
    while let Some(n) = queue.pop_front() {
        for &(edge, to) in adjacency.get(n).into_iter().flatten() {
            if to == n || !used.insert(edge) {
                continue;
            }
            if came.contains_key(&to) {
                closing.push((edge, n, to));
                continue;
            }
            // The pipe's place in the list, to walk back to the source.
            came.insert(to, Some(reached.len()));
            reached.push((edge, n, to));
            queue.push_back(to);
        }
    }
    if let Some(n) = demand.outlets.keys().find(|n| !came.contains_key(n)) {
        return Err(HydraulicError::Unreached(*n));
    }
    if closing.len() > MAX_LOOPS {
        return Err(HydraulicError::Loops(closing.len()));
    }
    let tree = reached.len();
    let pipes: Vec<Reach> = reached
        .into_iter()
        .chain(closing)
        .filter_map(|(edge, from, to)| {
            let e = net.edges.get(edge)?;
            let emitters = demand.emitters.get(&e.run).and_then(|m| {
                let count = (e.length / m.spacing + 1e-6).floor().max(0.0);
                (count > 0.0).then_some((count, *m))
            });
            let bore = bore(project, e.run).map(|(d, m)| (demand.bores.get(&e.run).copied().unwrap_or(d), m));
            Some(Reach { edge, run: e.run, from, to, length: e.length, bore, emitters })
        })
        .collect();
    // Flows add up from the ends back to the source, with nothing coming in
    // at the start of the pipes that close loops.
    let mut past: BTreeMap<usize, f64> = demand.outlets.clone();
    for x in pipes.iter().skip(tree) {
        *past.entry(x.to).or_default() += x.taken();
    }
    let mut flows = vec![0.0; pipes.len()];
    for (x, flow) in pipes.iter().zip(&mut flows).take(tree).rev() {
        *flow = past.get(&x.to).copied().unwrap_or(0.0) + x.taken();
        *past.entry(x.from).or_default() += *flow;
    }
    let coefficients = |flows: &[f64]| -> Vec<f64> {
        if !demand.fittings {
            return vec![0.0; pipes.len()];
        }
        // What comes in at each node by each pipe, the greatest first.
        let mut by: BTreeMap<usize, (usize, f64)> = BTreeMap::new();
        for (x, &q) in pipes.iter().zip(flows) {
            let out = q - x.taken();
            let (node, flow) = if out > 0.0 { (x.to, out) } else { (x.from, -q) };
            if flow > 0.0 && by.get(&node).is_none_or(|b| b.1 < flow) {
                by.insert(node, (x.edge, flow));
            }
        }
        let tree_edge = |n: usize| came.get(&n).copied().flatten().and_then(|i| pipes.get(i)).map(|x| x.edge);
        pipes
            .iter()
            .zip(flows)
            .map(|(x, &q)| {
                let at = if x.forward(q) { x.from } else { x.to };
                let from = by.get(&at).map(|b| b.0).or_else(|| tree_edge(at)).filter(|e| *e != x.edge);
                local_k(project, net, from, x.edge, at)
            })
            .collect()
    };
    let mut k = coefficients(&flows);
    if pipes.len() > tree {
        let loops: Vec<Vec<(usize, f64)>> = (tree..pipes.len()).map(|i| around(&pipes, &came, i)).collect();
        // The coefficients follow which way the water goes, which follows them: a few rounds settle both.
        for round in 0..10 {
            balance(&pipes, &loops, &k, demand.friction, &mut flows)?;
            let now = coefficients(&flows);
            if now == k || round == 9 {
                break;
            }
            k = now;
        }
    }
    // Losses add up from the source on.
    let mut out = Hydraulics { pipes: Vec::new(), lost: BTreeMap::from([(demand.source, 0.0)]) };
    for (i, ((x, &q), &k)) in pipes.iter().zip(&flows).zip(&k).enumerate() {
        let (friction, local) = (x.friction(demand.friction, q), x.local(k, q));
        if i < tree {
            let before = out.lost.get(&x.from).copied().unwrap_or(0.0);
            out.lost.insert(x.to, before + friction + local);
        }
        let Some((d, _)) = x.bore else { continue };
        let forward = x.forward(q);
        let (from, to, flow, sign) = if forward { (x.from, x.to, q, 1.0) } else { (x.to, x.from, x.taken() - q, -1.0) };
        out.pipes.push(PipeFlow {
            run: x.run,
            from,
            to,
            length: x.length,
            inside: d,
            flow,
            speed: speed(flow, d),
            // Without the minus sign of a zero.
            friction: sign * friction + 0.0,
            local: sign * local + 0.0,
        });
    }
    if pipes.len() > tree {
        let lost = |n: usize| out.lost.get(&n).copied().unwrap_or(0.0);
        let mut ordered = std::mem::take(&mut out.pipes);
        ordered.sort_by(|a, b| lost(a.from).total_cmp(&lost(b.from)));
        out.pipes = ordered;
    }
    Ok(out)
}

/// The loop that pipe `closing` closes: its pipes and which way each goes,
/// along `closing` and back through the tree.
fn around(pipes: &[Reach], came: &BTreeMap<usize, Option<usize>>, closing: usize) -> Vec<(usize, f64)> {
    let mut signs: BTreeMap<usize, f64> = BTreeMap::from([(closing, 1.0)]);
    let Some(x) = pipes.get(closing) else { return Vec::new() };
    for (mut node, sign) in [(x.from, 1.0), (x.to, -1.0)] {
        // The tree has no cycles, so this ends at the source.
        while let Some(i) = came.get(&node).copied().flatten() {
            *signs.entry(i).or_default() += sign;
            let Some(up) = pipes.get(i) else { break };
            node = up.from;
        }
    }
    signs.into_iter().filter(|(_, s)| *s != 0.0).collect()
}

/// Turn the flows around `loops` until the head lost around each is nothing
/// (Newton's method; the losses grow with the flows, so there is one answer).
fn balance(
    pipes: &[Reach],
    loops: &[Vec<(usize, f64)>],
    k: &[f64],
    by: Friction,
    flows: &mut Vec<f64>,
) -> Result<(), HydraulicError> {
    let loss = |i: usize, q: f64| {
        pipes.get(i).map_or(0.0, |x| x.friction(by, q) + x.local(k.get(i).copied().unwrap_or(0.0), q))
    };
    let heads = |flows: &[f64]| -> Vec<f64> {
        let each: Vec<f64> = flows.iter().enumerate().map(|(i, q)| loss(i, *q)).collect();
        loops.iter().map(|l| l.iter().map(|(i, s)| s * each.get(*i).copied().unwrap_or(0.0)).sum()).collect()
    };
    let size = |g: &[f64]| g.iter().map(|x| x * x).sum::<f64>().sqrt();
    let scale = flows.iter().fold(0.0_f64, |m, q| m.max(q.abs()));
    if scale <= 0.0 {
        return Ok(());
    }
    // How each pipe's loops cross it.
    let mut crossing: Vec<Vec<(usize, f64)>> = vec![Vec::new(); pipes.len()];
    for (l, pipes) in loops.iter().enumerate() {
        for (i, s) in pipes {
            if let Some(c) = crossing.get_mut(*i) {
                c.push((l, *s));
            }
        }
    }
    let mut g = heads(flows);
    for _ in 0..200 {
        // A hundredth of a millimeter of water.
        if g.iter().all(|x| x.abs() < 1e-5) {
            return Ok(());
        }
        let n = loops.len();
        let mut m = vec![vec![0.0; n + 1]; n];
        for (i, c) in crossing.iter().enumerate().filter(|(_, c)| !c.is_empty()) {
            let q = flows.get(i).copied().unwrap_or(0.0);
            let step = (q.abs() * 1e-3).max(scale * 1e-5);
            let slope = ((loss(i, q + step) - loss(i, q - step)) / (2.0 * step)).max(1e-9);
            for (a, sa) in c {
                for (b, sb) in c {
                    m[*a][*b] += sa * sb * slope;
                }
            }
        }
        for (row, x) in m.iter_mut().zip(&g) {
            row[n] = -x;
        }
        let Some(turn) = eliminate(m) else { return Err(HydraulicError::Unsettled) };
        let (before, mut part) = (size(&g), 1.0);
        loop {
            let mut tried = flows.clone();
            for (l, t) in loops.iter().zip(&turn) {
                for (i, s) in l {
                    if let Some(q) = tried.get_mut(*i) {
                        *q += part * s * t;
                    }
                }
            }
            let now = heads(&tried);
            if size(&now) < before {
                *flows = tried;
                g = now;
                break;
            }
            part *= 0.5;
            if part < 1e-9 {
                return Err(HydraulicError::Unsettled);
            }
        }
    }
    Err(HydraulicError::Unsettled)
}

/// Solve `m`, each row ending with its right side.
fn eliminate(mut m: Vec<Vec<f64>>) -> Option<Vec<f64>> {
    let n = m.len();
    for c in 0..n {
        let pivot = (c..n).max_by(|a, b| m[*a][c].abs().total_cmp(&m[*b][c].abs()))?;
        m.swap(c, pivot);
        let lead = m[c].clone();
        if !lead[c].is_normal() {
            return None;
        }
        for row in m.iter_mut().skip(c + 1) {
            let f = row[c] / lead[c];
            if f != 0.0 {
                row.iter_mut().zip(&lead).skip(c).for_each(|(x, l)| *x -= f * l);
            }
        }
    }
    let mut x = vec![0.0; n];
    for c in (0..n).rev() {
        let known: f64 = (c + 1..n).map(|j| m[c][j] * x[j]).sum();
        x[c] = (m[c][n] - known) / m[c][c];
    }
    x.iter().all(|v| v.is_finite()).then_some(x)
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
