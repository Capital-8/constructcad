//! Level marks: the finished level above a shelf line and the raw level
//! under it, beside a symbol on the point measured. Plans draw a circle
//! with two filled quarters crossed by the shelf and a vertical line;
//! elevations and sections a triangle pointing down to the point on a stem
//! that the shelf crosses. Sizes are paper millimeters converted with the
//! view scale, like the other annotations.
//!
//! Spot coordinates draw a cross on the point with the north coordinate
//! over the shelf and the east one under it; spot slopes an arrow through
//! the point down the slope, the slope written over it.

use crate::drawing::Anchor;
use crate::{Drawing2D, LineStyle};
use cc_core::level_mark::{LevelMark, SpotKind};
use cc_core::{ElementId, ElementKind, Project, TypeData, View};
use cc_geom::ModelGeometry;
use glam::DVec2;
use std::f64::consts::{FRAC_PI_2, PI};

/// Fill of the symbols.
const SYMBOL_FILL: [u8; 4] = [20, 20, 20, 255];

/// The texts a mark writes: the finished level, then the raw one when it
/// has one, each with its sign, the type's datum added, and its suffix.
pub fn texts(
    project: &Project,
    geom: Option<&ModelGeometry>,
    view: &View,
    mark: &LevelMark,
    data: &TypeData,
) -> Option<Vec<String>> {
    spot(project, geom, view, mark, data).map(|s| s.lines)
}

/// What a spot dimension writes, and the plan direction down the slope of a spot slope.
pub struct Spot {
    pub lines: Vec<String>,
    pub downhill: Option<DVec2>,
}

/// What `mark` writes in `view` (none where it cannot be measured: levels
/// outside views with levels, coordinates and slopes outside plans).
pub fn spot(
    project: &Project,
    geom: Option<&ModelGeometry>,
    view: &View,
    mark: &LevelMark,
    data: &TypeData,
) -> Option<Spot> {
    let TypeData::LevelMark { datum, finished_suffix, raw_suffix, slope_format, origin, .. } = data else {
        return None;
    };
    if !mark.spot.fits(view.is_plan()) {
        return None;
    }
    match mark.spot {
        SpotKind::Elevation => {}
        SpotKind::Coordinates => {
            let (east, north) = cc_geom::level_mark::coordinates(project, *origin, mark.position);
            let lines =
                vec![format!("N {}", crate::format::meters(north)), format!("E {}", crate::format::meters(east))];
            return Some(Spot { lines, downhill: None });
        }
        SpotKind::Slope => {
            let level = view.level();
            let surface = geom.and_then(|g| cc_geom::level_mark::surface_at(project, g, level, mark.position));
            let comma = crate::format::current().1;
            let Some(surface) = surface.filter(|s| s.slope().is_finite()) else {
                return Some(Spot { lines: vec!["—".into()], downhill: None });
            };
            let lines = vec![slope_format.write(surface.slope(), comma)];
            return Some(Spot { lines, downhill: surface.downhill() });
        }
    }
    let levels = cc_geom::level_mark::levels(project, geom, view, mark)?;
    let text = |level: f64, suffix: &str| {
        let value = datum + level;
        let sign = if value < -5e-4 { "-" } else { "+" };
        format!("{sign} {} {suffix}", crate::format::meters(value.abs())).trim_end().to_string()
    };
    let mut lines = vec![text(levels.finished, finished_suffix)];
    lines.extend(levels.raw.map(|raw| text(raw, raw_suffix)));
    Some(Spot { lines, downhill: None })
}

/// The level marks of `view`.
pub fn level_marks(d: &mut Drawing2D, project: &Project, geom: &ModelGeometry, view: &View) {
    let plan = view.is_plan();
    for e in project.elements.values() {
        let ElementKind::LevelMark(mark) = &e.kind else { continue };
        if mark.view != view.id {
            continue;
        }
        let Some(data) = project.element_type(e.type_id).map(|t| &t.data) else { continue };
        let TypeData::LevelMark { text_size, font, .. } = data else { continue };
        let Some(spot) = spot(project, Some(geom), view, mark, data) else { continue };
        let k = view.scale as f64 / 1000.0;
        let symbol = Symbol { at: mark.position, size: *text_size, font, k, side: if mark.flip { -1.0 } else { 1.0 } };
        match mark.spot {
            SpotKind::Coordinates => symbol.coordinates(d, &spot.lines, e.id),
            SpotKind::Slope => symbol.slope(d, &spot, e.id),
            SpotKind::Elevation if plan => symbol.plan(d, &spot.lines, e.id),
            SpotKind::Elevation => symbol.section(d, &spot.lines, e.id),
        }
    }
}

/// Where a mark is drawn: its point, text size (paper millimeters), meters
/// per paper millimeter and the side its values go to (+1 right, -1 left).
struct Symbol<'a> {
    at: DVec2,
    size: f64,
    font: &'a cc_core::TextFont,
    k: f64,
    side: f64,
}

impl Symbol<'_> {
    /// A point `x`, `y` paper millimeters from the mark's point, `x` toward its values.
    fn p(&self, x: f64, y: f64) -> DVec2 {
        self.at + DVec2::new(x * self.side, y) * self.k
    }

    /// Paper width of the longest value.
    fn text_width(&self, lines: &[String]) -> f64 {
        crate::text_fonts::widest(lines.iter().map(String::as_str), self.size, self.font)
    }

    /// The shelf at height `y` from `x0` to past the values starting at
    /// `x1`, the finished level above it and the raw one under it.
    fn shelf(&self, d: &mut Drawing2D, lines: &[String], (x0, x1, y): (f64, f64, f64), id: Option<ElementId>) {
        let gap = 0.25 * self.size;
        d.line(self.p(x0, y), self.p(x1 + self.text_width(lines) + gap, y), LineStyle::Annotation, id);
        let anchor = if self.side > 0.0 { Anchor::LeftBottom } else { Anchor::RightBottom };
        for (i, line) in lines.iter().enumerate().take(2) {
            let baseline = if i == 0 { y + gap } else { y - gap - self.size };
            let at = self.p(x1, baseline);
            d.styled_text(at, line.as_str(), self.size, (anchor, 0.0), id, (None, self.font));
        }
    }

    /// Plan symbol: a circle on the point with its upper quarter on the
    /// values' side and the opposite one filled, a vertical line through it
    /// and the shelf through its center.
    fn plan(&self, d: &mut Drawing2D, lines: &[String], id: ElementId) {
        let id = Some(id);
        let r = 0.6 * self.size;
        let reach = 1.6 * r;
        d.arc(self.at, r * self.k, 0.0, 2.0 * PI, LineStyle::Annotation, id);
        // Quarters as fans: the one over the values and the one opposite it.
        let first = if self.side > 0.0 { 0.0 } else { FRAC_PI_2 };
        for start in [first, first + PI] {
            let mut pts = vec![self.at];
            pts.extend((0..=8).map(|i| {
                let a = start + FRAC_PI_2 * f64::from(i) / 8.0;
                self.at + DVec2::from_angle(a) * r * self.k
            }));
            d.fill(pts, SYMBOL_FILL, id);
        }
        d.line(self.p(0.0, -reach), self.p(0.0, reach), LineStyle::Annotation, id);
        self.shelf(d, lines, (-reach, r + 0.5 * self.size, 0.0), id);
    }

    /// Spot coordinates: a cross on the point and the shelf from it, the
    /// north coordinate over the shelf and the east one under it.
    fn coordinates(&self, d: &mut Drawing2D, lines: &[String], id: ElementId) {
        let id = Some(id);
        let r = 0.6 * self.size;
        d.line(self.p(-r, 0.0), self.p(r, 0.0), LineStyle::Annotation, id);
        d.line(self.p(0.0, -r), self.p(0.0, r), LineStyle::Annotation, id);
        d.arc(self.at, 0.5 * r * self.k, 0.0, 2.0 * PI, LineStyle::Annotation, id);
        self.shelf(d, lines, (r, r + 0.5 * self.size, 0.0), id);
    }

    /// Spot slope: an arrow through the point pointing down the slope, the
    /// slope written over it (turned along it, read from below or the right).
    fn slope(&self, d: &mut Drawing2D, spot: &Spot, id: ElementId) {
        let id = Some(id);
        let half = 4.0 * self.size;
        let text = spot.lines.first().cloned().unwrap_or_default();
        let Some(dir) = spot.downhill else {
            d.styled_text(self.at, text, self.size, (Anchor::Center, 0.0), id, (None, self.font));
            return;
        };
        let (a, b) = (self.at - dir * half * self.k, self.at + dir * half * self.k);
        d.line(a, b, LineStyle::Annotation, id);
        let side = DVec2::new(-dir.y, dir.x);
        let (len, wide) = (1.0 * self.size * self.k, 0.35 * self.size * self.k);
        d.fill(vec![b, b - dir * len + side * wide, b - dir * len - side * wide], SYMBOL_FILL, id);
        let mut angle = dir.to_angle();
        if angle > FRAC_PI_2 + 1e-9 || angle <= -FRAC_PI_2 + 1e-9 {
            angle += PI;
        }
        let up = DVec2::from_angle(angle + FRAC_PI_2);
        let at = self.at + up * 0.3 * self.size * self.k;
        d.styled_text(at, text, self.size, (Anchor::CenterBottom, angle), id, (None, self.font));
    }

    /// Section symbol: a triangle with its apex on the point, on a stem
    /// rising from it, the shelf across the stem above the triangle.
    fn section(&self, d: &mut Drawing2D, lines: &[String], id: ElementId) {
        let id = Some(id);
        let (h, half) = (0.8 * self.size, 0.6 * self.size);
        let shelf = 3.2 * self.size;
        d.polyline(&[self.at, self.p(-half, h), self.p(half, h)], true, LineStyle::Annotation, id);
        d.line(self.at, self.p(0.0, shelf + 1.2 * self.size), LineStyle::Annotation, id);
        self.shelf(d, lines, (-1.2 * self.size, 1.0 * self.size, shelf), id);
    }
}
