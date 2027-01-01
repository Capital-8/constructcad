//! Zones: named groups of rooms (a social or private zone, a fire
//! compartment, a ventilation zone…), each with a number, a color and a
//! description. A room belongs to one zone at most (`Room::zone`); a
//! zone's area and volume are those of its rooms.

use crate::{ElementId, ElementKind, Project, ZoneId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// The most zones a project keeps.
pub const MAX_ZONES: usize = 1000;
/// The longest text of a zone.
pub const MAX_TEXT: usize = 500;

/// A zone of rooms.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Zone {
    pub id: ZoneId,
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub number: String,
    /// The color its rooms are drawn and listed with.
    pub color: [u8; 3],
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
}

/// Colors given to new zones in turn: soft and apart from each other.
pub const PALETTE: [[u8; 3]; 8] = [
    [244, 177, 131],
    [142, 202, 230],
    [183, 228, 159],
    [255, 214, 102],
    [205, 180, 219],
    [255, 175, 204],
    [162, 210, 196],
    [214, 196, 160],
];

impl Zone {
    /// Why it is not valid as it stands.
    pub fn check(&self) -> Option<String> {
        if self.name.trim().is_empty() {
            return Some("a zone needs a name".into());
        }
        if [&self.name, &self.number, &self.description].iter().any(|t| t.chars().count() > MAX_TEXT) {
            return Some(format!("zone texts are at most {MAX_TEXT} characters"));
        }
        None
    }
}

impl Project {
    pub fn zone(&self, id: ZoneId) -> Option<&Zone> {
        self.zones.iter().find(|z| z.id == id)
    }

    /// The rooms of zone `id`.
    pub fn zone_rooms(&self, id: ZoneId) -> Vec<ElementId> {
        self.elements
            .values()
            .filter(|e| matches!(&e.kind, ElementKind::Room(r) if r.zone == Some(id)))
            .map(|e| e.id)
            .collect()
    }

    /// The zone of room `room`, if it has one.
    pub fn room_zone(&self, room: ElementId) -> Option<&Zone> {
        match self.element(room).map(|e| &e.kind) {
            Some(ElementKind::Room(r)) => r.zone.and_then(|z| self.zone(z)),
            _ => None,
        }
    }

    /// Drop invalid and repeated zones and the rooms' references to zones
    /// that are gone; returns how many things changed.
    pub(crate) fn repair_zones(&mut self) -> usize {
        let mut seen = BTreeSet::new();
        let before = self.zones.len();
        self.zones.retain(|z| z.check().is_none() && seen.insert(z.id));
        self.zones.truncate(MAX_ZONES);
        let mut n = before - self.zones.len();
        let known: BTreeSet<ZoneId> = self.zones.iter().map(|z| z.id).collect();
        for e in self.elements.values_mut() {
            if let ElementKind::Room(r) = &mut e.kind
                && r.zone.is_some_and(|z| !known.contains(&z))
            {
                r.zone = None;
                n += 1;
            }
        }
        n
    }
}
