//! Dimensions in a DXF (issue #766): each is a native `DIMENSION` with the
//! points it measures, a dimension style of its type, and the block of its
//! drawn lines and text, which programs show until it is edited.

use crate::annotate::{dimension_layout, dimension_type};
use crate::dxf::{DxfBlock, DxfBlocks, Writer, aci, layer_name, num, text_value};
use crate::{Drawing2D, Prim};
use cc_core::dim_style::DimensionStyle;
use cc_core::units::LengthUnit;
use cc_core::{Dimension, DimensionKind, Element, ElementKind, ElementTypeId, LeaderSymbol, Project, Units, ViewId};
use glam::DVec2;
use std::collections::BTreeMap;

/// A dimension written as a `DIMENSION`, its points in drawing units.
#[derive(Debug, Clone)]
pub struct DxfDimension {
    /// The block of its graphics (`*D1`).
    pub block: String,
    pub style: String,
    pub layer: String,
    pub text_pos: DVec2,
    shape: Shape,
}

#[derive(Debug, Clone, Copy)]
enum Shape {
    /// The measured points, a point of the dimension line and the angle
    /// measured along, in degrees.
    Linear { a: DVec2, b: DVec2, line: DVec2, angle: f64, aligned: bool },
    /// The points on the rays, the vertex and a point of the arc.
    Angular { a: DVec2, b: DVec2, vertex: DVec2, arc: DVec2 },
    /// The center and a point of the arc.
    Radius { center: DVec2, rim: DVec2 },
    /// The ends of a diameter.
    Diameter { from: DVec2, to: DVec2 },
}

/// A dimension type as a `DIMSTYLE`, its sizes in paper millimeters.
#[derive(Debug, Clone)]
pub struct DxfDimStyle {
    pub name: String,
    text_size: f64,
    style: DimensionStyle,
}

/// How the programs that read the file measure lengths: the factor from
/// millimeters to the unit shown, `$LUNITS` and `$LUPREC`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DxfUnits {
    pub factor: f64,
    pub format: u8,
    pub precision: u8,
}

impl DxfUnits {
    pub fn of(units: &Units) -> Self {
        let f = units.length;
        let (format, per_meter) = match f.unit {
            // Feet and inches are written from inches.
            LengthUnit::FeetInches => (4, LengthUnit::Inch.per_meter()),
            LengthUnit::FractionalInch => (5, f.unit.per_meter()),
            _ => (2, f.unit.per_meter()),
        };
        Self { factor: per_meter / 1000.0, format, precision: f.decimals.min(8) }
    }
}

/// Add the dimensions of `view` that `drawing` (turned by `turn`, as a view
/// is printed) shows whole to `blocks`. Running dimensions, and those that
/// show only their value, have no like in a DXF and stay drawn.
pub fn add_dimensions(
    blocks: &mut DxfBlocks,
    project: &Project,
    view: ViewId,
    (drawing, turn): (&Drawing2D, DVec2),
    scale: u32,
    layer: &dyn Fn(&Element) -> String,
) {
    blocks.units = Some(DxfUnits::of(&project.units));
    let mut prims: BTreeMap<cc_core::ElementId, Vec<&Prim>> = BTreeMap::new();
    for prim in &drawing.prims {
        if let Some(id) = prim.element() {
            prims.entry(id).or_default().push(prim);
        }
    }
    let mut styles: BTreeMap<ElementTypeId, String> = BTreeMap::new();
    for e in project.elements.values() {
        let ElementKind::Dimension(dim) = &e.kind else { continue };
        let Some(drawn) = prims.get(&e.id).filter(|_| dim.view == view && !dim.text_only) else { continue };
        let (text_size, style) = dimension_type(project, e.type_id);
        let Some(layout) = dimension_layout(dim, scale, &style) else { continue };
        let Some(shape) = shape(dim, turn) else { continue };
        // A view that moves or cuts what it draws shows the dimension
        // elsewhere than where its points are: then it stays drawn.
        let text_pos = turn.rotate(layout.text_pos);
        let mut mid = (layout.lines.iter()).map(|(a, b, _)| (turn.rotate(*a), turn.rotate(*b)));
        let whole = mid.all(|(a, b)| {
            drawn
                .iter()
                .any(|p| matches!(p, Prim::Line { a: s, b: t, .. } if s.distance(a) < 1e-6 && t.distance(b) < 1e-6))
        });
        let named = drawn.iter().any(|p| matches!(p, Prim::Text { pos, .. } if pos.distance(text_pos) < 1e-6));
        if !(whole && named) {
            continue;
        }
        let name = styles.entry(e.type_id).or_insert_with(|| {
            let type_name = project.element_type(e.type_id).map_or("", |t| t.name.as_str());
            let name = layer_name(&format!("CC_{}_{type_name}", blocks.dim_styles.len() + 1));
            blocks.dim_styles.push(DxfDimStyle { name: name.clone(), text_size, style });
            name
        });
        let block = format!("*D{}", blocks.dimensions.len() + 1);
        blocks.dimensions.push(DxfDimension {
            block: block.clone(),
            style: name.clone(),
            layer: layer(e),
            text_pos,
            shape,
        });
        let prims = drawn.iter().map(|p| (*p).clone()).collect();
        blocks.blocks.push(DxfBlock { name: block, prims, inserts: Vec::new() });
        blocks.skip.insert(e.id);
    }
}

/// What `dim` measures, turned by `turn`.
fn shape(dim: &Dimension, turn: DVec2) -> Option<Shape> {
    let at = |p: DVec2| turn.rotate(p);
    let shape = match dim.kind {
        DimensionKind::Aligned | DimensionKind::Linear { .. } => {
            let dir = dim.direction()?;
            let line = dim.a + dir.perp() * dim.offset + dir * (dim.b - dim.a).dot(dir);
            let angle = at(dir).to_angle().to_degrees();
            let aligned = matches!(dim.kind, DimensionKind::Aligned);
            Shape::Linear { a: at(dim.a), b: at(dim.b), line: at(line), angle, aligned }
        }
        DimensionKind::Angular { vertex, .. } => {
            let (r1, r2) = ((dim.a - vertex).try_normalize()?, (dim.b - vertex).try_normalize()?);
            let mid = DVec2::from_angle(r1.angle_to(r2) / 2.0).rotate(r1);
            let arc = vertex + mid * dim.offset.abs();
            Shape::Angular { a: at(dim.a), b: at(dim.b), vertex: at(vertex), arc: at(arc) }
        }
        DimensionKind::Radial => Shape::Radius { center: at(dim.a), rim: at(dim.b) },
        DimensionKind::Diameter => Shape::Diameter { from: at(dim.a * 2.0 - dim.b), to: at(dim.b) },
        DimensionKind::Ordinate { .. } => return None,
    };
    Some(shape)
}

/// The `DIMENSION` of `d`. It gives no text, so that it is measured.
pub(crate) fn write_dimension(w: &mut Writer, d: &DxfDimension, unit: f64) {
    let (kind, defining) = match d.shape {
        Shape::Linear { line, aligned, .. } => (u8::from(aligned), line),
        Shape::Angular { arc, .. } => (5, arc),
        Shape::Radius { center, .. } => (4, center),
        Shape::Diameter { from, .. } => (3, from),
    };
    w.pair(0, "DIMENSION");
    w.pair(8, layer_name(&d.layer));
    w.pair(2, &d.block);
    w.point(10, defining * unit);
    w.point(11, d.text_pos * unit);
    w.pair(70, kind);
    w.pair(3, &d.style);
    match d.shape {
        Shape::Linear { a, b, angle, aligned, .. } => {
            w.point(13, a * unit);
            w.point(14, b * unit);
            if !aligned {
                w.pair(50, num(angle));
            }
        }
        Shape::Angular { a, b, vertex, .. } => {
            w.point(13, a * unit);
            w.point(14, b * unit);
            w.point(15, vertex * unit);
        }
        Shape::Radius { rim: to, .. } | Shape::Diameter { to, .. } => {
            w.point(15, to * unit);
            w.pair(40, "0.0");
        }
    }
}

/// The table of dimension styles.
pub(crate) fn write_styles(w: &mut Writer, styles: &[DxfDimStyle], paper: f64, units: DxfUnits) {
    w.pair(0, "TABLE");
    w.pair(2, "DIMSTYLE");
    w.pair(70, styles.len());
    for s in styles {
        let st = &s.style;
        // A tick is measured from the line, across; its stroke runs both ways at 45 degrees.
        let tick = if st.mark == LeaderSymbol::Tick { st.mark_size / 8.0_f64.sqrt() } else { 0.0 };
        let arrow = if st.mark == LeaderSymbol::None { 0.0 } else { st.mark_size };
        let affixes = !(st.prefix.is_empty() && st.suffix.is_empty());
        let post = if affixes { text_value(&format!("{}<>{}", st.prefix, st.suffix)) } else { String::new() };
        // 0: by block, where the type keeps the annotation color.
        let color = |c: Option<[u8; 3]>| c.map_or(0, aci);
        w.pair(0, "DIMSTYLE");
        w.pair(2, &s.name);
        w.pair(70, 0);
        for (code, text) in [(3, post.as_str()), (4, ""), (5, ""), (6, ""), (7, "")] {
            w.pair(code, text);
        }
        for (code, value) in [
            (40, paper),
            (41, arrow),
            (42, st.witness_gap),
            (43, 8.0),
            (44, st.witness_extension),
            (45, 0.0),
            (46, st.line_extension),
            (47, 0.0),
            (48, 0.0),
            (140, s.text_size),
            (141, 1.0),
            (142, tick),
            (143, 1.0),
            (144, units.factor),
            (145, 0.0),
            (146, 1.0),
            (147, st.text_offset),
        ] {
            w.pair(code, num(value));
        }
        // Text along the line and above it, the line always drawn whole.
        for (code, flag) in [
            (71, 0),
            (72, 0),
            (73, 0),
            (74, 0),
            (75, 0),
            (76, 0),
            (77, 1),
            (78, 0),
            (170, 0),
            (171, 2),
            (172, 1),
            (173, 0),
            (174, 1),
            (175, 0),
            (176, color(st.color)),
            (177, color(st.color)),
            (178, color(st.text_color)),
        ] {
            w.pair(code, flag);
        }
    }
    w.pair(0, "ENDTAB");
}
