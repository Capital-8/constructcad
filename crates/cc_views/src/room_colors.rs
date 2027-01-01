//! Rooms colored by a value in floor plans, and their legend (see
//! [`cc_core::room_colors`]): each enclosed room of the plan's level is
//! filled in the color of its value, under the model's linework, and the
//! legend lists the values with their colors, room counts and areas.

use crate::drawing::{Anchor, Prim};
use crate::{Drawing2D, LineStyle, format};
use cc_core::room_colors::{ColorBy, RoomColors, value_key};
use cc_core::{Element, ElementKind, LevelId, Project, View, ViewKind};
use cc_geom::ModelGeometry;
use glam::DVec2;
use std::collections::BTreeMap;

/// How opaque room fills are (0–255).
const FILL_ALPHA: u8 = 150;

/// One value of a plan's rooms: its key, the text the legend writes, its
/// color, and how many rooms (enclosed ones) and how much area have it.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub key: String,
    pub label: String,
    pub color: [u8; 3],
    pub count: usize,
    pub area: f64,
}

/// The plan's level and its room colors, when it is a floor plan that has them.
fn setup(view: &View) -> Option<(LevelId, &RoomColors)> {
    match (&view.kind, &view.room_colors) {
        (ViewKind::FloorPlan { level, structural: false, .. }, Some(c)) => Some((*level, c)),
        _ => None,
    }
}

/// The enclosed rooms of `level` with their boundaries and value keys.
fn rooms<'a>(
    project: &'a Project,
    geom: &'a ModelGeometry,
    level: LevelId,
    c: &'a RoomColors,
) -> impl Iterator<Item = (&'a Element, &'a Vec<DVec2>, String, String)> + 'a {
    project.elements.values().filter(move |e| e.level == level).filter_map(move |e| {
        let ElementKind::Room(r) = &e.kind else { return None };
        let boundary = geom.rooms.get(&e.id)?;
        let text = match c.by {
            ColorBy::Name => r.name.as_str(),
            ColorBy::Number => r.number.as_str(),
            ColorBy::Comments => e.comments.as_str(),
            ColorBy::Area => "",
        };
        let area = cc_geom::polygon::area(boundary);
        let key = value_key(c.by, text, Some(area), c.area_step);
        Some((e, boundary, key, text.trim().to_string()))
    })
}

/// The values of the plan's rooms, in the legend's order (areas by range,
/// texts alphabetically); empty when the plan colors no rooms.
pub fn entries(project: &Project, geom: &ModelGeometry, view: &View, label: &dyn Fn(&str) -> String) -> Vec<Entry> {
    let Some((level, c)) = setup(view) else { return Vec::new() };
    let mut by_key: BTreeMap<String, Entry> = BTreeMap::new();
    for (_, boundary, key, text) in rooms(project, geom, level, c) {
        let entry = by_key.entry(key.clone()).or_insert_with(|| Entry {
            label: entry_label(c, &key, &text, label),
            color: c.color(&key),
            key,
            count: 0,
            area: 0.0,
        });
        entry.count += 1;
        entry.area += cc_geom::polygon::area(boundary);
    }
    let mut out: Vec<Entry> = by_key.into_values().collect();
    match c.by {
        ColorBy::Area => out.sort_by_key(|e| e.key.parse::<u64>().unwrap_or(u64::MAX)),
        _ => out.sort_by_key(|e| e.label.to_lowercase()),
    }
    out
}

/// What the legend writes for a value.
fn entry_label(c: &RoomColors, key: &str, text: &str, label: &dyn Fn(&str) -> String) -> String {
    match c.by {
        ColorBy::Area => match key.parse::<u64>() {
            Ok(i) => {
                let lo = i as f64 * c.area_step;
                format!("{} – {}", format::area(lo), format::area(lo + c.area_step))
            }
            Err(_) => label("room-colors-none"),
        },
        _ if text.is_empty() => label("room-colors-none"),
        _ => text.to_string(),
    }
}

/// The fills of the plan's colored rooms, to lay under its linework.
pub fn fills(project: &Project, geom: &ModelGeometry, view: &View) -> Vec<Prim> {
    let Some((level, c)) = setup(view) else { return Vec::new() };
    rooms(project, geom, level, c)
        .map(|(e, boundary, key, _)| {
            let [r, g, b] = c.color(&key);
            Prim::Fill {
                pts: boundary.clone(),
                color: [r, g, b, FILL_ALPHA],
                element: Some(e.id),
                cut: false,
                layer: None,
            }
        })
        .collect()
}

/// Where the legend's top left corner goes by default: to the right of the
/// plan's rooms, or inside the crop when that would fall outside it.
pub fn default_legend_at(project: &Project, geom: &ModelGeometry, view: &View) -> Option<DVec2> {
    let (level, c) = setup(view)?;
    let hi = rooms(project, geom, level, c).flat_map(|(_, b, _, _)| b.iter().copied()).reduce(|a, b| a.max(b))?;
    Some(beside(view, hi))
}

/// The top left corner of a legend to the right of what reaches `hi` in the
/// plan, or inside the crop when that would fall outside it.
pub(crate) fn beside(view: &View, hi: DVec2) -> DVec2 {
    let mm = view.scale as f64 / 1000.0;
    let beside = DVec2::new(hi.x + 12.0 * mm, hi.y);
    match view.crop {
        Some(crop) if view.crop_settings.active && !(crop.min.cmplt(beside).all() && beside.cmplt(crop.max).all()) => {
            DVec2::new(crop.min.x + 5.0 * mm, crop.max.y - 5.0 * mm)
        }
        _ => beside,
    }
}

/// Draw the legend of the plan's room colors: a title, then a row per
/// value with its swatch, its text, the number of rooms and their area.
pub fn legend(d: &mut Drawing2D, project: &Project, geom: &ModelGeometry, view: &View, label: &dyn Fn(&str) -> String) {
    let Some((_, c)) = setup(view) else { return };
    if !c.legend {
        return;
    }
    let list = entries(project, geom, view, label);
    if list.is_empty() {
        return;
    }
    let Some(at) = c.legend_at.or_else(|| default_legend_at(project, geom, view)) else { return };
    let mm = view.scale as f64 / 1000.0;
    let title = if c.title.trim().is_empty() { label(c.by.key()) } else { c.title.trim().to_string() };
    // Its box, with the texts' widths guessed from their lengths (for picking it).
    let widest =
        list.iter().map(|e| e.label.chars().count() + 20).chain([title.chars().count()]).max().unwrap_or(0) as f64;
    let width = 8.0 * mm + widest * 2.5 * 0.6 * mm;
    let height = (8.0 + 6.0 * list.len() as f64) * mm;
    d.room_legend = Some((DVec2::new(at.x, at.y - height), DVec2::new(at.x + width, at.y)));
    d.text_at(at - DVec2::new(0.0, 4.0 * mm), title, 3.0, Anchor::LeftBottom, 0.0);
    for (i, e) in list.iter().enumerate() {
        let top = at.y - (8.0 + 6.0 * i as f64) * mm;
        let swatch = vec![
            DVec2::new(at.x, top - 4.0 * mm),
            DVec2::new(at.x + 6.0 * mm, top - 4.0 * mm),
            DVec2::new(at.x + 6.0 * mm, top),
            DVec2::new(at.x, top),
        ];
        let [r, g, b] = e.color;
        d.fill(swatch.clone(), [r, g, b, 255], None);
        d.polyline(&swatch, true, LineStyle::Thin, None);
        let text = format!("{}  ({})  {}", e.label, e.count, format::area(e.area));
        d.text_at(DVec2::new(at.x + 8.0 * mm, top - 3.5 * mm), text, 2.5, Anchor::LeftBottom, 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn area_ranges_read_as_bounds() {
        let mut c = RoomColors::new(ColorBy::Area);
        c.area_step = 10.0;
        let label = |k: &str| k.to_string();
        assert!(entry_label(&c, "2", "", &label).contains("20"));
        assert_eq!(entry_label(&c, "", "", &label), "room-colors-none");
        c.by = ColorBy::Name;
        assert_eq!(entry_label(&c, "sala", "Sala", &label), "Sala");
    }
}
