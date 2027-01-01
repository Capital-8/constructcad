//! Rooms colored by a value in a floor plan, with a legend: the plan's
//! [`RoomColors`] says which value of its rooms picks their color (their
//! name, number, comments or a range of their area), the colors chosen for
//! some values, and where the legend goes. Rooms of one value share a
//! color; values with no color of their own get one of [`PALETTE`].

use glam::DVec2;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The most colors a plan keeps for its values.
pub const MAX_COLORS: usize = 1000;
/// The longest value a color is kept for, and the longest legend title.
pub const MAX_TEXT: usize = 200;
/// The narrowest and widest range of areas, square meters.
pub const MIN_AREA_STEP: f64 = 0.1;
pub const MAX_AREA_STEP: f64 = 100_000.0;
/// The default range of areas.
pub const DEFAULT_AREA_STEP: f64 = 10.0;
/// The farthest a legend may sit from the origin, meters.
pub const MAX_LEGEND_OFFSET: f64 = 1.0e6;

/// Soft colors values take by default, picked by the value.
pub const PALETTE: [[u8; 3]; 16] = [
    [129, 199, 132],
    [100, 181, 246],
    [255, 183, 77],
    [186, 104, 200],
    [77, 208, 225],
    [240, 98, 146],
    [174, 213, 129],
    [121, 134, 203],
    [255, 213, 79],
    [161, 136, 127],
    [79, 195, 160],
    [255, 138, 101],
    [149, 117, 205],
    [220, 231, 117],
    [144, 164, 174],
    [246, 160, 196],
];

/// The value of a room that picks its color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorBy {
    #[default]
    Name,
    Number,
    Comments,
    /// Ranges of [`RoomColors::area_step`] square meters.
    Area,
}

impl ColorBy {
    pub const ALL: [ColorBy; 4] = [ColorBy::Name, ColorBy::Number, ColorBy::Comments, ColorBy::Area];

    /// Its name in commands.
    pub fn code(self) -> &'static str {
        match self {
            ColorBy::Name => "name",
            ColorBy::Number => "number",
            ColorBy::Comments => "comments",
            ColorBy::Area => "area",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.code().eq_ignore_ascii_case(code.trim()))
    }

    /// The translation key of its name.
    pub fn key(self) -> &'static str {
        match self {
            ColorBy::Name => "col-name",
            ColorBy::Number => "col-number",
            ColorBy::Comments => "col-comments",
            ColorBy::Area => "col-area",
        }
    }
}

/// How a floor plan colors its rooms.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoomColors {
    pub by: ColorBy,
    /// Colors chosen for values (by [`value_key`]); the others take one of [`PALETTE`].
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub colors: BTreeMap<String, [u8; 3]>,
    /// The size of each range of areas, square meters.
    #[serde(default = "default_step")]
    pub area_step: f64,
    /// Whether the plan draws the legend.
    #[serde(default = "yes")]
    pub legend: bool,
    /// Where the legend's top left corner is, in the plan; `None`: to the
    /// right of the rooms.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub legend_at: Option<DVec2>,
    /// The legend's title; empty: the name of the value.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
}

fn default_step() -> f64 {
    DEFAULT_AREA_STEP
}

fn yes() -> bool {
    true
}

impl RoomColors {
    pub fn new(by: ColorBy) -> Self {
        RoomColors {
            by,
            colors: BTreeMap::new(),
            area_step: DEFAULT_AREA_STEP,
            legend: true,
            legend_at: None,
            title: String::new(),
        }
    }

    /// The color of the value keyed `key`: its own, else one of the palette.
    pub fn color(&self, key: &str) -> [u8; 3] {
        self.colors.get(key).copied().unwrap_or_else(|| default_color(key))
    }

    /// Bring every value within its limits; returns how many were changed.
    pub fn repair(&mut self) -> usize {
        let mut repairs = 0;
        if !self.area_step.is_finite() || !(MIN_AREA_STEP..=MAX_AREA_STEP).contains(&self.area_step) {
            self.area_step = DEFAULT_AREA_STEP;
            repairs += 1;
        }
        if self.legend_at.is_some_and(|p| !p.is_finite() || p.abs().max_element() > MAX_LEGEND_OFFSET) {
            self.legend_at = None;
            repairs += 1;
        }
        if self.title.chars().count() > MAX_TEXT {
            self.title = self.title.chars().take(MAX_TEXT).collect();
            repairs += 1;
        }
        let before = self.colors.len();
        self.colors.retain(|k, _| k.chars().count() <= MAX_TEXT);
        while self.colors.len() > MAX_COLORS {
            self.colors.pop_last();
        }
        repairs + before - self.colors.len()
    }
}

/// The key a room's value is kept by: its text trimmed (names and numbers
/// match without regard to case), or for areas the index of its range.
pub fn value_key(by: ColorBy, text: &str, area: Option<f64>, step: f64) -> String {
    match by {
        ColorBy::Area => match area.filter(|a| a.is_finite() && *a >= 0.0) {
            Some(a) if step > 0.0 => format!("{}", (a / step).floor().min(1.0e9) as u64),
            _ => String::new(),
        },
        _ => text.trim().to_lowercase(),
    }
}

/// The palette's color for a value key.
pub fn default_color(key: &str) -> [u8; 3] {
    let hash = key.bytes().fold(5381u64, |h, b| h.wrapping_mul(33) ^ u64::from(b));
    PALETTE[(hash % PALETTE.len() as u64) as usize]
}

/// A color as `#rrggbb`.
pub fn to_hex(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

/// A `#rrggbb` (or `rrggbb`) color.
pub fn from_hex(text: &str) -> Option<[u8; 3]> {
    let t = text.trim().trim_start_matches('#');
    if t.len() != 6 || !t.is_ascii() {
        return None;
    }
    let part = |i: usize| u8::from_str_radix(t.get(i..i + 2)?, 16).ok();
    Some([part(0)?, part(2)?, part(4)?])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_colors_and_repair() {
        assert_eq!(value_key(ColorBy::Name, " Sala ", None, 10.0), "sala");
        assert_eq!(value_key(ColorBy::Area, "", Some(25.0), 10.0), "2");
        assert_eq!(value_key(ColorBy::Area, "", None, 10.0), "");
        assert_eq!(from_hex("#ff8000"), Some([255, 128, 0]));
        assert_eq!(from_hex("ff80"), None);
        assert_eq!(to_hex([255, 128, 0]), "#ff8000");
        let mut c = RoomColors::new(ColorBy::Name);
        assert_eq!(c.color("sala"), default_color("sala"));
        c.colors.insert("sala".into(), [1, 2, 3]);
        assert_eq!(c.color("sala"), [1, 2, 3]);
        c.area_step = f64::NAN;
        c.legend_at = Some(DVec2::new(f64::INFINITY, 0.0));
        assert_eq!(c.repair(), 2);
        assert_eq!(c.area_step, DEFAULT_AREA_STEP);
        assert_eq!(ColorBy::from_code("AREA"), Some(ColorBy::Area));
    }
}
