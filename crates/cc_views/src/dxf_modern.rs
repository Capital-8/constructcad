//! The DXF of AutoCAD 2004 and later (AC1018), made from the R12 document
//! [`crate::dxf`] writes (issue #766): every object gets a handle, an owner
//! and its subclass markers, polylines become `LWPOLYLINE`s, and the tables,
//! blocks and dictionaries R12 does without are added. What R12 cannot say
//! (true colors, line weights, hatches) the writer puts in the document
//! itself when it is asked for this version; this module also finds the
//! hatches: the pattern lines drawn in a fill that are whole families of
//! parallel lines become one `HATCH`.

use crate::dxf::num;
use glam::DVec2;
use std::fmt::Write as _;

/// The line weights a DXF may give, hundredths of a millimeter.
const WEIGHTS: [u16; 24] =
    [0, 5, 9, 13, 15, 18, 20, 25, 30, 35, 40, 50, 53, 60, 70, 80, 90, 100, 106, 120, 140, 158, 200, 211];

/// The nearest line weight to `mm`, in hundredths of a millimeter.
pub(crate) fn weight(mm: f64) -> u16 {
    let wanted = mm * 100.0;
    WEIGHTS
        .into_iter()
        .min_by(|a, b| (f64::from(*a) - wanted).abs().total_cmp(&(f64::from(*b) - wanted).abs()))
        .unwrap_or(25)
}

/// Parallel lines at even steps: one line of a hatch pattern.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Family {
    /// Their direction, radians in `[0, π)`.
    pub angle: f64,
    /// A point one of them goes through.
    pub base: DVec2,
    /// From one line to the next, square to them.
    pub step: DVec2,
}

/// Most lines of a family looked for in a fill.
const MAX_LINES: f64 = 5_000.0;
/// Most families of a pattern.
const MAX_FAMILIES: usize = 8;

/// The families `lines` are made of, when they fill the outline `poly`
/// whole: each at even steps, every line running from side to side. `None`
/// for anything else (dashed patterns, lines cut around something), which
/// stays drawn line by line.
pub(crate) fn families(lines: &[(DVec2, DVec2)], poly: &[DVec2]) -> Option<Vec<Family>> {
    if poly.len() < 3 || lines.len() < 2 || !poly.iter().all(|p| p.is_finite()) {
        return None;
    }
    let (mut lo, mut hi) = (DVec2::INFINITY, DVec2::NEG_INFINITY);
    for p in poly {
        (lo, hi) = (lo.min(*p), hi.max(*p));
    }
    let tol = (hi - lo).length() * 1e-6;
    if tol <= 0.0 {
        return None;
    }
    // By direction.
    let mut groups: Vec<(f64, Vec<(DVec2, DVec2)>)> = Vec::new();
    for (a, b) in lines {
        let d = *b - *a;
        if !(d.is_finite() && d.length() > tol) {
            return None;
        }
        let pi = std::f64::consts::PI;
        let angle = d.to_angle().rem_euclid(pi);
        let near = |g: f64| {
            let off = (g - angle).abs();
            off.min(pi - off) < 1e-4
        };
        let full = groups.len() == MAX_FAMILIES;
        match groups.iter_mut().find(|(g, _)| near(*g)) {
            Some((_, group)) => group.push((*a, *b)),
            None if full => return None,
            None => groups.push((angle, vec![(*a, *b)])),
        }
    }
    groups.into_iter().map(|(angle, lines)| family(angle, &lines, poly, tol)).collect()
}

fn family(angle: f64, lines: &[(DVec2, DVec2)], poly: &[DVec2], tol: f64) -> Option<Family> {
    let along = DVec2::from_angle(angle);
    let across = along.perp();
    // Each line: how far across it is, and its stretch along.
    let mut at: Vec<(f64, f64, f64)> = lines
        .iter()
        .map(|(a, b)| {
            let (s, t) = (a.dot(along), b.dot(along));
            ((a + b).dot(across) / 2.0, s.min(t), s.max(t))
        })
        .collect();
    at.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut rows: Vec<(f64, f64)> = Vec::new();
    for (v, s, t) in at {
        match rows.last_mut() {
            Some((row, drawn)) if v - *row <= tol * 10.0 => *drawn += t - s,
            _ => rows.push((v, t - s)),
        }
    }
    let gaps = rows.iter().zip(rows.iter().skip(1)).map(|(a, b)| b.0 - a.0);
    let step = gaps.fold(f64::INFINITY, f64::min);
    let first = rows.first()?.0;
    if !step.is_finite() || step <= tol * 20.0 {
        return None;
    }
    // Every row falls on a step, and every step across the outline is drawn whole.
    let index = |v: f64| ((v - first) / step).round();
    if rows.iter().any(|(v, _)| ((v - first) / step - index(*v)).abs() > 1e-3) {
        return None;
    }
    let (lo, hi) =
        poly.iter().map(|p| p.dot(across)).fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (l.min(v), h.max(v)));
    let (from, to) = (((lo - first) / step).floor(), ((hi - first) / step).ceil());
    if !(to - from).is_finite() || to - from > MAX_LINES {
        return None;
    }
    let mut next = rows.iter().peekable();
    let mut whole = false;
    let mut k = from;
    while k <= to {
        let drawn = next.next_if(|(v, _)| index(*v) == k).map_or(0.0, |r| r.1);
        let v = first + k * step;
        // A line through a corner (or along a side) is in or out by rounding.
        let corner = poly.iter().any(|p| (p.dot(across) - v).abs() < tol * 50.0);
        if !corner {
            if (length_inside(poly, along, across, v) - drawn).abs() > tol * 1e3 {
                return None;
            }
            whole |= drawn > 0.0;
        }
        k += 1.0;
    }
    (whole && next.next().is_none()).then_some(Family { angle, base: across * first, step: across * step })
}

/// How much of the line `v` across runs inside `poly` (even-odd).
fn length_inside(poly: &[DVec2], along: DVec2, across: DVec2, v: f64) -> f64 {
    let mut at: Vec<f64> = poly
        .iter()
        .zip(poly.iter().cycle().skip(1))
        .filter_map(|(a, b)| {
            let (va, vb) = (a.dot(across), b.dot(across));
            ((va <= v) != (vb <= v)).then(|| a.lerp(*b, (v - va) / (vb - va)).dot(along))
        })
        .collect();
    at.sort_by(f64::total_cmp);
    at.chunks_exact(2).map(|c| c.last().zip(c.first()).map_or(0.0, |(b, a)| b - a)).sum()
}

/// A group: its code and its value.
type Pair<'a> = (u16, &'a str);

/// The codes every entity may have, before its own.
const COMMON: [u16; 5] = [8, 6, 62, 420, 370];

struct Out {
    text: String,
    handle: u32,
}

impl Out {
    fn pair(&mut self, code: u16, value: impl std::fmt::Display) {
        let _ = write!(self.text, "{code:>3}\n{value}\n");
    }

    fn pairs(&mut self, pairs: &[Pair<'_>]) {
        for (code, value) in pairs {
            self.pair(*code, value);
        }
    }

    fn next(&mut self) -> String {
        self.handle += 1;
        format!("{:X}", self.handle)
    }

    /// An object of `kind`: its handle, its owner and its classes.
    fn object(&mut self, kind: &str, handle: &str, owner: &str, classes: &[&str]) {
        self.pair(0, kind);
        self.pair(if kind == "DIMSTYLE" { 105 } else { 5 }, handle);
        self.pair(330, owner);
        for class in classes {
            self.pair(100, class);
        }
    }

    fn table(&mut self, name: &str, handle: &str, count: usize) {
        self.pair(0, "TABLE");
        self.pair(2, name);
        self.pair(5, handle);
        self.pair(330, "0");
        self.pair(100, "AcDbSymbolTable");
        self.pair(70, count);
    }
}

/// The groups of `text`, split where an object starts (code 0).
fn objects(text: &str) -> Vec<Vec<Pair<'_>>> {
    let mut out: Vec<Vec<Pair<'_>>> = Vec::new();
    let mut lines = text.lines();
    while let (Some(code), Some(value)) = (lines.next(), lines.next()) {
        let Ok(code) = code.trim().parse::<u16>() else { continue };
        match out.last_mut() {
            Some(last) if code != 0 => last.push((code, value)),
            _ => out.push(vec![(code, value)]),
        }
    }
    out
}

/// The value of the first group of `code`.
fn get<'a>(object: &[Pair<'a>], code: u16) -> Option<&'a str> {
    object.iter().find(|(c, _)| *c == code).map(|(_, v)| *v)
}

/// The handles of the plot style every layer names.
const PLOT_STYLES: &str = "D";
const PLOT_STYLE: &str = "E";

/// The R12 document `text` as AC1018, its drawing between `lo` and `hi`.
pub(crate) fn modernize(text: &str, (lo, hi): (DVec2, DVec2)) -> String {
    let all = objects(text);
    let kind = |o: &[Pair<'_>]| get(o, 0).unwrap_or_default().to_string();
    // Handles below 0x40 are those of the tables and dictionaries.
    let mut w = Out { text: String::with_capacity(text.len() * 2), handle: 0x40 };
    let section = |name: &str| -> Vec<&Vec<Pair<'_>>> {
        let start = all.iter().position(|o| kind(o) == "SECTION" && get(o, 2) == Some(name));
        let Some(start) = start else { return Vec::new() };
        all.iter().skip(start + 1).take_while(|o| kind(o) != "ENDSEC").collect()
    };
    // The header is one object: its section's start.
    w.pair(0, "SECTION");
    w.pair(2, "HEADER");
    let header = all.iter().find(|o| kind(o) == "SECTION" && get(o, 2) == Some("HEADER"));
    for (code, value) in header.into_iter().flatten().skip(2) {
        w.pair(*code, if *value == "AC1009" { "AC1018" } else { value });
    }
    w.pair(9, "$LWDISPLAY");
    w.pair(290, 1);
    w.pair(9, "$HANDSEED");
    let seed = w.text.len() + 4;
    w.pair(5, "00000000");
    w.pair(0, "ENDSEC");
    w.pair(0, "SECTION");
    w.pair(2, "CLASSES");
    for (name, class) in [("ACDBDICTIONARYWDFLT", "AcDbDictionaryWithDefault"), ("ACDBPLACEHOLDER", "AcDbPlaceHolder")]
    {
        w.pair(0, "CLASS");
        for (code, value) in
            [(1, name), (2, class), (3, "ObjectDBX Classes"), (90, "0"), (91, "1"), (280, "0"), (281, "0")]
        {
            w.pair(code, value);
        }
    }
    w.pair(0, "ENDSEC");

    let tables = section("TABLES");
    let records = |name: &str| tables.iter().filter(|o| kind(o) == name).collect::<Vec<_>>();
    w.pair(0, "SECTION");
    w.pair(2, "TABLES");
    view_port(&mut w, lo, hi);
    let line_types = records("LTYPE");
    w.table("LTYPE", "5", line_types.len() + 2);
    for name in ["ByBlock", "ByLayer"] {
        let h = w.next();
        w.object("LTYPE", &h, "5", &["AcDbSymbolTableRecord", "AcDbLinetypeTableRecord"]);
        for (code, value) in [(2, name), (70, "0"), (3, ""), (72, "65"), (73, "0"), (40, "0.0")] {
            w.pair(code, value);
        }
    }
    for t in line_types {
        let h = w.next();
        w.object("LTYPE", &h, "5", &["AcDbSymbolTableRecord", "AcDbLinetypeTableRecord"]);
        for (code, value) in t.iter().skip(1) {
            w.pair(*code, value);
            if *code == 49 {
                w.pair(74, 0);
            }
        }
    }
    w.pair(0, "ENDTAB");
    let layers = records("LAYER");
    w.table("LAYER", "2", layers.len());
    for l in layers {
        let h = w.next();
        w.object("LAYER", &h, "2", &["AcDbSymbolTableRecord", "AcDbLayerTableRecord"]);
        w.pairs(l.get(1..).unwrap_or_default());
        w.pair(370, -3);
        w.pair(390, PLOT_STYLE);
    }
    w.pair(0, "ENDTAB");
    let styles = records("STYLE");
    w.table("STYLE", "3", styles.len());
    for s in styles {
        let h = w.next();
        w.object("STYLE", &h, "3", &["AcDbSymbolTableRecord", "AcDbTextStyleTableRecord"]);
        w.pairs(s.get(1..).unwrap_or_default());
    }
    w.pair(0, "ENDTAB");
    for (name, handle) in [("VIEW", "6"), ("UCS", "7")] {
        w.table(name, handle, 0);
        w.pair(0, "ENDTAB");
    }
    w.table("APPID", "9", 1);
    w.object("APPID", "12", "9", &["AcDbSymbolTableRecord", "AcDbRegAppTableRecord"]);
    w.pair(2, "ACAD");
    w.pair(70, 0);
    w.pair(0, "ENDTAB");
    let dims = records("DIMSTYLE");
    w.table("DIMSTYLE", "4", dims.len() + 1);
    w.pair(100, "AcDbDimStyleTable");
    let units = header.map(|h| {
        let after = |name: &str| h.iter().skip_while(|(_, v)| *v != name).nth(1).map(|(_, v)| *v);
        (after("$LUNITS").unwrap_or("2"), after("$LUPREC").unwrap_or("4"))
    });
    let (format, precision) = units.unwrap_or(("2", "4"));
    let h = w.next();
    w.object("DIMSTYLE", &h, "4", &["AcDbSymbolTableRecord", "AcDbDimStyleTableRecord"]);
    w.pair(2, "STANDARD");
    w.pair(70, 0);
    for d in dims {
        let h = w.next();
        w.object("DIMSTYLE", &h, "4", &["AcDbSymbolTableRecord", "AcDbDimStyleTableRecord"]);
        // The names of arrow blocks (5, 6, 7) are handles since R13, and they are empty.
        let kept: Vec<Pair<'_>> = d.iter().skip(1).filter(|(c, _)| !matches!(c, 5..=7)).copied().collect();
        w.pairs(&kept);
        w.pair(271, precision);
        w.pair(277, format);
    }
    w.pair(0, "ENDTAB");
    // The blocks' records: the two spaces, then the document's.
    let blocks = section("BLOCKS");
    let names: Vec<&str> = blocks.iter().filter(|o| kind(o) == "BLOCK").filter_map(|o| get(o, 2)).collect();
    let (model, paper) = ("1F".to_string(), "1E".to_string());
    let mut owners = vec![("*Model_Space", model.clone()), ("*Paper_Space", paper)];
    for name in names {
        let h = w.next();
        owners.push((name, h));
    }
    w.table("BLOCK_RECORD", "1", owners.len());
    for (name, handle) in &owners {
        w.object("BLOCK_RECORD", handle, "1", &["AcDbSymbolTableRecord", "AcDbBlockTableRecord"]);
        w.pair(2, name);
        w.pair(340, 0);
    }
    w.pair(0, "ENDTAB");
    w.pair(0, "ENDSEC");

    w.pair(0, "SECTION");
    w.pair(2, "BLOCKS");
    for (name, owner) in owners.iter().take(2) {
        begin_block(
            &mut w,
            owner,
            &[(0, "BLOCK"), (8, "0"), (2, name), (70, "0"), (10, "0"), (20, "0"), (30, "0"), (3, name), (1, "")],
        );
        end_block(&mut w, owner);
    }
    let mut owner = model.clone();
    let mut inside: Vec<&Vec<Pair<'_>>> = Vec::new();
    for o in &blocks {
        match kind(o).as_str() {
            "BLOCK" => {
                let name = get(o, 2).unwrap_or_default();
                owner =
                    owners.iter().skip(2).find(|(n, _)| *n == name).map_or_else(|| model.clone(), |(_, h)| h.clone());
                begin_block(&mut w, &owner, o);
            }
            "ENDBLK" => {
                entities(&mut w, &std::mem::take(&mut inside), &owner);
                end_block(&mut w, &owner);
            }
            _ => inside.push(o),
        }
    }
    w.pair(0, "ENDSEC");
    w.pair(0, "SECTION");
    w.pair(2, "ENTITIES");
    entities(&mut w, &section("ENTITIES"), &model);
    w.pair(0, "ENDSEC");
    dictionaries(&mut w);
    w.pair(0, "EOF");
    let next = format!("{:08X}", w.handle + 1);
    if w.text.get(seed..seed + 8) == Some("00000000") {
        w.text.replace_range(seed..seed + 8, &next);
    }
    w.text
}

/// The table of view ports: the active one shows the whole drawing.
fn view_port(w: &mut Out, lo: DVec2, hi: DVec2) {
    w.table("VPORT", "8", 1);
    w.object("VPORT", "20", "8", &["AcDbSymbolTableRecord", "AcDbViewportTableRecord"]);
    w.pair(2, "*ACTIVE");
    w.pair(70, 0);
    let middle = (lo + hi) / 2.0;
    let size = hi - lo;
    let aspect = 1.5;
    let height = (size.y.max(size.x / aspect) * 1.05).max(1.0);
    for (code, p) in [
        (10, DVec2::ZERO),
        (11, DVec2::ONE),
        (12, middle),
        (13, DVec2::ZERO),
        (14, DVec2::splat(10.0)),
        (15, DVec2::splat(10.0)),
        (16, DVec2::ZERO),
        (17, DVec2::ZERO),
    ] {
        w.pair(code, num(p.x));
        w.pair(code + 10, num(p.y));
        if code >= 16 {
            w.pair(code + 20, if code == 16 { "1.0" } else { "0.0" });
        }
    }
    for (code, v) in [(40, height), (41, aspect), (42, 50.0), (43, 0.0), (44, 0.0), (50, 0.0), (51, 0.0)] {
        w.pair(code, num(v));
    }
    for (code, v) in [(71, 0), (72, 100), (73, 1), (74, 3), (75, 0), (76, 0), (77, 0), (78, 0)] {
        w.pair(code, v);
    }
    w.pair(0, "ENDTAB");
}

fn begin_block(w: &mut Out, owner: &str, block: &[Pair<'_>]) {
    let h = w.next();
    w.object("BLOCK", &h, owner, &["AcDbEntity"]);
    w.pair(8, "0");
    w.pair(100, "AcDbBlockBegin");
    for (code, value) in block.iter().filter(|(c, _)| !matches!(c, 0 | 8)) {
        w.pair(*code, value);
    }
}

fn end_block(w: &mut Out, owner: &str) {
    let h = w.next();
    w.object("ENDBLK", &h, owner, &["AcDbEntity"]);
    w.pair(8, "0");
    w.pair(100, "AcDbBlockEnd");
}

/// Entities with their handles and classes; a `POLYLINE` and its vertices as one `LWPOLYLINE`.
fn entities(w: &mut Out, objects: &[&Vec<Pair<'_>>], owner: &str) {
    let mut i = 0;
    while let Some(o) = objects.get(i) {
        i += 1;
        let kind = get(o, 0).unwrap_or_default();
        let own: Vec<Pair<'_>> = o.iter().skip(1).filter(|(c, _)| !COMMON.contains(c)).copied().collect();
        let h = w.next();
        let head = |w: &mut Out, kind: &str| {
            w.object(kind, &h, owner, &["AcDbEntity"]);
            let common: Vec<Pair<'_>> = o.iter().filter(|(c, _)| COMMON.contains(c)).copied().collect();
            w.pairs(&common);
        };
        if kind == "POLYLINE" {
            let is = |o: &[Pair<'_>], k: &str| get(o, 0) == Some(k);
            let vertices: Vec<_> = objects.iter().skip(i).take_while(|v| is(v, "VERTEX")).collect();
            i += vertices.len() + usize::from(objects.get(i + vertices.len()).is_some_and(|o| is(o, "SEQEND")));
            head(w, "LWPOLYLINE");
            w.pair(100, "AcDbPolyline");
            w.pair(90, vertices.len());
            w.pair(70, get(o, 70).unwrap_or("0"));
            w.pair(43, "0.0");
            for v in vertices {
                let point: Vec<Pair<'_>> = v.iter().filter(|(c, _)| matches!(c, 10 | 20 | 42)).copied().collect();
                w.pairs(&point);
            }
            continue;
        }
        head(w, kind);
        match kind {
            "ARC" => {
                w.pair(100, "AcDbCircle");
                let (angles, circle): (Vec<_>, Vec<_>) = own.iter().copied().partition(|(c, _)| matches!(c, 50 | 51));
                w.pairs(&circle);
                w.pair(100, "AcDbArc");
                w.pairs(&angles);
            }
            "TEXT" => {
                w.pair(100, "AcDbText");
                let (vertical, text): (Vec<_>, Vec<_>) = own.iter().copied().partition(|(c, _)| *c == 73);
                w.pairs(&text);
                w.pair(100, "AcDbText");
                w.pairs(&vertical);
            }
            "DIMENSION" => dimension(w, &own),
            _ => {
                let class = match kind {
                    "LINE" => "AcDbLine",
                    "CIRCLE" => "AcDbCircle",
                    "SOLID" => "AcDbTrace",
                    "INSERT" => "AcDbBlockReference",
                    "HATCH" => "AcDbHatch",
                    _ => "AcDbEntity",
                };
                w.pair(100, class);
                w.pairs(&own);
            }
        }
    }
}

/// A dimension: what all have, then the points of its kind.
fn dimension(w: &mut Out, own: &[Pair<'_>]) {
    let (shared, points): (Vec<_>, Vec<_>) =
        own.iter().copied().partition(|(c, _)| matches!(c, 2 | 3 | 10 | 20 | 30 | 11 | 21 | 31 | 70));
    w.pair(100, "AcDbDimension");
    for (code, value) in &shared {
        // 32: its block is its own.
        match value.parse::<u8>() {
            Ok(kind) if *code == 70 => w.pair(70, kind | 32),
            _ => w.pair(*code, value),
        }
    }
    let kind = get(own, 70).unwrap_or("0");
    w.pair(
        100,
        match kind {
            "3" => "AcDbDiametricDimension",
            "4" => "AcDbRadialDimension",
            "5" => "AcDb3PointAngularDimension",
            _ => "AcDbAlignedDimension",
        },
    );
    w.pairs(&points);
    if kind == "0" {
        w.pair(100, "AcDbRotatedDimension");
    }
}

/// The dictionaries a drawing must have: the root, its groups and plot styles.
fn dictionaries(w: &mut Out) {
    w.pair(0, "SECTION");
    w.pair(2, "OBJECTS");
    w.object("DICTIONARY", "A", "0", &["AcDbDictionary"]);
    w.pair(281, 1);
    for (name, handle) in [("ACAD_GROUP", "B"), ("ACAD_PLOTSTYLENAME", PLOT_STYLES)] {
        w.pair(3, name);
        w.pair(350, handle);
    }
    w.object("DICTIONARY", "B", "A", &["AcDbDictionary"]);
    w.pair(281, 1);
    w.object("ACDBDICTIONARYWDFLT", PLOT_STYLES, "A", &["AcDbDictionary"]);
    w.pair(281, 1);
    w.pair(3, "Normal");
    w.pair(350, PLOT_STYLE);
    w.pair(100, "AcDbDictionaryWithDefault");
    w.pair(340, PLOT_STYLE);
    w.object("ACDBPLACEHOLDER", PLOT_STYLE, PLOT_STYLES, &[]);
    w.pair(0, "ENDSEC");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square() -> Vec<DVec2> {
        vec![DVec2::ZERO, DVec2::new(4.0, 0.0), DVec2::new(4.0, 4.0), DVec2::new(0.0, 4.0)]
    }

    #[test]
    fn pattern_lines_are_found_to_be_families() {
        let lines = crate::hatch::hatch(cc_core::Pattern::Diagonal, &square(), 0.3);
        let found = families(&lines, &square()).expect("a family of diagonal lines");
        assert_eq!(found.len(), 1);
        assert!((found[0].angle - std::f64::consts::FRAC_PI_4).abs() < 1e-6, "{found:?}");
        let crossed = crate::hatch::hatch(cc_core::Pattern::Crosshatch, &square(), 0.3);
        assert_eq!(families(&crossed, &square()).map(|f| f.len()), Some(2));
        // One line missing, or cut short, and it is no pattern.
        assert_eq!(families(&lines[1..lines.len() - 3], &square()), None);
        let mut short = lines.clone();
        // (The middle one runs from corner to corner.)
        let middle = short.len() / 2 + 1;
        short[middle].1 = short[middle].0.lerp(short[middle].1, 0.5);
        assert_eq!(families(&short, &square()), None);
        // An outline with a notch: lines drawn in two stretches.
        let mut notched = square();
        notched.splice(2..2, [DVec2::new(4.0, 1.5), DVec2::new(2.0, 2.0), DVec2::new(4.0, 2.5)]);
        let lines = crate::hatch::hatch(cc_core::Pattern::Diagonal, &notched, 0.3);
        assert!(families(&lines, &notched).is_some());
    }

    #[test]
    fn weights_are_those_a_dxf_has() {
        assert_eq!([weight(0.13), weight(0.5), weight(0.26), weight(9.0)], [13, 50, 25, 211]);
    }
}
