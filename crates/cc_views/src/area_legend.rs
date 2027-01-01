//! The legend of an area plan (see [`cc_core::area::AreaLegend`]): a swatch
//! of each area name's color with the name and the total area of that name.

use crate::annotate::area_color;
use crate::drawing::Anchor;
use crate::{Drawing2D, LineStyle, format};
use cc_core::{ElementKind, Project, View, ViewKind};
use cc_geom::ModelGeometry;
use glam::DVec2;
use std::collections::BTreeMap;

/// The total area of each area name of the plan, by name, and the highest
/// corner of its areas; `None` when it is no area plan or encloses no area.
fn totals(project: &Project, geom: &ModelGeometry, view: &View) -> Option<(BTreeMap<String, f64>, DVec2)> {
    let ViewKind::FloorPlan { level, area_scheme: Some(scheme), .. } = &view.kind else { return None };
    let mut totals: BTreeMap<String, f64> = BTreeMap::new();
    let mut hi = DVec2::splat(f64::NEG_INFINITY);
    for e in project.elements.values() {
        let ElementKind::Area(a) = &e.kind else { continue };
        if e.level != *level || a.scheme != *scheme {
            continue;
        }
        let Some(b) = geom.areas.get(&e.id) else { continue };
        hi = b.iter().fold(hi, |hi, p| hi.max(*p));
        *totals.entry(a.name.trim().to_string()).or_default() += cc_geom::polygon::area(b);
    }
    (!totals.is_empty() && hi.is_finite()).then_some((totals, hi))
}

/// Where the legend's top left corner goes by default: to the right of the
/// plan's areas, or inside the crop when that would fall outside it.
pub fn default_at(project: &Project, geom: &ModelGeometry, view: &View) -> Option<DVec2> {
    totals(project, geom, view).map(|(_, hi)| crate::room_colors::beside(view, hi))
}

/// Draw the legend: its title, if any, then a row per name. Its box goes to
/// [`Drawing2D::area_legend`].
pub fn draw(d: &mut Drawing2D, project: &Project, geom: &ModelGeometry, view: &View) {
    let legend = &view.area_legend;
    if !legend.show {
        return;
    }
    let Some((totals, hi)) = totals(project, geom, view) else { return };
    let at = legend.at.unwrap_or_else(|| crate::room_colors::beside(view, hi));
    let mm = view.scale as f64 / 1000.0;
    let title = legend.title.trim();
    let rows: Vec<(String, [u8; 3])> =
        totals.iter().map(|(name, total)| (format!("{name}  {}", format::area(*total)), area_color(name))).collect();
    let head = if title.is_empty() { 0.0 } else { 8.0 };
    // Its box, with the texts' widths guessed from their lengths (for picking it).
    let widest = rows.iter().map(|(text, _)| text.chars().count()).max().unwrap_or(0) as f64;
    let width = (8.0 + widest * 2.5 * 0.6).max(title.chars().count() as f64 * 3.0 * 0.6) * mm;
    let height = (head + 6.0 * rows.len() as f64) * mm;
    d.area_legend = Some((DVec2::new(at.x, at.y - height), DVec2::new(at.x + width, at.y)));
    if !title.is_empty() {
        d.text_at(at - DVec2::new(0.0, 4.0 * mm), title.to_string(), 3.0, Anchor::LeftBottom, 0.0);
    }
    for (i, (text, [r, g, b])) in rows.into_iter().enumerate() {
        let top = at.y - (head + 6.0 * i as f64) * mm;
        let swatch = vec![
            DVec2::new(at.x, top - 4.0 * mm),
            DVec2::new(at.x + 6.0 * mm, top - 4.0 * mm),
            DVec2::new(at.x + 6.0 * mm, top),
            DVec2::new(at.x, top),
        ];
        d.polyline(&swatch, true, LineStyle::Thin, None);
        d.fill(swatch, [r, g, b, 110], None);
        d.text_at(DVec2::new(at.x + 8.0 * mm, top - 3.5 * mm), text, 2.5, Anchor::LeftBottom, 0.0);
    }
}
