//! Supports of pipes (issue #697): how far apart they stand, where along a
//! run they go, and the built-in clamp.
//!
//! A support is a component holding on to a pipe
//! ([`crate::ComponentHost::Pipe`]) of a type whose service data is
//! [`crate::MepData::PipeSupport`]. Its first three instance parameters take,
//! in order: the outside diameter of the pipe, the length of the hanger from
//! the pipe's axis up to the slab over it (0 for none), and 1 on a riser (0
//! elsewhere). Its frame stands on the axis of the pipe, X along it. Any
//! component made this way can take the place of the built-in clamp.
//!
//! The spacings come from the pipe series ([`SupportRow`]); a series without
//! them, or a type without a series, takes [`default_spacing`], which is
//! indicative only.

use crate::component::{ComponentItem, ComponentParam, ComponentShape};
use crate::pipe_series::{PipeMaterial, PipeSeries, PipeUse};
use crate::profile::{ProfilePoint, SketchPlane};
use crate::{ComponentDef, ElementTypeId, MepData, ParamKind, Project, TypeData};
use serde::{Deserialize, Serialize};

/// Least and greatest distance between supports, meters.
pub const MIN_SPACING: f64 = 0.05;
pub const MAX_SPACING: f64 = 20.0;
/// Highest temperature of a row, °C.
pub const MAX_TEMPERATURE: f64 = 400.0;
/// Most support rows in a series.
pub const MAX_SUPPORT_ROWS: usize = 1024;
/// Most supports along one pipe.
pub const MAX_SUPPORTS: usize = 2000;
/// Temperatures supposed of cold and hot water, °C.
pub const COLD: f64 = 20.0;
pub const HOT: f64 = 60.0;

/// The greatest distances between the supports of one size of a series.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SupportRow {
    /// Label of the size.
    pub size: String,
    /// Along horizontal runs, meters.
    pub horizontal: f64,
    /// Along risers, meters.
    pub vertical: f64,
    /// Up to this temperature, °C (`None`: whatever it is).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
}

impl SupportRow {
    pub fn check(&self) -> Result<(), String> {
        for (name, v) in [("horizontal", self.horizontal), ("vertical", self.vertical)] {
            if !(v.is_finite() && (MIN_SPACING..=MAX_SPACING).contains(&v)) {
                return Err(format!("the {name} support spacing {v} is out of range"));
            }
        }
        match self.temperature {
            Some(t) if !(t.is_finite() && (0.0..=MAX_TEMPERATURE).contains(&t)) => {
                Err(format!("the support temperature {t} is out of range"))
            }
            _ => Ok(()),
        }
    }

    /// What no two rows of a series share: size and temperature.
    pub(crate) fn key(&self) -> (String, Option<i64>) {
        (self.size.clone(), self.temperature.map(|t| (t * 100.0).round() as i64))
    }
}

/// The greatest distances between supports, meters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spacing {
    pub horizontal: f64,
    pub vertical: f64,
    /// Given by the pipe's series, not the indicative ones.
    pub from_series: bool,
}

/// The last value of `rows` (outside diameter in millimeters, spacing) whose
/// diameter is not over `mm`; under the first, less in proportion.
fn at_least(rows: &[(f64, f64)], mm: f64) -> f64 {
    let Some(first) = rows.first() else { return 1.0 };
    match rows.iter().rfind(|(d, _)| *d <= mm + 0.5) {
        Some((_, s)) => *s,
        None => first.1 * mm / first.0,
    }
}

/// Indicative distances between the supports of a pipe `de` across (meters)
/// at `temperature` (°C), for series that give none; the maker's figures
/// come first. Plastic drains take ten diameters; PVC and CPVC the usual
/// tables of building specifications; the rest the figures of model
/// plumbing codes, on the safe side.
pub fn default_spacing(material: PipeMaterial, drain: bool, de: f64, temperature: f64) -> Spacing {
    use PipeMaterial as M;
    const PVC: [(f64, f64); 9] = [
        (20.0, 0.9),
        (25.0, 1.0),
        (32.0, 1.1),
        (40.0, 1.3),
        (50.0, 1.5),
        (60.0, 1.7),
        (75.0, 1.9),
        (85.0, 2.1),
        (110.0, 2.5),
    ];
    const CPVC_WARM: [(f64, f64); 6] = [(15.0, 1.1), (22.0, 1.2), (28.0, 1.4), (35.0, 1.5), (42.0, 1.7), (54.0, 2.0)];
    const CPVC_HOT: [(f64, f64); 2] = [(15.0, 0.9), (35.0, 1.2)];
    let mm = if de.is_finite() { (de * 1000.0).max(1.0) } else { 20.0 };
    let plastic = !matches!(material, M::Copper | M::Steel | M::CastIron);
    let soft = if temperature > 40.0 { 0.8 } else { 1.0 };
    let horizontal = match material {
        _ if drain && plastic => 10.0 * mm / 1000.0,
        M::Pvc => at_least(&PVC, mm) * soft,
        M::Cpvc if temperature > 60.0 => at_least(&CPVC_HOT, mm),
        M::Cpvc => at_least(&CPVC_WARM, mm),
        M::Ppr | M::Pe | M::Pex if mm <= 32.5 => 0.8 * soft,
        M::Ppr => 0.9 * soft,
        M::Pe | M::Pex => 1.2 * soft,
        M::Copper if mm <= 36.0 => 1.8,
        M::Copper => 3.0,
        M::Steel if mm <= 34.5 => 2.4,
        M::Steel => 3.6,
        M::CastIron => 1.5,
    };
    let vertical = match material {
        M::Copper => 3.0,
        M::Steel | M::CastIron => 4.5,
        _ => 2.0,
    };
    Spacing { horizontal: horizontal.clamp(MIN_SPACING, MAX_SPACING), vertical, from_series: false }
}

impl PipeSeries {
    /// The support row of `size` at `temperature`: the coolest that reaches it.
    pub fn support_row(&self, size: &str, temperature: f64) -> Option<&SupportRow> {
        let up_to = |r: &SupportRow| r.temperature.unwrap_or(f64::INFINITY);
        self.supports
            .iter()
            .filter(|r| r.size == size && up_to(r) >= temperature)
            .min_by(|a, b| up_to(a).total_cmp(&up_to(b)))
    }
}

impl Project {
    /// How far apart the supports of pipes of type `ty` stand at
    /// `temperature` (°C); `drain` for a pipe of a drainage system.
    pub fn support_spacing(&self, ty: ElementTypeId, drain: bool, temperature: f64) -> Spacing {
        let data = self.element_type(ty).map(|t| &t.data);
        if let Some((series, size)) = data.and_then(|d| self.pipe_row(d)) {
            let drain = drain || series.use_ == PipeUse::Drain;
            return match series.support_row(&size.size, temperature) {
                Some(r) => Spacing { horizontal: r.horizontal, vertical: r.vertical, from_series: true },
                None => default_spacing(series.material, drain, size.de, temperature),
            };
        }
        let metal = matches!(data, Some(TypeData::Pipe { material, .. })
            if self.material(material).is_some_and(|m| m.identity.class == crate::material::MaterialClass::Metal));
        let de = self.element_type(ty).and_then(|t| t.diameter()).unwrap_or(0.02);
        default_spacing(if metal { PipeMaterial::Steel } else { PipeMaterial::Pvc }, drain, de, temperature)
    }

    /// Whether component type `ty` is a pipe support.
    pub fn is_pipe_support(&self, ty: ElementTypeId) -> bool {
        matches!(self.element_type(ty).map(|t| &t.data),
            Some(TypeData::Component { def, .. }) if def.mep == Some(MepData::PipeSupport))
    }
}

/// What a run has besides its two ends that wants a support by it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stop {
    /// A valve this far along: a support on each side.
    Valve(f64),
    /// A branch this far along: a support past it.
    Branch(f64),
}

/// Where the supports of a run `length` long go, meters from its start: one
/// `end` away from each of its ends and `stops`, the rest shared evenly so
/// that none is more than `spacing` from the next. An end that is not
/// `held` goes on into another pipe, whose support stands `end` before it.
/// A run too short for two takes one in its middle.
pub fn positions(length: f64, held: [bool; 2], stops: &[Stop], spacing: f64, end: f64) -> Vec<f64> {
    if !(length.is_finite() && length > 0.0 && spacing.is_finite() && spacing > 0.0 && end.is_finite()) {
        return Vec::new();
    }
    let end = end.clamp(0.0, spacing / 2.0);
    // Two supports nearer than this are one.
    let near = end.max(0.05);
    if held == [true, true] && length < 2.0 * end + near {
        return vec![length / 2.0];
    }
    let first = if held[0] { end } else { -end };
    let last = if held[1] { length - end } else { length + end };
    let mut fixed = vec![first];
    let mut wanted: Vec<f64> = stops
        .iter()
        .flat_map(|s| match *s {
            Stop::Valve(at) => vec![at - end, at + end],
            Stop::Branch(at) => vec![at + end],
        })
        .filter(|v| v.is_finite())
        .collect();
    wanted.sort_by(f64::total_cmp);
    for v in wanted {
        if fixed.last().is_none_or(|l| v - l > near - 1e-9) && last - v > near - 1e-9 {
            fixed.push(v);
        }
    }
    fixed.push(last);
    let mut out = Vec::new();
    for (i, w) in fixed.windows(2).enumerate() {
        if i == 0 && held[0] {
            out.push(w[0]);
        }
        let parts = ((w[1] - w[0]) / spacing - 1e-9).ceil().clamp(1.0, MAX_SUPPORTS as f64) as usize;
        let step = (w[1] - w[0]) / parts as f64;
        out.extend((1..=parts).map(|k| w[0] + step * k as f64));
    }
    if !held[1] {
        out.pop();
    }
    // Past an end that goes on, the other pipe has them.
    out.retain(|v| (-1e-9..=length + 1e-9).contains(v));
    out.truncate(MAX_SUPPORTS);
    out
}

/// The built-in support, a clamp round the pipe on a rod from the slab over
/// it: names of the component and of its type, and the component.
pub fn library(n: &dyn Fn(&str) -> String) -> (String, String, ComponentDef) {
    let (d, h, v) = (n("tpl-param-diameter"), n("tpl-param-hanger"), n("tpl-param-riser"));
    let steel = n("tpl-mat-steel");
    let param = |name: &str, value: f64, kind: ParamKind| ComponentParam {
        name: name.to_string(),
        value,
        kind,
        instance: true,
        ..Default::default()
    };
    let piece = |name: String, shape: ComponentShape, visible: String| ComponentItem {
        name,
        shape,
        material: steel.clone(),
        in_plan: true,
        void: false,
        plan_only: false,
        detail: Default::default(),
        visible,
        array: None,
    };
    let radius = format!("({d} / 2 + 0.004)");
    let corner = |u: &str, w: &str| ProfilePoint {
        u: u.replace('R', &radius),
        v: w.replace('R', &radius),
        radius: radius.clone(),
        ..Default::default()
    };
    let ring = ComponentShape::Profile {
        plane: SketchPlane::Side,
        points: vec![corner("R", "0"), corner("0", "R"), corner("0 - R", "0"), corner("0", "0 - R")],
        offset: "0 - 0.0125".into(),
        depth: "0.025".into(),
    };
    let cylinder = |z: String, radius: &str, height: String| ComponentShape::Cylinder {
        x: "0".into(),
        y: "0".into(),
        z,
        radius: radius.into(),
        height,
    };
    let def = ComponentDef {
        params: vec![
            param(&d, 0.025, ParamKind::Length),
            param(&h, 0.0, ParamKind::Length),
            param(&v, 0.0, ParamKind::Boolean),
        ],
        items: vec![
            piece(n("tpl-part-clamp"), ring, format!("1 - {v}")),
            piece(n("tpl-part-clamp"), cylinder("0 - 0.0125".into(), &radius, "0.025".into()), v.clone()),
            piece(n("tpl-part-rod"), cylinder(format!("{d} / 2"), "0.004", format!("{h} - {d} / 2")), h.clone()),
        ],
        mep: Some(MepData::PipeSupport),
        ..Default::default()
    };
    (n("tpl-comp-pipe-support"), n("tpl-type-pipe-support"), def)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(got: &[f64], want: &[f64]) {
        assert!(got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-9), "{got:?} {want:?}");
    }

    #[test]
    fn supports_share_a_run_evenly() {
        let both = [true, true];
        close(&positions(3.2, both, &[], 1.0, 0.1), &[0.1, 1.1, 2.1, 3.1]);
        close(&positions(3.3, both, &[], 1.0, 0.1), &[0.1, 0.875, 1.65, 2.425, 3.2]);
        close(&positions(0.2, both, &[], 1.0, 0.1), &[0.1]);
        // A valve has one on each side, a branch one past it.
        close(&positions(2.2, both, &[Stop::Valve(1.1)], 1.0, 0.1), &[0.1, 1.0, 1.2, 2.1]);
        close(&positions(2.2, both, &[Stop::Branch(1.0)], 1.0, 0.1), &[0.1, 1.1, 2.1]);
        // Two pipes in line share the support at their joint.
        let (a, b) = (positions(2.0, [true, true], &[], 1.0, 0.1), positions(2.0, [false, true], &[], 1.0, 0.1));
        close(&a, &[0.1, 1.0, 1.9]);
        close(&b, &[0.9, 1.9]);
        assert!(positions(f64::NAN, both, &[], 1.0, 0.1).is_empty());
        assert!(positions(1e12, both, &[], 1.0, 0.1).len() <= MAX_SUPPORTS);
    }

    #[test]
    fn no_two_supports_are_farther_apart_than_the_spacing() {
        for i in 1..400 {
            let length = f64::from(i) * 0.037;
            let stops = [Stop::Valve(length * 0.4), Stop::Branch(length * 0.45), Stop::Branch(length * 0.8)];
            let at = positions(length, [true, true], &stops, 0.8, 0.15);
            assert!(at.windows(2).all(|w| w[1] - w[0] <= 0.8 + 1e-9 && w[1] > w[0]), "{length}: {at:?}");
            assert!(at.iter().all(|v| (0.0..=length).contains(v)), "{length}: {at:?}");
        }
    }

    #[test]
    fn default_spacings_follow_material_size_and_temperature() {
        let h = |m, drain, de, t| default_spacing(m, drain, de, t).horizontal;
        assert_eq!(h(PipeMaterial::Pvc, false, 0.025, 20.0), 1.0);
        assert_eq!(h(PipeMaterial::Pvc, false, 0.110, 20.0), 2.5);
        assert_eq!(h(PipeMaterial::Pvc, true, 0.100, 20.0), 1.0);
        assert_eq!(h(PipeMaterial::Cpvc, false, 0.022, 60.0), 1.2);
        assert_eq!(h(PipeMaterial::Cpvc, false, 0.022, 80.0), 0.9);
        assert!(h(PipeMaterial::Ppr, false, 0.025, 60.0) < h(PipeMaterial::Ppr, false, 0.025, 20.0));
        assert_eq!(default_spacing(PipeMaterial::Copper, false, 0.022, 60.0).vertical, 3.0);
    }

    #[test]
    fn the_built_in_clamp_resolves_on_runs_and_risers() {
        let (_, _, def) = library(&|k| k.rsplit('-').next().unwrap_or(k).to_string());
        let with = |h: f64, v: f64| {
            let values = [("diameter".to_string(), 0.05), ("hanger".to_string(), h), ("riser".to_string(), v)];
            let (parts, errors) = def.resolve(&values.into_iter().collect());
            assert!(errors.is_empty(), "{errors:?}");
            parts
        };
        let parts = with(0.5, 0.0);
        assert_eq!(parts.len(), 2);
        assert!((parts.iter().map(|p| p.z1).fold(0.0, f64::max) - 0.5).abs() < 1e-9);
        assert!((parts.iter().map(|p| p.z0).fold(0.0, f64::min) + 0.029).abs() < 1e-6, "round the pipe");
        assert_eq!(with(0.0, 0.0).len(), 1);
        assert_eq!(with(0.0, 1.0).len(), 1);
    }
}
