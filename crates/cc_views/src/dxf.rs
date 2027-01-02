//! DXF export of drawings, for exchanging 2D views with other CAD programs.
//! The writer is self-contained and writes ASCII DXF R12 (AC1009), the
//! version every CAD program reads: lines as `LINE` with their dash
//! patterns as line types (the chords of a curve as a `CIRCLE` or an `ARC`,
//! a closed outline as a `POLYLINE`), opaque fills as `SOLID`s (one for a
//! convex quadrilateral, else triangles), and texts as `TEXT` with their
//! alignment. Dimensions may be `DIMENSION`s ([`crate::dxf_dims`]). Each primitive goes to the layer the
//! caller names (the element's category); colors are the nearest
//! AutoCAD Color Index of the pen's color, so a plot style by color can give
//! the pens their weights (R12 has no line weights). Asked for
//! [`DxfVersion::R2004`], it writes instead what programs of this century
//! read: true colors, line weights and native hatches, in the structure
//! [`crate::dxf_modern`] gives the document.

use crate::linework::{Linework, Polyline};
use crate::{Anchor, Drawing2D, LineStyle, Prim};
use cc_core::TextFont;
use glam::DVec2;
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// The version of the format a drawing is written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DxfVersion {
    /// AC1009, which every CAD program reads.
    #[default]
    R12,
    /// AC1018: true colors, line weights, `HATCH`es and `LWPOLYLINE`s.
    R2004,
}

/// How a drawing is written: coordinates are multiplied by `unit`; text
/// heights and dash lengths, in paper millimeters, by `paper`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DxfScale {
    pub unit: f64,
    pub paper: f64,
    pub version: DxfVersion,
}

impl DxfScale {
    /// A view in meters drawn at 1:`scale`, written in millimeters at full size.
    pub fn model(scale: u32) -> Self {
        Self { unit: 1000.0, paper: scale.max(1) as f64, version: DxfVersion::R12 }
    }

    /// A drawing already in paper millimeters (a sheet).
    pub const PAPER: Self = Self { unit: 1.0, paper: 1.0, version: DxfVersion::R12 };

    /// The same scale, written in `version`.
    pub fn in_version(self, version: DxfVersion) -> Self {
        Self { version, ..self }
    }
}

/// Fills more transparent than this are left out (overlays, not surfaces).
const MIN_FILL_ALPHA: u8 = 200;

/// The named colors of the AutoCAD Color Index used for pens: the seven
/// standard colors, the grays and white (masking regions, white fills).
const ACI: [(u8, [u8; 3]); 14] = [
    (1, [255, 0, 0]),
    (2, [255, 255, 0]),
    (3, [0, 255, 0]),
    (4, [0, 255, 255]),
    (5, [0, 0, 255]),
    (6, [255, 0, 255]),
    (7, [0, 0, 0]),
    (8, [128, 128, 128]),
    (9, [192, 192, 192]),
    (250, [51, 51, 51]),
    (251, [91, 91, 91]),
    (252, [132, 132, 132]),
    (253, [173, 173, 173]),
    (255, [255, 255, 255]),
];

/// The nearest index color of `c` (7, black on white paper, for dark colors).
pub fn aci(c: [u8; 3]) -> u8 {
    let d = |a: [u8; 3]| (0..3).map(|i| (i32::from(a[i]) - i32::from(c[i])).pow(2)).sum::<i32>();
    ACI.iter().min_by_key(|(_, rgb)| d(*rgb)).map_or(7, |(i, _)| *i)
}

/// A layer name DXF R12 accepts: letters, digits, `$`, `-` and `_`, at
/// most 31 characters, upper case.
pub fn layer_name(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '$' | '-' | '_') { c.to_ascii_uppercase() } else { '_' })
        .take(31)
        .collect();
    if s.is_empty() { "0".to_string() } else { s }
}

/// The text styles of the chosen fonts, by font. Their names start with a
/// number, as two fonts' names may read the same once sanitized.
fn text_styles<'a>(prims: impl Iterator<Item = &'a Prim>) -> TextStyles<'a> {
    let mut styles: TextStyles = prims
        .filter_map(|p| match p {
            Prim::Text { font: Some(font), .. } => Some((font.as_ref(), String::new())),
            _ => None,
        })
        .collect();
    for (i, (font, name)) in styles.iter_mut().enumerate() {
        let style = format!("{}{}", if font.bold { "B" } else { "" }, if font.italic { "I" } else { "" });
        *name = layer_name(&format!("CC_{}{style}_{}", i + 1, font.family));
    }
    styles
}

/// A text style of the font `font`: its file, and its family and style for
/// the programs that look for those.
fn font_style(w: &mut Writer, font: &TextFont, name: &str) {
    w.pair(0, "STYLE");
    w.pair(2, name);
    w.pair(70, 0);
    w.pair(40, "0.0");
    w.pair(41, "1.0");
    w.pair(50, "0.0");
    w.pair(71, 0);
    w.pair(42, "2.5");
    w.pair(3, text_value(&crate::text_fonts::file_name(font)));
    w.pair(4, "");
    w.pair(1001, "ACAD");
    w.pair(1000, text_value(&font.family));
    w.pair(1071, if font.bold { 0x0200_0000 } else { 0 } | if font.italic { 0x0100_0000 } else { 0 });
}

/// The corners of a picture's parallelogram, in order round it.
fn image_frame(origin: DVec2, u: DVec2, v: DVec2) -> [DVec2; 4] {
    [origin, origin + u, origin + u + v, origin + v]
}

/// The layer of a primitive with no element: annotation lines, texts, or the rest.
pub fn default_layer(prim: &Prim) -> &'static str {
    match prim {
        Prim::Line { style: LineStyle::Annotation | LineStyle::Center, .. } => "ANNOTATION",
        Prim::Text { .. } => "TEXT",
        _ => "DRAWING",
    }
}

pub(crate) fn num(v: f64) -> String {
    let v = if v.is_finite() { v } else { 0.0 };
    let s = format!("{v:.6}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" || s.is_empty() { "0".to_string() } else { s.to_string() }
}

/// The characters of code page 1252 from 0x80 to 0x9F (0 where it has none).
const CP1252_HIGH: [u16; 32] = [
    0x20AC, 0, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039, 0x0152, 0, 0x017D, 0, 0,
    0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0, 0x017E, 0x0178,
];

/// The byte of `c` in code page 1252 (the file's `$DWGCODEPAGE`), if it has one.
fn cp1252(c: char) -> Option<u8> {
    let u = c as u32;
    match u {
        0..=0x7F | 0xA0..=0xFF => u8::try_from(u).ok(),
        _ => CP1252_HIGH.iter().position(|&h| u32::from(h) == u && h != 0).and_then(|i| u8::try_from(0x80 + i).ok()),
    }
}

/// The document's text in code page 1252 (every character the writer
/// leaves in it has a byte there; others were escaped).
fn encode(s: &str) -> Vec<u8> {
    s.chars().map(|c| cp1252(c).unwrap_or(b'?')).collect()
}

/// Text as DXF R12 writes it: the characters of code page 1252 as they are
/// (written in it), others as `\U+XXXX` escapes; line breaks become spaces.
pub(crate) fn text_value(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\n' | '\r' | '\t' => out.push(' '),
            c if (c as u32) < 0x20 || c == '\u{7F}' => {}
            c if cp1252(c).is_some() => out.push(c),
            c if (c as u32) <= 0xFFFF => {
                let _ = write!(out, "\\U+{:04X}", c as u32);
            }
            // Outside the basic plane: not representable in R12 text.
            _ => out.push('?'),
        }
    }
    out
}

pub(crate) struct Writer {
    out: String,
    /// What R12 cannot say is written too (see [`DxfVersion::R2004`]).
    modern: bool,
}

impl Writer {
    pub(crate) fn pair(&mut self, code: u16, value: impl std::fmt::Display) {
        let _ = write!(self.out, "{code:>3}\n{value}\n");
    }

    /// The index color nearest to `c`, and in modern documents `c` itself:
    /// but black, which the index color draws in white on a dark screen.
    fn color(&mut self, c: [u8; 3]) {
        let index = aci(c);
        self.pair(62, index);
        if self.modern && index != 7 {
            let [r, g, b] = c.map(u32::from);
            self.pair(420, (r << 16) | (g << 8) | b);
        }
    }

    /// The pen of a line `width` paper millimeters wide.
    fn pen(&mut self, color: [u8; 3], width: f64) {
        self.color(color);
        if self.modern {
            self.pair(370, crate::dxf_modern::weight(width));
        }
    }

    pub(crate) fn point(&mut self, base: u16, p: DVec2) {
        self.pair(base, num(p.x));
        self.pair(base + 10, num(p.y));
        self.pair(base + 20, "0.0");
    }
}

/// A block definition: primitives in its own frame (drawing units, as the
/// drawing's), on layer 0, and the blocks it inserts.
#[derive(Debug, Clone, Default)]
pub struct DxfBlock {
    pub name: String,
    pub prims: Vec<Prim>,
    pub inserts: Vec<DxfInsert>,
}

/// A block placed: its origin at `position` (drawing units), scaled by
/// `scale` along its own axes (a negative one mirrors), then turned
/// `rotation_deg` counter-clockwise.
#[derive(Debug, Clone, PartialEq)]
pub struct DxfInsert {
    pub block: String,
    pub position: DVec2,
    pub rotation_deg: f64,
    pub scale: DVec2,
    pub layer: String,
}

/// Blocks written with a drawing: their definitions, where the drawing
/// inserts them, and the elements they stand for (left out of the
/// drawing's own entities).
#[derive(Debug, Clone, Default)]
pub struct DxfBlocks {
    pub blocks: Vec<DxfBlock>,
    pub inserts: Vec<DxfInsert>,
    pub skip: std::collections::BTreeSet<cc_core::ElementId>,
    /// Dimensions written as such, each with its block in `blocks`, and
    /// their styles.
    pub dimensions: Vec<crate::dxf_dims::DxfDimension>,
    pub dim_styles: Vec<crate::dxf_dims::DxfDimStyle>,
    /// How they measure.
    pub units: Option<crate::dxf_dims::DxfUnits>,
}

/// The DXF R12 document of `drawing` (in code page 1252), scaled by
/// `scale`, each primitive on the layer `layer` names (sanitized with
/// [`layer_name`]).
pub fn to_dxf(drawing: &Drawing2D, scale: DxfScale, layer: &dyn Fn(&Prim) -> String) -> Vec<u8> {
    to_dxf_with(drawing, scale, layer, &DxfBlocks::default())
}

/// [`to_dxf`] with `blocks`: their definitions in the BLOCKS section and
/// their inserts in the entities, in place of the primitives of the
/// elements in `blocks.skip`. Block names are sanitized like layer names.
pub fn to_dxf_with(
    drawing: &Drawing2D,
    scale: DxfScale,
    layer: &dyn Fn(&Prim) -> String,
    blocks: &DxfBlocks,
) -> Vec<u8> {
    let skipped = |prim: &Prim| prim.element().is_some_and(|e| blocks.skip.contains(&e));
    let prims: Vec<&Prim> = drawing.prims.iter().filter(|p| !skipped(p)).collect();
    let runs = runs(&prims, layer);
    let mut entities: Vec<Entity<'_>> = Vec::with_capacity(prims.len());
    let mut next = 0;
    for (range, run) in &runs {
        entities.extend(prims.get(next..range.start).unwrap_or_default().iter().map(|p| Entity::Prim(p)));
        entities.push(Entity::Run(run));
        next = range.end;
    }
    entities.extend(prims.get(next..).unwrap_or_default().iter().map(|p| Entity::Prim(p)));
    write_dxf(&entities, scale, layer, blocks)
}

/// [`to_dxf_with`] for a drawing cleaned by [`crate::linework::clean`]:
/// its fills and pictures first, then its lines (a run of two points as a
/// `LINE`, a longer one as a `POLYLINE`, closed or not, on the layer it
/// names), then its texts. The primitives of the elements in `blocks.skip`
/// are left out.
pub fn to_dxf_clean(
    linework: &Linework,
    scale: DxfScale,
    layer: &dyn Fn(&Prim) -> String,
    blocks: &DxfBlocks,
) -> Vec<u8> {
    let skipped = |prim: &Prim| prim.element().is_some_and(|e| blocks.skip.contains(&e));
    let kept = || linework.prims.iter().filter(|p| !skipped(p));
    let entities: Vec<Entity<'_>> = kept()
        .filter(|p| !matches!(p, Prim::Text { .. }))
        .map(Entity::Prim)
        .chain(linework.lines.iter().filter(|l| !l.element.is_some_and(|e| blocks.skip.contains(&e))).map(Entity::Run))
        .chain(kept().filter(|p| matches!(p, Prim::Text { .. })).map(Entity::Prim))
        .collect();
    write_dxf(&entities, scale, layer, blocks)
}

/// The lines of `prims` drawn end to end, one after the other with one look,
/// that make a closed outline or have a curve in them (by their place in `prims`).
fn runs(prims: &[&Prim], layer: &dyn Fn(&Prim) -> String) -> Vec<(std::ops::Range<usize>, Polyline)> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(first) = prims.get(i) {
        let Prim::Line { a, b, style, element, pen } = first else {
            i += 1;
            continue;
        };
        let mut pts = vec![*a, *b];
        let mut closed = false;
        let mut end = i + 1;
        while let Some(Prim::Line { a: c, b: d, style: s, element: e, pen: p }) = prims.get(end) {
            if closed || (s, e, p) != (style, element, pen) || pts.last() != Some(c) {
                break;
            }
            end += 1;
            closed = *d == *a;
            if !closed {
                pts.push(*d);
            }
        }
        closed &= pts.len() > 2;
        if closed || pieces(&pts, closed).iter().any(|p| matches!(p, Piece::Arc(_))) {
            let run =
                Polyline { pts, closed, layer: layer(first), style: *style, pen: *pen, element: *element, order: i };
            out.push((i..end, run));
        }
        i = end;
    }
    out
}

/// Most a curve turns from a chord to the next, radians (a circle of 24
/// sides): a polygon of fewer sides is drawn as one.
const MAX_CHORD_TURN: f64 = 15.5 * std::f64::consts::PI / 180.0;
/// Fewest chords that are taken for a curve.
const MIN_CHORDS: usize = 4;

/// An arc found in a run of chords, from the run's point `from`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct ChordArc {
    from: usize,
    chords: usize,
    center: DVec2,
    radius: f64,
    /// The angle it turns, positive counter-clockwise.
    sweep: f64,
}

/// A piece of a run of lines: the segment from a point, or an arc.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Piece {
    Line(usize),
    Arc(ChordArc),
}

/// A run as segments and the arcs its even chords stand for.
fn pieces(pts: &[DVec2], closed: bool) -> Vec<Piece> {
    let n = pts.len();
    let segments = if closed { n } else { n.saturating_sub(1) };
    let at = |i: usize| pts.get(if closed { i % n.max(1) } else { i }).copied();
    let turn = |i: usize| -> Option<(f64, f64)> {
        let (p, q, r) = (at(i)?, at(i + 1)?, at(i + 2)?);
        Some((p.distance(q), (q - p).angle_to(r - q)))
    };
    let mut out = Vec::new();
    let mut i = 0;
    while i < segments {
        let mut chords = 1;
        if let Some((chord, angle)) = turn(i).filter(|t| t.0 > 0.0 && (1e-3..=MAX_CHORD_TURN).contains(&t.1.abs())) {
            let even = |k: usize| {
                turn(k).is_some_and(|(_, t)| (t - angle).abs() <= 1e-3 * angle.abs())
                    && at(k + 1).zip(at(k + 2)).is_some_and(|(a, b)| (a.distance(b) - chord).abs() <= 1e-3 * chord)
            };
            while i + chords < segments && even(i + chords - 1) {
                chords += 1;
            }
            if chords >= MIN_CHORDS
                && let (Some(p), Some(q)) = (at(i), at(i + 1))
            {
                let half = angle.abs() / 2.0;
                let radius = chord / (2.0 * half.sin());
                let center = (p + q) / 2.0 + (q - p).perp() / chord * radius * half.cos() * angle.signum();
                out.push(Piece::Arc(ChordArc { from: i, chords, center, radius, sweep: angle * chords as f64 }));
                i += chords;
                continue;
            }
        }
        out.push(Piece::Line(i));
        i += 1;
    }
    out
}

/// What the entities section holds: a primitive, or a run of lines.
#[derive(Clone, Copy)]
enum Entity<'a> {
    Prim(&'a Prim),
    Run(&'a Polyline),
}

/// The name of the line type of a dash pattern.
type DashName<'a> = &'a dyn Fn(&[f64]) -> String;

/// The text styles' names, by font.
type TextStyles<'a> = BTreeMap<&'a TextFont, String>;

fn write_dxf(entities: &[Entity<'_>], scale: DxfScale, layer: &dyn Fn(&Prim) -> String, blocks: &DxfBlocks) -> Vec<u8> {
    let unit = if scale.unit.is_finite() && scale.unit > 0.0 { scale.unit } else { 1.0 };
    let paper = if scale.paper.is_finite() && scale.paper > 0.0 { scale.paper } else { 1.0 };
    let at = |p: DVec2| p * unit;
    // The line types of the dash patterns used, and the layers.
    let mut line_types: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    let mut layers: BTreeMap<String, ()> = BTreeMap::new();
    let mut lo = DVec2::splat(f64::INFINITY);
    let mut hi = DVec2::splat(f64::NEG_INFINITY);
    let mut grow = |p: DVec2| {
        if p.is_finite() {
            lo = lo.min(p);
            hi = hi.max(p);
        }
    };
    let dash_name = |dashes: &[f64]| {
        let parts: Vec<String> = dashes.iter().map(|d| num(d * paper).replace('.', "_")).collect();
        layer_name(&format!("CC_{}", parts.join("-")))
    };
    let mut add_type = |style: &LineStyle, pen: Option<&crate::Pen>| {
        let dashes = style.resolve(pen).dashes;
        if !dashes.is_empty() {
            line_types.entry(dash_name(dashes)).or_insert_with(|| dashes.iter().map(|d| d * paper).collect());
        }
    };
    for insert in blocks.inserts.iter().chain(blocks.blocks.iter().flat_map(|b| b.inserts.iter())) {
        layers.insert(layer_name(&insert.layer), ());
    }
    for i in &blocks.inserts {
        grow(at(i.position));
    }
    for d in &blocks.dimensions {
        layers.insert(layer_name(&d.layer), ());
        let drawn = blocks.blocks.iter().filter(|b| b.name == d.block).flat_map(|b| &b.prims);
        for prim in drawn {
            if let Prim::Line { a, b, .. } = prim {
                grow(at(*a));
                grow(at(*b));
            }
        }
    }
    let own = entities.iter().map(|e| (*e, true));
    let in_blocks = blocks.blocks.iter().flat_map(|b| b.prims.iter()).map(|p| (Entity::Prim(p), false));
    for (entity, mine) in own.chain(in_blocks) {
        let prim = match entity {
            Entity::Run(run) => {
                layers.insert(layer_name(&run.layer), ());
                run.pts.iter().for_each(|p| grow(at(*p)));
                add_type(&run.style, run.pen.as_ref());
                continue;
            }
            Entity::Prim(prim) => prim,
        };
        if mine {
            layers.insert(layer_name(&layer(prim)), ());
        }
        match prim {
            Prim::Line { a, b, style, pen, .. } => {
                if mine {
                    grow(at(*a));
                    grow(at(*b));
                }
                add_type(style, pen.as_ref());
            }
            _ if !mine => {}
            Prim::Fill { pts, .. } => pts.iter().for_each(|p| grow(at(*p))),
            Prim::Text { pos, .. } => grow(at(*pos)),
            Prim::Image { origin, u, v, .. } => image_frame(*origin, *u, *v).iter().for_each(|p| grow(at(*p))),
        }
    }
    if !(lo.is_finite() && hi.is_finite()) {
        (lo, hi) = (DVec2::ZERO, DVec2::ZERO);
    }
    let own_prims = entities.iter().filter_map(|e| match e {
        Entity::Prim(prim) => Some(*prim),
        Entity::Run(_) => None,
    });
    let styles = text_styles(own_prims.chain(blocks.blocks.iter().flat_map(|b| b.prims.iter())));
    let modern = scale.version != DxfVersion::R12;
    let hatches = if modern { hatches(entities) } else { Hatches::default() };
    let mut w = Writer { out: String::new(), modern };
    // Header: version, code page, units (millimeters) and extents.
    w.pair(0, "SECTION");
    w.pair(2, "HEADER");
    w.pair(9, "$ACADVER");
    w.pair(1, "AC1009");
    w.pair(9, "$DWGCODEPAGE");
    w.pair(3, "ANSI_1252");
    w.pair(9, "$INSUNITS");
    w.pair(70, 4);
    w.pair(9, "$INSBASE");
    w.point(10, DVec2::ZERO);
    w.pair(9, "$EXTMIN");
    w.point(10, lo);
    w.pair(9, "$EXTMAX");
    w.point(10, hi);
    w.pair(9, "$LTSCALE");
    w.pair(40, "1.0");
    if let Some(units) = blocks.units {
        w.pair(9, "$LUNITS");
        w.pair(70, units.format);
        w.pair(9, "$LUPREC");
        w.pair(70, units.precision);
    }
    w.pair(0, "ENDSEC");
    // Tables: line types, layers, the text style.
    w.pair(0, "SECTION");
    w.pair(2, "TABLES");
    w.pair(0, "TABLE");
    w.pair(2, "LTYPE");
    w.pair(70, line_types.len() + 1);
    w.pair(0, "LTYPE");
    w.pair(2, "CONTINUOUS");
    w.pair(70, 0);
    w.pair(3, "Solid line");
    w.pair(72, 65);
    w.pair(73, 0);
    w.pair(40, "0.0");
    for (name, dashes) in &line_types {
        w.pair(0, "LTYPE");
        w.pair(2, name);
        w.pair(70, 0);
        w.pair(3, "");
        w.pair(72, 65);
        w.pair(73, dashes.len());
        w.pair(40, num(dashes.iter().sum()));
        // Dashes positive, gaps negative, alternating from a dash.
        for (i, d) in dashes.iter().enumerate() {
            w.pair(49, num(if i % 2 == 0 { *d } else { -*d }));
        }
    }
    w.pair(0, "ENDTAB");
    w.pair(0, "TABLE");
    w.pair(2, "LAYER");
    w.pair(70, layers.len() + 1);
    for name in std::iter::once("0").chain(layers.keys().map(String::as_str).filter(|n| *n != "0")) {
        w.pair(0, "LAYER");
        w.pair(2, name);
        w.pair(70, 0);
        w.pair(62, 7);
        w.pair(6, "CONTINUOUS");
    }
    w.pair(0, "ENDTAB");
    w.pair(0, "TABLE");
    w.pair(2, "STYLE");
    w.pair(70, styles.len() + 1);
    w.pair(0, "STYLE");
    w.pair(2, "STANDARD");
    w.pair(70, 0);
    w.pair(40, "0.0");
    w.pair(41, "1.0");
    w.pair(50, "0.0");
    w.pair(71, 0);
    w.pair(42, "2.5");
    w.pair(3, "txt");
    w.pair(4, "");
    for (font, name) in &styles {
        font_style(&mut w, font, name);
    }
    w.pair(0, "ENDTAB");
    if !styles.is_empty() {
        // The program the styles' font names are for.
        w.pair(0, "TABLE");
        w.pair(2, "APPID");
        w.pair(70, 1);
        w.pair(0, "APPID");
        w.pair(2, "ACAD");
        w.pair(70, 0);
        w.pair(0, "ENDTAB");
    }
    if let (Some(units), false) = (blocks.units, blocks.dim_styles.is_empty()) {
        crate::dxf_dims::write_styles(&mut w, &blocks.dim_styles, paper, units);
    }
    w.pair(0, "ENDSEC");
    w.pair(0, "SECTION");
    w.pair(2, "BLOCKS");
    for b in &blocks.blocks {
        // The blocks of dimensions are anonymous (flag 1), and keep their `*`.
        let anonymous = b.name.starts_with("*D");
        let name = if anonymous { b.name.clone() } else { layer_name(&b.name) };
        w.pair(0, "BLOCK");
        w.pair(8, "0");
        w.pair(2, &name);
        w.pair(70, u8::from(anonymous));
        w.point(10, DVec2::ZERO);
        w.pair(3, &name);
        for prim in &b.prims {
            entity(&mut w, prim, "0", unit, paper, (&dash_name, &styles));
        }
        for i in &b.inserts {
            insert(&mut w, i, unit);
        }
        w.pair(0, "ENDBLK");
        w.pair(8, "0");
    }
    w.pair(0, "ENDSEC");
    // Entities, in drawing order; the blocks' elements as their inserts.
    w.pair(0, "SECTION");
    w.pair(2, "ENTITIES");
    for (i, e) in entities.iter().enumerate() {
        if hatches.taken.contains(&i) {
            continue;
        }
        match e {
            Entity::Prim(prim) => entity(&mut w, prim, &layer_name(&layer(prim)), unit, paper, (&dash_name, &styles)),
            Entity::Run(run) => polyline(&mut w, run, unit, &dash_name),
        }
        if let (Entity::Prim(prim @ Prim::Fill { pts, .. }), Some(pattern)) = (e, hatches.patterns.get(&i)) {
            let pts: Vec<DVec2> = pts.iter().map(|p| at(*p)).collect();
            hatch(&mut w, &layer_name(&layer(prim)), &pts, pattern.color, Some((pattern, unit)));
        }
    }
    for i in &blocks.inserts {
        insert(&mut w, i, unit);
    }
    for d in &blocks.dimensions {
        crate::dxf_dims::write_dimension(&mut w, d, unit);
    }
    w.pair(0, "ENDSEC");
    w.pair(0, "EOF");
    if modern {
        return encode(&crate::dxf_modern::modernize(&w.out, (lo, hi)));
    }
    encode(&w.out)
}

/// The pattern lines drawn in a fill, as the families of a `HATCH`.
struct HatchLines {
    families: Vec<crate::dxf_modern::Family>,
    color: [u8; 3],
    width: f64,
}

/// The fills (by their place in the entities) whose pattern lines are
/// written as a `HATCH`, and the places of those lines.
#[derive(Default)]
struct Hatches {
    patterns: BTreeMap<usize, HatchLines>,
    taken: std::collections::BTreeSet<usize>,
}

/// Most pairs of a fill and a pattern line of its element looked at; past
/// it the element's lines stay lines.
const MAX_HATCH_PAIRS: usize = 20_000_000;

/// Find the pattern lines that fill their element's fills whole.
fn hatches(entities: &[Entity<'_>]) -> Hatches {
    type Drawn = (usize, (DVec2, DVec2), LineStyle, Option<crate::Pen>);
    let mut lines: BTreeMap<cc_core::ElementId, Vec<Drawn>> = BTreeMap::new();
    let mut fills: BTreeMap<cc_core::ElementId, Vec<(usize, &[DVec2])>> = BTreeMap::new();
    for (i, e) in entities.iter().enumerate() {
        match e {
            Entity::Prim(Prim::Line { a, b, style: style @ LineStyle::Hatch, element: Some(id), pen }) => {
                lines.entry(*id).or_default().push((i, (*a, *b), *style, *pen));
            }
            Entity::Run(run) if run.style == LineStyle::Hatch => {
                if let (Some(id), [a, b]) = (run.element, &run.pts[..]) {
                    lines.entry(id).or_default().push((i, (*a, *b), run.style, run.pen));
                }
            }
            Entity::Prim(Prim::Fill { pts, element: Some(id), color, .. }) if color[3] >= MIN_FILL_ALPHA => {
                fills.entry(*id).or_default().push((i, pts));
            }
            _ => {}
        }
    }
    let mut out = Hatches::default();
    for (id, fills) in fills {
        let Some(lines) = lines.get(&id) else { continue };
        if fills.len().saturating_mul(lines.len()) > MAX_HATCH_PAIRS {
            continue;
        }
        for (at, pts) in fills {
            let inside: Vec<&Drawn> = lines
                .iter()
                .filter(|(i, (a, b), ..)| !out.taken.contains(i) && cc_geom::polygon::contains(pts, a.midpoint(*b)))
                .collect();
            let Some((_, _, style, pen)) = inside.first() else { continue };
            let look = style.resolve(pen.as_ref());
            if !look.dashes.is_empty() || inside.iter().any(|(_, _, s, p)| s.resolve(p.as_ref()) != look) {
                continue;
            }
            let segments: Vec<(DVec2, DVec2)> = inside.iter().map(|(_, l, ..)| *l).collect();
            if let Some(families) = crate::dxf_modern::families(&segments, pts) {
                out.taken.extend(inside.iter().map(|(i, ..)| *i));
                out.patterns.insert(at, HatchLines { families, color: look.color, width: look.width });
            }
        }
    }
    out
}

/// A `HATCH` of the outline `pts` (written coordinates): solid, or the
/// families of a pattern found in drawing units of `unit`.
fn hatch(w: &mut Writer, layer: &str, pts: &[DVec2], color: [u8; 3], pattern: Option<(&HatchLines, f64)>) {
    w.pair(0, "HATCH");
    w.pair(8, layer);
    match pattern {
        Some((p, _)) => w.pen(color, p.width),
        None => w.color(color),
    }
    w.point(10, DVec2::ZERO);
    for (code, v) in [(210, "0.0"), (220, "0.0"), (230, "1.0")] {
        w.pair(code, v);
    }
    w.pair(2, if pattern.is_some() { "CC_LINES" } else { "SOLID" });
    w.pair(70, u8::from(pattern.is_none()));
    w.pair(71, 0);
    // One outline: a closed polyline without bulges.
    w.pair(91, 1);
    w.pair(92, 3);
    w.pair(72, 0);
    w.pair(73, 1);
    w.pair(93, pts.len());
    for p in pts {
        w.pair(10, num(p.x));
        w.pair(20, num(p.y));
    }
    w.pair(97, 0);
    w.pair(75, 0);
    match pattern {
        None => w.pair(76, 1),
        Some((p, unit)) => {
            w.pair(76, 2);
            w.pair(52, "0.0");
            w.pair(41, "1.0");
            w.pair(77, 0);
            w.pair(78, p.families.len());
            for f in &p.families {
                w.pair(53, num(f.angle.to_degrees()));
                for (code, v) in [(43, f.base.x), (44, f.base.y), (45, f.step.x), (46, f.step.y)] {
                    w.pair(code, num(v * unit));
                }
                w.pair(79, 0);
            }
        }
    }
    w.pair(98, 0);
}

/// A run of lines: a `LINE` for two points, a `CIRCLE` or an `ARC` for the
/// chords of one, else a `POLYLINE` of `VERTEX`es (flag 1 when closed; an
/// arc in it as a vertex with a bulge) ended by `SEQEND`.
fn polyline(w: &mut Writer, run: &Polyline, unit: f64, dash_name: &dyn Fn(&[f64]) -> String) {
    let pts: Vec<DVec2> = run.pts.iter().map(|p| *p * unit).collect();
    if pts.len() < 2 || !pts.iter().all(|p| p.is_finite()) {
        return;
    }
    let layer = layer_name(&run.layer);
    let resolved = run.style.resolve(run.pen.as_ref());
    let head = |w: &mut Writer, kind: &str| {
        w.pair(0, kind);
        w.pair(8, &layer);
        if !resolved.dashes.is_empty() {
            w.pair(6, dash_name(resolved.dashes));
        }
        w.pen(resolved.color, resolved.width);
    };
    if let [a, b] = pts[..] {
        head(w, "LINE");
        w.point(10, a);
        w.point(11, b);
        return;
    }
    let pieces = pieces(&pts, run.closed);
    if let [Piece::Arc(arc)] = pieces[..] {
        let full = (arc.sweep.abs() - std::f64::consts::TAU).abs() < 1e-3;
        if full || !run.closed {
            head(w, if full { "CIRCLE" } else { "ARC" });
            w.point(10, arc.center);
            w.pair(40, num(arc.radius));
            if !full && let (Some(a), Some(b)) = (pts.first(), pts.last()) {
                // From its start counter-clockwise.
                let (a, b) = if arc.sweep > 0.0 { (a, b) } else { (b, a) };
                // A hair under a full turn is the start of the circle.
                let angle = |p: DVec2| {
                    let deg = (p - arc.center).to_angle().to_degrees().rem_euclid(360.0);
                    if deg > 360.0 - 1e-6 { 0.0 } else { deg }
                };
                w.pair(50, num(angle(*a)));
                w.pair(51, num(angle(*b)));
            }
            return;
        }
    }
    head(w, "POLYLINE");
    w.pair(66, 1);
    w.point(10, DVec2::ZERO);
    w.pair(70, u8::from(run.closed));
    let mut vertex = |p: DVec2, bulge: f64| {
        w.pair(0, "VERTEX");
        w.pair(8, &layer);
        w.point(10, p);
        if bulge != 0.0 {
            w.pair(42, num(bulge));
        }
    };
    for piece in &pieces {
        let (from, bulge) = match piece {
            Piece::Line(i) => (*i, 0.0),
            Piece::Arc(arc) => (arc.from, (arc.sweep / 4.0).tan()),
        };
        if let Some(p) = pts.get(from) {
            vertex(*p, bulge);
        }
    }
    if !run.closed
        && let Some(p) = pts.last()
    {
        vertex(*p, 0.0);
    }
    w.pair(0, "SEQEND");
    w.pair(8, &layer);
}

/// An INSERT of a block.
fn insert(w: &mut Writer, i: &DxfInsert, unit: f64) {
    let p = i.position * unit;
    if !(p.is_finite() && i.scale.is_finite() && i.rotation_deg.is_finite()) {
        return;
    }
    w.pair(0, "INSERT");
    w.pair(8, layer_name(&i.layer));
    w.pair(2, layer_name(&i.block));
    w.point(10, p);
    w.pair(41, num(i.scale.x));
    w.pair(42, num(i.scale.y));
    w.pair(43, "1.0");
    if i.rotation_deg.abs() > 1e-9 {
        w.pair(50, num(i.rotation_deg));
    }
}

/// One primitive as entities on `layer`.
fn entity(
    w: &mut Writer,
    prim: &Prim,
    layer: &str,
    unit: f64,
    paper: f64,
    (dash_name, styles): (DashName, &TextStyles),
) {
    let at = |p: DVec2| p * unit;
    let layer = layer.to_string();
    match prim {
        Prim::Line { a, b, style, pen, .. } => {
            let (a, b) = (at(*a), at(*b));
            if !(a.is_finite() && b.is_finite()) {
                return;
            }
            let resolved = style.resolve(pen.as_ref());
            w.pair(0, "LINE");
            w.pair(8, &layer);
            if !resolved.dashes.is_empty() {
                w.pair(6, dash_name(resolved.dashes));
            }
            w.pen(resolved.color, resolved.width);
            w.point(10, a);
            w.point(11, b);
        }
        Prim::Fill { pts, color, .. } => {
            let [r, g, b, alpha] = *color;
            if alpha < MIN_FILL_ALPHA || pts.len() < 3 {
                return;
            }
            let pts: Vec<DVec2> = pts.iter().map(|p| at(*p)).collect();
            if !pts.iter().all(|p| p.is_finite()) {
                return;
            }
            if w.modern {
                hatch(w, &layer, &pts, [r, g, b], None);
                return;
            }
            let mut solid = |p: DVec2, q: DVec2, s: DVec2, t: DVec2| {
                w.pair(0, "SOLID");
                w.pair(8, &layer);
                w.pair(62, aci([r, g, b]));
                w.point(10, p);
                w.point(11, q);
                w.point(12, s);
                w.point(13, t);
            };
            // A convex quadrilateral is one solid, its last two corners
            // swapped: a SOLID's third corner is across from its second.
            if let [p, q, s, t] = pts[..] {
                let turns = [(p, q, s), (q, s, t), (s, t, p), (t, p, q)].map(|(a, b, c)| (b - a).perp_dot(c - b));
                if turns.iter().all(|x| *x > 0.0) || turns.iter().all(|x| *x < 0.0) {
                    solid(p, q, t, s);
                    return;
                }
            }
            for [i, j, k] in cc_geom::polygon::triangulate(&pts) {
                let (Some(p), Some(q), Some(s)) = (pts.get(i), pts.get(j), pts.get(k)) else { continue };
                // A triangle repeats its last corner as the fourth.
                solid(*p, *q, *s, *s);
            }
        }
        // R12 has no images: a picture is written as its frame.
        Prim::Image { origin, u, v, .. } => {
            let corners = image_frame(*origin, *u, *v).map(at);
            if !corners.iter().all(|p| p.is_finite()) {
                return;
            }
            for i in 0..4 {
                w.pair(0, "LINE");
                w.pair(8, &layer);
                w.pair(62, 8);
                w.point(10, corners[i]);
                w.point(11, corners[(i + 1) % 4]);
            }
        }
        Prim::Text { pos, text, size, anchor, angle, color, font, .. } => {
            let value = text_value(text);
            let p = at(*pos);
            if value.trim().is_empty() || !p.is_finite() || !(size.is_finite() && *size > 0.0) {
                return;
            }
            // Horizontal (left, center, right) and vertical (bottom, middle) alignment.
            let (h, v) = match anchor {
                Anchor::LeftBottom => (0, 1),
                Anchor::CenterBottom => (1, 1),
                Anchor::RightBottom => (2, 1),
                Anchor::Center => (1, 2),
            };
            w.pair(0, "TEXT");
            w.pair(8, &layer);
            w.color(color.unwrap_or([0, 0, 0]));
            w.point(10, p);
            w.pair(40, num(size * paper));
            w.pair(1, value);
            let angle = if angle.is_finite() { angle.to_degrees() } else { 0.0 };
            if angle.abs() > 1e-9 {
                w.pair(50, num(angle));
            }
            if let Some(style) = font.as_deref().and_then(|font| styles.get(font)) {
                w.pair(7, style);
            }
            w.pair(72, h);
            w.point(11, p);
            w.pair(73, v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The group code / value pairs of a DXF document.
    fn pairs(bytes: &[u8]) -> Vec<(u16, String)> {
        // Code page 1252 read back as Latin-1 (the same for the characters tested).
        let s: String = bytes.iter().map(|&b| char::from(b)).collect();
        let lines: Vec<&str> = s.lines().collect();
        lines.chunks(2).map(|c| (c[0].trim().parse().unwrap(), c[1].to_string())).collect()
    }

    #[test]
    fn drawings_become_lines_solids_and_texts_on_their_layers() {
        let mut d = Drawing2D::default();
        let line = |a: DVec2, b: DVec2, style| Prim::Line { a, b, style, element: None, pen: None };
        d.prims.push(line(DVec2::ZERO, DVec2::new(4.0, 0.0), LineStyle::Cut));
        d.prims.push(line(DVec2::ZERO, DVec2::new(0.0, 3.0), LineStyle::Hidden));
        d.prims.push(line(DVec2::ZERO, DVec2::new(2.0, 2.0), LineStyle::Center));
        let square = vec![DVec2::ZERO, DVec2::new(1.0, 0.0), DVec2::new(1.0, 1.0), DVec2::new(0.0, 1.0)];
        d.prims.push(Prim::Fill {
            pts: square.clone(),
            color: [40, 40, 40, 255],
            element: None,
            cut: true,
            layer: None,
        });
        d.prims.push(Prim::Fill { pts: square, color: [200, 0, 0, 40], element: None, cut: false, layer: None });
        d.prims.push(Prim::Text {
            pos: DVec2::new(1.0, 1.0),
            text: "Área 12,5 m² ∅".into(),
            size: 2.5,
            anchor: Anchor::Center,
            angle: std::f64::consts::FRAC_PI_2,
            element: None,
            color: None,
            font: None,
        });
        let dxf = to_dxf(&d, DxfScale::model(50), &|p| match p {
            Prim::Fill { .. } => "Wall".into(),
            p => default_layer(p).into(),
        });
        let p = pairs(&dxf);
        let count = |name: &str| p.iter().filter(|(c, v)| *c == 0 && v == name).count();
        assert_eq!((count("LINE"), count("SOLID"), count("TEXT")), (3, 1, 1), "the faint fill is left out");
        assert_eq!(p.last(), Some(&(0, "EOF".to_string())));
        // Meters at 1:50 become millimeters at full size; text 2.5 mm on paper is 125 mm.
        assert!(p.windows(2).any(|w| w[0] == (11, "4000".into()) && w[1] == (21, "0".into())));
        assert!(p.contains(&(40, "125".into())) && p.contains(&(50, "90".into())));
        // Latin letters in the code page, others escaped.
        assert!(p.contains(&(1, "Área 12,5 m² \\U+2205".into())), "{:?}", p.iter().find(|(c, _)| *c == 1));
        assert_eq!(encode("€Ÿ"), vec![0x80, 0x9F]);
        // The hidden and center lines have line types, defined in the table.
        let types: Vec<&String> = p.iter().filter(|(c, v)| *c == 6 && v != "CONTINUOUS").map(|(_, v)| v).collect();
        assert_eq!(types.len(), 2);
        for t in types {
            assert!(p.iter().any(|(c, v)| *c == 2 && v == t), "{t} is defined");
        }
        for layer in ["ANNOTATION", "DRAWING", "TEXT", "WALL"] {
            assert!(p.contains(&(2, layer.into())), "{layer}");
        }
        assert_eq!(aci([10, 10, 10]), 7);
        // A picture becomes its frame.
        let mut d = Drawing2D::default();
        let image = std::sync::Arc::new(cc_core::raster::RasterImage {
            format: cc_core::raster::RasterFormat::Png,
            width: 1,
            height: 1,
            data: Vec::new(),
        });
        d.prims.push(Prim::Image {
            origin: DVec2::ZERO,
            u: DVec2::new(2.0, 0.0),
            v: DVec2::new(0.0, 1.0),
            image,
            element: None,
            faded: false,
        });
        let p = pairs(&to_dxf(&d, DxfScale::PAPER, &|p| default_layer(p).into()));
        assert_eq!(p.iter().filter(|(c, v)| *c == 0 && v == "LINE").count(), 4);
        assert_eq!(layer_name("Sala de estar/1"), "SALA_DE_ESTAR_1");
    }

    /// The chosen fonts are text styles that name them; without one the
    /// file is as it always was.
    #[test]
    fn chosen_fonts_are_text_styles() {
        let mut d = Drawing2D::default();
        d.text(DVec2::ZERO, "Plain", 2.5);
        let plain = pairs(&to_dxf(&d, DxfScale::PAPER, &|p| default_layer(p).into()));
        assert!(!plain.iter().any(|(c, v)| *c == 7 || v == "APPID"));
        let font = TextFont { bold: true, ..TextFont::of("Source Serif 4") };
        d.styled_text(DVec2::ZERO, "Serif", 2.5, (Anchor::Center, 0.0), None, (None, &font));
        let p = pairs(&to_dxf(&d, DxfScale::PAPER, &|p| default_layer(p).into()));
        let name = p.iter().find(|(c, _)| *c == 7).map(|(_, v)| v.clone()).unwrap();
        assert_eq!(name, "CC_1B_SOURCE_SERIF_4");
        let style = p.iter().position(|(c, v)| *c == 2 && *v == name).unwrap();
        assert_eq!(p[style - 1], (0, "STYLE".into()));
        assert!(p[style..].contains(&(3, "SourceSerif4-Bold.ttf".into())));
        assert!(p[style..].contains(&(1000, "Source Serif 4".into())));
        assert_eq!(p.iter().filter(|(c, _)| *c == 7).count(), 1, "only the text with a font");
    }

    #[test]
    fn blocks_are_defined_and_inserted_in_place_of_their_elements() {
        let id = cc_core::ElementId(5);
        let line = |a: DVec2, b: DVec2, element| Prim::Line { a, b, style: LineStyle::Thin, element, pen: None };
        let mut d = Drawing2D::default();
        d.prims.push(line(DVec2::ZERO, DVec2::X, None));
        d.prims.push(line(DVec2::new(5.0, 0.0), DVec2::new(5.0, 1.0), Some(id)));
        let mut blocks = DxfBlocks::default();
        blocks.blocks.push(DxfBlock {
            name: "Brick wall".into(),
            prims: vec![line(DVec2::ZERO, DVec2::new(0.0, 1.0), None)],
            inserts: vec![],
        });
        blocks.inserts.push(DxfInsert {
            block: "Brick wall".into(),
            position: DVec2::new(5.0, 0.0),
            rotation_deg: 90.0,
            scale: DVec2::new(2.0, -2.0),
            layer: "DetailComponent".into(),
        });
        blocks.skip.insert(id);
        let p = pairs(&to_dxf_with(&d, DxfScale::model(20), &|p| default_layer(p).into(), &blocks));
        let count = |name: &str| p.iter().filter(|(c, v)| *c == 0 && v == name).count();
        assert_eq!((count("BLOCK"), count("ENDBLK"), count("INSERT"), count("LINE")), (1, 1, 1, 2));
        let at = p.iter().position(|e| *e == (0, "INSERT".into())).unwrap();
        let insert = &p[at..at + 10];
        for pair in [(2, "BRICK_WALL"), (8, "DETAILCOMPONENT"), (10, "5000"), (41, "2"), (42, "-2"), (50, "90")] {
            assert!(insert.contains(&(pair.0, pair.1.to_string())), "{pair:?} in {insert:?}");
        }
        assert!(p.contains(&(2, "DETAILCOMPONENT".into())), "the insert's layer is defined");
    }

    #[test]
    fn cleaned_runs_become_polylines_with_their_layer_color_and_type() {
        let run = |pts: Vec<DVec2>, closed, style| Polyline {
            pts,
            closed,
            layer: "Wall".into(),
            style,
            pen: None,
            element: None,
            order: 0,
        };
        let square = vec![DVec2::ZERO, DVec2::X, DVec2::ONE, DVec2::Y];
        let linework = Linework {
            prims: vec![Prim::Text {
                pos: DVec2::ZERO,
                text: "A".into(),
                size: 2.5,
                anchor: Anchor::LeftBottom,
                angle: 0.0,
                element: None,
                color: None,
                font: None,
            }],
            lines: vec![
                run(square, true, LineStyle::Projection),
                run(vec![DVec2::ZERO, DVec2::new(2.0, 0.0), DVec2::new(2.0, 2.0)], false, LineStyle::Hidden),
                run(vec![DVec2::ZERO, DVec2::new(0.0, 5.0)], false, LineStyle::Cut),
            ],
        };
        let p =
            pairs(&to_dxf_clean(&linework, DxfScale::model(50), &|p| default_layer(p).into(), &DxfBlocks::default()));
        let count = |name: &str| p.iter().filter(|(c, v)| *c == 0 && v == name).count();
        assert_eq!((count("POLYLINE"), count("VERTEX"), count("SEQEND"), count("LINE")), (2, 7, 2, 1));
        assert_eq!(count("TEXT"), 1);
        let at = p.iter().position(|e| *e == (0, "POLYLINE".into())).unwrap();
        let head = &p[at..at + 8];
        for pair in [(8, "WALL"), (62, "250"), (66, "1"), (70, "1")] {
            assert!(head.contains(&(pair.0, pair.1.to_string())), "{pair:?} in {head:?}");
        }
        let second = p.iter().skip(at + 1).position(|e| *e == (0, "POLYLINE".into())).unwrap() + at + 1;
        let head = &p[second..second + 9];
        assert!(head.contains(&(70, "0".into())), "open: {head:?}");
        let dashed = head.iter().find(|(c, _)| *c == 6).map(|(_, v)| v.clone()).unwrap();
        assert!(p.iter().any(|(c, v)| *c == 2 && *v == dashed), "{dashed} is defined");
        // Vertices at full size in millimeters, on the run's layer.
        assert!(
            p.windows(3)
                .any(|w| w[0] == (8, "WALL".into()) && w[1] == (10, "1000".into()) && w[2] == (20, "1000".into()))
        );
        assert!(p.contains(&(2, "WALL".into())), "the layer is defined");
        // Texts come last, over the lines.
        let text = p.iter().position(|e| *e == (0, "TEXT".into())).unwrap();
        assert!(text > p.iter().rposition(|e| *e == (0, "SEQEND".into())).unwrap());
    }

    /// Issue #766: the chords of a circle are a CIRCLE, those of an arc an
    /// ARC, a closed outline a POLYLINE (its arcs as bulges), and a
    /// quadrilateral's fill one SOLID; polygons of few sides stay polygons.
    #[test]
    fn curves_outlines_and_quads_are_native() {
        let ring = |n: usize, sides: usize| -> Vec<DVec2> {
            let angle = |i: usize| std::f64::consts::TAU * i as f64 / sides as f64;
            (0..n).map(|i| DVec2::new(3.0, 1.0) + DVec2::from_angle(angle(i)) * 0.5).collect()
        };
        let dxf = |pts: &[DVec2], closed: bool| {
            let mut d = Drawing2D::default();
            d.polyline(pts, closed, LineStyle::Cut, None);
            pairs(&to_dxf(&d, DxfScale::model(50), &|_| "A".into()))
        };
        let count = |p: &[(u16, String)], k: &str| p.iter().filter(|e| **e == (0, k.to_string())).count();
        let after = |p: &[(u16, String)], k: &str, code: u16| -> f64 {
            let at = p.iter().position(|e| *e == (0, k.to_string())).unwrap();
            p[at..].iter().find(|e| e.0 == code).unwrap().1.parse().unwrap()
        };
        let p = dxf(&ring(48, 48), true);
        assert_eq!((count(&p, "CIRCLE"), count(&p, "LINE"), count(&p, "POLYLINE")), (1, 0, 0));
        assert!((after(&p, "CIRCLE", 10) - 3000.0).abs() < 1e-3 && (after(&p, "CIRCLE", 20) - 1000.0).abs() < 1e-3);
        assert!((after(&p, "CIRCLE", 40) - 500.0).abs() < 1e-3);
        // A quarter of it, drawn either way, runs counter-clockwise from 0 to 90 degrees.
        let mut quarter = ring(13, 48);
        for _ in 0..2 {
            let p = dxf(&quarter, false);
            assert_eq!((count(&p, "ARC"), count(&p, "LINE")), (1, 0));
            assert!(after(&p, "ARC", 50).abs() < 1e-3 && (after(&p, "ARC", 51) - 90.0).abs() < 1e-3);
            quarter.reverse();
        }
        // A slice: two straight sides and a bulge of tan(90 / 4).
        quarter.push(DVec2::new(3.0, 1.0));
        let p = dxf(&quarter, true);
        assert_eq!((count(&p, "POLYLINE"), count(&p, "VERTEX"), count(&p, "LINE")), (1, 3, 0));
        assert!((after(&p, "VERTEX", 42) - 22.5f64.to_radians().tan()).abs() < 1e-4);
        let p = dxf(&ring(8, 8), true);
        assert_eq!((count(&p, "CIRCLE"), count(&p, "VERTEX")), (0, 8), "an octagon");

        let solids = |pts: &[[f64; 2]]| {
            let mut d = Drawing2D::default();
            d.fill(pts.iter().map(|p| DVec2::from(*p)).collect(), [0, 0, 0, 255], None);
            count(&pairs(&to_dxf(&d, DxfScale::PAPER, &|_| "A".into())), "SOLID")
        };
        assert_eq!(solids(&[[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0]]), 1);
        assert_eq!(solids(&[[0.0, 0.0], [2.0, 0.0], [0.5, 0.5], [0.0, 2.0]]), 2, "a concave one");
    }
}
