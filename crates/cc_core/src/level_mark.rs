//! Level marks: annotations that write the elevation of a point in a plan,
//! an elevation or a section — the finished level above a shelf line and
//! the raw (structural) level under it. Plans draw a circle with two filled
//! quarters on the point; elevations and sections a triangle pointing down
//! to it. Like text notes, a mark lives in one view (`view`).
//!
//! The levels are measured from the model (see `cc_geom::level_mark`) unless
//! the mark sets them; the type adds its `datum` (the value written for the
//! project's zero, e.g. 100.00) and the suffixes after each value.
//!
//! A mark is one of the spot dimensions ([`SpotKind`]): besides the level
//! of its point, a plan mark can write the point's coordinates (east and
//! north, from the type's `origin` along the site's true north) or the
//! slope of the surface under it, with an arrow pointing down the slope.

use crate::ViewId;
use glam::DVec2;
use serde::{Deserialize, Serialize};

/// A level mark in a view.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LevelMark {
    pub view: ViewId,
    /// The point measured, in the view's drawing coordinates: a plan point,
    /// or in elevations and sections a point whose `y` is its elevation.
    pub position: DVec2,
    /// The values on the left of the symbol instead of the right.
    #[serde(default)]
    pub flip: bool,
    /// Finished level written instead of the measured one (meters, an
    /// elevation of the project, before the type's datum is added).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finished: Option<f64>,
    /// Raw level written instead of the measured one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw: Option<f64>,
    /// Whether the raw level is written (when there is one: set, or measured
    /// on a floor with layers over its structure).
    #[serde(default = "yes")]
    pub show_raw: bool,
    /// What it writes: the level (the default), coordinates or a slope.
    #[serde(default, skip_serializing_if = "SpotKind::is_default")]
    pub spot: SpotKind,
}

/// What a spot dimension writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpotKind {
    /// The level of the point (finished and raw).
    #[default]
    Elevation,
    /// The point's east and north coordinates (plans only).
    Coordinates,
    /// The slope of the surface under the point, with an arrow down it (plans only).
    Slope,
}

impl SpotKind {
    pub const ALL: [SpotKind; 3] = [SpotKind::Elevation, SpotKind::Coordinates, SpotKind::Slope];

    pub fn is_default(&self) -> bool {
        *self == SpotKind::Elevation
    }

    pub fn code(self) -> &'static str {
        match self {
            SpotKind::Elevation => "elevation",
            SpotKind::Coordinates => "coordinates",
            SpotKind::Slope => "slope",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.code().eq_ignore_ascii_case(code.trim()))
    }

    /// Whether views of `kind` can hold it: levels anywhere marks go,
    /// coordinates and slopes in plans.
    pub fn fits(self, plan: bool) -> bool {
        plan || self == SpotKind::Elevation
    }
}

/// How a slope is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SlopeFormat {
    /// Rise over run in percent: `8.3 %`.
    #[default]
    Percent,
    /// The angle from the horizontal: `4.76°`.
    Degrees,
    /// Run for a rise of one: `1:12.0`.
    Ratio,
}

impl SlopeFormat {
    pub const ALL: [SlopeFormat; 3] = [SlopeFormat::Percent, SlopeFormat::Degrees, SlopeFormat::Ratio];

    pub fn is_default(&self) -> bool {
        *self == SlopeFormat::Percent
    }

    pub fn code(self) -> &'static str {
        match self {
            SlopeFormat::Percent => "percent",
            SlopeFormat::Degrees => "degrees",
            SlopeFormat::Ratio => "ratio",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.code().eq_ignore_ascii_case(code.trim()))
    }

    /// A slope (rise over run) written this way, with `comma` as the
    /// decimal separator when asked.
    pub fn write(self, slope: f64, comma: bool) -> String {
        let slope = slope.abs();
        let text = match self {
            SlopeFormat::Percent => format!("{:.1} %", slope * 100.0),
            SlopeFormat::Degrees => format!("{:.2}°", slope.atan().to_degrees()),
            SlopeFormat::Ratio if slope < 1e-9 => "—".to_string(),
            SlopeFormat::Ratio => format!("1:{:.1}", 1.0 / slope),
        };
        if comma { text.replace('.', ",") } else { text }
    }
}

/// Whether both coordinates are zero (serde's skip test of a type's `origin`).
pub fn is_zero(origin: &[f64; 2]) -> bool {
    origin.iter().all(|v| *v == 0.0)
}

fn yes() -> bool {
    true
}

impl LevelMark {
    pub fn new(view: ViewId, position: DVec2) -> Self {
        Self { view, position, flip: false, finished: None, raw: None, show_raw: true, spot: SpotKind::Elevation }
    }

    /// Replace invalid values (non-finite, out of range); returns how many changed.
    pub fn repair(&mut self) -> usize {
        let mut n = 0;
        if !self.position.is_finite() || self.position.abs().max_element() > MAX_COORD {
            self.position = DVec2::ZERO;
            n += 1;
        }
        for v in [&mut self.finished, &mut self.raw] {
            if v.is_some_and(|x| !x.is_finite() || x.abs() > MAX_LEVEL) {
                *v = None;
                n += 1;
            }
        }
        n
    }
}

/// Largest coordinate a type gives the project origin, meters.
pub const MAX_ORIGIN: f64 = 1e8;

/// Farthest a mark's point goes from the origin, meters.
const MAX_COORD: f64 = 1e7;

/// Largest level a mark writes either way from zero, meters (datum included).
pub const MAX_LEVEL: f64 = 1e5;

/// Text size of the default type, paper millimeters.
pub const DEFAULT_TEXT_SIZE: f64 = 2.5;

/// The type a project gets with its first level mark, with the suffixes
/// `name` gives the keys `tpl-level-mark-finished` and `tpl-level-mark-raw`
/// (in the interface language).
pub fn default_type(name: &dyn Fn(&str) -> String) -> crate::TypeData {
    crate::TypeData::LevelMark {
        text_size: DEFAULT_TEXT_SIZE,
        datum: 0.0,
        finished_suffix: name("tpl-level-mark-finished"),
        raw_suffix: name("tpl-level-mark-raw"),
        font: Default::default(),
        slope_format: SlopeFormat::Percent,
        origin: [0.0, 0.0],
    }
}

/// Replace invalid type values; returns how many changed.
pub fn repair_type(text_size: &mut f64, datum: &mut f64, origin: &mut [f64; 2]) -> usize {
    let mut n = 0;
    if origin.iter().any(|v| !v.is_finite() || v.abs() > MAX_ORIGIN) {
        *origin = [0.0, 0.0];
        n += 1;
    }
    if !text_size.is_finite() || !(0.5..=50.0).contains(text_size) {
        *text_size = DEFAULT_TEXT_SIZE;
        n += 1;
    }
    if !datum.is_finite() || datum.abs() > MAX_LEVEL {
        *datum = 0.0;
        n += 1;
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repair_resets_bad_values() {
        let mut m = LevelMark { finished: Some(f64::NAN), raw: Some(1e9), ..LevelMark::new(ViewId(1), DVec2::NAN) };
        assert_eq!(m.repair(), 3);
        assert_eq!((m.position, m.finished, m.raw), (DVec2::ZERO, None, None));
        let (mut size, mut datum, mut origin) = (0.0, f64::INFINITY, [f64::NAN, 0.0]);
        assert_eq!(repair_type(&mut size, &mut datum, &mut origin), 3);
        assert_eq!((size, datum, origin), (DEFAULT_TEXT_SIZE, 0.0, [0.0, 0.0]));
    }

    #[test]
    fn old_marks_show_the_raw_level() {
        let m: LevelMark = ron::from_str("(view: (3), position: (1.0, 2.0))").unwrap();
        assert!(m.show_raw && !m.flip && m.finished.is_none());
        assert_eq!(m.spot, SpotKind::Elevation);
    }

    #[test]
    fn slopes_are_written_as_percent_degrees_or_ratio() {
        assert_eq!(SlopeFormat::Percent.write(1.0 / 12.0, false), "8.3 %");
        assert_eq!(SlopeFormat::Degrees.write(1.0, true), "45,00°");
        assert_eq!(SlopeFormat::Ratio.write(0.05, false), "1:20.0");
        assert_eq!(SlopeFormat::Ratio.write(0.0, false), "—");
    }
}
