//! Sheet composition: the title block and the placed viewports, as one
//! drawing in paper millimeters (origin at the bottom-left corner). The
//! title block is a component type (`ComponentKind::TitleBlock`) whose 2D
//! pieces draw the border and the block; its texts' `{fields}` are filled
//! in from the sheet and the project. The application paints the result
//! and the exporters write it, so the screen and the PDF/SVG files match.

use crate::drawing::{Anchor, Pen};
use crate::{Drawing2D, LineStyle, Prim};
use cc_core::title_block::{SheetPieces, SheetText, TextAnchor};
use cc_core::viewport_title::{TitleAlign, ViewportTitle};
use cc_core::{CropBox, Project, TypeData, View, ViewId, ViewKind, Viewport};
use glam::DVec2;
use std::rc::Rc;

/// The margin of the standard title block's border, millimeters.
pub const MARGIN: f64 = 10.0;

/// What a sheet's fields read besides the model.
#[derive(Debug, Clone)]
pub struct SheetEnv {
    /// Today's date (year, month, day), for `{date}` without an issue date.
    pub today: (i32, u32, u32),
    /// Writes a date the way the interface language does.
    pub format_date: fn(i32, u32, u32) -> String,
    /// "As indicated", translated (`{sheet_scale}` with several scales).
    pub as_indicated: String,
}

/// A viewport resolved on the sheet (for selection and dragging).
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedViewport {
    pub index: usize,
    pub view: ViewId,
    /// Center and half extents of the drawing on the sheet, in millimeters.
    pub center: DVec2,
    pub half: DVec2,
    /// Its title as drawn (schedules, whose title is a row, have none).
    pub title: Option<PlacedTitle>,
    /// The crop its sides are dragged by on the sheet (issue #655), when
    /// the view is cropped by a plain rectangle (not turned, edited into a
    /// polygon or broken; not a 3D view or a schedule).
    pub crop: Option<PlacedCrop>,
}

/// The crop of a placed view, as its sides are dragged on the sheet: the
/// view's crop, or for a view without one the extents of its drawing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedCrop {
    /// In the view's coordinates, meters.
    pub model: CropBox,
    /// On the sheet, millimeters.
    pub paper: CropBox,
}

impl PlacedCrop {
    /// Millimeters on the sheet per meter of the view.
    pub fn k(&self) -> f64 {
        let (m, p) = (self.model.size(), self.paper.size());
        if m.x > 1e-12 { p.x / m.x } else { 1.0 }
    }

    /// Where a point of the view lands on the sheet.
    pub fn to_paper(&self, p: DVec2) -> DVec2 {
        self.paper.min + (p - self.model.min) * self.k()
    }
}

/// A viewport's title on the sheet, millimeters: where it is picked and dragged.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedTitle {
    /// The left end of the line under the title (where the name starts).
    pub origin: DVec2,
    /// The right end of that line: its length grip.
    pub line_end: DVec2,
    /// The box around the name, the scale and the line.
    pub min: DVec2,
    pub max: DVec2,
}

impl PlacedTitle {
    pub fn contains(&self, p: DVec2) -> bool {
        p.cmpge(self.min).all() && p.cmple(self.max).all()
    }
}

impl PlacedViewport {
    /// The box around the drawing and its title, millimeters (what a
    /// selected or hovered viewport is outlined by).
    pub fn outline(&self) -> (DVec2, DVec2) {
        let (lo, hi) = (self.center - self.half, self.center + self.half);
        match &self.title {
            Some(t) => (lo.min(t.min), hi.max(t.max)),
            None => (lo, hi),
        }
    }
}

/// How far a viewport title's line is under its name, and the texts under
/// the line from it, millimeters.
const TITLE_LINE_GAP_MM: f64 = 0.8;
const TITLE_SCALE_GAP_MM: f64 = 1.0;
/// Pen of the crop boundary drawn on a sheet, millimeters.
const SHEET_CROP_PEN_MM: f64 = 0.18;

/// A composed sheet.
#[derive(Debug, Clone, Default)]
pub struct Sheet {
    pub paper: DVec2,
    pub drawing: Drawing2D,
    pub viewports: Vec<PlacedViewport>,
}

/// Compose `sheet`; `drawing_of` returns the drawing of a placed view as
/// its viewport shows it, as printed: a turned view turned (see
/// [`crate::turned`]), a schedule split into columns (see
/// [`crate::schedule_on_sheet`]). A viewport's extent is its whole drawing,
/// every column of a split schedule.
pub fn compose(
    project: &Project,
    sheet: &View,
    env: &SheetEnv,
    mut drawing_of: impl FnMut(&Viewport) -> Option<Rc<Drawing2D>>,
) -> Option<Sheet> {
    let ViewKind::Sheet { viewports, title_block, .. } = &sheet.kind else { return None };
    let paper = sheet.paper_mm()?;
    let mut d = Drawing2D::default();
    let def = title_block.and_then(|t| match project.element_type(t).map(|t| &t.data) {
        Some(TypeData::Component { def, .. }) => Some(def),
        _ => None,
    });
    let ctx = crate::sheet_fields::FieldCtx {
        project,
        sheet,
        def,
        today: env.today,
        format_date: env.format_date,
        as_indicated: &env.as_indicated,
        sheets: Default::default(),
    };
    if let Some(def) = def {
        draw_title_block(&mut d, &def.resolve_sheet(paper), &|t| crate::sheet_fields::expand(t, &ctx));
    }

    let mut placed = Vec::new();
    for (index, vp) in viewports.iter().enumerate() {
        let Some(view) = project.view(vp.view) else { continue };
        let Some(drawing) = drawing_of(vp) else { continue };
        // View breaks leave their strips out here.
        let breaks: &[cc_core::CropBreak] =
            if view.kind.croppable() && view.crop.is_some() { &view.crop_settings.breaks } else { &[] };
        let drawing =
            if breaks.is_empty() { drawing } else { Rc::new(crate::breaks::apply(&drawing, breaks, view.scale)) };
        let (lo, hi) = drawing.bounds().unwrap_or((DVec2::ZERO, DVec2::ONE));
        let k = 1000.0 / view.scale.max(1) as f64;
        let anchor = (lo + hi) * 0.5;
        let map = |p: DVec2| vp.center + (p - anchor) * k;
        d.prims.extend(drawing.prims.iter().map(|prim| prim.mapped(map)));
        let half = (hi - lo) * 0.5 * k;
        let plain = view.kind.croppable()
            && !matches!(view.kind, ViewKind::ThreeD { .. })
            && breaks.is_empty()
            && view.crop_settings.rotation == 0.0
            && view.crop_settings.shape.is_none();
        let crop = plain
            .then(|| view.crop.filter(CropBox::is_valid).unwrap_or(CropBox { min: lo, max: hi }))
            .filter(CropBox::is_valid)
            .map(|model| PlacedCrop { model, paper: CropBox { min: map(model.min), max: map(model.max) } });
        // The view's crop, when this sheet shows it (and the view's own
        // drawing does not carry it already).
        let settings = &view.crop_settings;
        if vp.show_crop
            && !(settings.visible && settings.printed)
            && view.kind.croppable()
            && let Some(rect) = view.drawn_crop().filter(cc_core::CropBox::is_valid)
        {
            let solid = crate::Pen { weight: Some(SHEET_CROP_PEN_MM), ..Default::default() };
            let dashed = crate::Pen { pattern: Some(cc_core::LinePattern::Dash), ..solid };
            let mut outline = Drawing2D::default();
            let mut ring = |c: &[DVec2], pen: crate::Pen| {
                for i in 0..c.len() {
                    let (a, b) = (c[i], c[(i + 1) % c.len()]);
                    outline.prims.push(Prim::Line {
                        a,
                        b,
                        style: LineStyle::Annotation,
                        element: None,
                        pen: Some(pen),
                    });
                }
            };
            // In the turned view, as the drawing is.
            let framed: Vec<DVec2> = settings.outline(rect).iter().map(|p| settings.frame(*p)).collect();
            ring(&framed, solid);
            if let Some(a) = settings.annotation_rect(rect, view.scale) {
                ring(&a.corners(), dashed);
            }
            // Each part of a broken view is closed at its strip's sides.
            for (a, b) in crate::breaks::strip_sides(breaks, settings.frame_bounds(rect)) {
                outline.prims.push(Prim::Line { a, b, style: LineStyle::Annotation, element: None, pen: Some(solid) });
            }
            let outline = if breaks.is_empty() { outline } else { crate::breaks::apply(&outline, breaks, view.scale) };
            d.prims.extend(outline.prims.iter().map(|prim| prim.mapped(map)));
        }
        // A schedule's title is in its first row; other views may go without one.
        if !vp.show_title || matches!(view.kind, ViewKind::Schedule { .. }) {
            placed.push(PlacedViewport { index, view: vp.view, center: vp.center, half, title: None, crop: None });
            continue;
        }
        // Viewport title under the drawing's lower left corner unless moved.
        let origin = vp.center + DVec2::new(-half.x, -half.y - 7.0) + vp.title_offset;
        let style = vp.title_style.as_deref().unwrap_or(&project.viewport_title);
        let line = vp.title_line_mm(half.x, style);
        let placed_title = draw_title(&mut d, origin, line, style, view, &ctx);
        placed.push(PlacedViewport { index, view: vp.view, center: vp.center, half, title: Some(placed_title), crop });
    }
    Some(Sheet { paper, drawing: d, viewports: placed })
}

/// Draws a viewport's title, its line starting under `origin` and `line`
/// long: the name over it and, but for 3D views, the scale's row under it.
/// The texts' `{view_name}`, `{scale}` and `{detail_number}` (its number on
/// the sheet, as in section marks) are the placed view's, their other fields
/// the sheet's. A style with a component draws that instead.
fn draw_title(
    d: &mut Drawing2D,
    origin: DVec2,
    line: f64,
    style: &ViewportTitle,
    view: &View,
    ctx: &crate::sheet_fields::FieldCtx,
) -> PlacedTitle {
    let three_d = matches!(view.kind, ViewKind::ThreeD { .. });
    let fill = |text: &str| {
        crate::sheet_fields::expand_with(text, &|key| match key.trim() {
            "view_name" => Some(view.name.clone()),
            "scale" if three_d => Some(String::new()),
            "scale" => Some(crate::format::scale_with(&ctx.project.units, view.scale)),
            "detail_number" => Some(crate::plan::section_labels(ctx.project, view).0),
            _ => crate::sheet_fields::value(key, ctx),
        })
    };
    let start = origin - DVec2::new(0.0, TITLE_LINE_GAP_MM);
    let end = start + DVec2::new(line, 0.0);
    if let Some(component) = style.component {
        let at = match style.align {
            TitleAlign::Left => start,
            TitleAlign::Center => (start + end) / 2.0,
            TitleAlign::Right => end,
        };
        let mut symbol = Drawing2D::default();
        // On a sheet a unit is a paper millimeter, as in a view at 1:1000.
        crate::tag::draw_symbol_component(&mut symbol, ctx.project, component, (at, 0.0, 1000), None, &fill);
        if let Some((lo, hi)) = symbol.bounds() {
            d.prims.append(&mut symbol.prims);
            return PlacedTitle { origin: start, line_end: end, min: lo - DVec2::ONE, max: hi + DVec2::ONE };
        }
    }
    // The extent along the line, the texts' widths roughly.
    let (mut left, mut right) = (0.0_f64, line);
    let mut write = |text: String, size: f64, y: f64, align: TitleAlign| {
        if text.is_empty() {
            return;
        }
        let w = text.chars().count() as f64 * size * crate::text_fonts::CHAR_WIDTH;
        let (x, from, anchor) = match align {
            TitleAlign::Left => (0.0, 0.0, Anchor::LeftBottom),
            TitleAlign::Center => (line / 2.0, (line - w) / 2.0, Anchor::CenterBottom),
            TitleAlign::Right => (line, line - w, Anchor::RightBottom),
        };
        left = left.min(from);
        right = right.max(from + w);
        d.text_at(origin + DVec2::new(x, y), text, size, anchor, 0.0);
    };
    write(fill(&style.name), style.name_size, 0.0, style.align);
    let (label, scale) = if three_d { Default::default() } else { (fill(&style.label), fill(&style.scale)) };
    let row = !(label.is_empty() && scale.is_empty());
    let drop = TITLE_LINE_GAP_MM + TITLE_SCALE_GAP_MM + style.scale_size;
    let scale_align = if label.is_empty() { style.align } else { TitleAlign::Right };
    write(label, style.scale_size, -drop, TitleAlign::Left);
    write(scale, style.scale_size, -drop, scale_align);
    let pen = style.line_weight.map(|w| Pen { weight: Some(w), ..Default::default() });
    d.prims.push(Prim::Line { a: start, b: end, style: LineStyle::Cut, element: None, pen });
    PlacedTitle {
        origin: start,
        line_end: end,
        min: origin + DVec2::new(left - 1.0, if row { -drop - 1.0 } else { -2.0 }),
        max: origin + DVec2::new(right + 1.0, style.name_size + 1.0),
    }
}

/// The drawing of a title block's resolved pieces (paper millimeters),
/// each text passed through `expand` (the editor fills fields or shows them raw).
pub fn title_block_drawing(pieces: &SheetPieces, expand: &dyn Fn(&str) -> String) -> Drawing2D {
    let mut d = Drawing2D::default();
    draw_title_block(&mut d, pieces, expand);
    d
}

/// The least a text is made smaller to fit its room, as a fraction of its size.
const MIN_FIT: f64 = 0.4;

/// The lines of a piece's `text` (its fields filled in) and the size they
/// are drawn at: wrapped to the piece's width and, when they are then taller
/// than its height (1.5 text heights a line), as much smaller as they need.
/// What does not fit at [`MIN_FIT`] of the size is cut with an ellipsis.
/// Several lines made smaller keep the top the text has at its full size
/// ([`raised`]), so that they end within the height.
pub fn fitted_lines(t: &SheetText, text: &str) -> (f64, Vec<String>) {
    let Some(width) = t.width else { return (t.size, text.lines().map(str::to_string).collect()) };
    let wrapped = |size: f64| crate::notes::wrap(text.trim_end(), size, Some(width), &t.font);
    let Some(height) = t.height else { return (t.size, wrapped(t.size)) };
    let room = |size: f64| ((height / size - 1.0) / 1.5 + 1e-9).floor().max(0.0) as usize + 1;
    // No word is split while a smaller size keeps it whole.
    let words = |size: f64| {
        let widest = crate::text_fonts::widest(text.split_whitespace(), size, &t.font);
        widest <= width + 1e-6
    };
    let mut size = t.size;
    while size > t.size * MIN_FIT {
        let lines = wrapped(size);
        if lines.len() <= room(size) && words(size) {
            return (size, lines);
        }
        size *= 0.97;
    }
    let size = t.size * MIN_FIT;
    let mut lines = wrapped(size);
    if lines.len() > room(size) {
        lines.truncate(room(size));
        if let Some(last) = lines.last_mut() {
            while !last.is_empty() && crate::text_fonts::width(&format!("{last}…"), size, &t.font) > width {
                last.pop();
            }
            last.push('…');
        }
    }
    (size, lines)
}

/// How far above the text's position its first line goes when it is drawn as
/// `lines` lines of `size` (see [`fitted_lines`]).
pub fn raised(t: &SheetText, size: f64, lines: usize) -> f64 {
    if lines > 1 && t.anchor != TextAnchor::Middle { t.size - size } else { 0.0 }
}

/// Draws the resolved pieces of a title block: pictures first, then the
/// strokes (each fill under its own lines), then the texts with their
/// fields filled in.
fn draw_title_block(d: &mut Drawing2D, pieces: &SheetPieces, expand: &dyn Fn(&str) -> String) {
    for img in &pieces.images {
        d.prims.push(Prim::Image {
            origin: img.corner,
            u: DVec2::new(img.size.x, 0.0),
            v: DVec2::new(0.0, img.size.y),
            image: img.image.clone(),
            element: None,
            faded: false,
        });
    }
    for s in &pieces.strokes {
        if let Some([r, g, b]) = s.fill {
            d.fill(s.points.clone(), [r, g, b, 255], None);
        }
        let pen = Pen { color: Some(s.color), weight: Some(s.weight), ..Default::default() };
        let n = s.points.len();
        let segments = if s.closed && n > 2 { n } else { n.saturating_sub(1) };
        for k in 0..segments {
            let (Some(&a), Some(&b)) = (s.points.get(k), s.points.get((k + 1) % n)) else { continue };
            d.prims.push(Prim::Line { a, b, style: LineStyle::Cut, element: None, pen: Some(pen) });
        }
    }
    for t in &pieces.texts {
        let text = expand(&t.text);
        let angle = t.rotation_deg.to_radians();
        let (anchor, mid) = match t.anchor {
            TextAnchor::Left => (Anchor::LeftBottom, false),
            TextAnchor::Center => (Anchor::CenterBottom, false),
            TextAnchor::Right => (Anchor::RightBottom, false),
            TextAnchor::Middle => (Anchor::Center, true),
        };
        let (size, lines) = fitted_lines(t, &text);
        // One line down, 1.5 text heights, across the text's direction.
        let step = DVec2::from_angle(angle).perp() * (-1.5 * size);
        // Centered text is centered as a block; the others hang down from the first line.
        let first = if mid { -step * ((lines.len() as f64 - 1.0) / 2.0) } else { DVec2::ZERO }
            + DVec2::from_angle(angle).perp() * raised(t, size, lines.len());
        for (i, line) in lines.iter().enumerate().filter(|(_, l)| !l.is_empty()) {
            d.styled_text(
                t.position + first + step * i as f64,
                line.as_str(),
                size,
                (anchor, angle),
                None,
                (None, &t.font),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cc_core::title_block::{SheetItem, SheetShape, TextAnchor};
    use cc_core::{ComponentDef, ComponentKind, ElementType, ElementTypeId, TypeData};

    fn env() -> SheetEnv {
        SheetEnv {
            today: (2026, 11, 6),
            format_date: |y, m, d| format!("{d:02}/{m:02}/{y}"),
            as_indicated: "Ind.".into(),
        }
    }

    #[test]
    fn the_title_block_is_drawn_with_its_fields() {
        let mut p = Project::from_template();
        let def = ComponentDef {
            kind: ComponentKind::TitleBlock,
            sheet: vec![
                SheetItem {
                    name: "Border".into(),
                    shape: SheetShape::Stroke {
                        points: ["10", "SheetWidth - 10"]
                            .iter()
                            .flat_map(|x| [cc_core::profile::ProfilePoint::new(*x, "10")])
                            .collect(),
                        closed: false,
                        weight: "0.7".into(),
                        color: None,
                        fill: None,
                        pattern: Default::default(),
                        hatch: None,
                    },
                },
                SheetItem {
                    name: "Number".into(),
                    shape: SheetShape::Text {
                        x: "SheetWidth - 12".into(),
                        y: "14".into(),
                        text: "{sheet_number}\n{date}".into(),
                        size: "5".into(),
                        width: String::new(),
                        height: String::new(),
                        anchor: TextAnchor::Right,
                        rotation: String::new(),
                        font: Default::default(),
                    },
                },
            ],
            ..Default::default()
        };
        let tb = ElementTypeId(77_000);
        p.types.insert(
            tb,
            ElementType {
                id: tb,
                name: "TB".into(),
                data: TypeData::Component { component: "TB".into(), def },
                info: Default::default(),
                uid: Default::default(),
            },
        );
        let sheet = p.views.values_mut().find(|v| matches!(v.kind, ViewKind::Sheet { .. })).unwrap();
        if let ViewKind::Sheet { title_block, number, .. } = &mut sheet.kind {
            *title_block = Some(tb);
            *number = "A7".into();
        }
        let sheet = sheet.clone();
        let s = compose(&p, &sheet, &env(), |_| None).unwrap();
        let paper = s.paper;
        let texts: Vec<(&str, DVec2, Anchor)> = s
            .drawing
            .prims
            .iter()
            .filter_map(|q| match q {
                Prim::Text { text, pos, anchor, .. } => Some((text.as_str(), *pos, *anchor)),
                _ => None,
            })
            .collect();
        assert!(texts.contains(&("A7", DVec2::new(paper.x - 12.0, 14.0), Anchor::RightBottom)), "{texts:?}");
        assert!(texts.iter().any(|t| t.0 == "06/11/2026" && t.1.y < 14.0), "second line below: {texts:?}");
        assert!(s.drawing.prims.iter().any(|q| matches!(q,
            Prim::Line { a, b, pen: Some(pen), .. }
                if *a == DVec2::new(10.0, 10.0) && *b == DVec2::new(paper.x - 10.0, 10.0) && pen.weight == Some(0.7))));
    }

    /// Issue 804: the texts of the standard title block stay in their cells,
    /// whatever their length, and short ones keep their size.
    #[test]
    fn long_texts_stay_inside_the_standard_title_block() {
        let drawn = |fill: &dyn Fn(&mut Project)| {
            let mut p = Project::from_template();
            fill(&mut p);
            let sheet = p.views.values().find(|v| matches!(v.kind, ViewKind::Sheet { .. })).unwrap().clone();
            let s = compose(&p, &sheet, &env(), |_| None).unwrap();
            let texts: Vec<(String, DVec2, f64)> = (s.drawing.prims.iter())
                .filter_map(|q| match q {
                    Prim::Text { text, pos, size, .. } => Some((text.clone(), *pos, *size)),
                    _ => None,
                })
                .collect();
            (s.paper, texts)
        };
        let author = "Structural Engineer Full Name With Several Surnames and Registration 0000000000";
        let (paper, texts) = drawn(&|p| p.info.author = author.into());
        let lines: Vec<_> = texts.iter().filter(|(_, at, _)| at.x > paper.x - 49.0 && at.y < 16.0).collect();
        assert!(lines.len() > 1, "{texts:?}");
        let words: Vec<&str> = lines.iter().map(|(t, ..)| t.as_str()).collect();
        assert!(words.join(" ").ends_with(author), "nothing is lost: {words:?}");
        for (text, at, size) in &lines {
            let right = at.x + crate::text_fonts::width(text, *size, &Default::default());
            assert!(right <= paper.x - 10.0 && at.y >= 10.0, "{text} at {at}, {size} mm");
            assert!(*size > 1.2, "still legible: {size}");
        }
        let long = "word ".repeat(400);
        let (paper, texts) = drawn(&|p| {
            (p.info.author, p.info.client) = (long.clone(), long.clone());
            p.info.name = "x".repeat(500);
        });
        for (text, at, size) in &texts {
            let right = at.x + crate::text_fonts::width(text, *size, &Default::default());
            assert!(right <= paper.x - 10.0 && at.y >= 10.0, "{text} at {at}, {size} mm");
        }
        let (_, texts) = drawn(&|p| p.info.author = "Ana Souza".into());
        assert!(texts.iter().any(|(t, _, size)| t.ends_with("Ana Souza") && *size == 2.2), "{texts:?}");
    }

    #[test]
    fn viewport_titles_write_the_scale_as_the_project_does() {
        use cc_core::MeasurementSystem;
        for (system, expected) in [(MeasurementSystem::Metric, "1:50"), (MeasurementSystem::Imperial, "1/4\" = 1'-0\"")]
        {
            let p = Project::from_template_system(system, &|_| None);
            let plan = p.views.values().find(|v| matches!(v.kind, ViewKind::FloorPlan { .. })).unwrap();
            let mut sheet = p.views.values().find(|v| matches!(v.kind, ViewKind::Sheet { .. })).unwrap().clone();
            if let ViewKind::Sheet { viewports, title_block, .. } = &mut sheet.kind {
                *title_block = None;
                *viewports = vec![Viewport::new(plan.id, DVec2::new(200.0, 150.0))];
            }
            let s = compose(&p, &sheet, &env(), |_| Some(Rc::new(Drawing2D::default()))).unwrap();
            let texts: Vec<&str> = s
                .drawing
                .prims
                .iter()
                .filter_map(|q| match q {
                    Prim::Text { text, .. } => Some(text.as_str()),
                    _ => None,
                })
                .collect();
            assert!(texts.contains(&expected), "{system:?}: {texts:?}");
        }
    }

    #[test]
    fn a_viewport_title_moves_and_stretches_on_its_own_and_the_crop_shows_on_request() {
        use cc_core::{CropBox, Viewport};
        let mut p = Project::from_template();
        let plan_id = p.views.values().find(|v| matches!(v.kind, ViewKind::FloorPlan { .. })).unwrap().id;
        let plan = p.views.get_mut(&plan_id).unwrap();
        plan.scale = 100;
        plan.crop = Some(CropBox::new(DVec2::ZERO, DVec2::new(10.0, 5.0)));
        let name = plan.name.clone();
        let mut sheet = p.views.values().find(|v| matches!(v.kind, ViewKind::Sheet { .. })).unwrap().clone();
        let center = DVec2::new(200.0, 150.0);
        let mut vp = Viewport::new(plan_id, center);
        // 10 x 5 m at 1:100 is 100 x 50 mm: the title sits 7 mm under the
        // lower left corner, here moved 20 mm right and 10 mm down.
        vp.title_offset = DVec2::new(20.0, -10.0);
        vp.title_line = Some(30.0);
        vp.show_crop = true;
        let set = |sheet: &mut View, vp: Viewport| {
            if let ViewKind::Sheet { viewports, title_block, .. } = &mut sheet.kind {
                *title_block = None;
                *viewports = vec![vp];
            }
        };
        set(&mut sheet, vp.clone());
        let mut drawing = Drawing2D::default();
        drawing.line(DVec2::ZERO, DVec2::new(10.0, 5.0), LineStyle::Cut, None);
        let drawing = Rc::new(drawing);
        let s = compose(&p, &sheet, &env(), |_| Some(drawing.clone())).unwrap();
        let title = center + DVec2::new(-50.0, -25.0 - 7.0) + DVec2::new(20.0, -10.0);
        assert!(
            s.drawing.prims.iter().any(|q| matches!(q, Prim::Text { text, pos, .. } if *text == name && *pos == title))
        );
        let placed = s.viewports[0].title.unwrap();
        assert_eq!(placed.line_end - placed.origin, DVec2::new(30.0, 0.0));
        assert!(placed.contains(title + DVec2::new(1.0, 1.0)));
        let (lo, hi) = s.viewports[0].outline();
        assert!(lo.y <= title.y - 4.0 && hi.y >= center.y + 25.0);
        // The crop: four thin lines around the drawing.
        let crop_lines = |s: &Sheet| {
            s.drawing
                .prims
                .iter()
                .filter(|q| matches!(q, Prim::Line { pen: Some(pen), .. } if pen.weight == Some(SHEET_CROP_PEN_MM)))
                .count()
        };
        assert_eq!(crop_lines(&s), 4);
        assert!(
            s.drawing.prims.iter().any(|q| matches!(q, Prim::Line { a, .. } if *a == center - DVec2::new(50.0, 25.0)))
        );
        // Off by default.
        set(&mut sheet, Viewport::new(plan_id, center));
        let s = compose(&p, &sheet, &env(), |_| Some(drawing.clone())).unwrap();
        assert_eq!(crop_lines(&s), 0);
        let placed = s.viewports[0].title.unwrap();
        assert_eq!(placed.line_end.x - placed.origin.x, 50.0, "half the width, at most 60 mm");
    }

    #[test]
    fn no_title_block_draws_the_blank_paper() {
        let p = Project::from_template();
        let mut sheet = p.views.values().find(|v| matches!(v.kind, ViewKind::Sheet { .. })).unwrap().clone();
        if let ViewKind::Sheet { title_block, .. } = &mut sheet.kind {
            *title_block = None;
        }
        let s = compose(&p, &sheet, &env(), |_| None).unwrap();
        assert!(s.drawing.prims.is_empty());
    }
}
