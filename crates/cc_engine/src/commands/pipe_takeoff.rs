//! The pipe takeoff (issue #696): what to buy for the pipes of the model.
//! Cut lengths are packed into the lengths pipes are sold in, runs longer
//! than one get couplings, and these are counted with the fittings where
//! runs meet. The list goes to CSV, a line per item.

use crate::error::{EngineError, Result};
use crate::refs::{self, Ref, finite};
use crate::registry::{Command, CommandKind};
use crate::session::Session;
use crate::t;
use cc_core::pipe_series::{FittingRowKind, MAX_STOCK, MAX_WASTE, MIN_STOCK};
use cc_core::{Category, ElementTypeId, LevelId, PipeSeries, Project};
use cc_geom::ModelGeometry;
use cc_geom::fitting_catalog::{Part, PartInfo, kind_key};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// The stock length of pipes whose series gives none (meters).
const DEFAULT_STOCK: f64 = 6.0;
/// Lengths nearer than this are equal (meters).
const SAME: f64 = 1e-6;

/// How many stock lengths `pieces` are cut from, and how many couplings
/// join the pieces longer than one. Long pieces take whole lengths first;
/// what is left of them and the others go, longest first, each into the
/// fullest length it still fits (best fit decreasing).
pub(crate) fn pack(pieces: impl IntoIterator<Item = f64>, stock: f64) -> (u64, u64) {
    let (mut bars, mut couplings) = (0u64, 0u64);
    let mut rest = Vec::new();
    for length in pieces {
        if !(length.is_finite() && length > SAME) {
            continue;
        }
        let parts = ((length - SAME) / stock).ceil().max(1.0);
        bars += parts as u64 - 1;
        couplings += parts as u64 - 1;
        rest.push(length - (parts - 1.0) * stock);
    }
    rest.sort_by(|a, b| b.total_cmp(a));
    // What is left of each length begun, in micrometers, and how many have as much.
    let micro = |m: f64| (m * 1e6).round().max(0.0) as u64;
    let mut open: BTreeMap<u64, u64> = BTreeMap::new();
    for length in rest {
        let need = micro(length);
        let found = open.range(need..).next().map(|(left, _)| *left);
        let left = match found {
            Some(left) => {
                if let Some(n) = open.get_mut(&left) {
                    *n -= 1;
                    if *n == 0 {
                        open.remove(&left);
                    }
                }
                left
            }
            None => {
                bars += 1;
                micro(stock)
            }
        };
        *open.entry(left.saturating_sub(need)).or_default() += 1;
    }
    (bars, couplings)
}

/// A line of the purchase list: series code, name, size, second size.
type Item = (String, String, String, String);

/// The pipes of one type.
#[derive(Default)]
struct Pipes {
    runs: usize,
    length: f64,
    pieces: Vec<f64>,
}

struct Takeoff {
    pipes: Vec<Value>,
    /// Each fitting with its kind, how many, and whether its series sells it.
    fittings: BTreeMap<Item, (String, u64, bool)>,
}

fn stock_arg(stock: Option<f64>) -> Result<f64> {
    let stock = finite(stock.unwrap_or(DEFAULT_STOCK), "stock_length")?;
    if !(MIN_STOCK..=MAX_STOCK).contains(&stock) {
        return Err(EngineError::invalid(format!("stock_length must be from {MIN_STOCK} to {MAX_STOCK} m")));
    }
    Ok(stock)
}

/// The coupling of size `size` the series sells.
fn coupling(series: &PipeSeries, size: &str) -> Option<Part> {
    let same = |f: &&cc_core::CatalogFitting| {
        f.kind == FittingRowKind::Coupling && f.size == size && f.size2.as_ref().is_none_or(|s| s == size)
    };
    series.fittings.iter().position(|f| same(&f)).map(Part::Row)
}

fn takeoff(p: &Project, g: &ModelGeometry, level: Option<LevelId>, fallback: f64) -> Takeoff {
    let pieces = cc_geom::mep::pipe_pieces(&g.mep, &g.segments);
    let mut types: BTreeMap<ElementTypeId, Pipes> = BTreeMap::new();
    for (id, pieces) in pieces {
        let Some(e) = p.element(id).filter(|e| e.category() == Category::Pipe) else { continue };
        if level.is_some_and(|l| e.level != l) {
            continue;
        }
        let of = types.entry(e.type_id).or_default();
        of.runs += 1;
        of.length += g.segments.get(&id).map_or(0.0, |s| s.length());
        of.pieces.extend(pieces);
    }
    let mut fittings: BTreeMap<Item, (String, u64, bool)> = BTreeMap::new();
    let mut add = |item: Item, kind: &str, n: u64, sold: bool| {
        if n > 0 {
            fittings.entry(item).or_insert_with(|| (kind.to_string(), 0, sold)).1 += n;
        }
    };
    let item = |series: &PipeSeries, i: PartInfo| (series.code.clone(), i.name, i.size, i.size2.unwrap_or_default());
    let mut pipes = Vec::new();
    for (id, of) in types {
        let Some(ty) = p.element_type(id) else { continue };
        let row = p.pipe_row(&ty.data);
        let given = row.and_then(|(s, r)| r.stock.or(s.stock));
        let stock = given.unwrap_or(fallback);
        let (bars, joints) = pack(of.pieces.iter().copied(), stock);
        let waste = row.map_or(0.0, |(s, _)| s.waste);
        let buy = (bars as f64 * (1.0 + waste / 100.0) - 1e-9).ceil().max(bars as f64) as u64;
        let diameter = (ty.diameter().unwrap_or(0.0) * 1000.0 * 100.0).round() / 100.0;
        let size = row.map_or_else(|| format!("Ø{diameter}"), |(_, r)| r.size.clone());
        match row.and_then(|(s, r)| Some((s, coupling(s, &r.size)?.info(s, crate::i18n::tr)?))) {
            Some((series, info)) => add(item(series, info), "coupling", joints, true),
            None => {
                let name = format!("{} {}", crate::i18n::tr(kind_key(FittingRowKind::Coupling)), ty.name);
                let code = row.map_or_else(String::new, |(s, _)| s.code.clone());
                // Only a series can be missing a fitting.
                add((code, name, size.clone(), String::new()), "coupling", joints, row.is_none());
            }
        }
        // The cut lengths, to the millimeter, longest first.
        let mut cuts: BTreeMap<u64, u64> = BTreeMap::new();
        for piece in &of.pieces {
            *cuts.entry((piece * 1000.0).round() as u64).or_default() += 1;
        }
        let cuts: Vec<Value> =
            cuts.into_iter().rev().map(|(mm, n)| json!({"length": mm as f64 / 1000.0, "count": n})).collect();
        pipes.push(json!({
            "type": id.0,
            "name": ty.name,
            "series": row.map(|(s, _)| s.code.clone()),
            "size": size,
            "diameter_mm": diameter,
            "runs": of.runs,
            "length": of.length,
            "cut_length": of.pieces.iter().sum::<f64>(),
            "cuts": cuts,
            "stock_length": stock,
            "stock_assumed": given.is_none(),
            "bars": bars,
            "waste_percent": waste,
            "bars_to_buy": buy,
            "couplings": joints,
        }));
    }
    for f in &g.mep.fittings {
        if f.category != Category::Pipe || level.is_some_and(|l| f.level != l) {
            continue;
        }
        let series = f.catalog.as_ref().and_then(|m| Some((m, p.pipe_series.get(&m.series)?)));
        if let Some((m, series)) = series.filter(|(m, _)| !m.is_missing()) {
            for info in m.pieces.iter().filter_map(|x| x.part.info(series, crate::i18n::tr)) {
                let kind = info.kind;
                add(item(series, info), kind, 1, true);
            }
            continue;
        }
        // No catalog row: its kind, angle and diameters.
        let angle = f.kind.nominal_angle().map_or_else(String::new, |a| format!(" {a:.0}°"));
        let sizes: Vec<String> = f.diameters().iter().map(|d| format!("Ø{:.0}", d * 1000.0)).collect();
        let name = format!("{}{angle} {}", crate::i18n::tr(f.kind.key()), sizes.join(" × "));
        let mut sizes = sizes.into_iter();
        let (size, size2) = (sizes.next().unwrap_or_default(), sizes.next().unwrap_or_default());
        let code = series.map_or_else(String::new, |(_, s)| s.code.clone());
        add((code, name, size, size2), f.kind.key().trim_start_matches("fitting-"), 1, series.is_none());
    }
    Takeoff { pipes, fittings }
}

/// What to buy for the pipes of the model. For each pipe type: its `runs`,
/// their `length` and `cut_length` (less the laying lengths of the
/// fittings), the `cuts` (pieces between fittings), the `bars` of
/// `stock_length` they are cut from (longest piece first, each in the
/// fullest bar it still fits), `bars_to_buy` with the series' waste, and the
/// `couplings` that join pieces longer than a bar. The stock length is the
/// size's, else the series' (`pipe_series_set`), else the one given here
/// (`stock_assumed` is then true). `fittings` counts those couplings with
/// the fittings where pipes meet, by catalog item (composites by their
/// pieces); `missing` ones are not sold in the series. `supports` counts
/// those set on pipes (`pipe_supports_create`) by their type and the pipe's
/// size. Lengths in meters.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct PipeTakeoff {
    /// Level id or name (default: every level).
    #[serde(default)]
    pub level: Option<Ref>,
    /// Stock length of pipes whose series gives none, meters (0.1 to 1000; default 6).
    #[serde(default)]
    pub stock_length: Option<f64>,
}

fn compute(s: &mut Session, level: Option<&Ref>, stock: Option<f64>) -> Result<Takeoff> {
    let level = level.map(|r| refs::level(s.project(), r)).transpose()?;
    let stock = stock_arg(stock)?;
    let (p, g) = s.project_and_geometry();
    Ok(takeoff(p, g, level, stock))
}

impl Command for PipeTakeoff {
    const NAME: &'static str = "pipe_takeoff";
    const KIND: CommandKind = CommandKind::Query;
    fn run(self, s: &mut Session) -> Result<Value> {
        let out = compute(s, self.level.as_ref(), self.stock_length)?;
        let fittings: Vec<Value> = out
            .fittings
            .into_iter()
            .map(|((series, name, size, size2), (kind, count, sold))| {
                let some = |s: String| (!s.is_empty()).then_some(s);
                json!({
                    "series": some(series), "name": name, "kind": kind, "size": size, "size2": some(size2),
                    "count": count, "missing": !sold,
                })
            })
            .collect();
        let level = self.level.as_ref().map(|r| refs::level(s.project(), r)).transpose()?;
        let supports = super::pipe_supports::takeoff(s.project(), level);
        Ok(json!({ "pipes": out.pipes, "fittings": fittings, "supports": supports }))
    }
}

/// Write the pipe takeoff (`pipe_takeoff`) as CSV, a line per item to buy:
/// series code, item, size, second size, quantity, unit (bars or pieces)
/// and, for pipes, their cut length and stock length in meters; supports
/// come last. Semicolons separate the columns when the decimal comma is used.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PipeTakeoffExport {
    /// Path of the .csv file to write.
    pub path: PathBuf,
    /// Level id or name (default: every level).
    #[serde(default)]
    pub level: Option<Ref>,
    /// Stock length of pipes whose series gives none, meters (0.1 to 1000; default 6).
    #[serde(default)]
    pub stock_length: Option<f64>,
}

impl Command for PipeTakeoffExport {
    const NAME: &'static str = "pipe_takeoff_export";
    const KIND: CommandKind = CommandKind::File;
    const CHECKS_PATHS: bool = true;
    fn run(self, s: &mut Session) -> Result<Value> {
        s.require_write("path", &self.path)?;
        let out = compute(s, self.level.as_ref(), self.stock_length)?;
        let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
        let meters = |v: &Value| cc_views::format::number(v.as_f64().unwrap_or(0.0), 3);
        let mut lines = vec![vec![
            t!("takeoff-series"),
            t!("takeoff-item"),
            t!("col-pipe-size"),
            t!("takeoff-size2"),
            t!("col-quantity"),
            t!("takeoff-unit"),
            t!("takeoff-length-m"),
            t!("takeoff-stock-m"),
        ]];
        for x in &out.pipes {
            lines.push(vec![
                text(&x["series"]),
                text(&x["name"]),
                text(&x["size"]),
                String::new(),
                x["bars_to_buy"].to_string(),
                t!("takeoff-unit-bars"),
                meters(&x["cut_length"]),
                meters(&x["stock_length"]),
            ]);
        }
        for ((series, name, size, size2), (_, count, _)) in out.fittings {
            let unit = t!("takeoff-unit-pieces");
            lines.push(vec![series, name, size, size2, count.to_string(), unit, String::new(), String::new()]);
        }
        let level = self.level.as_ref().map(|r| refs::level(s.project(), r)).transpose()?;
        for x in super::pipe_supports::takeoff(s.project(), level) {
            lines.push(vec![
                text(&x["series"]),
                text(&x["name"]),
                text(&x["size"]),
                String::new(),
                x["count"].to_string(),
                t!("takeoff-unit-pieces"),
                String::new(),
                String::new(),
            ]);
        }
        // A BOM so spreadsheets read UTF-8 (accents) correctly.
        let csv: String = lines.iter().map(|l| cc_views::csv_line(l)).collect();
        std::fs::write(&self.path, format!("\u{feff}{csv}"))?;
        Ok(json!({ "path": self.path, "rows": lines.len() - 1 }))
    }
}

/// Set what pipes of a series of the project are bought in: the stock
/// length of its bars or coils, for the series and for single sizes, and
/// the waste added to their number. They are kept in the project and in
/// exported series files. One undo step.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PipeSeriesSet {
    /// The series' id, code or name.
    pub series: Ref,
    /// Stock length of every size without one of its own, meters (0.1 to 1000; 0 for none).
    #[serde(default)]
    pub stock_length: Option<f64>,
    /// Stock lengths of single sizes, meters, by the size's label (0 goes back to the series').
    #[serde(default)]
    pub sizes: BTreeMap<String, f64>,
    /// Percentage added to the number of bars for waste (0 to 100).
    #[serde(default)]
    pub waste_percent: Option<f64>,
}

impl Command for PipeSeriesSet {
    const NAME: &'static str = "pipe_series_set";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let p = s.project();
        let id = refs::pipe_series(p, &self.series)?;
        let series = p.pipe_series_by_id(id).ok_or_else(|| EngineError::not_found("pipe series"))?;
        let length = |v: f64| if v == 0.0 { Ok(None) } else { stock_arg(Some(v)).map(Some) };
        let stock = self.stock_length.map(length).transpose()?;
        let mut sizes = Vec::new();
        for (label, v) in &self.sizes {
            let Some(row) = series.pipes.iter().position(|r| r.size == label.trim()) else {
                return Err(EngineError::not_found(format!("unknown_size: the series has no size '{label}'")));
            };
            sizes.push((row, length(*v)?));
        }
        let waste = self.waste_percent.map(|w| finite(w, "waste_percent")).transpose()?;
        if waste.is_some_and(|w| !(0.0..=MAX_WASTE).contains(&w)) {
            return Err(EngineError::invalid(format!("waste_percent must be from 0 to {MAX_WASTE}")));
        }
        super::edit(s, t!("tx-pipe-series-set"), |e| {
            if let Some(x) = e.pipe_series_mut().get_mut(&id) {
                if let Some(stock) = stock {
                    x.stock = stock;
                }
                if let Some(waste) = waste {
                    x.waste = waste;
                }
                for (row, stock) in sizes {
                    if let Some(r) = x.pipes.get_mut(row) {
                        r.stock = stock;
                    }
                }
            }
            Ok(())
        })?;
        Ok(json!({ "series": id.0 }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_share_bars() {
        assert_eq!(pack([], 6.0), (0, 0));
        assert_eq!(pack([2.0, 2.0, 2.0], 6.0), (1, 0));
        // By total length two bars would do; the pieces need three.
        assert_eq!(pack([4.0, 4.0, 4.0], 6.0), (3, 0));
        assert_eq!(pack([4.0, 2.0, 3.0, 3.0], 6.0), (2, 0));
        // Each goes where it fits best, not where it fits first.
        assert_eq!(pack([5.0, 4.0, 2.0, 1.0], 6.0), (2, 0));
        assert_eq!(pack([0.0, f64::NAN, -1.0], 6.0), (0, 0));
    }

    #[test]
    fn long_runs_take_couplings() {
        assert_eq!(pack([6.0], 6.0), (1, 0));
        assert_eq!(pack([12.0], 6.0), (2, 1));
        assert_eq!(pack([14.0], 6.0), (3, 2));
        // The rest of one long run serves another.
        assert_eq!(pack([8.0, 10.0], 6.0), (3, 2));
        assert_eq!(pack([1e9], 0.1).1, 9_999_999_999);
    }
}
