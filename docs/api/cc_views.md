# `cc_views` API

{% raw %}
[← API reference](index.md) · Generated from the source by `cargo run -p api_doc`; edit the doc comments, not this page.

View generation for ConstructCraft.
Each `cc_core::View` is a query over the model. `generate` produces a
resolution-independent `Drawing2D` for graphical views; `schedule`
computes tables.

## Modules

| Module | Items | Summary |
|---|---|---|
| [`cc_views`](#mod-cc_views) | 7 | View generation for ConstructCraft. |
| [`cc_views::annotate`](#mod-cc_views-annotate) | 15 | Annotations drawn over views: room, door and window tags, grids and dimensions. |
| [`cc_views::bar_tags`](#mod-cc_views-bar_tags) | 4 | Bar tags in plans, elevations and sections (see `cc_core::bar_tag`): the text `2x 25 N1 Ø12.5 c/12 C=500` derived from the tagged set, with an optional leader, and the set's bars drawn in that view as `crate::rebar_view` draws them, within the view's range (cut bars and bars seen end-on are dots), so a tag always points at its bars; a view that shows all the reinforcement has drawn them already. |
| [`cc_views::bending`](#mod-cc_views-bending) | 16 | Bending schedules: a reinforcement schedule with one row per bar mark (mark, diameter, grade, a sketch of the shape with its dimensions, the length of one bar, the count, the total length and the weight; rows of bars longer than the stock length noted) and a summary per diameter and grade under it (total length and weight, with the waste added when the schedule gives one). |
| [`cc_views::breaks`](#mod-cc_views-breaks) | 4 | View breaks (a split crop region): a strip of a view is left out where the view is placed on a sheet, and what lies beyond it moves back, leaving `cc_core::callout::BREAK_GAP_MM` on paper between the parts. |
| [`cc_views::cad`](#mod-cc_views-cad) | 3 | Imported CAD drawings (underlays) in the view they belong to: pictures, then thin lines in their own pen (grey, black or the layer colors, faded when the element asks), fills and texts, all below the model's linework and picked only when nothing of the model is under the pointer. |
| [`cc_views::callout`](#mod-cc_views-callout) | 5 | Crop regions and callout marks (see `cc_core::callout`). |
| [`cc_views::component_view`](#mod-cc_views-component_view) | 6 | Views of a component definition for the modeling environment: the pieces seen from above, the front, the right or in a 3D axonometric, with the reference planes seen edge-on as dash-dot lines named at one end, the reference lines of that view and the dimensions between planes (labeled ones show their parameter). |
| [`cc_views::cut`](#mod-cc_views-cut) | 7 | Fills of cut regions (plans and sections) from the material's cut pattern. |
| [`cc_views::detail`](#mod-cc_views-detail) | 3 | Detail lines in the view they belong to: each curve as short segments in its style's own pen (width, color, dash pattern; built-in or one of the project's line styles), on top of the model's linework. |
| [`cc_views::detail_component`](#mod-cc_views-detail_component) | 5 | Detail components in the view they belong to (see `cc_core::detail_component`), in id order over the model and the view's regions, under its detail lines and annotations: each one's pieces and those of the components it nests, through its placement (position, rotation, mirror, scale). |
| [`cc_views::diagram`](#mod-cc_views-diagram) | 1 | The single-line diagram of a distribution board with its load schedule: the supply and main breaker, the busbar and one branch per circuit with its breaker, conductor and load, then a table of the circuits (from `cc_geom::sizing`). |
| [`cc_views::drawing`](#mod-cc_views-drawing) | 16 |  |
| [`cc_views::drawing_index`](#mod-cc_views-drawing_index) | 1 | Lookups over a drawing's primitives: the primitives of each element and a grid of the pickable ones, so picking under the pointer does not walk every primitive of a large drawing (an imported DXF holds 100 000). |
| [`cc_views::dxf`](#mod-cc_views-dxf) | 10 | DXF export of drawings, for exchanging 2D views with other CAD programs. |
| [`cc_views::export`](#mod-cc_views-export) | 10 | Vector export of drawings in paper millimeters (composed sheets) to SVG and PDF. |
| [`cc_views::fine_openings`](#mod-cc_views-fine_openings) | 2 | Doors and windows in plans at the Fine detail level (issue 588): drawn from the pieces of their components instead of the category's symbol. |
| [`cc_views::fonts`](#mod-cc_views-fonts) | 6 | Fallback fonts for the scripts Inter lacks (Chinese, Japanese, Korean, Lao, Thai), found among the fonts operating systems usually ship (and Noto Sans Lao where it is installed, which goes first) and read once. |
| [`cc_views::format`](#mod-cc_views-format) | 56 | Number formatting for drawings, schedules and the interface. |
| [`cc_views::graphics`](#mod-cc_views-graphics) | 5 | View graphics applied to drawings: hidden categories, filters and elements leave the drawing, as do elements the view's phase and phase filter leave out, and the resolved overrides change the pens of lines and the colors and patterns of fills (see `cc_core::graphics` and `cc_core::phase`). |
| [`cc_views::hatch`](#mod-cc_views-hatch) | 10 | Hatch patterns: the line work of a material `Pattern` clipped to a polygon. |
| [`cc_views::interior`](#mod-cc_views-interior) | 14 | Interior elevations (see `cc_core::interior`): where a view of a marker's side looks and how it is cropped, worked out from the space closed by walls around the marker each time the view is drawn. |
| [`cc_views::joins`](#mod-cc_views-joins) | 1 | Joined geometry in cut views (plans and sections): the outline of the element that is cut stops where the cutting element begins, the cutting element is painted over it, and when both are cut in the same material the line between them goes, so they read as one piece. |
| [`cc_views::legend`](#mod-cc_views-legend) | 1 |  |
| [`cc_views::level_heads`](#mod-cc_views-level_heads) | 1 | The levels of an elevation or a section: a line across the drawing per level with a head (a triangle down to the line, the level's name above and its elevation below) at the ends the view asks for. |
| [`cc_views::level_marks`](#mod-cc_views-level_marks) | 4 | Level marks: the finished level above a shelf line and the raw level under it, beside a symbol on the point measured. |
| [`cc_views::linework`](#mod-cc_views-linework) | 12 | Clean linework from a painted drawing, for formats that draw every line (DXF). |
| [`cc_views::links`](#mod-cc_views-links) | 1 | Linked models in 2D views (see `cc_geom::link`): a floor or ceiling plan draws the plan of the linked model's level at its cut, an elevation, a section or a 3D view on a sheet draws the linked model seen through the same frame put in the linked model's coordinates. |
| [`cc_views::mep`](#mod-cc_views-mep) | 7 | Building services in plans: pipes and conduits as bands in their system's color with diameter, slope and circuit tags, cable trays as outlines as wide as they are, valves on pipes, and electrical devices as the usual plan symbols (sizes in paper millimeters). |
| [`cc_views::notes`](#mod-cc_views-notes) | 11 | Text notes and their leaders. |
| [`cc_views::plan`](#mod-cc_views-plan) | 24 |  |
| [`cc_views::projected`](#mod-cc_views-projected) | 17 | Orthographic projected views: elevations, sections and axonometrics, with painter's-algorithm hidden surface removal. |
| [`cc_views::property_line`](#mod-cc_views-property_line) | 2 | Property lines in floor plans: the chain in a dash-dot-dot boundary line, and each segment's bearing (from true north) above it and its distance below (for a curve, its arc length and radius), when the line shows labels. |
| [`cc_views::raster`](#mod-cc_views-raster) | 4 | Imported pictures: reading their size and decoding their pixels. |
| [`cc_views::rebar_view`](#mod-cc_views-rebar_view) | 9 | Reinforcing bars in floor plans, elevations and sections: the bars of a set as the view sees them, within its range. |
| [`cc_views::region`](#mod-cc_views-region) | 6 | Filled and masking regions in the view they belong to (see `cc_core::region`), in id order, over the model's linework and under the view's annotations: a filled region as its type's fill (a solid color, or a clear background under pattern lines), a masking region opaque white; then the boundary in its line style, when it has one. |
| [`cc_views::room_colors`](#mod-cc_views-room_colors) | 5 | Rooms colored by a value in floor plans, and their legend (see `cc_core::room_colors`): each enclosed room of the plan's level is filled in the color of its value, under the model's linework, and the legend lists the values with their colors, room counts and areas. |
| [`cc_views::schedule`](#mod-cc_views-schedule) | 15 | Schedules: one row per element of a category, one column per field of the schedule definition, with filtering, sorting and totals. |
| [`cc_views::shadow`](#mod-cc_views-shadow) | 18 | The shadows a view's sun casts in projected views and plans, as exact polygons (see `crate::projected::render`). |
| [`cc_views::shaping`](#mod-cc_views-shaping) | 5 | Where the glyphs of a line of text go: one glyph per character, each after the other by its advance, except in the runs that need shaping (text with combining marks, Thai, Lao), which the font's OpenType layout (GSUB and GPOS, applied by `harfrust`) sets: marks are placed on their bases and on each other (a Thai tone mark over an upper vowel, issue #641), and glyphs are replaced where the script asks for it. |
| [`cc_views::sheet`](#mod-cc_views-sheet) | 8 | Sheet composition: the title block and the placed viewports, as one drawing in paper millimeters (origin at the bottom-left corner). |
| [`cc_views::sheet_fields`](#mod-cc_views-sheet_fields) | 5 | `{fields}` in title block texts: sheet, project and date values, and the title block's per-sheet parameters. |
| [`cc_views::sun_path`](#mod-cc_views-sun_path) | 34 | The sun path diagram of a view with a sun (`cc_core::View::sun` with `show_path`): a compass ring turned to true north on the ground, the sky dome's path of the sun over the day shown (and, over several days, over the first and last), its whole hours, sunrise, sunset and the date, and the sun where it stands. |
| [`cc_views::tag`](#mod-cc_views-tag) | 15 | Tags of elements in plans (see `cc_core::tag`): each target finds its tag's default spot (`TagSpot`), and `draw` draws the tag there as its type's style says, moved, turned, retyped or hidden as the view's placement for the element says. |
| [`cc_views::text_fonts`](#mod-cc_views-text_fonts) | 17 | The fonts a text style can choose (`cc_core::TextFont`): the bundled families, then those installed on this computer, found by family name. |
| [`cc_views::topography`](#mod-cc_views-topography) | 1 | Terrain in floor plans: contour lines (majors heavier) and the boundary below the cut plane; where the cut plane crosses the surface, the earth above it hatched in the type's material and outlined as cut. |
| [`cc_views::trench`](#mod-cc_views-trench) | 2 | Trenches (`cc_geom::trench`): their outline in plans and their profile, filled layer by layer, in sections. |

<a id="mod-cc_views"></a>

## `cc_views`

<sub>`crates/cc_views/src/lib.rs`</sub>

**Re-exports**

- `pub use mep::{discipline_of, fitting_lines, plan_fittings}`
- `pub use annotate::{ DimensionLayout, HIGHLIGHT_ONLY, dimension_layout, dimension_type, draw_dimension, draw_marks, grid_style, }`
- `pub use component_view::{ComponentView, ComponentViewKind, ViewConnector, ViewDimension, component_view}`
- `pub use drawing::{ Anchor, BubbleHandle, Drawing2D, FittingTagHandle, InteriorArrow, LevelHandle, LevelHeadHandle, LineStyle, MAX_HITS, MarkHandle, Pen, Prim, ResolvedPen, SectionHandle, TagHandle, halftone, }`
- `pub use drawing_index::DrawingIndex`
- `pub use legend::legend`
- `pub use plan::{is_structural, plan, plan_of, section_far_line, section_pieces}`
- `pub use projected::{Frame, Look, axonometric, elevation, section, view_frame, with_stop}`
- `pub use schedule::{ Cell, Row, SPLIT_GAP, Split as ScheduleSplit, Table, TableNote, csv_line, field_value, schedule, schedule_where, to_csv, totaled_by_default, }`
- `pub use shadow::{Catch as ShadowCatch, Indoors, Shadows, Skip as ShadowSkip, Storey}`
- `pub use sheet::{ MARGIN, PlacedCrop, PlacedTitle, PlacedViewport, Sheet, SheetEnv, compose as compose_sheet, title_block_drawing, }`
- `pub use sun_path::{SunDiagram, SunLabel, SunLabelKind, SunLine, SunLineKind, SunText, diagram as sun_diagram}`

**Items:** [`schedule_on_sheet`](#cc_views-schedule_on_sheet) · [`generate`](#cc_views-generate) · [`generate_labeled`](#cc_views-generate_labeled) · [`generate_temporary`](#cc_views-generate_temporary) · [`view_turn`](#cc_views-view_turn) · [`turned`](#cc_views-turned) · [`hosts_cad`](#cc_views-hosts_cad)

<a id="cc_views-schedule_on_sheet"></a>

### fn `schedule_on_sheet`

```rust
pub fn schedule_on_sheet(project: &Project, geom: &ModelGeometry, view: &View, split: schedule::Split, label: &dyn Fn(&str) -> String, note: &dyn Fn(&TableNote) -> String) -> Option<Drawing2D>
```

A schedule view's table drawn for a sheet (the elements its phase and
design options show), split into columns side by side as `split` says
(columns side by side, each with the title and headers); none for other views.

<a id="cc_views-generate"></a>

### fn `generate`

```rust
pub fn generate(project: &Project, geom: &ModelGeometry, view: &View) -> Option<Drawing2D>
```

Drawing for any graphical view (`None` for schedules and sheets), with
the headings of diagrams left as their translation keys.

<a id="cc_views-generate_labeled"></a>

### fn `generate_labeled`

```rust
pub fn generate_labeled(project: &Project, geom: &ModelGeometry, view: &View, label: &dyn Fn(&str) -> String, note: &dyn Fn(&TableNote) -> String) -> Option<Drawing2D>
```

Drawing for any graphical view, with the view's graphics applied;
`label` translates the headings drawn by the view itself (diagrams).

<a id="cc_views-generate_temporary"></a>

### fn `generate_temporary`

```rust
pub fn generate_temporary(project: &Project, geom: &ModelGeometry, view: &View, label: &dyn Fn(&str) -> String, note: &dyn Fn(&TableNote) -> String, temporary: Option<&cc_core::TemporaryVisibility>) -> Option<Drawing2D>
```

Drawing for any graphical view with its graphics and, when given, the
elements temporarily hidden or isolated in it.

<a id="cc_views-view_turn"></a>

### fn `view_turn`

```rust
pub fn view_turn(view: &View) -> glam::DVec2
```

How `view` is turned on screen, on sheets and in exports (see
`cc_core::CropSettings::frame`): its crop's turn, as a unit vector
(cos, sin); `DVec2::X` for a view without a crop, and for 3D views
(which turn with their camera).

<a id="cc_views-turned"></a>

### fn `turned`

```rust
pub fn turned(d: &Drawing2D, turn: glam::DVec2) -> Drawing2D
```

The primitives of `d` turned by `turn` (a unit vector) about the origin,
texts with them: a turned view as it goes on paper.

<a id="cc_views-hosts_cad"></a>

### fn `hosts_cad`

```rust
pub fn hosts_cad(kind: &ViewKind) -> bool
```

Whether a view can hold imported CAD drawings: plans, ceiling plans,
elevations, sections, legends and drafting views (2D views with a drawing plane).

<a id="mod-cc_views-annotate"></a>

## `cc_views::annotate`

<sub>`crates/cc_views/src/annotate.rs`</sub>

Annotations drawn over views: room, door and window tags, grids and
dimensions. Sizes are given in paper millimeters and converted with the
view scale, so annotations read the same at any scale.

**Items:** [`HIGHLIGHT_ONLY`](#cc_views-annotate-highlight_only) · [`area_color`](#cc_views-annotate-area_color) · [`TagOffsets`](#cc_views-annotate-tagoffsets) · [`plan_annotations`](#cc_views-annotate-plan_annotations) · [`section_label`](#cc_views-annotate-section_label) · [`structure_tags_in`](#cc_views-annotate-structure_tags_in) · [`grid_style`](#cc_views-annotate-grid_style) · [`projected_grids`](#cc_views-annotate-projected_grids) · [`dimension_type`](#cc_views-annotate-dimension_type) · [`dimensions`](#cc_views-annotate-dimensions) · [`text_only_picks`](#cc_views-annotate-text_only_picks) · [`draw_dimension`](#cc_views-annotate-draw_dimension) · [`draw_marks`](#cc_views-annotate-draw_marks) · [`DimensionLayout`](#cc_views-annotate-dimensionlayout) · [`dimension_layout`](#cc_views-annotate-dimension_layout)

<a id="cc_views-annotate-highlight_only"></a>

### const `HIGHLIGHT_ONLY`

```rust
pub const HIGHLIGHT_ONLY: [u8; 4]
```

Fill color that is invisible but highlights when the element is selected.

<a id="cc_views-annotate-area_color"></a>

### fn `area_color`

```rust
pub fn area_color(name: &str) -> [u8; 3]
```

The fill color of areas named `name`.

<a id="cc_views-annotate-tagoffsets"></a>

### type alias `TagOffsets`

```rust
pub type TagOffsets = std::collections::BTreeMap<cc_core::ElementId, DVec2>
```

Tags a view moved by hand: offsets in plan by the element they tag.

<a id="cc_views-annotate-plan_annotations"></a>

### fn `plan_annotations`

```rust
pub fn plan_annotations(d: &mut Drawing2D, project: &Project, geom: &ModelGeometry, level: LevelId, ceiling: bool, structural: bool, view: &cc_core::View, label: &dyn Fn(&str) -> String)
```

Tags of rooms and openings, room separation lines, property lines and grids, for a floor or ceiling plan of
`level`; `label` translates the keys some tag fields give.

<a id="cc_views-annotate-section_label"></a>

### fn `section_label`

```rust
pub fn section_label(project: &Project, data: &TypeData) -> Option<String>
```

A steel or cold-formed profile's name (`IPE 200`), else the section's size in
centimeters (inches in imperial units): `15×40`, `Ø30`, or an annular
sector's inner and outer radii and turn: `R200/220 30°`.

<a id="cc_views-annotate-structure_tags_in"></a>

### fn `structure_tags_in`

```rust
pub fn structure_tags_in(d: &mut Drawing2D, ctx: &TagCtx, level: LevelId, cut_z: f64)
```

`structure_tags` with a view's tag adjustments and types, in the plan
of `level` cut at `cut_z`: the columns of other levels the plan sees
(see `crate::plan::column_in_plan`) are tagged too.

<a id="cc_views-annotate-grid_style"></a>

### fn `grid_style`

```rust
pub fn grid_style(project: &Project, e: &cc_core::Element, grid: &cc_core::Grid) -> (f64, GridStyle, BubbleEnds)
```

The bubble size (paper mm) and style of the grid `e`'s type, and the
ends that get a bubble (the grid's own, else its style's).

<a id="cc_views-annotate-projected_grids"></a>

### fn `projected_grids`

```rust
pub fn projected_grids(d: &mut Drawing2D, project: &Project, frame: &crate::projected::Frame, scale: u32, placements: &BTreeMap<cc_core::ElementId, TagPlacement>)
```

Grids in an elevation or a section looking through `frame` (issue #332):
each grid running square to the view's plane, as a vertical line where it
stands with its bubble on top, as tall as what the view draws. A section
shows the grids that cross what it sees: between the ends of its line,
and between its cut and its depth. They belong to their grid, so the
view's graphics hide them with the category or one by one. The grid's
style draws them, the line's bottom being its start; the view's
`placements` move or hide their bubbles as in plans.

<a id="cc_views-annotate-dimension_type"></a>

### fn `dimension_type`

```rust
pub fn dimension_type(project: &Project, type_id: cc_core::ElementTypeId) -> (f64, DimensionStyle)
```

The text size and style of a dimension type (the defaults for a missing one).

<a id="cc_views-annotate-dimensions"></a>

### fn `dimensions`

```rust
pub fn dimensions(d: &mut Drawing2D, project: &Project, view: ViewId, scale: u32)
```

Dimensions placed in `view`, in its drawing coordinates.

<a id="cc_views-annotate-text_only_picks"></a>

### fn `text_only_picks`

```rust
pub fn text_only_picks(d: &mut Drawing2D, project: &Project, view: ViewId, scale: u32)
```

Dimensions that show only their text have no line to click: their text's
box picks them, where the view still shows it.

<a id="cc_views-annotate-draw_dimension"></a>

### fn `draw_dimension`

```rust
pub fn draw_dimension(d: &mut Drawing2D, layout: &DimensionLayout, style: &DimensionStyle, text_size: f64, scale: u32, id: Option<cc_core::ElementId>)
```

Draw a laid-out dimension: lines, marks, the box behind an opaque
text, and the text (in the style's `text_color`).

<a id="cc_views-annotate-draw_marks"></a>

### fn `draw_marks`

```rust
pub fn draw_marks(d: &mut Drawing2D, layout: &DimensionLayout, style: &DimensionStyle, scale: u32, id: Option<cc_core::ElementId>)
```

The marks at the ends of a laid-out dimension line.

<a id="cc_views-annotate-dimensionlayout"></a>

### struct `DimensionLayout`

```rust
pub struct DimensionLayout
```

Linework and text of a dimension, in its view's drawing coordinates.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `lines: Vec<(DVec2, DVec2, LineStyle)>`
- `marks: Vec<(DVec2, DVec2)>`

  Where the dimension line ends at a mark, and the direction (a unit
  vector) it arrives there in.

- `text: String`

  The value with the style's prefix and suffix.

- `text_pos: DVec2`

  Bottom center of the text, which is rotated by `text_angle` (radians).

- `text_angle: f64`

<a id="cc_views-annotate-dimension_layout"></a>

### fn `dimension_layout`

```rust
pub fn dimension_layout(dim: &Dimension, scale: u32, style: &DimensionStyle) -> Option<DimensionLayout>
```

Lay out a dimension at a view `scale` as `style` says; `None` when it measures nothing.

<a id="mod-cc_views-bar_tags"></a>

## `cc_views::bar_tags`

<sub>`crates/cc_views/src/bar_tags.rs`</sub>

Bar tags in plans, elevations and sections (see `cc_core::bar_tag`):
the text `2x 25 N1 Ø12.5 c/12 C=500` derived from the tagged set, with an
optional leader, and the set's bars drawn in that view as
`crate::rebar_view` draws them, within the view's range (cut bars and
bars seen end-on are dots), so a tag always points at its bars; a view
that shows all the reinforcement has drawn them already. Sizes are paper
millimeters at the view scale.

**Items:** [`mark_list`](#cc_views-bar_tags-mark_list) · [`text`](#cc_views-bar_tags-text) · [`takes_tags`](#cc_views-bar_tags-takes_tags) · [`bar_tags`](#cc_views-bar_tags-bar_tags)

<a id="cc_views-bar_tags-mark_list"></a>

### fn `mark_list`

```rust
pub fn mark_list(marks: &[&str]) -> String
```

Marks in natural order, runs of three or more consecutive numbers with
the same text joined by an en dash: `N25, N35–N48`; two in a row stay
apart (`N3, N4`).

<a id="cc_views-bar_tags-text"></a>

### fn `text`

```rust
pub fn text(project: &Project, geom: &ModelGeometry, marks: &BarMarks, tag: &BarTag) -> Option<String>
```

The text of `tag`: its parts, from the tagged set's bars (in `geom`)
and their `marks`; `None` when the set has no bars there.

<a id="cc_views-bar_tags-takes_tags"></a>

### fn `takes_tags`

```rust
pub fn takes_tags(view: &View) -> bool
```

Whether `view` takes bar tags: plans, elevations and sections.

<a id="cc_views-bar_tags-bar_tags"></a>

### fn `bar_tags`

```rust
pub fn bar_tags(d: &mut Drawing2D, project: &Project, geom: &ModelGeometry, view: &View)
```

The bar tags of `view`, with the bars of the sets they tag.

<a id="mod-cc_views-bending"></a>

## `cc_views::bending`

<sub>`crates/cc_views/src/bending.rs`</sub>

Bending schedules: a reinforcement schedule with one row per bar mark
(mark, diameter, grade, a sketch of the shape with its dimensions, the
length of one bar, the count, the total length and the weight; rows of
bars longer than the stock length noted) and a summary per diameter and
grade under it (total length and weight, with the waste added when the
schedule gives one).
Every total is the exact sum of the bars it counts: a row adds its bars'
lengths and weights, the totals and the summary add the rows, so the
summary per diameter equals the sum of the individual bars.
The shape of a mark is written as a code (CSV, the app's table):
`straight 500`, `L 30-470`, `U 30-470-30`, `Z …`, `bent …`,
`stirrup 14x44`, `ring R=50 L=314`, `closed …`, `arc R=220 L=345`, a
spiral as `spiral R=15 p=10 L=5546` (its radius, rise per turn and exact
length; sketched as a few turns of a zigzag), legs
of arcs as `(R=… L=…)`, and a loop closed by hooks as the loop's code with
each hook's angle and straight end (`stirrup 14x44 hook 135° 5 hook 135°
5`), a tie as its length with its hooks (`tie 20 hook 135° 5 hook 180°
5`); lengths as `format::bar_length` writes them.
Sheets draw a sketch instead (`BarSketch`): the bar's legs laid flat in
order, to proportion (very short straight legs drawn longer), normalized
into the cell, each leg labelled with its length.

**Items:** [`SKETCH_ROW`](#cc_views-bending-sketch_row) · [`SHAPED_ROW`](#cc_views-bending-shaped_row) · [`SKETCH_WIDTH`](#cc_views-bending-sketch_width) · [`SKETCH_TEXT`](#cc_views-bending-sketch_text) · [`BarSketch`](#cc_views-bending-barsketch) · [`SketchLabel`](#cc_views-bending-sketchlabel) · [`shape_code`](#cc_views-bending-shape_code) · [`sketch_of`](#cc_views-bending-sketch_of) · [`draw_sketch`](#cc_views-bending-draw_sketch) · [`sketch_row_height`](#cc_views-bending-sketch_row_height) · [`diameter_text`](#cc_views-bending-diameter_text) · [`BendingRow`](#cc_views-bending-bendingrow) · [`DiameterTotal`](#cc_views-bending-diametertotal) · [`Bending`](#cc_views-bending-bending) · [`bending`](#cc_views-bending-bending) · [`table`](#cc_views-bending-table)

<a id="cc_views-bending-sketch_row"></a>

### const `SKETCH_ROW`

```rust
pub const SKETCH_ROW: f64
```

Tallest automatic row with a sketch, paper millimeters (the height of
every such row before rows were sized from their sketch).

<a id="cc_views-bending-shaped_row"></a>

### const `SHAPED_ROW`

```rust
pub const SHAPED_ROW: f64
```

Shortest automatic row of a shape that needs room (a bend, a loop, an
arc), paper millimeters.

<a id="cc_views-bending-sketch_width"></a>

### const `SKETCH_WIDTH`

```rust
pub const SKETCH_WIDTH: f64
```

Narrowest column of sketches, paper millimeters.

<a id="cc_views-bending-sketch_text"></a>

### const `SKETCH_TEXT`

```rust
pub const SKETCH_TEXT: f64
```

Text height of the sketches' dimensions, paper millimeters.

<a id="cc_views-bending-barsketch"></a>

### struct `BarSketch`

```rust
pub struct BarSketch
```

A bar's shape drawn for a schedule: one polyline per leg in the
sketch's own frame (meters, schematic) and the dimensions.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `legs: Vec<Vec<DVec2>>`
- `labels: Vec<SketchLabel>`

<a id="cc_views-bending-sketchlabel"></a>

### struct `SketchLabel`

```rust
pub struct SketchLabel
```

A dimension of a sketch: its text, the point of the leg it stands by and
the unit direction it stands off to.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `text: String`
- `at: DVec2`
- `away: DVec2`

<a id="cc_views-bending-shape_code"></a>

### fn `shape_code`

```rust
pub fn shape_code(shape: &ShapeSummary) -> String
```

The code of a shape (see the module's documentation).

<a id="cc_views-bending-sketch_of"></a>

### fn `sketch_of`

```rust
pub fn sketch_of(shape: &ShapeSummary) -> BarSketch
```

The sketch of a shape (see `BarSketch`): its legs laid flat one after
another, each bend turning the way the bar turns, the longest straight
leg along x and the rest above it, short straight legs of open bars
drawn longer, each leg labelled with its length (arcs also with their
radius). A loop closed by hooks is drawn closed, its hooks bent into it
at its closing corner (drawn longer when short, and not labelled).

<a id="cc_views-bending-draw_sketch"></a>

### fn `draw_sketch`

```rust
pub fn draw_sketch(d: &mut Drawing2D, sketch: &BarSketch, (lo, hi): (DVec2, DVec2), k: f64)
```

Draw `sketch` into the cell from `lo` to `hi` (paper millimeters, y up)
of a drawing at `k` meters per paper millimeter.

<a id="cc_views-bending-sketch_row_height"></a>

### fn `sketch_row_height`

```rust
pub fn sketch_row_height(sketch: &BarSketch, body_row: f64, text_size: f64, width: f64) -> f64
```

The height of a row drawing `sketch` on paper, millimeters, for rows of
`body_row` (the table's text rows) and a column `width` wide: a straight
bar's row is compact, twice its text (at least a text row); a shape that
needs room is as tall as it is drawn to proportion across the column,
with room for its dimensions, from `SHAPED_ROW` to `SKETCH_ROW`.

<a id="cc_views-bending-diameter_text"></a>

### fn `diameter_text`

```rust
pub fn diameter_text(diameter: f64) -> String
```

A rebar diameter as schedules write it (`Ø 12,5 mm`, `Ø 1/2"`).

<a id="cc_views-bending-bendingrow"></a>

### struct `BendingRow`

```rust
pub struct BendingRow
```

One row of a bending schedule: the bars of one mark (in one partition
when grouped), with exact sums.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `partition: String`

  The partition heading the row when grouped (else empty).

- `mark: usize`

  Index of the mark in the resolved `bar_marks::BarMarks`.

- `count: usize`
- `length: f64`

  The bars' lengths added up, meters.

- `weight: f64`

  Their weight, kilograms.

- `longest: f64`

  The longest bar, meters.

- `first: ElementId`

  The first set with bars of the row.


<a id="cc_views-bending-diametertotal"></a>

### struct `DiameterTotal`

```rust
pub struct DiameterTotal
```

The total of one diameter and grade: the rows of it added up.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `diameter: f64`
- `grade: String`
- `length: f64`
- `weight: f64`

<a id="cc_views-bending-bending"></a>

### struct `Bending`

```rust
pub struct Bending
```

A bending schedule's numbers: the marks, the rows in order and the
totals per diameter and grade (diameters ascending).

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `marks: bar_marks::BarMarks`
- `rows: Vec<BendingRow>`
- `totals: Vec<DiameterTotal>`

<a id="cc_views-bending-bending"></a>

### fn `bending`

```rust
pub fn bending(project: &Project, geom: &ModelGeometry, options: &BendingOptions, keep: &mut dyn FnMut(&Element) -> bool) -> Bending
```

The rows and totals of a bending schedule of the reinforcement sets
`keep` accepts (those a view's phase and options show) and `options`
lets through. Marks are resolved over the whole model, so they read the
same in every schedule. Each row adds its bars in set and bar order; the
totals add the rows in order.

<a id="cc_views-bending-table"></a>

### fn `table`

```rust
pub fn table(project: &Project, geom: &ModelGeometry, def: &ScheduleDef, options: &BendingOptions, keep: &mut dyn FnMut(&Element) -> bool) -> Table
```

The bending schedule as a table (see `bending`): a row per mark (under
a heading per partition when grouped), the totals, and the summary per
diameter under it.

<a id="mod-cc_views-breaks"></a>

## `cc_views::breaks`

<sub>`crates/cc_views/src/breaks.rs`</sub>

View breaks (a split crop region): a strip of a view is left out
where the view is placed on a sheet, and what lies beyond it moves back,
leaving `cc_core::callout::BREAK_GAP_MM` on paper between the parts.
The view itself is drawn whole (so what is picked in it is where it is
in the model); the application shows the strips it leaves out.

**Items:** [`shift`](#cc_views-breaks-shift) · [`map_point`](#cc_views-breaks-map_point) · [`apply`](#cc_views-breaks-apply) · [`strip_sides`](#cc_views-breaks-strip_sides)

<a id="cc_views-breaks-shift"></a>

### fn `shift`

```rust
pub fn shift(b: &CropBreak, scale: u32) -> f64
```

How far what lies beyond `b` moves back, meters on the view: the strip
less the gap left on paper at 1:`scale` (never forward).

<a id="cc_views-breaks-map_point"></a>

### fn `map_point`

```rust
pub fn map_point(breaks: &[CropBreak], scale: u32, p: DVec2) -> DVec2
```

Where point `p` goes with `breaks` (in the strip it stays at the strip's start).

<a id="cc_views-breaks-apply"></a>

### fn `apply`

```rust
pub fn apply(d: &Drawing2D, breaks: &[CropBreak], scale: u32) -> Drawing2D
```

`d`'s primitives with the strips of `breaks` left out and the parts
beyond them moved back. With `crop`, lines along the strips' sides close
the crop outline at each break (for a boundary drawn through it).

<a id="cc_views-breaks-strip_sides"></a>

### fn `strip_sides`

```rust
pub fn strip_sides(breaks: &[CropBreak], crop: CropBox) -> Vec<(DVec2, DVec2)>
```

The sides of the strips of `breaks` within `crop`, as segments (to close
a crop outline drawn through `apply`).

<a id="mod-cc_views-cad"></a>

## `cc_views::cad`

<sub>`crates/cc_views/src/cad.rs`</sub>

Imported CAD drawings (underlays) in the view they belong to: pictures,
then thin lines in their own pen (grey, black or the layer colors, faded
when the element asks), fills and texts, all below the model's linework
and picked only when nothing of the model is under the pointer.

**Items:** [`GREY`](#cc_views-cad-grey) · [`underlays`](#cc_views-cad-underlays) · [`draw`](#cc_views-cad-draw)

<a id="cc_views-cad-grey"></a>

### const `GREY`

```rust
pub const GREY: [u8; 3]
```

The grey of `CadColorMode::Grey`.

<a id="cc_views-cad-underlays"></a>

### fn `underlays`

```rust
pub fn underlays(d: &mut Drawing2D, project: &Project, view: ViewId, scale: u32)
```

Draw the imported drawings of `view` under what `d` holds.

<a id="cc_views-cad-draw"></a>

### fn `draw`

```rust
pub fn draw(d: &mut Drawing2D, c: &CadImport, id: ElementId, scale: u32)
```

One imported drawing, in view coordinates.

<a id="mod-cc_views-callout"></a>

## `cc_views::callout`

<sub>`crates/cc_views/src/callout.rs`</sub>

Crop regions and callout marks (see `cc_core::callout`).

**Items:** [`CalloutHandle`](#cc_views-callout-callouthandle) · [`marks`](#cc_views-callout-marks) · [`Clip`](#cc_views-callout-clip) · [`crop`](#cc_views-callout-crop) · [`boundary`](#cc_views-callout-boundary)

<a id="cc_views-callout-callouthandle"></a>

### struct `CalloutHandle`

```rust
pub struct CalloutHandle
```

A callout's mark in its parent, as drawn (meters on the parent's plane).

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `view: ViewId`

  The detail (or drafting) view the callout stands for.

- `rect: CropBox`
- `tag: DVec2`

  Center of the tag's circle.

- `radius: f64`

**Methods**

- `pub fn hits(&self, p: DVec2, tol: f64) -> bool`

  Whether `p` lies on the mark: within `tol` of the rectangle's sides or in the tag.


<a id="cc_views-callout-marks"></a>

### fn `marks`

```rust
pub(crate) fn marks(d: &mut Drawing2D, project: &Project, view: &View)
```

The marks of the callouts drawn in `view`, each listed in `d.callouts`;
those the view's graphics hide are left out.

<a id="cc_views-callout-clip"></a>

### enum `Clip`

```rust
pub(crate) enum Clip
```

What a view is clipped to: its crop rectangle, or a polygon (an edited
crop, or the rectangle turned), split into convex parts to clip fills.

**Variants**

- `Rect(CropBox)`
- `Poly { pts: Vec<DVec2>, parts: Vec<Vec<DVec2>>, bounds: CropBox }`

**Methods**

- `pub(crate) fn new(rect: CropBox, region: Option<Vec<DVec2>>) -> Clip`

  The crop `rect`, or `region` when the view has one.

- `pub(crate) fn annotation(settings: &cc_core::CropSettings, rect: CropBox, scale: u32) -> Option<Clip>`

  The annotation crop of a view with `settings` and crop `rect` at
  1:`scale`, when it has one (turned with the view).

- `pub(crate) fn contains(&self, p: DVec2) -> bool`
- `pub(crate) fn bounds(&self) -> CropBox`

  The rectangle around it.

- `pub(crate) fn outline(&self) -> Vec<DVec2>`

  The outline, counter-clockwise.


<a id="cc_views-callout-crop"></a>

### fn `crop`

```rust
pub(crate) fn crop(d: &mut Drawing2D, project: &Project, view: ViewId, clip: &Clip, annotation: Option<&Clip>)
```

Crop the drawing of `view` to `clip`: lines and fills of the model, and
the detail items the view owns (detail lines, filled and masking
regions, detail components, imported CAD), are clipped to it, texts and
pictures outside it dropped; the annotations the view owns (notes,
dimensions, level marks, bar tags) are kept whole.
With an annotation crop `annotation` (a rectangle around the crop, turned
with the view), the
annotations are measured against it instead: texts and annotation lines
(marks, leaders, level lines) are clipped to it, the annotations the
view owns are kept whole when they lie within it and dropped whole
otherwise, and tags, marks, bubbles and level heads are kept within it.
The model and the detail items are still clipped at the crop.

<a id="cc_views-callout-boundary"></a>

### fn `boundary`

```rust
pub(crate) fn boundary(d: &mut Drawing2D, outline: &[DVec2], annotation: Option<&Clip>)
```

The crop's boundary as lines of the drawing (for sheets and exports that
ask for it): the crop solid, the annotation crop dashed outside it.

<a id="mod-cc_views-component_view"></a>

## `cc_views::component_view`

<sub>`crates/cc_views/src/component_view.rs`</sub>

Views of a component definition for the modeling environment: the
pieces seen from above, the front, the right or in a 3D axonometric,
with the reference planes seen edge-on as dash-dot lines named at one
end, the reference lines of that view and the dimensions between planes
(labeled ones show their parameter).
Coordinates are the view's own (u, v) in meters, as `SketchPlane`
defines them: plan x, y; front x, z; side y, z. Lines carry no element:
the environment picks planes and dimensions from the lists returned.

**Items:** [`ComponentViewKind`](#cc_views-component_view-componentviewkind) · [`ViewPlane`](#cc_views-component_view-viewplane) · [`ViewDimension`](#cc_views-component_view-viewdimension) · [`ViewConnector`](#cc_views-component_view-viewconnector) · [`ComponentView`](#cc_views-component_view-componentview) · [`component_view`](#cc_views-component_view-component_view)

<a id="cc_views-component_view-componentviewkind"></a>

### enum `ComponentViewKind`

```rust
pub enum ComponentViewKind
```

The views of the environment.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`, `Default`

**Variants**

- `Plan`
- `Front`
- `Side`
- `ThreeD`

  From the front, right and above.


**Methods**

- `pub const ALL: [ComponentViewKind; 4]`
- `pub fn plane(self) -> Option<SketchPlane>`

  The sketch plane drawn in this view (none in 3D).

- `pub fn key(self) -> &'static str`
- `pub fn project(self, p: DVec3) -> DVec3`

  A model point in this view: (u, v) and the depth toward the viewer.


<a id="cc_views-component_view-viewplane"></a>

### struct `ViewPlane`

```rust
pub struct ViewPlane
```

A reference plane seen edge-on: its name and the ends of its line.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `name: String`
- `a: DVec2`
- `b: DVec2`
- `origin: bool`

  One of the origin planes (cannot move).


<a id="cc_views-component_view-viewdimension"></a>

### struct `ViewDimension`

```rust
pub struct ViewDimension
```

A dimension between planes as drawn: where its text sits.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `index: usize`
- `text_pos: DVec2`
- `text_angle: f64`
- `value: f64`
- `label: Option<String>`
- `line: (DVec2, DVec2)`

  The dimension line, between its end marks.

- `text_width: f64`

  About how wide and how tall its text is (model units), for picking.

- `text_height: f64`
- `locked: bool`

  Locked: it keeps its distance.


**Methods**

- `pub fn distance_to(&self, p: DVec2) -> f64`

  How far `p` is from the dimension: from its line or from its text's
  box (zero inside it), so a click anywhere on either picks it.


<a id="cc_views-component_view-viewconnector"></a>

### struct `ViewConnector`

```rust
pub struct ViewConnector
```

A connector as seen in a view: where it is and which way runs leave it.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `index: usize`

  Its index in the definition.

- `point: DVec2`
- `dir: DVec2`

  The direction in the view (zero length when it points at or away from the viewer).

- `facing: i8`

  Toward the viewer (+1), away (-1) or across the view (0).

- `system: cc_core::SystemKind`
- `radius: Option<f64>`

  Radius of the run it takes, when it has a diameter.


<a id="cc_views-component_view-componentview"></a>

### struct `ComponentView`

```rust
pub struct ComponentView
```

A view of a component: its drawing and what can be picked in it.

**Traits:** `Debug`, `Clone`, `Default`

**Fields**

- `drawing: Drawing2D`
- `planes: Vec<ViewPlane>`
- `dimensions: Vec<ViewDimension>`
- `equals: Vec<ViewDimension>`

  Equalities (EQ) drawn in this view, by index: where each "EQ" text sits.

- `connectors: Vec<ViewConnector>`

  Connectors, drawn by the environment in their system's color.

- `pieces: Vec<(usize, Vec<(DVec2, DVec2)>)>`

  Each piece's edges in this view (by index in the definition), for picking.

- `bounds: Option<(DVec2, DVec2)>`

  Box of the pieces and planes, for zoom to fit.

- `errors: Vec<String>`

  Pieces that do not resolve, with why.


<a id="cc_views-component_view-component_view"></a>

### fn `component_view`

```rust
pub fn component_view(def: &ComponentDef, overrides: &BTreeMap<String, f64>, kind: ComponentViewKind, scale: u32) -> ComponentView
```

The component `def` (with instance `overrides`) in `kind`, drawn at a
view `scale` (for text and dimension sizes).

<a id="mod-cc_views-cut"></a>

## `cc_views::cut`

<sub>`crates/cc_views/src/cut.rs`</sub>

Fills of cut regions (plans and sections) from the material's cut pattern.

**Items:** [`POCHE`](#cc_views-cut-poche) · [`PATTERN_MM`](#cc_views-cut-pattern_mm) · [`spacing`](#cc_views-cut-spacing) · [`cut_fill`](#cc_views-cut-cut_fill) · [`cut_fill_with_holes`](#cc_views-cut-cut_fill_with_holes) · [`coarse_fill_of`](#cc_views-cut-coarse_fill_of) · [`coarse_cut_fill`](#cc_views-cut-coarse_cut_fill)

<a id="cc_views-cut-poche"></a>

### const `POCHE`

```rust
pub(crate) const POCHE: [u8; 4]
```

Neutral fill of cut regions whose material has no cut pattern.

<a id="cc_views-cut-pattern_mm"></a>

### const `PATTERN_MM`

```rust
pub(crate) const PATTERN_MM: f64
```

Base spacing of hatch patterns on paper, millimeters.

<a id="cc_views-cut-spacing"></a>

### fn `spacing`

```rust
pub(crate) fn spacing(scale: u32) -> f64
```

Hatch spacing in drawing units for a view at `1:scale`.

<a id="cc_views-cut-cut_fill"></a>

### fn `cut_fill`

```rust
pub(crate) fn cut_fill(d: &mut Drawing2D, project: &Project, material: &str, poly: Vec<DVec2>, spacing: f64, id: Option<ElementId>)
```

Fill `poly` with the cut pattern of `material` (or the neutral poche).

<a id="cc_views-cut-cut_fill_with_holes"></a>

### fn `cut_fill_with_holes`

```rust
pub(crate) fn cut_fill_with_holes(d: &mut Drawing2D, project: &Project, material: &str, outer: &[DVec2], holes: &[Vec<DVec2>], spacing: f64, id: Option<ElementId>)
```

`cut_fill` of a region with `holes`: one keyhole ring (triangles when
no ring can be made), the pattern lines clipped out of the holes.

<a id="cc_views-cut-coarse_fill_of"></a>

### fn `coarse_fill_of`

```rust
pub(crate) fn coarse_fill_of(project: &Project, element: ElementId) -> Option<PatternFill>
```

The coarse fill of `element`'s type (see `cc_core::TypeInfo::coarse_fill`).

<a id="cc_views-cut-coarse_cut_fill"></a>

### fn `coarse_cut_fill`

```rust
pub(crate) fn coarse_cut_fill(d: &mut Drawing2D, project: &Project, element: ElementId, poly: Vec<DVec2>, spacing: f64)
```

Fill the cut `poly` of `element` at the coarse level, where its layers
are not drawn: with its type's coarse fill, else the neutral poche.

<a id="mod-cc_views-detail"></a>

## `cc_views::detail`

<sub>`crates/cc_views/src/detail.rs`</sub>

Detail lines in the view they belong to: each curve as short segments
in its style's own pen (width, color, dash pattern; built-in or one of
the project's line styles), on top of the model's linework. View
graphics override them like any line.

**Items:** [`pen`](#cc_views-detail-pen) · [`draw`](#cc_views-detail-draw) · [`lines`](#cc_views-detail-lines)

<a id="cc_views-detail-pen"></a>

### fn `pen`

```rust
pub fn pen(style: LineStyleRef, styles: &LineStyles) -> Pen
```

The pen of a line style.

<a id="cc_views-detail-draw"></a>

### fn `draw`

```rust
pub fn draw(d: &mut Drawing2D, line: &DetailLine, styles: &LineStyles, id: Option<ElementId>)
```

Draw one detail line.

<a id="cc_views-detail-lines"></a>

### fn `lines`

```rust
pub fn lines(d: &mut Drawing2D, project: &Project, view: ViewId)
```

The detail lines of `view`.

<a id="mod-cc_views-detail_component"></a>

## `cc_views::detail_component`

<sub>`crates/cc_views/src/detail_component.rs`</sub>

Detail components in the view they belong to (see
`cc_core::detail_component`), in id order over the model and the
view's regions, under its detail lines and annotations: each one's
pieces and those of the components it nests, through its placement
(position, rotation, mirror, scale). Pictures first, then strokes (a
closed one's solid or pattern fill under its lines), then texts, as
title blocks draw theirs; lengths are meters, pen weights paper
millimeters, text heights meters turned into paper millimeters by the
view's scale.

**Items:** [`def_of`](#cc_views-detail_component-def_of) · [`components`](#cc_views-detail_component-components) · [`draw`](#cc_views-detail_component-draw) · [`draw_pieces`](#cc_views-detail_component-draw_pieces) · [`dxf_blocks`](#cc_views-detail_component-dxf_blocks)

<a id="cc_views-detail_component-def_of"></a>

### fn `def_of`

```rust
pub fn def_of<'a>(project: &'a Project, e: &cc_core::Element) -> Option<(&'a str, &'a ComponentDef)>
```

The definition and component name of an element's type, if it is a
detail component.

<a id="cc_views-detail_component-components"></a>

### fn `components`

```rust
pub fn components(d: &mut Drawing2D, project: &Project, view: ViewId, scale: u32)
```

The detail components of `view`, at `1:scale`.

<a id="cc_views-detail_component-draw"></a>

### fn `draw`

```rust
pub fn draw(d: &mut Drawing2D, project: &Project, name: &str, def: &ComponentDef, overrides: &std::collections::BTreeMap<String, f64>, place: Place, scale: u32, id: Option<ElementId>) -> bool
```

Draw the component `name` (`def`, with `overrides`) and what it nests
through `place`; returns whether nothing was left out.

<a id="cc_views-detail_component-draw_pieces"></a>

### fn `draw_pieces`

```rust
pub fn draw_pieces(d: &mut Drawing2D, patterns: &cc_core::fill_pattern::FillPatterns, pieces: &SheetPieces, place: &Place, scale: u32, id: Option<ElementId>)
```

Draw one resolution's own pieces (not what it nests) through `place`.

<a id="cc_views-detail_component-dxf_blocks"></a>

### fn `dxf_blocks`

```rust
pub fn dxf_blocks(project: &Project, view: ViewId, drawing: &Drawing2D, scale: u32, layer: &dyn Fn(&cc_core::Element) -> String) -> crate::dxf::DxfBlocks
```

The detail components of `view` that `drawing` shows, as DXF blocks:
one block per component (an element with its own parameter values gets
its own), drawn at `1:scale` with what it nests as inserts of further
blocks (a nested piece that would close a cycle is left out), and an
insert per element on the layer `layer` names.

<a id="mod-cc_views-diagram"></a>

## `cc_views::diagram`

<sub>`crates/cc_views/src/diagram.rs`</sub>

The single-line diagram of a distribution board with its load schedule:
the supply and main breaker, the busbar and one branch per circuit with
its breaker, conductor and load, then a table of the circuits (from
`cc_geom::sizing`). Sizes in paper millimeters; `label` translates the
headings (keys `diagram-*`).

**Items:** [`panel_diagram`](#cc_views-diagram-panel_diagram)

<a id="cc_views-diagram-panel_diagram"></a>

### fn `panel_diagram`

```rust
pub fn panel_diagram(project: &Project, geom: &ModelGeometry, panel: ElementId, scale: u32, label: &dyn Fn(&str) -> String) -> Drawing2D
```

<a id="mod-cc_views-drawing"></a>

## `cc_views::drawing`

<sub>`crates/cc_views/src/drawing.rs`</sub>

**Items:** [`LineStyle`](#cc_views-drawing-linestyle) · [`Pen`](#cc_views-drawing-pen) · [`ResolvedPen`](#cc_views-drawing-resolvedpen) · [`halftone`](#cc_views-drawing-halftone) · [`Anchor`](#cc_views-drawing-anchor) · [`Prim`](#cc_views-drawing-prim) · [`MAX_HITS`](#cc_views-drawing-max_hits) · [`Drawing2D`](#cc_views-drawing-drawing2d) · [`InteriorArrow`](#cc_views-drawing-interiorarrow) · [`FittingTagHandle`](#cc_views-drawing-fittingtaghandle) · [`SectionHandle`](#cc_views-drawing-sectionhandle) · [`TagHandle`](#cc_views-drawing-taghandle) · [`MarkHandle`](#cc_views-drawing-markhandle) · [`BubbleHandle`](#cc_views-drawing-bubblehandle) · [`LevelHandle`](#cc_views-drawing-levelhandle) · [`LevelHeadHandle`](#cc_views-drawing-levelheadhandle)

<a id="cc_views-drawing-linestyle"></a>

### enum `LineStyle`

```rust
pub enum LineStyle
```

Graphic weight of a line, resolved to pen widths by the renderer.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`

**Variants**

- `Cut`

  Element cut by the view plane.

- `Projection`

  Visible element beyond the cut plane.

- `Thin`

  Fine detail (layers, glass, door swings).

- `Hidden`

  Dashed: element above the cut plane or hidden.

- `Annotation`

  Levels, section marks, text leaders.

- `Center`

  Dash-dot: grid lines and center lines.

- `Faint`

  Background linework (the architecture under building services).

- `Hatch`

  Lines of a cut pattern (drawn like `Thin`; view graphics replace them
  when they override the cut pattern).


**Methods**

- `pub fn pen(self) -> (f64, [u8; 3])`

  The default pen of the style: width (paper mm) and color.

- `pub fn dashes(self) -> &'static [f64]`

  Dash pattern of the style, paper millimeters.

- `pub fn resolve(self, pen: Option<&Pen>) -> ResolvedPen`

  The pen of a line of this style with its overrides.


<a id="cc_views-drawing-pen"></a>

### struct `Pen`

```rust
pub struct Pen
```

Graphic overrides of one line (view graphics); `None` keeps the style's pen.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Default`

**Fields**

- `color: Option<[u8; 3]>`
- `weight: Option<f64>`

  Width on paper, millimeters.

- `pattern: Option<cc_core::LinePattern>`
- `halftone: bool`

  Mixed with white.

- `layer: Option<cc_core::LayerFunction>`

  The function of the layer the line belongs to (a cut wall's layer
  lines in plans), so view graphics give it its subcategory's lines (#452).


<a id="cc_views-drawing-resolvedpen"></a>

### struct `ResolvedPen`

```rust
pub struct ResolvedPen
```

A line's pen resolved: width in paper millimeters, color and dash lengths
in paper millimeters (empty: continuous).

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `width: f64`
- `color: [u8; 3]`
- `dashes: &'static [f64]`

<a id="cc_views-drawing-halftone"></a>

### fn `halftone`

```rust
pub fn halftone(c: [u8; 3]) -> [u8; 3]
```

A color mixed two thirds with white (faint drawing).

<a id="cc_views-drawing-anchor"></a>

### enum `Anchor`

```rust
pub enum Anchor
```

Which point of a text box sits at its position.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`

**Variants**

- `LeftBottom`
- `CenterBottom`
- `RightBottom`

  The end of the baseline (right-aligned).

- `Center`

<a id="cc_views-drawing-prim"></a>

### enum `Prim`

```rust
pub enum Prim
```

Drawing primitive, in view coordinates (meters on the view plane).

**Traits:** `Debug`, `Clone`, `PartialEq`

**Variants**

- `Line { a: DVec2, b: DVec2, style: LineStyle, element: Option<ElementId>, pen: Option<Pen>, }`
- `Fill { pts: Vec<DVec2>, color: [u8; 4], element: Option<ElementId>, cut: bool, }`

  Simple polygon fill (any winding, may be concave).

- `Text { pos: DVec2, text: String, size: f64, anchor: Anchor, angle: f64, element: Option<ElementId>, color: Option<[u8; 3]>, font: Option<Arc<TextFont>>, }`

  Text placed by `anchor` at `pos`, rotated by `angle` radians
  (counter-clockwise); `size` is paper height in millimeters.

- `Image { origin: DVec2, u: DVec2, v: DVec2, image: std::sync::Arc<cc_core::raster::RasterImage>, element: Option<ElementId>, faded: bool, }`

  A picture filling the parallelogram from `origin` (its bottom-left
  corner) along `u` (its width) and `v` (its height).


**Methods**

- `pub fn mapped(&self, f: impl Fn(DVec2) -> DVec2) -> Prim`

  The primitive with its points moved by the affine map `f` (an image's
  sides follow from where its corners land).

- `pub fn image_corners(origin: DVec2, u: DVec2, v: DVec2) -> [DVec2; 4]`

  The four corners of an image (bottom-left first, counter-clockwise when not mirrored).

- `pub fn element(&self) -> Option<ElementId>`

  The element a primitive belongs to, if any.


<a id="cc_views-drawing-max_hits"></a>

### const `MAX_HITS`

```rust
pub const MAX_HITS: usize
```

The most elements `Drawing2D::hits_at` gives.

<a id="cc_views-drawing-drawing2d"></a>

### struct `Drawing2D`

```rust
pub struct Drawing2D
```

Ordered list of primitives, painted first to last.

**Traits:** `Debug`, `Clone`, `Default`, `PartialEq`

**Fields**

- `prims: Vec<Prim>`
- `fit_elements: bool`

  Fit the view to the geometry of elements only (plans: the markers of
  elevations and sections stand outside the model).

- `background: std::collections::BTreeSet<ElementId>`

  Elements drawn as background (imported CAD drawings): picked only
  where nothing else is.

- `datum: std::collections::BTreeSet<ElementId>`

  Datum elements (grids, levels): their lines are picked after any
  model line within reach, however near (see `Self::hits_at`).

- `yielding: std::collections::BTreeSet<ElementId>`

  Elements whose outline often lies on another's (floors, ceilings,
  roofs, foundations, terrain, pads): among lines as near, picked last.

- `tags: Vec<TagHandle>`

  Tags that can be dragged: where each is and how far it was moved.

- `fitting_tags: Vec<FittingTagHandle>`

  Labels of fittings in services plans that can be dragged, by key
  (`cc_core::tag::fitting_key`).

- `underlay: usize`

  How many of the first `prims` are the plans of other levels drawn
  under a plan (`cc_core::Underlay`): halftone, with no element, not
  picked or snapped to.

- `overlay: usize`

  How many of the last `prims` are an overlay drawn over the view (the
  sun path diagram, `crate::sun_path`): with no element, not picked
  or snapped to, but part of the extents to fit the view to.

- `sections: Vec<SectionHandle>`

  The marks of sections in a plan: picked, moved and flipped there.

- `callouts: Vec<crate::callout::CalloutHandle>`

  The marks of callouts drawn in the view: picked, moved and resized there.

- `marks: Vec<MarkHandle>`

  The markers of elevations in a plan: picked and moved there.

- `room_legend: Option<(DVec2, DVec2)>`

  The room colors legend of a plan, its corners (lowest and highest):
  picked and moved there.

- `bubbles: Vec<BubbleHandle>`

  The bubbles of grids: picked and moved in the view.

- `interior_arrows: Vec<InteriorArrow>`

  The arrows of interior elevation markers in a plan: a double click
  opens the arrow's view.

- `levels: Vec<LevelHandle>`

  The levels of an elevation or a section: picked, and their heads
  moved, in the view.

- `crop: Option<cc_core::CropBox>`

  The crop region the view was cut to (its own, or an interior
  elevation's automatic one): shown and resized in the view.

- `pick_areas: Vec<(Vec<DVec2>, ElementId)>`

  Areas with nothing drawn in them that pick an element: the holes of
  wall openings, which have no lines of their own where a plan cuts
  through them or in elevations (issue #627). Picked after the lines,
  before the fills.

- `shadows_left_out: bool`

  Some of the sun's shadows the view should draw were left out: a
  limit of the work they take was passed (`crate::shadow`, issue
  #731). The view says so.

- `index: DrawingIndex`

  Lookups over `prims`, built the first time they are needed (see
  `DrawingIndex`); a copy of the drawing starts without them.


**Methods**

- `pub fn own_prims(&self) -> &[Prim]`

  The primitives of the view itself, without its underlay and its overlay.

- `pub fn snap_lines(&self) -> Vec<(DVec2, DVec2)>`

  The lines of the view itself that tools snap to by their ends: its
  linework without the pattern lines of hatches, which are not geometry.

- `pub fn overlay_prims(&self) -> &[Prim]`

  The overlay drawn over the view (see `Self::overlay`).

- `pub fn without_underlay(&self) -> Drawing2D`

  The drawing without its underlay (printed when the view says so).

- `pub fn section_at(&self, p: DVec2, tol: f64) -> Option<&SectionHandle>`

  The section mark at `p` (the last drawn on top), if any.

- `pub fn callout_at(&self, p: DVec2, tol: f64) -> Option<&crate::callout::CalloutHandle>`

  The callout mark at `p` (the last drawn on top), if any.

- `pub fn interior_arrow_at(&self, p: DVec2, tol: f64) -> Option<cc_core::ViewId>`

  The view of the interior elevation arrow at `p` (within `tol`), if any.

- `pub fn tag_at(&self, p: DVec2) -> Option<TagHandle>`

  The tag at `p` (the last drawn on top), if any.

- `pub fn fitting_tag_at(&self, p: DVec2) -> Option<FittingTagHandle>`

  The fitting label at `p` (the last drawn on top), if any.

- `pub fn mark_at(&self, p: DVec2) -> Option<MarkHandle>`

  The elevation marker at `p` (the last drawn on top), if any.

- `pub fn level_at(&self, p: DVec2, tol: f64) -> Option<(cc_core::LevelId, Option<bool>)>`

  The level whose head is at `p` (with which head: `true` at the
  start), else whose line passes within `tol` of it.

- `pub fn bubble_at(&self, p: DVec2) -> Option<BubbleHandle>`

  The grid bubble at `p` (the last drawn on top), if any.

- `pub fn line(&mut self, a: DVec2, b: DVec2, style: LineStyle, element: Option<ElementId>)`
- `pub fn line_pen(&mut self, a: DVec2, b: DVec2, style: LineStyle, pen: Option<Pen>, element: Option<ElementId>)`

  A line with its own pen (view graphics still override what they set).

- `pub fn polyline(&mut self, pts: &[DVec2], closed: bool, style: LineStyle, element: Option<ElementId>)`
- `pub fn polyline_pen(&mut self, pts: &[DVec2], closed: bool, style: LineStyle, pen: Option<Pen>, element: Option<ElementId>)`

  `Self::polyline` with its own pen.

- `pub fn fill(&mut self, pts: Vec<DVec2>, color: [u8; 4], element: Option<ElementId>)`
- `pub fn cut_fill(&mut self, pts: Vec<DVec2>, color: [u8; 4], element: Option<ElementId>)`

  A fill of a cut region.

- `pub fn text(&mut self, pos: DVec2, text: impl Into<String>, size: f64)`
- `pub fn text_at(&mut self, pos: DVec2, text: impl Into<String>, size: f64, anchor: Anchor, angle: f64)`
- `pub fn tag_text(&mut self, pos: DVec2, text: impl Into<String>, size: f64, anchor: Anchor, angle: f64, element: Option<ElementId>)`

  Text that annotates `element` (a tag, a dimension value…).

- `pub fn styled_text(&mut self, pos: DVec2, text: impl Into<String>, size: f64, (anchor, angle): (Anchor, f64), element: Option<ElementId>, (color, font): (Option<[u8; 3]>, &TextFont))`

  `Self::tag_text` in its own `color` (`None`: the annotation ink)
  and font.

- `pub fn arc(&mut self, center: DVec2, radius: f64, a0: f64, a1: f64, style: LineStyle, element: Option<ElementId>)`

  Circular arc approximated with line segments.

- `pub fn dashed_arc(&mut self, center: DVec2, radius: f64, (a0, a1): (f64, f64), style: LineStyle, element: Option<ElementId>, scale: u32)`

  A circular arc in a dashed `style` at `1:scale`, its dashes laid
  along the whole arc (each a few chords, the gaps left empty), so the
  pattern shows however short the chords of `Self::arc` would be.

- `pub fn bounds(&self) -> Option<(DVec2, DVec2)>`

  Bounding box of geometry (text anchors included).

- `pub fn fit_bounds(&self) -> Option<(DVec2, DVec2)>`

  The extents to fit the view to: [`bounds`](Self::bounds), or only the
  elements' geometry and the overlay with `fit_elements` (all of it
  when there is none).

- `pub fn hit_test(&self, p: DVec2, tol: f64) -> Option<ElementId>`

  Topmost element under `p` within `tol` (view units). Background
  elements (imported drawings) are picked only where nothing else is.
  The first of `Self::hits_at`.

- `pub fn hits_at(&self, p: DVec2, tol: f64) -> Vec<ElementId>`

  Every element under `p` within `tol`, in pick order and without
  repeats: the lines of the model before those of `Self::datum`
  elements, each by distance (the nearest first; among lines within a
  quarter of `tol` of each other, `Self::yielding` ones last), then the fills and
  pictures topmost first, then background elements (imported drawings)
  the same way. The first is what `Self::hit_test` picks; Tab steps
  through the others. At most `MAX_HITS`.

- `pub fn around(&self, p: DVec2, tol: f64) -> Vec<ElementId>`

  The elements whose lines reach around `p` on all sides (within `tol`),
  though none may pass near it: what `p` may be in the middle of.
  Background elements are left out.

- `pub fn prims_of(&self, ids: &std::collections::BTreeSet<ElementId>) -> Vec<usize>`

  The indices of the primitives of `ids`, in drawing order.

- `pub fn hit_test_line(&self, p: DVec2, tol: f64) -> Option<ElementId>`

  The element whose line passes within `tol` of `p` (the nearest),
  leaving out fills and background elements: what a drag starting at
  `p` grabs.

- `pub fn lines_near(&self, p: DVec2, tol: f64) -> Vec<(DVec2, DVec2, ElementId)>`

  The lines of elements passing within `tol` of `p`, with their
  element: the model as the view draws it, for snapping. The underlay,
  background elements (imported drawings), pattern lines, faded
  linework and annotations are left out.

- `pub(crate) fn hit_test_all(&self, p: DVec2, tol: f64) -> Option<ElementId>`

  `Self::hit_test` searching every primitive (tests of the index).

- `pub(crate) fn hits_at_all(&self, p: DVec2, tol: f64) -> Vec<ElementId>`

  `Self::hits_at` searching every primitive (tests of the index).

- `pub(crate) fn nearest_line_all(&self, p: DVec2, tol: f64) -> Option<ElementId>`

  `Self::hit_test_line` searching every primitive (tests of the index).

- `pub fn elements_in(&self, lo: DVec2, hi: DVec2, fully: bool) -> Vec<ElementId>`

  Elements taken by the rectangle `lo`..`hi`: with `fully` (a window)
  those whose lines, fills and texts all lie inside it, otherwise (a
  crossing) those that any of them reaches into: a line crossing it, a
  fill overlapping it, a text anchored in it. A crossing leaves out
  background elements (imported drawings), which lie under everything.


<a id="cc_views-drawing-interiorarrow"></a>

### struct `InteriorArrow`

```rust
pub struct InteriorArrow
```

An arrow of an interior elevation marker, as drawn: picked within
`radius` of `center`.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `view: cc_core::ViewId`
- `center: DVec2`
- `radius: f64`

<a id="cc_views-drawing-fittingtaghandle"></a>

### struct `FittingTagHandle`

```rust
pub struct FittingTagHandle
```

The label of a fitting, as drawn: its key in the view's
`fitting_placements` and its box (`tag.element` is the fitting's first run).

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `key: String`
- `tag: TagHandle`

<a id="cc_views-drawing-sectionhandle"></a>

### struct `SectionHandle`

```rust
pub struct SectionHandle
```

A section's mark in a plan, as drawn (meters on the plan).

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `view: cc_core::ViewId`
- `start: DVec2`
- `end: DVec2`
- `segments: Option<[f64; 2]>`

  The view's split line (see `cc_core::ViewKind::Section`).

- `pieces: Vec<(DVec2, DVec2)>`

  The pieces of line drawn between the heads.

- `radius: f64`

  Radius of a head's circle.

- `head: f64`

  How far from each end the line starts (half the triangle's base).


**Methods**

- `pub fn hits(&self, p: DVec2, tol: f64) -> bool`

  Whether `p` lies on the mark: within `tol` of its line or in a head.

- `pub fn segment_ends(&self) -> Option<[DVec2; 2]>`

  The inner ends of a split line's pieces, next to the start and to
  the end: dragged closer to or away from their head.


<a id="cc_views-drawing-taghandle"></a>

### struct `TagHandle`

```rust
pub struct TagHandle
```

A tag of an element in a view, as drawn: its box, `half` its size
along and across the tag around `center`, turned `rotation` radians
counter-clockwise; `offset` is how far the view moved it from its
default spot.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `element: ElementId`
- `center: DVec2`
- `half: DVec2`
- `rotation: f64`
- `offset: DVec2`

**Methods**

- `pub fn contains(&self, p: DVec2) -> bool`

  Whether `p` lies in the tag's turned box.

- `pub fn corners_at(&self, center: DVec2) -> [DVec2; 4]`

  The corners of the turned box around `center`, counter-clockwise
  from the bottom left.

- `pub fn rotate_grip(&self, gap: f64) -> DVec2`

  Where the grip that turns the tag sits: `gap` meters past the middle
  of the box's right side.


<a id="cc_views-drawing-markhandle"></a>

### struct `MarkHandle`

```rust
pub struct MarkHandle
```

The marker of an elevation in a plan, as drawn: picked within `half` of
`center`; `offset` is how far the plan moved it from where it sits.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `view: cc_core::ViewId`
- `center: DVec2`
- `half: DVec2`
- `offset: DVec2`

<a id="cc_views-drawing-bubblehandle"></a>

### struct `BubbleHandle`

```rust
pub struct BubbleHandle
```

A grid's bubble, as drawn: picked within `radius` of `center`; `start`
for the bubble at the grid's start, and `offset` how far the view moved it.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `element: ElementId`
- `start: bool`
- `center: DVec2`
- `radius: f64`
- `offset: DVec2`

<a id="cc_views-drawing-levelhandle"></a>

### struct `LevelHandle`

```rust
pub struct LevelHandle
```

A level's line in an elevation or a section, as drawn (meters in the view).

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `level: cc_core::LevelId`
- `a: DVec2`

  The line's ends: the start on the left.

- `b: DVec2`
- `heads: Vec<LevelHeadHandle>`

  The heads drawn at its ends.


**Methods**

- `pub fn on_line(&self, p: DVec2, tol: f64) -> bool`

  Whether `p` lies within `tol` of the line.


<a id="cc_views-drawing-levelheadhandle"></a>

### struct `LevelHeadHandle`

```rust
pub struct LevelHeadHandle
```

One head of a level's line, as drawn.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `start: bool`

  At the line's start (else its end).

- `tip: DVec2`

  The end of the line the head belongs to.

- `point: DVec2`

  Where the head's symbol points: `tip`, or past its elbow.

- `center: DVec2`

  The box the symbol and the texts take.

- `half: DVec2`
- `elbow: f64`

  How far the head is moved up from the line, meters in the view.

- `kink: Option<DVec2>`

  Where its elbow's kink reaches the head's height, when it has one.


**Methods**

- `pub fn contains(&self, p: DVec2) -> bool`

<a id="mod-cc_views-drawing_index"></a>

## `cc_views::drawing_index`

<sub>`crates/cc_views/src/drawing_index.rs`</sub>

Lookups over a drawing's primitives: the primitives of each element and
a grid of the pickable ones, so picking under the pointer does not walk
every primitive of a large drawing (an imported DXF holds 100 000).

**Items:** [`DrawingIndex`](#cc_views-drawing_index-drawingindex)

<a id="cc_views-drawing_index-drawingindex"></a>

### struct `DrawingIndex`

```rust
pub struct DrawingIndex
```

Built once for a drawing whose primitives no longer change: the cached
drawings of views are shared and read only. Each lookup checks that the
primitives are still the ones it was built from (their count and
storage); when they are not, callers fall back to searching them all.

**Traits:** `Default`, `Clone`, `PartialEq`, `std::fmt::Debug`

*Some fields are private.*

**Methods**

- `pub(crate) fn elements(&self, prims: &[Prim]) -> Option<&HashMap<ElementId, Vec<u32>>>`

  The primitives of each element, in drawing order.

- `pub(crate) fn candidates(&self, prims: &[Prim], p: DVec2, tol: f64) -> Option<Vec<u32>>`

  The pickable primitives (lines, fills and pictures of an element)
  that may lie within `tol` of `p`, sorted in drawing order; `None`
  when they should all be searched.


<a id="mod-cc_views-dxf"></a>

## `cc_views::dxf`

<sub>`crates/cc_views/src/dxf.rs`</sub>

DXF export of drawings, for exchanging 2D views with other CAD programs.
The writer is self-contained and writes ASCII DXF R12 (AC1009), the
version every CAD program reads: lines as `LINE` with their dash
patterns as line types, opaque fills as `SOLID` triangles, and texts as
`TEXT` with their alignment. Each primitive goes to the layer the
caller names (the element's category); colors are the nearest
AutoCAD Color Index of the pen's color, so a plot style by color can give
the pens their weights (R12 has no line weights).

**Items:** [`DxfScale`](#cc_views-dxf-dxfscale) · [`aci`](#cc_views-dxf-aci) · [`layer_name`](#cc_views-dxf-layer_name) · [`default_layer`](#cc_views-dxf-default_layer) · [`DxfBlock`](#cc_views-dxf-dxfblock) · [`DxfInsert`](#cc_views-dxf-dxfinsert) · [`DxfBlocks`](#cc_views-dxf-dxfblocks) · [`to_dxf`](#cc_views-dxf-to_dxf) · [`to_dxf_with`](#cc_views-dxf-to_dxf_with) · [`to_dxf_clean`](#cc_views-dxf-to_dxf_clean)

<a id="cc_views-dxf-dxfscale"></a>

### struct `DxfScale`

```rust
pub struct DxfScale
```

How a drawing is written: coordinates are multiplied by `unit`; text
heights and dash lengths, in paper millimeters, by `paper`.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `unit: f64`
- `paper: f64`

**Methods**

- `pub fn model(scale: u32) -> Self`

  A view in meters drawn at 1:`scale`, written in millimeters at full size.

- `pub const PAPER: Self`

  A drawing already in paper millimeters (a sheet).


<a id="cc_views-dxf-aci"></a>

### fn `aci`

```rust
pub fn aci(c: [u8; 3]) -> u8
```

The nearest index color of `c` (7, black on white paper, for dark colors).

<a id="cc_views-dxf-layer_name"></a>

### fn `layer_name`

```rust
pub fn layer_name(name: &str) -> String
```

A layer name DXF R12 accepts: letters, digits, `$`, `-` and `_`, at
most 31 characters, upper case.

<a id="cc_views-dxf-default_layer"></a>

### fn `default_layer`

```rust
pub fn default_layer(prim: &Prim) -> &'static str
```

The layer of a primitive with no element: annotation lines, texts, or the rest.

<a id="cc_views-dxf-dxfblock"></a>

### struct `DxfBlock`

```rust
pub struct DxfBlock
```

A block definition: primitives in its own frame (drawing units, as the
drawing's), on layer 0, and the blocks it inserts.

**Traits:** `Debug`, `Clone`, `Default`

**Fields**

- `name: String`
- `prims: Vec<Prim>`
- `inserts: Vec<DxfInsert>`

<a id="cc_views-dxf-dxfinsert"></a>

### struct `DxfInsert`

```rust
pub struct DxfInsert
```

A block placed: its origin at `position` (drawing units), scaled by
`scale` along its own axes (a negative one mirrors), then turned
`rotation_deg` counter-clockwise.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `block: String`
- `position: DVec2`
- `rotation_deg: f64`
- `scale: DVec2`
- `layer: String`

<a id="cc_views-dxf-dxfblocks"></a>

### struct `DxfBlocks`

```rust
pub struct DxfBlocks
```

Blocks written with a drawing: their definitions, where the drawing
inserts them, and the elements they stand for (left out of the
drawing's own entities).

**Traits:** `Debug`, `Clone`, `Default`

**Fields**

- `blocks: Vec<DxfBlock>`
- `inserts: Vec<DxfInsert>`
- `skip: std::collections::BTreeSet<cc_core::ElementId>`

<a id="cc_views-dxf-to_dxf"></a>

### fn `to_dxf`

```rust
pub fn to_dxf(drawing: &Drawing2D, scale: DxfScale, layer: &dyn Fn(&Prim) -> String) -> Vec<u8>
```

The DXF R12 document of `drawing` (in code page 1252), scaled by
`scale`, each primitive on the layer `layer` names (sanitized with
`layer_name`).

<a id="cc_views-dxf-to_dxf_with"></a>

### fn `to_dxf_with`

```rust
pub fn to_dxf_with(drawing: &Drawing2D, scale: DxfScale, layer: &dyn Fn(&Prim) -> String, blocks: &DxfBlocks) -> Vec<u8>
```

`to_dxf` with `blocks`: their definitions in the BLOCKS section and
their inserts in the entities, in place of the primitives of the
elements in `blocks.skip`. Block names are sanitized like layer names.

<a id="cc_views-dxf-to_dxf_clean"></a>

### fn `to_dxf_clean`

```rust
pub fn to_dxf_clean(linework: &Linework, scale: DxfScale, layer: &dyn Fn(&Prim) -> String, blocks: &DxfBlocks) -> Vec<u8>
```

`to_dxf_with` for a drawing cleaned by `crate::linework::clean`:
its fills and pictures first, then its lines (a run of two points as a
`LINE`, a longer one as a `POLYLINE`, closed or not, on the layer it
names), then its texts. The primitives of the elements in `blocks.skip`
are left out.

<a id="mod-cc_views-export"></a>

## `cc_views::export`

<sub>`crates/cc_views/src/export.rs`</sub>

Vector export of drawings in paper millimeters (composed sheets) to SVG
and PDF. Both writers are self-contained. The PDF uses standard
Helvetica and, for lines with a character that has no byte in the
writer's WinAnsi table, embeds subsets of Inter and of the system's
fallback fonts (CJK, Lao) as composite fonts.

**Items:** [`to_svg`](#cc_views-export-to_svg) · [`to_pdf`](#cc_views-export-to_pdf) · [`line_image`](#cc_views-export-line_image) · [`MAX_PIXELS`](#cc_views-export-max_pixels) · [`embeddable`](#cc_views-export-embeddable) · [`pdf_refused_fonts`](#cc_views-export-pdf_refused_fonts) · [`pick_glyph`](#cc_views-export-pick_glyph) · [`view_on_paper`](#cc_views-export-view_on_paper) · [`view_on_pdf_paper`](#cc_views-export-view_on_pdf_paper) · [`to_png`](#cc_views-export-to_png)

<a id="cc_views-export-to_svg"></a>

### fn `to_svg`

```rust
pub fn to_svg(drawing: &Drawing2D, paper: DVec2) -> String
```

SVG document of `drawing` on a sheet of `paper` millimeters: its visible
linework (`crate::linework::for_paper`).

<a id="cc_views-export-to_pdf"></a>

### fn `to_pdf`

```rust
pub fn to_pdf(drawing: &Drawing2D, paper: DVec2) -> Vec<u8>
```

PDF document (one page) of `drawing` on a sheet of `paper` millimeters.

<a id="cc_views-export-line_image"></a>

### fn `line_image`

```rust
pub(crate) fn line_image(text: &str, fonts: &[skrifa::FontRef], height: u32) -> Option<crate::raster::Rgba>
```

`text` in `fonts` as an image `height` pixels high: white, with the
letters in its alpha. `None` when it would be empty.

<a id="cc_views-export-max_pixels"></a>

### const `MAX_PIXELS`

```rust
pub const MAX_PIXELS: u64
```

The largest raster export, in pixels (about 20000 x 5000, or an A0
sheet at 300 dpi).

<a id="cc_views-export-embeddable"></a>

### fn `embeddable`

```rust
pub(crate) fn embeddable(font: &skrifa::FontRef) -> bool
```

Whether `font` has TrueType outlines (what `subset` writes) and its
license allows embedding a subset (OS/2 `fsType`: not restricted, not
bitmap-only, subsetting allowed).

<a id="cc_views-export-pdf_refused_fonts"></a>

### fn `pdf_refused_fonts`

```rust
pub fn pdf_refused_fonts(drawing: &Drawing2D) -> Vec<String>
```

The families of `drawing` whose license does not let a PDF embed them:
`to_pdf` writes their texts in Inter.

<a id="cc_views-export-pick_glyph"></a>

### fn `pick_glyph`

```rust
pub(crate) fn pick_glyph(charmaps: &[skrifa::charmap::Charmap], c: char) -> (usize, skrifa::GlyphId)
```

The font (index in `charmaps`) and glyph of `c`: the first font that
has it, else the first font's missing-glyph box.

<a id="cc_views-export-view_on_paper"></a>

### fn `view_on_paper`

```rust
pub fn view_on_paper(drawing: &Drawing2D, scale: u32, margin: f64) -> (Drawing2D, DVec2)
```

A view's drawing (meters, drawn at 1:`scale`; text sizes in paper
millimeters) laid out on paper: the drawing in millimeters with `margin`
around it, and the paper size.

<a id="cc_views-export-view_on_pdf_paper"></a>

### fn `view_on_pdf_paper`

```rust
pub fn view_on_pdf_paper(drawing: &Drawing2D, scale: u32, margin: f64) -> (Drawing2D, DVec2)
```

Lay out a standalone PDF view, including the extents of embedded text.

<a id="cc_views-export-to_png"></a>

### fn `to_png`

```rust
pub fn to_png(drawing: &Drawing2D, paper: DVec2, dpi: f64) -> Result<Vec<u8>, String>
```

PNG image of `drawing` on a sheet of `paper` millimeters at `dpi` dots
per inch, on white; text is drawn as outlines of Inter (embedded), with
the system's fallback fonts (`fonts::fallbacks`: CJK, Lao, Thai) for the
characters Inter lacks.

<a id="mod-cc_views-fine_openings"></a>

## `cc_views::fine_openings`

<sub>`crates/cc_views/src/fine_openings.rs`</sub>

Doors and windows in plans at the Fine detail level (issue 588): drawn
from the pieces of their components instead of the category's symbol.
The pieces the plan cuts are drawn where they stand in the wall (jambs,
casings, sashes and panes, each frame piece in its material's cut
pattern, panes in thin lines), the pieces below the cut in projection
(sill boards, thresholds); a door's leaves (the pieces cut between the
ends of the opening) are drawn open, square to the wall, turned about
their hinge on their face on the side the door opens to, with the arc
their free edge runs back to the closed position. Windows keep their
dashed swings (drawn by the caller).

**Items:** [`Swing`](#cc_views-fine_openings-swing) · [`draw`](#cc_views-fine_openings-draw)

<a id="cc_views-fine_openings-swing"></a>

### struct `Swing`

```rust
pub(crate) struct Swing<'a>
```

How a door's leaves open: the hinges of its operation (as
`cc_core::DoorOperation::hinges`, with the hand flip applied) and the
side of the wall it opens to (+1 along the wall's normal).

**Fields**

- `hinges: &'a [(f64, f64)]`
- `flip_hand: bool`
- `side: f64`

<a id="cc_views-fine_openings-draw"></a>

### fn `draw`

```rust
pub(crate) fn draw(d: &mut Drawing2D, project: &Project, geom: &ModelGeometry, (g, o, e): (&WallGeom, &Opening, &Element), swing: Option<Swing>, (cut_z, scale): (f64, u32)) -> bool
```

Draws the door or window `e` in opening `o` of wall `g` from its pieces;
`swing` for a door. Returns false, having drawn nothing, when the plan
cuts none of its pieces (the caller then draws the symbol).

<a id="mod-cc_views-fonts"></a>

## `cc_views::fonts`

<sub>`crates/cc_views/src/fonts.rs`</sub>

Fallback fonts for the scripts Inter lacks (Chinese, Japanese, Korean,
Lao, Thai), found among the fonts operating systems usually ship (and
Noto Sans Lao where it is installed, which goes first) and read once.
Nothing is bundled, so a system without them shows missing glyphs as
boxes, as before.

**Items:** [`FontFile`](#cc_views-fonts-fontfile) · [`cjk`](#cc_views-fonts-cjk) · [`lao`](#cc_views-fonts-lao) · [`thai`](#cc_views-fonts-thai) · [`fallbacks`](#cc_views-fonts-fallbacks) · [`load`](#cc_views-fonts-load)

<a id="cc_views-fonts-fontfile"></a>

### struct `FontFile`

```rust
pub struct FontFile
```

A font file and the face to use in it (collections hold several).

**Fields**

- `data: Vec<u8>`
- `index: u32`

**Methods**

- `pub fn font_ref(&self) -> Option<skrifa::FontRef<'_>>`

<a id="cc_views-fonts-cjk"></a>

### fn `cjk`

```rust
pub fn cjk() -> &'static [FontFile]
```

The system's CJK fonts in fallback order (empty when there is none).

<a id="cc_views-fonts-lao"></a>

### fn `lao`

```rust
pub fn lao() -> &'static [FontFile]
```

The system's Lao font (empty when there is none).

<a id="cc_views-fonts-thai"></a>

### fn `thai`

```rust
pub fn thai() -> &'static [FontFile]
```

The system's Thai font: none when there is none, or when the Lao font
has the Thai letters too (Leelawadee UI has both).

<a id="cc_views-fonts-fallbacks"></a>

### fn `fallbacks`

```rust
pub fn fallbacks() -> impl Iterator<Item = &'static FontFile>
```

Every fallback font, in order: CJK, then Lao, then Thai.

<a id="cc_views-fonts-load"></a>

### fn `load`

```rust
pub(crate) fn load(path: &Path, index: u32) -> Option<FontFile>
```

<a id="mod-cc_views-format"></a>

## `cc_views::format`

<sub>`crates/cc_views/src/format.rs`</sub>

Number formatting for drawings, schedules and the interface.
Quantities follow the project units (`cc_core::Units`), set by the
application with `set_units`; with the default number style the
decimal symbol follows the interface language (`set_decimal_comma`).
Unit symbols use the active notation (`set_russian_unit_symbols`).
The `*_with` functions take the project units and decimal symbol
explicitly (used by tests and previews).

**Items:** [`set_decimal_comma`](#cc_views-format-set_decimal_comma) · [`set_russian_unit_symbols`](#cc_views-format-set_russian_unit_symbols) · [`russian_unit_symbols`](#cc_views-format-russian_unit_symbols) · [`unit_symbol`](#cc_views-format-unit_symbol) · [`set_units`](#cc_views-format-set_units) · [`current`](#cc_views-format-current) · [`number_with`](#cc_views-format-number_with) · [`length_number_with`](#cc_views-format-length_number_with) · [`length_with`](#cc_views-format-length_with) · [`length_unit_with`](#cc_views-format-length_unit_with) · [`inch_size_with`](#cc_views-format-inch_size_with) · [`MetricSize`](#cc_views-format-metricsize) · [`size_with`](#cc_views-format-size_with) · [`POUND`](#cc_views-format-pound) · [`Quantity`](#cc_views-format-quantity) · [`quantity_with`](#cc_views-format-quantity_with) · [`area_with`](#cc_views-format-area_with) · [`volume_with`](#cc_views-format-volume_with) · [`angle_with`](#cc_views-format-angle_with) · [`slope_with`](#cc_views-format-slope_with) · [`parse_area_with`](#cc_views-format-parse_area_with) · [`parse_volume_with`](#cc_views-format-parse_volume_with) · [`parse_slope_with`](#cc_views-format-parse_slope_with) · [`money_with`](#cc_views-format-money_with) · [`scale_with`](#cc_views-format-scale_with) · [`paper_with`](#cc_views-format-paper_with) · [`paper_weight_with`](#cc_views-format-paper_weight_with) · [`parse_paper_with`](#cc_views-format-parse_paper_with) · [`parse_number`](#cc_views-format-parse_number) · [`parse_length_with`](#cc_views-format-parse_length_with) · [`parse_size_with`](#cc_views-format-parse_size_with) · [`number`](#cc_views-format-number) · [`meters`](#cc_views-format-meters) · [`length`](#cc_views-format-length) · [`imperial`](#cc_views-format-imperial) · [`bar_length`](#cc_views-format-bar_length) · [`trimmed`](#cc_views-format-trimmed) · [`bar_diameter`](#cc_views-format-bar_diameter) · [`bar_size`](#cc_views-format-bar_size) · [`scale`](#cc_views-format-scale) · [`inch_size`](#cc_views-format-inch_size) · [`size`](#cc_views-format-size) · [`quantity`](#cc_views-format-quantity) · [`system`](#cc_views-format-system) · [`parse_size`](#cc_views-format-parse_size) · [`parse_slope`](#cc_views-format-parse_slope) · [`area`](#cc_views-format-area) · [`volume`](#cc_views-format-volume) · [`angle`](#cc_views-format-angle) · [`slope`](#cc_views-format-slope) · [`money`](#cc_views-format-money) · [`parse_length`](#cc_views-format-parse_length) · [`paper`](#cc_views-format-paper) · [`paper_weight`](#cc_views-format-paper_weight) · [`parse_paper`](#cc_views-format-parse_paper) · [`elevation`](#cc_views-format-elevation)

<a id="cc_views-format-set_decimal_comma"></a>

### fn `set_decimal_comma`

```rust
pub fn set_decimal_comma(comma: bool)
```

Use `,` (true) or `.` (false) as the decimal separator of the language.

<a id="cc_views-format-set_russian_unit_symbols"></a>

### fn `set_russian_unit_symbols`

```rust
pub fn set_russian_unit_symbols(enabled: bool)
```

Use Russian unit symbols in human-readable quantities.

<a id="cc_views-format-russian_unit_symbols"></a>

### fn `russian_unit_symbols`

```rust
pub(crate) fn russian_unit_symbols() -> bool
```

<a id="cc_views-format-unit_symbol"></a>

### fn `unit_symbol`

```rust
pub fn unit_symbol(symbol: &str) -> &str
```

The symbol of a displayed unit in the active language.

<a id="cc_views-format-set_units"></a>

### fn `set_units`

```rust
pub fn set_units(units: &Units)
```

Display quantities with `units` from now on.

<a id="cc_views-format-current"></a>

### fn `current`

```rust
pub fn current() -> (Units, bool)
```

The current units and language decimal symbol.

<a id="cc_views-format-number_with"></a>

### fn `number_with`

```rust
pub fn number_with(units: &Units, comma: bool, value: f64, decimals: usize) -> String
```

`value` with `decimals` places, the style's decimal symbol and grouping.

<a id="cc_views-format-length_number_with"></a>

### fn `length_number_with`

```rust
pub fn length_number_with(units: &Units, comma: bool, meters: f64) -> String
```

A length's number in the length unit, without the unit symbol; feet
and inches and fractional inches carry their own marks.

<a id="cc_views-format-length_with"></a>

### fn `length_with`

```rust
pub fn length_with(units: &Units, comma: bool, meters: f64) -> String
```

Length in meters, in the length unit (symbol when the settings ask for it).

<a id="cc_views-format-length_unit_with"></a>

### fn `length_unit_with`

```rust
pub fn length_unit_with(units: &Units, comma: bool, meters: f64) -> String
```

Length always with its unit symbol (property fields, labels).

<a id="cc_views-format-inch_size_with"></a>

### fn `inch_size_with`

```rust
pub fn inch_size_with(units: &Units, comma: bool, meters: f64) -> String
```

A small size (a section's side, a diameter, a layer) in inches, without
feet, with the inch mark: a fraction at the length precision (`1 1/4"`,
`5/16"`, `16"`; sixteenths when lengths are not in fractional inches),
or the length's decimals when lengths are in decimal feet or inches
(`1.25"`).

<a id="cc_views-format-metricsize"></a>

### enum `MetricSize`

```rust
pub enum MetricSize
```

How `size_with` writes a small size in metric projects: each place
keeps the form it always had there.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Length`

  A length with its unit symbol (see `length_unit_with`): `0,20 m`.

- `Mm(usize)`

  Millimeters with this many decimals and the unit: `12,5 mm`.

- `MmNumber(usize)`

  Millimeters with this many decimals, no unit (tags): `200`.

- `Cm(usize)`

  Centimeters with this many decimals and the unit: `18,0 cm`.

- `CmNumber(usize)`

  Centimeters with this many decimals, no unit: `18,0`.

- `CmTag`

  Centimeters, whole or with one decimal, no unit (section tags): `15`.


<a id="cc_views-format-size_with"></a>

### fn `size_with`

```rust
pub fn size_with(units: &Units, comma: bool, meters: f64, metric: MetricSize) -> String
```

A small size (a section's side, a diameter, a layer, a riser): as
`metric` says in metric projects, in inches with the inch mark in
imperial ones (see `inch_size_with`).

<a id="cc_views-format-pound"></a>

### const `POUND`

```rust
pub const POUND: f64
```

Kilograms in a pound (exact, by definition).

<a id="cc_views-format-quantity"></a>

### enum `Quantity`

```rust
pub enum Quantity
```

A physical quantity stored in SI units: shown in them in metric
projects and in US customary units in imperial ones. Engine commands
and files keep the SI value; only the text changes.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Mass`

  Kilograms; pounds.

- `LinearMass`

  Kilograms per meter; pounds per foot.

- `AreaMass`

  Kilograms per square meter; pounds per square foot.

- `Density`

  Kilograms per cubic meter; pounds per cubic foot.

- `Stress`

  Megapascals; kips per square inch.

- `Flow`

  Liters per second; US gallons per minute.


**Methods**

- `pub fn per_si(self, system: cc_core::MeasurementSystem) -> f64`

  Displayed units per SI unit in `system`.

- `pub fn symbol(self, system: cc_core::MeasurementSystem) -> &'static str`

  The unit's symbol in `system`.


<a id="cc_views-format-quantity_with"></a>

### fn `quantity_with`

```rust
pub fn quantity_with(units: &Units, comma: bool, q: Quantity, si: f64, decimals: usize) -> String
```

`si` (a `Quantity` in SI units) in the units' system, with `decimals`
places and its symbol: `12,50 kg`, `27.56 lb`.

<a id="cc_views-format-area_with"></a>

### fn `area_with`

```rust
pub fn area_with(units: &Units, comma: bool, square_meters: f64) -> String
```

<a id="cc_views-format-volume_with"></a>

### fn `volume_with`

```rust
pub fn volume_with(units: &Units, comma: bool, cubic_meters: f64) -> String
```

<a id="cc_views-format-angle_with"></a>

### fn `angle_with`

```rust
pub fn angle_with(units: &Units, comma: bool, degrees: f64) -> String
```

<a id="cc_views-format-slope_with"></a>

### fn `slope_with`

```rust
pub fn slope_with(units: &Units, comma: bool, slope: f64) -> String
```

Slope given as rise over run: `8,3 %`, `4,76°`, or the rise per 12 of
run (`6:12`, `4.5:12`; trailing zeros dropped).

<a id="cc_views-format-parse_area_with"></a>

### fn `parse_area_with`

```rust
pub fn parse_area_with(units: &Units, text: &str) -> Option<f64>
```

Parse an area typed in `units`: a number in the project's area unit, or
with an area symbol (`m²`, `cm²`, `ft²`, `in²`) overriding it. Returns
square metres.

<a id="cc_views-format-parse_volume_with"></a>

### fn `parse_volume_with`

```rust
pub fn parse_volume_with(units: &Units, text: &str) -> Option<f64>
```

Parse a volume typed in `units`: a number in the project's volume unit,
or with a volume symbol (`m³`, `ft³`…) overriding it. Returns cubic
metres.

<a id="cc_views-format-parse_slope_with"></a>

### fn `parse_slope_with`

```rust
pub fn parse_slope_with(units: &Units, text: &str) -> Option<f64>
```

Parse a slope as rise over run: a number in the slope unit (percent,
degrees, or the rise per 12 of run), or with its unit typed: `8.3 %`,
`5°`, a ratio `6:12` or `6/12` (`1 1/2:12` too). `None` for anything
else, and for 90° or more.

<a id="cc_views-format-money_with"></a>

### fn `money_with`

```rust
pub fn money_with(units: &Units, comma: bool, amount: f64) -> String
```

<a id="cc_views-format-scale_with"></a>

### fn `scale_with`

```rust
pub fn scale_with(units: &Units, n: u32) -> String
```

The scale 1:`n` as a project with `units` writes it (`1/4" = 1'-0"` in
imperial projects, else `1:n`; see `cc_core::scale::label`).

<a id="cc_views-format-paper_with"></a>

### fn `paper_with`

```rust
pub fn paper_with(units: &Units, comma: bool, mm: f64) -> String
```

A size on paper (text heights, bubbles, gaps, sheet sides), stored in
millimeters, with its unit: `2,5 mm` in metric projects; in imperial
ones inches as a fraction to 1/64 (`3/32"`, `1 1/2"`, `17"`), or with
three decimals when the size is not on a 1/64 step (`0.098"`).

<a id="cc_views-format-paper_weight_with"></a>

### fn `paper_weight_with`

```rust
pub fn paper_weight_with(units: &Units, comma: bool, mm: f64) -> String
```

A pen weight on paper, stored in millimeters: `0,25 mm` in metric
projects, decimal inches in imperial ones (`0.010"`).

<a id="cc_views-format-parse_paper_with"></a>

### fn `parse_paper_with`

```rust
pub fn parse_paper_with(units: &Units, text: &str) -> Option<f64>
```

Parse a size on paper, in millimeters: a bare number is millimeters in
metric projects and inches in imperial ones. A suffix (`mm`, `cm`, `in`,
their Russian spellings, or `"`) overrides the unit. Fractions and mixed
numbers are read (`3/32`, `1 1/2"`); `None` for anything else.

<a id="cc_views-format-parse_number"></a>

### fn `parse_number`

```rust
pub fn parse_number(text: &str) -> Option<f64>
```

Parse a number typed with either decimal symbol and optional grouping.

<a id="cc_views-format-parse_length_with"></a>

### fn `parse_length_with`

```rust
pub fn parse_length_with(units: &Units, text: &str) -> Option<f64>
```

Parse a length typed in the length unit (a trailing Latin or Russian
unit symbol, or feet and inch marks, override it).

<a id="cc_views-format-parse_size_with"></a>

### fn `parse_size_with`

```rust
pub fn parse_size_with(units: &Units, text: &str) -> Option<f64>
```

Parse a small size (see `size_with`) typed in a project of `units`:
in imperial projects a bare number is inches (`3/4`, `1 1/2`, `6`);
otherwise, and with feet or a unit typed, as `parse_length_with`.

<a id="cc_views-format-number"></a>

### fn `number`

```rust
pub fn number(value: f64, decimals: usize) -> String
```

Plain number with the current decimal symbol and grouping.

<a id="cc_views-format-meters"></a>

### fn `meters`

```rust
pub fn meters(value: f64) -> String
```

Length in the project's length unit (dimensions, tags, schedules).

<a id="cc_views-format-length"></a>

### fn `length`

```rust
pub fn length(value: f64) -> String
```

Length with its unit symbol.

<a id="cc_views-format-imperial"></a>

### fn `imperial`

```rust
pub fn imperial() -> bool
```

Whether lengths are shown in US customary units.

<a id="cc_views-format-bar_length"></a>

### fn `bar_length`

```rust
pub fn bar_length(meters: f64) -> String
```

A bar's length (or a leg's, a radius, a spacing) as bending schedules
and bar tags write it: whole centimeters without the unit in metric
projects, the project's length format in imperial ones.

<a id="cc_views-format-trimmed"></a>

### fn `trimmed`

```rust
pub fn trimmed(value: f64, decimals: usize) -> String
```

A number with up to `decimals` places, trailing zeros dropped (12.5, 10).

<a id="cc_views-format-bar_diameter"></a>

### fn `bar_diameter`

```rust
pub fn bar_diameter(meters: f64) -> String
```

A bar diameter as bar tags write it: `Ø12.5` (millimeters), `Ø1/2"` in imperial projects.

<a id="cc_views-format-bar_size"></a>

### fn `bar_size`

```rust
pub fn bar_size(meters: f64) -> String
```

A bar diameter as schedules write it: `12,5 mm` (or `12.5 mm` with
`Units::diameter_point`), `1/2"` in imperial projects.

<a id="cc_views-format-scale"></a>

### fn `scale`

```rust
pub fn scale(n: u32) -> String
```

The scale 1:`n` in the current units (see `scale_with`).

<a id="cc_views-format-inch_size"></a>

### fn `inch_size`

```rust
pub fn inch_size(meters: f64) -> String
```

A small size in inches with the inch mark (see `inch_size_with`).

<a id="cc_views-format-size"></a>

### fn `size`

```rust
pub fn size(meters: f64, metric: MetricSize) -> String
```

A small size in the current units (see `size_with`).

<a id="cc_views-format-quantity"></a>

### fn `quantity`

```rust
pub fn quantity(q: Quantity, si: f64, decimals: usize) -> String
```

A physical quantity in the current units (see `quantity_with`).

<a id="cc_views-format-system"></a>

### fn `system`

```rust
pub fn system() -> cc_core::MeasurementSystem
```

The measurement system of the current units.

<a id="cc_views-format-parse_size"></a>

### fn `parse_size`

```rust
pub fn parse_size(text: &str) -> Option<f64>
```

Parse a small size in the current units (see `parse_size_with`).

<a id="cc_views-format-parse_slope"></a>

### fn `parse_slope`

```rust
pub fn parse_slope(text: &str) -> Option<f64>
```

Parse a slope in the current units (see `parse_slope_with`).

<a id="cc_views-format-area"></a>

### fn `area`

```rust
pub fn area(value: f64) -> String
```

<a id="cc_views-format-volume"></a>

### fn `volume`

```rust
pub fn volume(value: f64) -> String
```

<a id="cc_views-format-angle"></a>

### fn `angle`

```rust
pub fn angle(degrees: f64) -> String
```

<a id="cc_views-format-slope"></a>

### fn `slope`

```rust
pub fn slope(value: f64) -> String
```

<a id="cc_views-format-money"></a>

### fn `money`

```rust
pub fn money(value: f64) -> String
```

<a id="cc_views-format-parse_length"></a>

### fn `parse_length`

```rust
pub fn parse_length(text: &str) -> Option<f64>
```

<a id="cc_views-format-paper"></a>

### fn `paper`

```rust
pub fn paper(mm: f64) -> String
```

A size on paper in the current units (see `paper_with`).

<a id="cc_views-format-paper_weight"></a>

### fn `paper_weight`

```rust
pub fn paper_weight(mm: f64) -> String
```

A pen weight in the current units (see `paper_weight_with`).

<a id="cc_views-format-parse_paper"></a>

### fn `parse_paper`

```rust
pub fn parse_paper(text: &str) -> Option<f64>
```

Parse a size on paper in the current units (see `parse_paper_with`).

<a id="cc_views-format-elevation"></a>

### fn `elevation`

```rust
pub fn elevation(value: f64) -> String
```

Level elevation with an explicit sign, e.g. `+3,00`.

<a id="mod-cc_views-graphics"></a>

## `cc_views::graphics`

<sub>`crates/cc_views/src/graphics.rs`</sub>

View graphics applied to drawings: hidden categories, filters and
elements leave the drawing, as do elements the view's phase and phase
filter leave out, and the resolved overrides change the pens of lines and
the colors and patterns of fills (see `cc_core::graphics` and
`cc_core::phase`).

**Items:** [`filter_matches`](#cc_views-graphics-filter_matches) · [`filter_elements`](#cc_views-graphics-filter_elements) · [`PhaseView`](#cc_views-graphics-phaseview) · [`Resolver`](#cc_views-graphics-resolver) · [`apply`](#cc_views-graphics-apply)

<a id="cc_views-graphics-filter_matches"></a>

### fn `filter_matches`

```rust
pub fn filter_matches(project: &Project, geom: &ModelGeometry, filter: &ViewFilter, e: &Element) -> bool
```

Whether `filter` matches the element `e`.

<a id="cc_views-graphics-filter_elements"></a>

### fn `filter_elements`

```rust
pub fn filter_elements(project: &Project, geom: &ModelGeometry, filter: &ViewFilter) -> Vec<ElementId>
```

The elements `filter` matches, in id order.

<a id="cc_views-graphics-phaseview"></a>

### struct `PhaseView`

```rust
pub struct PhaseView<'a>
```

A view's phase (an index into the project's phases) and phase filter.

**Traits:** `Debug`, `Clone`, `Copy`

**Fields**

- `index: usize`
- `filter: Option<&'a PhaseFilter>`

**Methods**

- `pub fn of(project: &'a Project, view: &View) -> Option<Self>`

  The phase of `view`, or `None` for views without one (legends,
  sheets, diagrams) or projects without phases.

- `pub fn style(&self, project: &Project, e: &Element) -> Option<GraphicOverride>`

  The phase overrides of `e` in the view, or `None` when the view
  does not show it (absent from the phase, or a status the filter does
  not display).

- `pub fn shows(&self, project: &Project, e: &Element) -> bool`

  Whether the view shows `e`.


<a id="cc_views-graphics-resolver"></a>

### struct `Resolver`

```rust
pub struct Resolver<'a>
```

Resolves the graphics of elements in one view (cached per element).

*Some fields are private.*

**Methods**

- `pub fn new(project: &'a Project, geom: &'a ModelGeometry, view: &'a View, temporary: Option<&'a TemporaryVisibility>) -> Self`
- `pub fn is_trivial(&self) -> bool`

  Whether the view draws everything as generated.

- `pub fn style(&mut self, id: ElementId) -> Option<GraphicOverride>`

  The overrides of an element, or `None` when it is hidden. Ids that
  are not elements are drawn as they are.

- `pub fn style_split(&mut self, id: ElementId) -> Option<(GraphicOverride, CategoryGraphics)>`

  `Self::style` in two parts: the element's own override, filters
  and phase, and its category's graphics (with its layers' lines).


<a id="cc_views-graphics-apply"></a>

### fn `apply`

```rust
pub fn apply(d: &mut Drawing2D, resolver: &mut Resolver, scale: u32)
```

Apply the view's graphics to a generated drawing at `1:scale`.

<a id="mod-cc_views-hatch"></a>

## `cc_views::hatch`

<sub>`crates/cc_views/src/hatch.rs`</sub>

Hatch patterns: the line work of a material `Pattern` clipped to a
polygon. Lines are anchored to the drawing origin so neighbouring
regions line up; `spacing` is the pattern's base spacing in drawing
units (callers derive it from paper millimeters and the view scale).
A region is always hatched all over. One whose pattern would pass the
limits (`MAX_SEGMENTS`, `MAX_WORK`) is hatched coarser (the pattern
scaled up, uniformly over the whole region) until it fits; a pattern is
never cut off part-way through the region.

**Items:** [`MAX_SEGMENTS`](#cc_views-hatch-max_segments) · [`MAX_WORK`](#cc_views-hatch-max_work) · [`hatch`](#cc_views-hatch-hatch) · [`hatch_with_holes`](#cc_views-hatch-hatch_with_holes) · [`MIN_PAPER_SPACING`](#cc_views-hatch-min_paper_spacing) · [`paper_unit`](#cc_views-hatch-paper_unit) · [`custom_unit`](#cc_views-hatch-custom_unit) · [`hatch_in`](#cc_views-hatch-hatch_in) · [`hatch_with_holes_in`](#cc_views-hatch-hatch_with_holes_in) · [`hatch_custom`](#cc_views-hatch-hatch_custom)

<a id="cc_views-hatch-max_segments"></a>

### const `MAX_SEGMENTS`

```rust
pub const MAX_SEGMENTS: usize
```

Most segments the pattern of one region may produce.

<a id="cc_views-hatch-max_work"></a>

### const `MAX_WORK`

```rust
pub const MAX_WORK: usize
```

Most units of work (pattern lines, cells, dash steps) walked for one region.

<a id="cc_views-hatch-hatch"></a>

### fn `hatch`

```rust
pub fn hatch(pattern: Pattern, poly: &[DVec2], spacing: f64) -> Vec<(DVec2, DVec2)>
```

Segments of `pattern` inside `poly`. `Solid` and `None` give no lines
(solid patterns are filled by the caller).

<a id="cc_views-hatch-hatch_with_holes"></a>

### fn `hatch_with_holes`

```rust
pub fn hatch_with_holes(pattern: Pattern, poly: &[DVec2], holes: &[Vec<DVec2>], spacing: f64) -> Vec<(DVec2, DVec2)>
```

Segments of `pattern` inside `poly` and outside each of `holes`.

<a id="cc_views-hatch-min_paper_spacing"></a>

### const `MIN_PAPER_SPACING`

```rust
pub const MIN_PAPER_SPACING: f64
```

Families whose lines would print closer than this are left out
(they would print as a gray blot), paper millimeters.

<a id="cc_views-hatch-paper_unit"></a>

### fn `paper_unit`

```rust
pub fn paper_unit(spacing: f64) -> f64
```

Drawing units per paper millimeter for a hatch `spacing` (see `crate::cut::spacing`).

<a id="cc_views-hatch-custom_unit"></a>

### fn `custom_unit`

```rust
pub fn custom_unit(fp: &FillPattern, spacing: f64) -> f64
```

Drawing units per millimeter of `fp`'s definition, with its scale: paper
millimeters for drafting patterns, real ones (drawings in meters) for
model patterns.

<a id="cc_views-hatch-hatch_in"></a>

### fn `hatch_in`

```rust
pub fn hatch_in(patterns: &FillPatterns, pattern: Pattern, poly: &[DVec2], spacing: f64) -> Vec<(DVec2, DVec2)>
```

Segments of `pattern` (built-in, or one of `patterns`) inside `poly`;
a custom pattern that is gone gives none.

<a id="cc_views-hatch-hatch_with_holes_in"></a>

### fn `hatch_with_holes_in`

```rust
pub fn hatch_with_holes_in(patterns: &FillPatterns, pattern: Pattern, poly: &[DVec2], holes: &[Vec<DVec2>], spacing: f64) -> Vec<(DVec2, DVec2)>
```

`hatch_in` outside each of `holes`.

<a id="cc_views-hatch-hatch_custom"></a>

### fn `hatch_custom`

```rust
pub fn hatch_custom(fp: &FillPattern, poly: &[DVec2], unit: f64, paper: f64) -> Vec<(DVec2, DVec2)>
```

The line families of `fp` inside `poly`, its lengths at `unit` drawing
units per millimeter (scale included), `paper` drawing units per paper
millimeter (too dense families are left out; dots are drawn as short
strokes). Lines are anchored to the drawing origin, so neighbouring
regions line up. A pattern too fine for the limits is drawn at a larger
`unit`, over the whole region.

<a id="mod-cc_views-interior"></a>

## `cc_views::interior`

<sub>`crates/cc_views/src/interior.rs`</sub>

Interior elevations (see `cc_core::interior`): where a view of a
marker's side looks and how it is cropped, worked out from the space
closed by walls around the marker each time the view is drawn.
The view looks from the marker along its side's direction, through the
space up to the far wall's outer face. Across, it keeps the space's
extent (the side walls' inner faces); up, from the level to the
underside of what covers the space above the marker (a ceiling, the
floor above or a roof), else the room's height, else the level above.
With the view's `surroundings` that crop takes in the walls, floor and
ceiling cut around the space too.

**Items:** [`Resolved`](#cc_views-interior-resolved) · [`frame`](#cc_views-interior-frame) · [`Unresolved`](#cc_views-interior-unresolved) · [`resolve`](#cc_views-interior-resolve) · [`try_resolve`](#cc_views-interior-try_resolve) · [`WallFace`](#cc_views-interior-wallface) · [`MAX_WALL_FACES`](#cc_views-interior-max_wall_faces) · [`space_walls`](#cc_views-interior-space_walls) · [`wall_faces`](#cc_views-interior-wall_faces) · [`min_length`](#cc_views-interior-min_length) · [`MARKER_RADIUS_MM`](#cc_views-interior-marker_radius_mm) · [`LABEL_SIZE_MM`](#cc_views-interior-label_size_mm) · [`marks`](#cc_views-interior-marks) · [`arrow_at`](#cc_views-interior-arrow_at)

<a id="cc_views-interior-resolved"></a>

### struct `Resolved`

```rust
pub struct Resolved
```

How an interior elevation is drawn: its frame and its crop.

**Traits:** `Debug`, `Clone`

**Fields**

- `frame: Frame`
- `crop: Option<CropBox>`

  The crop of the drawing (the space's, with its surroundings when
  the view takes them in, or the one drawn on the view).

- `space: Option<CropBox>`

  With automatic extents, the space itself: from its floor to its
  ceiling, across its inner faces.


<a id="cc_views-interior-frame"></a>

### fn `frame`

```rust
pub fn frame(view: &View) -> Option<Frame>
```

The frame of an interior elevation without the space: it looks from its
origin along its direction (no depth or width limits). `None` for other views.

<a id="cc_views-interior-unresolved"></a>

### enum `Unresolved`

```rust
pub enum Unresolved
```

Why an interior elevation has nothing to draw now.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `NoMarker`

  Not an interior elevation, or its marker is gone.

- `NoSpace`

  No walls close a space around the marker.

- `WallGone`

  The view's wall is not one of the walls of the marker's space (or
  not on the face the view shows).


**Methods**

- `pub fn key(self) -> &'static str`

  The message the view draws instead (an i18n key).


<a id="cc_views-interior-resolve"></a>

### fn `resolve`

```rust
pub fn resolve(project: &Project, geom: &ModelGeometry, view: &View) -> Option<Resolved>
```

`try_resolve`, without the reason.

<a id="cc_views-interior-try_resolve"></a>

### fn `try_resolve`

```rust
pub fn try_resolve(project: &Project, geom: &ModelGeometry, view: &View) -> Result<Resolved, Unresolved>
```

How `view` (an interior elevation) is drawn now, or why it is not.
A side's view keeps the whole space across and looks to its far end; a
wall's view keeps the stretch of the boundary on the face it shows and
looks to the wall's other face.

<a id="cc_views-interior-wallface"></a>

### struct `WallFace`

```rust
pub struct WallFace
```

A wall a marker in walls mode can show: the face of it that bounds the
space, how much of that face lies along the space and its middle there.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `wall: cc_core::ElementId`
- `left: bool`

  The wall's left face (see `Project::wall_face_is_left`), else its right one.

- `length: f64`
- `mid: DVec2`

<a id="cc_views-interior-max_wall_faces"></a>

### const `MAX_WALL_FACES`

```rust
pub const MAX_WALL_FACES: usize
```

Most walls a marker lists.

<a id="cc_views-interior-space_walls"></a>

### fn `space_walls`

```rust
pub fn space_walls(project: &Project, geom: &ModelGeometry, level: cc_core::LevelId, marker: &cc_core::interior::InteriorMarker, phase: Option<cc_core::PhaseId>) -> Vec<WallFace>
```

Every wall of the space around `marker` (an element on `level`) in
`phase` (unknown: the last one), whatever its length: of a wall bounding
the space on both faces (a fin standing into it), the face with more of
it along the space. Clockwise from north as seen from the marker (by the
middle of each wall's stretch). Empty where no walls close a space.

<a id="cc_views-interior-wall_faces"></a>

### fn `wall_faces`

```rust
pub fn wall_faces(project: &Project, geom: &ModelGeometry, level: cc_core::LevelId, marker: &cc_core::interior::InteriorMarker, phase: Option<cc_core::PhaseId>) -> Vec<WallFace>
```

The walls `space_walls` gives that the marker's walls mode can show:
those with at least the mode's `min_length` along the space (the default
one in directions mode).

<a id="cc_views-interior-min_length"></a>

### fn `min_length`

```rust
pub fn min_length(marker: &cc_core::interior::InteriorMarker) -> f64
```

The least length along the space a wall needs for `marker` to show it.

<a id="cc_views-interior-marker_radius_mm"></a>

### const `MARKER_RADIUS_MM`

```rust
pub const MARKER_RADIUS_MM: f64
```

Radius of a marker's circle on paper, millimeters.

<a id="cc_views-interior-label_size_mm"></a>

### const `LABEL_SIZE_MM`

```rust
pub const LABEL_SIZE_MM: f64
```

Height of the labels of its views on paper, millimeters.

<a id="cc_views-interior-marks"></a>

### fn `marks`

```rust
pub(crate) fn marks(d: &mut crate::Drawing2D, project: &Project, geom: &ModelGeometry, level: cc_core::LevelId, scale: u32)
```

The interior elevation markers on `level` in a plan at 1:`scale`: a
circle (the marker, to pick and move) and, for each of its views, an
arrow pointing at the wall it shows (filled or outlined, as the marker
says), labelled with the view's number or letter (its drawing number
once on a sheet). A side's arrow stands out of the circle and its label
is inside the circle behind it; a wall's arrow stands where its view is
cut, in front of the middle of the wall's stretch of the space (in the
view's phase), its label behind it. Labels never lie on an arrow.

<a id="cc_views-interior-arrow_at"></a>

### fn `arrow_at`

```rust
pub fn arrow_at(base: DVec2, look: DVec2, half: f64, length: f64) -> [DVec2; 3]
```

The triangle of an arrow from `base` (`half` to each side of it) to its
tip `length` along `look`.

<a id="mod-cc_views-joins"></a>

## `cc_views::joins`

<sub>`crates/cc_views/src/joins.rs`</sub>

Joined geometry in cut views (plans and sections): the outline of the
element that is cut stops where the cutting element begins, the cutting
element is painted over it, and when both are cut in the same material
the line between them goes, so they read as one piece.

**Items:** [`merge`](#cc_views-joins-merge)

<a id="cc_views-joins-merge"></a>

### fn `merge`

```rust
pub(crate) fn merge(project: &Project, d: &mut Drawing2D)
```

Merge the cut regions of joined elements drawn in `d`.
Only the cut is merged: what an elevation, a section or a 3D view shows
of the elements beyond the cut plane (their faces, painted far to near)
keeps its place, so a joined beam seen beyond a section's cut is not
painted over what stands in front of it (#674).

<a id="mod-cc_views-legend"></a>

## `cc_views::legend`

<sub>`crates/cc_views/src/legend.rs`</sub>

**Items:** [`legend`](#cc_views-legend-legend)

<a id="cc_views-legend-legend"></a>

### fn `legend`

```rust
pub fn legend(project: &Project, types: &[ElementTypeId], scale: u32) -> Drawing2D
```

Legend: one row per type with a 2D symbol and its name.
Rows are spaced in paper units so the legend reads the same at any scale.

<a id="mod-cc_views-level_heads"></a>

## `cc_views::level_heads`

<sub>`crates/cc_views/src/level_heads.rs`</sub>

The levels of an elevation or a section: a line across the drawing per
level with a head (a triangle down to the line, the level's name above
and its elevation below) at the ends the view asks for. The view's
graphics hide them by category (`Category::Level`) or one by one
(`cc_core::level_head::LevelHead::hidden`) and give them the category's
projection lines; `Drawing2D::levels` keeps where each was drawn, so
the app picks and moves them.

**Items:** [`draw`](#cc_views-level_heads-draw)

<a id="cc_views-level_heads-draw"></a>

### fn `draw`

```rust
pub fn draw(d: &mut Drawing2D, project: &Project, view: &View, frame: &Frame)
```

Draw the levels of `view` (an elevation or a section seen through
`frame`) across what is drawn so far; before anything is modelled they
span the grids, or a few meters from the origin.

<a id="mod-cc_views-level_marks"></a>

## `cc_views::level_marks`

<sub>`crates/cc_views/src/level_marks.rs`</sub>

Level marks: the finished level above a shelf line and the raw level
under it, beside a symbol on the point measured. Plans draw a circle
with two filled quarters crossed by the shelf and a vertical line;
elevations and sections a triangle pointing down to the point on a stem
that the shelf crosses. Sizes are paper millimeters converted with the
view scale, like the other annotations.
Spot coordinates draw a cross on the point with the north coordinate
over the shelf and the east one under it; spot slopes an arrow through
the point down the slope, the slope written over it.

**Items:** [`texts`](#cc_views-level_marks-texts) · [`Spot`](#cc_views-level_marks-spot) · [`spot`](#cc_views-level_marks-spot) · [`level_marks`](#cc_views-level_marks-level_marks)

<a id="cc_views-level_marks-texts"></a>

### fn `texts`

```rust
pub fn texts(project: &Project, geom: Option<&ModelGeometry>, view: &View, mark: &LevelMark, data: &TypeData) -> Option<Vec<String>>
```

The texts a mark writes: the finished level, then the raw one when it
has one, each with its sign, the type's datum added, and its suffix.

<a id="cc_views-level_marks-spot"></a>

### struct `Spot`

```rust
pub struct Spot
```

What a spot dimension writes, and the plan direction down the slope of a spot slope.

**Fields**

- `lines: Vec<String>`
- `downhill: Option<DVec2>`

<a id="cc_views-level_marks-spot"></a>

### fn `spot`

```rust
pub fn spot(project: &Project, geom: Option<&ModelGeometry>, view: &View, mark: &LevelMark, data: &TypeData) -> Option<Spot>
```

What `mark` writes in `view` (none where it cannot be measured: levels
outside views with levels, coordinates and slopes outside plans).

<a id="cc_views-level_marks-level_marks"></a>

### fn `level_marks`

```rust
pub fn level_marks(d: &mut Drawing2D, project: &Project, geom: &ModelGeometry, view: &View)
```

The level marks of `view`.

<a id="mod-cc_views-linework"></a>

## `cc_views::linework`

<sub>`crates/cc_views/src/linework.rs`</sub>

Clean linework from a painted drawing, for formats that draw every line
(DXF). A `Drawing2D` is painted first to last: in projected views a
face's fill covers the edges of the faces behind it. `clean` keeps
what shows: each line less the parts strictly inside an opaque fill
painted after it, the cut fills and the fills of view-owned elements
(the surface fills of the model were only shading and occluders), and
the remaining lines of one layer, color, dash pattern and style merged
where they overlap and chained into polylines where two ends meet.
Lengths are drawing units (meters on the view). Points closer than the
tolerance `tolerance` gives are one point: a line within it of a fill's
boundary stays visible, pieces shorter are dropped, ends within it meet.

**Items:** [`MIN_TOLERANCE`](#cc_views-linework-min_tolerance) · [`RELATIVE_TOLERANCE`](#cc_views-linework-relative_tolerance) · [`ANGLE_TOLERANCE`](#cc_views-linework-angle_tolerance) · [`MAX_WORK`](#cc_views-linework-max_work) · [`MAX_SEGMENTS`](#cc_views-linework-max_segments) · [`Polyline`](#cc_views-linework-polyline) · [`Linework`](#cc_views-linework-linework) · [`LineworkError`](#cc_views-linework-lineworkerror) · [`Options`](#cc_views-linework-options) · [`tolerance`](#cc_views-linework-tolerance) · [`clean`](#cc_views-linework-clean) · [`for_paper`](#cc_views-linework-for_paper)

<a id="cc_views-linework-min_tolerance"></a>

### const `MIN_TOLERANCE`

```rust
pub const MIN_TOLERANCE: f64
```

The smallest tolerance, drawing units: a micrometer on a view in meters,
far below what any plot shows and far above the rounding of projected points.

<a id="cc_views-linework-relative_tolerance"></a>

### const `RELATIVE_TOLERANCE`

```rust
pub const RELATIVE_TOLERANCE: f64
```

The tolerance relative to the drawing's extent (its diagonal), so huge
coordinates keep a tolerance above their rounding.

<a id="cc_views-linework-angle_tolerance"></a>

### const `ANGLE_TOLERANCE`

```rust
pub const ANGLE_TOLERANCE: f64
```

Most a direction may turn, radians, for two segments to lie on one line.

<a id="cc_views-linework-max_work"></a>

### const `MAX_WORK`

```rust
pub const MAX_WORK: u64
```

Most unit steps of work (a fill's edge met by a line, a grid cell
visited) before `clean` gives up.

<a id="cc_views-linework-max_segments"></a>

### const `MAX_SEGMENTS`

```rust
pub const MAX_SEGMENTS: usize
```

Most visible pieces of lines `clean` makes before it gives up.

<a id="cc_views-linework-polyline"></a>

### struct `Polyline`

```rust
pub struct Polyline
```

A run of connected segments of one layer, color, dash pattern and style.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `pts: Vec<DVec2>`

  At least two points; a closed one returns from the last to the first.

- `closed: bool`
- `layer: String`

  The layer the caller named for its lines.

- `style: LineStyle`
- `pen: Option<Pen>`
- `element: Option<ElementId>`

  The element of its first segment.

- `order: usize`

  Where it is painted: the place in the drawing's primitives of the
  last line it takes a piece of.


<a id="cc_views-linework-linework"></a>

### struct `Linework`

```rust
pub struct Linework
```

A drawing cleaned by `clean`: the primitives other than lines that it
keeps (in drawing order, with any line whose points are not finite) and
the visible lines.

**Traits:** `Debug`, `Clone`, `Default`, `PartialEq`

**Fields**

- `prims: Vec<Prim>`
- `lines: Vec<Polyline>`

<a id="cc_views-linework-lineworkerror"></a>

### enum `LineworkError`

```rust
pub enum LineworkError
```

Why a drawing could not be cleaned: it is too large for the limits
(`MAX_WORK`, `MAX_SEGMENTS`); the caller writes it as it is.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `TooMuchWork`
- `TooManySegments`

<a id="cc_views-linework-options"></a>

### struct `Options`

```rust
pub struct Options<'a>
```

What `clean` asks of the caller.

**Fields**

- `layer: &'a dyn Fn(&Prim) -> String`

  The layer of a line: lines of different layers never merge.

- `view_owned: &'a dyn Fn(ElementId) -> bool`

  Whether an element belongs to a view (regions, notes): its fills are kept.

- `skip: &'a BTreeSet<ElementId>`

  Elements written some other way (blocks): their primitives are left
  out, but their fills still hide what they cover.


<a id="cc_views-linework-tolerance"></a>

### fn `tolerance`

```rust
pub fn tolerance(diagonal: f64) -> f64
```

The tolerance for a drawing whose points span `diagonal`.

<a id="cc_views-linework-clean"></a>

### fn `clean`

```rust
pub fn clean(drawing: &Drawing2D, options: &Options<'_>) -> Result<Linework, LineworkError>
```

The visible linework of `drawing` (see the module's documentation), or
an error when it passes a limit: never a drawing cleaned in part.

<a id="cc_views-linework-for_paper"></a>

### fn `for_paper`

```rust
pub fn for_paper(drawing: &Drawing2D) -> Result<Drawing2D, LineworkError>
```

A drawing on paper (millimeters) as the vector files write it (SVG,
PDF; issue #708): its visible linework without the masks that did the
hiding. Each line less the parts an opaque fill painted after it covers,
the lines of one color, dash pattern and style merged and chained (see
`clean`) into runs of consecutive segments, each run painted where
the last line it takes a piece of was; every other primitive in its
order, but for the fills no one sees: those with no opacity (pick areas) and the white ones over
nothing but white (the faces of a hidden-line view, which only hid the
lines behind them). An error when cleaning passes its limits: write the
drawing as it is.

<a id="mod-cc_views-links"></a>

## `cc_views::links`

<sub>`crates/cc_views/src/links.rs`</sub>

Linked models in 2D views (see `cc_geom::link`): a floor or ceiling
plan draws the plan of the linked model's level at its cut, an
elevation, a section or a 3D view on a sheet draws the linked model seen
through the same frame put in the linked model's coordinates. What they
draw belongs to no element of the host (it is not picked nor snapped
to), and a link set to halftone draws faint.

**Items:** [`draw`](#cc_views-links-draw)

<a id="cc_views-links-draw"></a>

### fn `draw`

```rust
pub(crate) fn draw(d: &mut Drawing2D, project: &Project, geom: &ModelGeometry, view: &View)
```

Add the visible linked models of `geom` to `d`, the drawing of `view`
of `project`.

<a id="mod-cc_views-mep"></a>

## `cc_views::mep`

<sub>`crates/cc_views/src/mep.rs`</sub>

Building services in plans: pipes and conduits as bands in their
system's color with diameter, slope and circuit tags, cable trays as
outlines as wide as they are, valves on pipes, and electrical devices
as the usual plan symbols (sizes in paper millimeters).
Symbols follow common Brazilian practice: an outlet is a triangle,
hollow when low, half filled at medium height and filled when high; a
ceiling light is a circle with its circuit above its power; a switch is
a small filled circle; a board is a rectangle with a filled half.

**Items:** [`services`](#cc_views-mep-services) · [`plan_fittings`](#cc_views-mep-plan_fittings) · [`discipline_of`](#cc_views-mep-discipline_of) · [`valve_symbol`](#cc_views-mep-valve_symbol) · [`fitting_lines`](#cc_views-mep-fitting_lines) · [`Frame`](#cc_views-mep-frame) · [`symbol`](#cc_views-mep-symbol)

<a id="cc_views-mep-services"></a>

### fn `services`

```rust
pub(crate) fn services(d: &mut Drawing2D, project: &Project, geom: &ModelGeometry, level: LevelId, cut_height: f64, discipline: MepDiscipline, view: &cc_core::View, label: &dyn Fn(&str) -> String)
```

Pipes or conduits of `level` and, in electrical plans, the device
symbols; runs are tagged as `view` adjusts their tags, and its fittings
labelled when it says so. `label` translates keys.

<a id="cc_views-mep-plan_fittings"></a>

### fn `plan_fittings`

```rust
pub fn plan_fittings(geom: &ModelGeometry, level: LevelId, discipline: MepDiscipline) -> impl Iterator<Item = &cc_geom::mep_net::Fitting>
```

The fittings a services plan of `level` shows: those of the
discipline's runs (none in communications plans).

<a id="cc_views-mep-discipline_of"></a>

### fn `discipline_of`

```rust
pub fn discipline_of(class: SystemClass) -> MepDiscipline
```

The services plan that shows devices of a family of systems.

<a id="cc_views-mep-valve_symbol"></a>

### fn `valve_symbol`

```rust
pub(crate) fn valve_symbol(d: &mut Drawing2D, c: DVec2, dir: DVec2, mm: f64, kind: cc_core::ValveKind, id: Option<cc_core::ElementId>)
```

The plan symbol of a valve at `c` on a pipe running along `dir`: two
triangles meeting at their tips (a gate valve); a ball valve adds a
hollow circle, a globe valve a filled one, and a check valve fills the
triangle the flow leaves through. `mm` is one paper millimeter.

<a id="cc_views-mep-fitting_lines"></a>

### fn `fitting_lines`

```rust
pub fn fitting_lines(ctx: &TagCtx, f: &cc_geom::mep_net::Fitting) -> (Vec<String>, bool)
```

The lines of a fitting's label: its catalog pieces' names (the main one
first); a fitting with no catalog its kind and sizes; a missing one
those and why it is missing. `true` when missing.

<a id="cc_views-mep-frame"></a>

### struct `Frame`

```rust
pub(crate) struct Frame
```

Where a symbol is drawn: the device's insertion point and rotation.
Wall devices stand out towards their local -Y.

**Fields**

- `origin: DVec2`
- `angle: f64`
- `mm: f64`

  One paper millimeter in model meters.


<a id="cc_views-mep-symbol"></a>

### fn `symbol`

```rust
pub(crate) fn symbol(d: &mut Drawing2D, f: &Frame, device: DeviceKind, height: f64, power: f64, circuit: Option<&str>, id: Option<cc_core::ElementId>)
```

The plan symbol of an electrical device mounted `height` above its level.

<a id="mod-cc_views-notes"></a>

## `cc_views::notes`

<sub>`crates/cc_views/src/notes.rs`</sub>

Text notes and their leaders. Sizes are paper millimeters converted with
the view scale, like the other annotations. Text widths are the chosen
font's or, with the default one, estimated from the character count (the
same widths wrap multiline text, place leaders and make it clickable).

**Items:** [`wrap`](#cc_views-notes-wrap) · [`TextLayout`](#cc_views-notes-textlayout) · [`text_layout`](#cc_views-notes-text_layout) · [`leader_points`](#cc_views-notes-leader_points) · [`leader_symbol`](#cc_views-notes-leader_symbol) · [`SymbolPens`](#cc_views-notes-symbolpens) · [`symbol_fill`](#cc_views-notes-symbol_fill) · [`symbol_at`](#cc_views-notes-symbol_at) · [`NoteStyle`](#cc_views-notes-notestyle) · [`draw_note`](#cc_views-notes-draw_note) · [`notes`](#cc_views-notes-notes)

<a id="cc_views-notes-wrap"></a>

### fn `wrap`

```rust
pub fn wrap(text: &str, size: f64, width: Option<f64>, font: &TextFont) -> Vec<String>
```

Lines of `text`: explicit line breaks, and words wrapped to `width`
paper millimeters when given (a word longer than the width is split).

<a id="cc_views-notes-textlayout"></a>

### struct `TextLayout`

```rust
pub struct TextLayout
```

Where a note's text goes, in its view's drawing coordinates.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `lines: Vec<(DVec2, String)>`

  Baseline start of each line.

- `angle: f64`

  Text angle, radians.

- `size: f64`

  Text size, paper millimeters.

- `outline: [DVec2; 4]`

  Corners of the text box (top left, top right, bottom right, bottom left).

- `sides: [DVec2; 2]`

  Leader attachment points beside the first line, on the left and right.


**Methods**

- `pub fn attach(&self, toward: DVec2) -> DVec2`

  The attachment point on the side facing `toward`.


<a id="cc_views-notes-text_layout"></a>

### fn `text_layout`

```rust
pub fn text_layout(note: &TextNote, (size, font): (f64, &TextFont), scale: u32) -> TextLayout
```

Layout of `note` with text of `size` paper millimeters in `font` at `scale`.

<a id="cc_views-notes-leader_points"></a>

### fn `leader_points`

```rust
pub fn leader_points(layout: &TextLayout, leader: &Leader) -> Vec<DVec2>
```

The polyline of a leader: from the text to its elbow (if any) and end.

<a id="cc_views-notes-leader_symbol"></a>

### fn `leader_symbol`

```rust
pub fn leader_symbol(d: &mut Drawing2D, symbol: LeaderSymbol, from: DVec2, end: DVec2, size: f64, scale: u32, id: Option<ElementId>)
```

The symbol at `end` of a leader coming from `from`, sized for text of
`size` paper millimeters at `scale`.

<a id="cc_views-notes-symbolpens"></a>

### struct `SymbolPens`

```rust
pub struct SymbolPens
```

Pens of a symbol's strokes and of a tick, and the color of its fills.

**Traits:** `Debug`, `Clone`, `Copy`, `Default`

**Fields**

- `stroke: (LineStyle, Option<crate::Pen>)`
- `tick: (LineStyle, Option<crate::Pen>)`
- `fill: [u8; 4]`

<a id="cc_views-notes-symbol_fill"></a>

### fn `symbol_fill`

```rust
pub fn symbol_fill(color: Option<[u8; 3]>) -> [u8; 4]
```

The fill of filled symbols drawn in `color` (the default symbol fill for none).

<a id="cc_views-notes-symbol_at"></a>

### fn `symbol_at`

```rust
pub fn symbol_at(d: &mut Drawing2D, symbol: LeaderSymbol, u: DVec2, end: DVec2, len: f64, pens: SymbolPens, id: Option<ElementId>)
```

`symbol` at `end` of a line arriving along `u` (a unit vector), `len`
drawing units long.

<a id="cc_views-notes-notestyle"></a>

### struct `NoteStyle`

```rust
pub struct NoteStyle
```

How a note's text is written: its size (paper millimeters), its color
(`None`: the annotation ink) and its font.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `size: f64`
- `color: Option<[u8; 3]>`
- `font: TextFont`

**Methods**

- `pub fn of(project: &Project, type_id: cc_core::ElementTypeId) -> Self`

  What the type `type_id` says.


<a id="cc_views-notes-draw_note"></a>

### fn `draw_note`

```rust
pub fn draw_note(d: &mut Drawing2D, note: &TextNote, style: &NoteStyle, scale: u32, id: Option<ElementId>)
```

Draw a note: its text, a clickable area and its leaders.

<a id="cc_views-notes-notes"></a>

### fn `notes`

```rust
pub fn notes(d: &mut Drawing2D, project: &Project, view: ViewId, scale: u32)
```

The text notes placed in `view`.

<a id="mod-cc_views-plan"></a>

## `cc_views::plan`

<sub>`crates/cc_views/src/plan.rs`</sub>

**Re-exports**

- `pub(crate) use crate::cut::POCHE`

**Items:** [`layer_functions`](#cc_views-plan-layer_functions) · [`boundary_function`](#cc_views-plan-boundary_function) · [`layer_pen`](#cc_views-plan-layer_pen) · [`plan`](#cc_views-plan-plan) · [`is_structural`](#cc_views-plan-is_structural) · [`plan_of`](#cc_views-plan-plan_of) · [`plan_drawing`](#cc_views-plan-plan_drawing) · [`elevation_marker`](#cc_views-plan-elevation_marker) · [`UNPLACED`](#cc_views-plan-unplaced) · [`MarkFields`](#cc_views-plan-markfields) · [`draw_mesh`](#cc_views-plan-draw_mesh) · [`floor_in_plan`](#cc_views-plan-floor_in_plan) · [`column_in_plan`](#cc_views-plan-column_in_plan) · [`swing`](#cc_views-plan-swing) · [`section_marks`](#cc_views-plan-section_marks) · [`mark_graphics`](#cc_views-plan-mark_graphics) · [`section_labels`](#cc_views-plan-section_labels) · [`section_far_line`](#cc_views-plan-section_far_line) · [`section_pieces`](#cc_views-plan-section_pieces) · [`style_underlay`](#cc_views-plan-style_underlay) · [`surface_patterns`](#cc_views-plan-surface_patterns) · [`roof_drawing`](#cc_views-plan-roof_drawing) · [`beyond_floor`](#cc_views-plan-beyond_floor) · [`strip_fills`](#cc_views-plan-strip_fills)

<a id="cc_views-plan-layer_functions"></a>

### fn `layer_functions`

```rust
pub(crate) fn layer_functions(project: &Project, g: &WallGeom) -> Vec<LayerFunction>
```

The functions of a wall's layers, in the order of `WallGeom::layers`
(empty when its type's layers do not match them).

<a id="cc_views-plan-boundary_function"></a>

### fn `boundary_function`

```rust
pub(crate) fn boundary_function(functions: &[LayerFunction], k: usize) -> Option<LayerFunction>
```

The subcategory of the line between layers `k` and `k + 1` (#452): the
core's when either is structure, else that of the one nearer the core
(nearer the middle of the wall when it has none).

<a id="cc_views-plan-layer_pen"></a>

### fn `layer_pen`

```rust
pub(crate) fn layer_pen(function: Option<LayerFunction>) -> Option<crate::Pen>
```

A pen that only says which layer function a line belongs to.

<a id="cc_views-plan-plan"></a>

### fn `plan`

```rust
pub fn plan(project: &Project, geom: &ModelGeometry, level: LevelId, cut_height: f64, ceiling: bool, scale: u32) -> Drawing2D
```

Floor plan (`ceiling == false`) or reflected ceiling plan of `level`.

<a id="cc_views-plan-is_structural"></a>

### fn `is_structural`

```rust
pub fn is_structural(e: &cc_core::Element) -> bool
```

Whether a structural plan shows the element: slabs, the load-bearing
walls and columns, beams and foundations.

<a id="cc_views-plan-plan_of"></a>

### fn `plan_of`

```rust
pub fn plan_of(project: &Project, geom: &ModelGeometry, level: LevelId, cut_height: f64, (ceiling, structural): (bool, bool), scale: u32, drawn: (DetailLevel, VisualStyle)) -> Drawing2D
```

A plan as `plan` draws it, at `detail`; a `structural` plan shows only
the structure, with the beams above the cut drawn as seen from below. A
floor plan in a visual `style` that fills faces draws the pieces of
components (and of swept profiles and connections) as seen from above:
their edges only where no face of them lies over them (see
`PlanCover`); the wireframe sees through them.

<a id="cc_views-plan-plan_drawing"></a>

### fn `plan_drawing`

```rust
pub(crate) fn plan_drawing(project: &Project, geom: &ModelGeometry, level: LevelId, cut_height: f64, (ceiling, structural): (bool, bool), (scale, marks, graphics): (u32, &BTreeMap<ViewId, DVec2>, &cc_core::ViewGraphics), (detail, style): (DetailLevel, VisualStyle)) -> Drawing2D
```

`plan_of` with the elevation markers moved by `marks` (a plan's
`cc_core::View::mark_offsets`) and shown as its `graphics` say
(`cc_core::ViewGraphics::shows_mark`).

<a id="cc_views-plan-elevation_marker"></a>

### fn `elevation_marker`

```rust
pub fn elevation_marker(project: &Project, geom: &ModelGeometry, view: &cc_core::View) -> Option<DVec2>
```

Where elevation `view`'s marker stands in plan: as the lowest floor plan
that moved it shows it, else where every plan draws it (its far clip is
measured from here).

<a id="cc_views-plan-unplaced"></a>

### const `UNPLACED`

```rust
pub(crate) const UNPLACED: &str
```

The number and the sheet of a view on no sheet, in its marks.

<a id="cc_views-plan-markfields"></a>

### struct `MarkFields`

```rust
pub(crate) struct MarkFields
```

What a view mark's `{Field}`s write: `Number`, `Sheet`, `Name`, `Letter`.

*Some fields are private.*

**Methods**

- `pub(crate) fn of(project: &Project, view: &cc_core::View) -> Self`
- `pub(crate) fn fill(&self, template: &str) -> String`

  `template` with its fields filled in.


<a id="cc_views-plan-draw_mesh"></a>

### fn `draw_mesh`

```rust
pub(crate) fn draw_mesh(d: &mut Drawing2D, faces: &[Vec<DVec3>], smooth: &[bool], cut_z: f64, ceiling: bool, id: ElementId)
```

A mesh as it cuts and shows (see `draw_plan`), hiding nothing.

<a id="cc_views-plan-floor_in_plan"></a>

### fn `floor_in_plan`

```rust
pub(crate) fn floor_in_plan(project: &Project, e: &cc_core::Element, level: LevelId, cut_z: f64) -> Option<LineStyle>
```

How the floor plan of `level` cut at `cut_z` sees the floor `e`, by its
elevation, whichever level holds it (issue 607): as projection when its
top lies at or under the cut plane and above the level below (the plan's
depth), or when the cut plane passes through it; dashed, overhead, when
it lies over the cut plane and its underside below the level above (the
top of the plan's range); `None` when the plan does not see it.

<a id="cc_views-plan-column_in_plan"></a>

### fn `column_in_plan`

```rust
pub(crate) fn column_in_plan(project: &Project, e: &cc_core::Element, level: LevelId, cut_z: f64) -> bool
```

Whether the column `e` shows in the plan of `level` cut at `cut_z`: a
column of the level, or one of another level that stands below the cut
plane and reaches above the level's floor, so the plan sees it cut (a
column from a level below to one above, issue 573) or below the cut. A
column of a level below that ends at this level's floor is not seen.

<a id="cc_views-plan-swing"></a>

### fn `swing`

```rust
pub(crate) fn swing(d: &mut Drawing2D, g: &WallGeom, center_u: f64, (hinge_u, toward): (f64, f64), (width, arc, scale): (f64, LineStyle, u32), side: f64, id: Option<cc_core::ElementId>)
```

A swing in plan: a leaf `width` long from the hinge at `hinge_u` on the
wall's face on `side`, square to the wall at `center_u` (an arc wall's
chord), and the arc (in style `arc`: windows dash it) its free end runs
back to the wall `toward` the opening's other end (+1 along the wall).

<a id="cc_views-plan-section_marks"></a>

### fn `section_marks`

```rust
pub(crate) fn section_marks(d: &mut Drawing2D, project: &Project, scale: u32, graphics: &cc_core::ViewGraphics)
```

The marks of every section in a plan at 1:`scale`, as their mark types
say, each listed in `d.sections` to be picked, moved and flipped; those
the plan's `graphics` hide are left out.

<a id="cc_views-plan-mark_graphics"></a>

### fn `mark_graphics`

```rust
pub(crate) fn mark_graphics(d: &mut Drawing2D, from: usize, graphics: &cc_core::ViewGraphics, category: cc_core::Category)
```

Draw what was added to `d` since prim `from` (marks of views) as the
view's `graphics` override their `category` (#599): the projection
lines' color and halftone go to the whole mark (lines, texts, arrows;
white fills stay white), their weight and pattern to the section line
alone (the heads keep their own pen).

<a id="cc_views-plan-section_labels"></a>

### fn `section_labels`

```rust
pub(crate) fn section_labels(project: &Project, view: &cc_core::View) -> (String, String)
```

What a section head shows: the drawing's number on its sheet and the
sheet's number, or, while the section is on no sheet, a dash over a
dash (never a word of its name, which need not be a letter: #574).

<a id="cc_views-plan-section_far_line"></a>

### fn `section_far_line`

```rust
pub fn section_far_line(start: DVec2, end: DVec2, depth: f64) -> Option<(DVec2, DVec2)>
```

The far clip line of a section from `start` to `end` looking `depth`
meters (to the right of its line): what the app draws, dashed, while the
section is selected; `None` for a line of no length.

<a id="cc_views-plan-section_pieces"></a>

### fn `section_pieces`

```rust
pub fn section_pieces(start: DVec2, end: DVec2, segments: Option<[f64; 2]>, head: f64) -> Vec<(DVec2, DVec2)>
```

The pieces of a section line drawn between its heads: the whole line, or
with `segments` only that much of it next to each head (the whole line
when they would meet). The line starts at the base of each head's
triangle, `head` from its end.

<a id="cc_views-plan-style_underlay"></a>

### fn `style_underlay`

```rust
pub fn style_underlay(geom: &ModelGeometry, cut_z: f64, ceiling: bool, mut look: crate::Look<'_>, patterns: &cc_core::fill_pattern::FillPatterns) -> (Vec<crate::Prim>, bool)
```

The faces a plan sees beyond its cut plane at `cut_z`, filled in the
view's visual style, to lie under the plan's linework: what is below the
cut in floor plans, above it in ceiling plans (the shaded, consistent
colors and textures styles). Only fills and surface patterns: the plan
draws its own edges and cuts.
The sun's shadows of a floor plan read the site
(`crate::shadow::Catch::Site`): the whole model casts them, what
stands above the cut plane too, on the faces and on the ground, but for
what is indoors of them (the spaces the look's shadows carry; none
when it carries none). A ceiling plan draws none. With the prims,
whether some shadows were left out (`Drawing2D::shadows_left_out`).

<a id="cc_views-plan-surface_patterns"></a>

### fn `surface_patterns`

```rust
pub fn surface_patterns(project: &Project, geom: &ModelGeometry, (level, cut_z): (LevelId, f64), ceiling: bool, look: crate::Look<'_>) -> Vec<crate::Prim>
```

The surface patterns of the faces a hidden-line plan of `level` sees
beyond its cut plane at `cut_z` (tiles on a floor; issue 757), as lines
alone, less what lies under other faces: a plan in this style has no
fills under its linework to hide them. It sees down to the level below
(a ceiling plan up to the level above). None, without rendering the
model, when no material shown has a pattern.

<a id="cc_views-plan-roof_drawing"></a>

### fn `roof_drawing`

```rust
pub fn roof_drawing(project: &Project, geom: &ModelGeometry, level: LevelId, depth: Option<f64>, look: crate::Look<'_>) -> Drawing2D
```

A roof plan of `level`: the model seen from above, uncut, what stands
higher hiding what is under it, down to `depth` below the level (`None`:
to the bottom of the model).

<a id="cc_views-plan-beyond_floor"></a>

### fn `beyond_floor`

```rust
pub fn beyond_floor(project: &Project, geom: &ModelGeometry, (level, cut_z): (LevelId, f64), depth: f64, look: crate::Look<'_>) -> Vec<crate::Prim>
```

What a floor plan of `level` with a view depth sees under its floor, down
to `depth` below the level (issue 582): the lines of the elements lying
wholly under the level (a lower terrace, a step, the ground) that
nothing under the cut plane at `cut_z` hides. The services are left to
their own plans.

<a id="cc_views-plan-strip_fills"></a>

### fn `strip_fills`

```rust
pub fn strip_fills(d: &mut Drawing2D)
```

The wireframe style of a plan: no fills (but the invisible room areas
that make rooms pickable) and no hatches, only lines.

<a id="mod-cc_views-projected"></a>

## `cc_views::projected`

<sub>`crates/cc_views/src/projected.rs`</sub>

Orthographic projected views: elevations, sections and axonometrics,
with painter's-algorithm hidden surface removal.
Faces are painted back to front. The order comes from comparing the depth
of every pair of faces that overlap on screen, at a point inside their
overlap; sorting by centroid depth alone fails for large faces such as roofs.

**Items:** [`Frame`](#cc_views-projected-frame) · [`Eye`](#cc_views-projected-eye) · [`clip_segment`](#cc_views-projected-clip_segment) · [`Look`](#cc_views-projected-look) · [`CutStyle`](#cc_views-projected-cutstyle) · [`render`](#cc_views-projected-render) · [`clip_convex`](#cc_views-projected-clip_convex) · [`with_stop`](#cc_views-projected-with_stop) · [`chain_loops`](#cc_views-projected-chain_loops) · [`view_frame`](#cc_views-projected-view_frame) · [`elevation`](#cc_views-projected-elevation) · [`elevation_depth`](#cc_views-projected-elevation_depth) · [`section`](#cc_views-projected-section) · [`section_in`](#cc_views-projected-section_in) · [`axonometric`](#cc_views-projected-axonometric) · [`analytical`](#cc_views-projected-analytical) · [`rebar`](#cc_views-projected-rebar)

<a id="cc_views-projected-frame"></a>

### struct `Frame`

```rust
pub struct Frame
```

View frame with optional clip planes: orthographic, or in perspective
from an eye (`Frame::perspective`, 3D views on sheets).

**Traits:** `Debug`, `Clone`, `Copy`

**Fields**

- `origin: DVec3`
- `right: DVec3`
- `up: DVec3`
- `forward: DVec3`

  View direction (into the scene).

- `near: Option<f64>`

  Keep depth in `near..far` (relative to `origin`).

- `far: Option<f64>`
- `crop_x: Option<(f64, f64)>`

  Keep screen x in this range.

- `eye: Option<Eye>`

  Seen in perspective from this eye: what lies on the plane through
  the eye's target facing it is drawn at true size, as orthographic,
  nearer larger and farther smaller.


**Methods**

- `pub fn looking(origin: DVec3, forward: DVec3) -> Self`
- `pub fn perspective(self, eye: DVec3, focal: f64) -> Self`

  The same frame seen in perspective from `eye`, `focal` from the plane
  drawn at true size; the eye's own point is drawn where it is in the
  orthographic frame.

- `pub fn project(&self, p: DVec3) -> DVec2`
- `pub fn ray(&self, s: DVec2) -> (DVec3, DVec3)`

  The ray of the points drawn at `s`: a point on it and its direction,
  one unit of depth long.

- `pub fn sight(&self, p: DVec3) -> DVec3`

  The direction from which the frame sees `p`: the view direction, or
  in perspective from the eye to `p`.

- `pub fn unproject(&self, p: DVec2, depth: f64) -> DVec3`

  The model point drawn at `p` that lies `depth` along the view
  direction (the inverse of `Frame::project` and `Frame::depth`).

- `pub fn depth(&self, p: DVec3) -> f64`
- `pub(crate) fn planes(&self) -> Vec<(DVec3, DVec3)>`

  Clip planes as (point, normal) keeping the positive side.


<a id="cc_views-projected-eye"></a>

### struct `Eye`

```rust
pub struct Eye
```

The eye of a perspective `Frame`.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `position: DVec3`
- `focal: f64`

  Distance from the eye to the plane drawn at true size.


<a id="cc_views-projected-clip_segment"></a>

### fn `clip_segment`

```rust
pub(crate) fn clip_segment(a: DVec3, b: DVec3, point: DVec3, normal: DVec3) -> Option<(DVec3, DVec3)>
```

<a id="cc_views-projected-look"></a>

### struct `Look`

```rust
pub struct Look<'a>
```

How a view draws the model: its detail level, its visual style, the
spacing of patterns (cut and surface hatches) in drawing units, the
light that shades its faces and the shadows it casts.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `detail: DetailLevel`
- `style: VisualStyle`
- `spacing: f64`
- `light: Option<DVec3>`

  The sun lighting the faces (shaded and textures styles): the unit
  vector towards it in project coordinates, or the zero vector when it
  is below the horizon (ambient light only). `None`: the default light,
  fixed to the view.

- `shadows: Option<Shadows<'a>>`

  The shadows the sun casts while it is above the horizon, in the
  styles that fill faces with more than white (see `shadow`); `None`: none.

- `shading: ShadingSettings`

  How light faces turned away from the light are and how dark shadows
  are (`cc_core::View::shading`).

- `patterns: bool`

  Draw the materials' surface patterns in every style that fills faces
  (plans, elevations and sections), not in the textures style alone
  (3D views, as they show on screen).


**Methods**

- `pub fn of(project: &Project, geom: &ModelGeometry, view: &cc_core::View, skip: Option<&'a shadow::Skip>, indoors: Option<&'a shadow::Indoors>) -> Self`

  The look of `view` in `project`: lit by the view's sun when it has
  one (`cc_core::View::sun`), which casts shadows when it is set to
  (`cc_core::sun::SunSettings::shadows`): on the model `geom` and on
  the ground plane (`Project::sun_ground_height`), `skip` being the
  elements the view's graphics leave out of them. What is `indoors`
  of a floor plan's or a section's faces catches none (without it,
  every face catches them; see `shadow::Catch`).

- `pub fn casts_shadows(view: &cc_core::View) -> bool`

  Whether `view` is set to draw its sun's shadows: it has a sun that
  casts them, in a visual style that shows them (wherever the sun
  stands). Ceiling plans, which look up at what the sun does not
  reach, draw none.

- `pub fn plain() -> Self`

  Shaded, at the medium detail level, patterns as at 1:100, the default light, no shadows.


<a id="cc_views-projected-cutstyle"></a>

### struct `CutStyle`

```rust
pub struct CutStyle<'a>
```

How section cuts are filled: the project's materials at a hatch spacing.

**Traits:** `Clone`, `Copy`

**Fields**

- `project: &'a Project`
- `spacing: f64`

<a id="cc_views-projected-render"></a>

### fn `render`

```rust
pub fn render(geom: &ModelGeometry, frame: &Frame, cut: Option<CutStyle>, look: Look<'_>, patterns: &cc_core::fill_pattern::FillPatterns) -> Drawing2D
```

Render the solids a view shows through `frame`, at its detail level and
in its visual style; section cuts use `cut` (else the neutral poche; at
the coarse level, a layered type's coarse fill or the poche; in the
wireframe, only their outline).

<a id="cc_views-projected-clip_convex"></a>

### fn `clip_convex`

```rust
pub(crate) fn clip_convex(subject: &[DVec2], clipper: &[DVec2]) -> Vec<DVec2>
```

Clip a polygon by a counter-clockwise convex polygon (Sutherland-Hodgman;
a polygon that is not convex may come out with sides along the clip's).

<a id="cc_views-projected-with_stop"></a>

### fn `with_stop`

```rust
pub fn with_stop<R>(stop: std::sync::Arc<std::sync::atomic::AtomicBool>, f: impl FnOnce() -> R) -> R
```

Run `f`, which makes drawings, stopping their slow parts (comparing and
ordering faces) as soon as `stop` is set: what they make then is
incomplete and is to be thrown away. For drawings made on another thread
that a newer one replaces (a 3D view's camera moved again).

<a id="cc_views-projected-chain_loops"></a>

### fn `chain_loops`

```rust
pub(crate) fn chain_loops(segs: &[(DVec2, DVec2)]) -> Vec<Vec<DVec2>>
```

Join segments end-to-end into closed loops.

<a id="cc_views-projected-view_frame"></a>

### fn `view_frame`

```rust
pub fn view_frame(view: &cc_core::View) -> Option<Frame>
```

The frame through which a projected view (elevation, section, the 2D
form of a 3D view) maps the model onto its drawing, as its generator
builds it; `None` for other views (plans draw plan coordinates as they are).

<a id="cc_views-projected-elevation"></a>

### fn `elevation`

```rust
pub fn elevation(project: &Project, geom: &ModelGeometry, direction: Direction, far: Option<f64>, look: Look<'_>) -> Drawing2D
```

An elevation looking along `direction`; with `far`, nothing deeper than
that (along the view, from the plan's origin) is drawn.

<a id="cc_views-projected-elevation_depth"></a>

### fn `elevation_depth`

```rust
pub fn elevation_depth(direction: Direction, p: DVec2) -> f64
```

How deep `p` (in plan) lies along an elevation looking along `direction`.

<a id="cc_views-projected-section"></a>

### fn `section`

```rust
pub fn section(project: &Project, geom: &ModelGeometry, (start, end): (DVec2, DVec2), depth: f64, scale: u32, look: Look<'_>) -> Drawing2D
```

<a id="cc_views-projected-section_in"></a>

### fn `section_in`

```rust
pub fn section_in(project: &Project, geom: &ModelGeometry, frame: &Frame, scale: u32, look: Look<'_>) -> Drawing2D
```

A section through `frame` (its near plane cuts; see `section`).

<a id="cc_views-projected-axonometric"></a>

### fn `axonometric`

```rust
pub fn axonometric(project: &Project, geom: &ModelGeometry, camera: &CameraState, look: Look<'_>) -> Drawing2D
```

<a id="cc_views-projected-analytical"></a>

### fn `analytical`

```rust
pub fn analytical(project: &Project, geom: &ModelGeometry, camera: &CameraState) -> Drawing2D
```

The analytical model seen along the camera: member lines (columns and
beams) and nodes, supports marked with a triangle.

<a id="cc_views-projected-rebar"></a>

### fn `rebar`

```rust
pub fn rebar(geom: &ModelGeometry, camera: &CameraState, scale: u32) -> Drawing2D
```

The reinforcing bars seen along the camera, tagged with their sets, at
`scale` (1:`scale`); a leg of an open bar seen end-on (the vertical bars
of a column seen from above, a starter bar's leg above its foot) is a dot
as wide as the bar, at least `crate::rebar_view::MIN_DOT` on paper, as
plans and sections draw it (`crate::rebar_view::dot`).

<a id="mod-cc_views-property_line"></a>

## `cc_views::property_line`

<sub>`crates/cc_views/src/property_line.rs`</sub>

Property lines in floor plans: the chain in a dash-dot-dot boundary
line, and each segment's bearing (from true north) above it and its
distance below (for a curve, its arc length and radius), when the line
shows labels.

**Items:** [`pen`](#cc_views-property_line-pen) · [`draw`](#cc_views-property_line-draw)

<a id="cc_views-property_line-pen"></a>

### fn `pen`

```rust
pub fn pen() -> Pen
```

The pen of property lines: a heavier dash-dot-dot line.

<a id="cc_views-property_line-draw"></a>

### fn `draw`

```rust
pub(crate) fn draw(d: &mut Drawing2D, line: &PropertyLine, id: ElementId, scale: u32, north_deg: f64)
```

Draws `line` (element `id`) at `scale`, bearings from the true north
`north_deg` degrees counter-clockwise from +Y.

<a id="mod-cc_views-raster"></a>

## `cc_views::raster`

<sub>`crates/cc_views/src/raster.rs`</sub>

Imported pictures: reading their size and decoding their pixels.

**Items:** [`Rgba`](#cc_views-raster-rgba) · [`probe`](#cc_views-raster-probe) · [`decode`](#cc_views-raster-decode) · [`fade`](#cc_views-raster-fade)

<a id="cc_views-raster-rgba"></a>

### struct `Rgba`

```rust
pub struct Rgba
```

Decoded pixels: width, height and RGBA rows from the top.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `width: u32`
- `height: u32`
- `pixels: Vec<u8>`

<a id="cc_views-raster-probe"></a>

### fn `probe`

```rust
pub fn probe(data: Vec<u8>) -> Option<RasterImage>
```

An image file read as a `RasterImage` (format from its signature, size
from its header); `None` when it is not a picture this reads, or too big.

<a id="cc_views-raster-decode"></a>

### fn `decode`

```rust
pub fn decode(image: &RasterImage, max_side: u32) -> Option<Rgba>
```

The pixels of `image`, reduced (by whole steps) so that neither side
exceeds `max_side`; `None` when it cannot be decoded.

<a id="cc_views-raster-fade"></a>

### fn `fade`

```rust
pub fn fade(pixels: &mut [u8])
```

`c` mixed two thirds with white (as faded lines are).

<a id="mod-cc_views-rebar_view"></a>

## `cc_views::rebar_view`

<sub>`crates/cc_views/src/rebar_view.rs`</sub>

Reinforcing bars in floor plans, elevations and sections: the bars of a
set as the view sees them, within its range. A bar the view's cut plane
crosses (a plan's cut height, a section's line) at least
`CUT_STEEPNESS` steeply is drawn where it is cut, as a dot as wide as
the bar; a bar crossing it more obliquely, nearly in the plane, is drawn
as a line only. The parts of bars between the cut and the view's depth
(a plan down to the level below, a section to its depth, within its
line's ends) are drawn as thin lines, and a leg of an open bar seen
end-on there (the vertical leg of a starter bar below a plan's cut,
whatever its hook) as a dot; a closed loop (a stirrup) is drawn by its
other legs. Nothing in front of the cut is drawn. Views with
`cc_core::View::rebar` draw every set this way over the model; bar tags
draw the sets they tag (`crate::bar_tags`), and a ceiling plan, which
has no range here, draws a tagged set whole, seen from above.

**Items:** [`DOT_FILL`](#cc_views-rebar_view-dot_fill) · [`MIN_DOT`](#cc_views-rebar_view-min_dot) · [`CUT_STEEPNESS`](#cc_views-rebar_view-cut_steepness) · [`END_ON`](#cc_views-rebar_view-end_on) · [`dot_radius`](#cc_views-rebar_view-dot_radius) · [`dot`](#cc_views-rebar_view-dot) · [`BarRange`](#cc_views-rebar_view-barrange) · [`draw_set`](#cc_views-rebar_view-draw_set) · [`draw_all`](#cc_views-rebar_view-draw_all)

<a id="cc_views-rebar_view-dot_fill"></a>

### const `DOT_FILL`

```rust
pub const DOT_FILL: [u8; 4]
```

Fill of the dots of cut bars and bars seen end-on.

<a id="cc_views-rebar_view-min_dot"></a>

### const `MIN_DOT`

```rust
pub const MIN_DOT: f64
```

Least radius of a dot on paper, millimeters, so a thin bar stays visible.

<a id="cc_views-rebar_view-cut_steepness"></a>

### const `CUT_STEEPNESS`

```rust
pub const CUT_STEEPNESS: f64
```

A bar is drawn as cut where it crosses the cut plane at least this
steeply (the cosine of its angle to the view direction, 60° from the
plane): bars lying nearly in the plane are drawn as lines.

<a id="cc_views-rebar_view-end_on"></a>

### const `END_ON`

```rust
pub const END_ON: f64
```

A segment whose projection is shorter than this is seen end-on, meters.

<a id="cc_views-rebar_view-dot_radius"></a>

### fn `dot_radius`

```rust
pub fn dot_radius(diameter: f64, k: f64) -> f64
```

The radius a bar `diameter` thick is drawn with as a dot at `k` meters
per paper millimeter: half the bar, at least `MIN_DOT` on paper.

<a id="cc_views-rebar_view-dot"></a>

### fn `dot`

```rust
pub fn dot(d: &mut Drawing2D, at: DVec2, r: f64, id: ElementId)
```

A filled dot of radius `r` at `at`, tagged with `id`.

<a id="cc_views-rebar_view-barrange"></a>

### struct `BarRange`

```rust
pub(crate) struct BarRange
```

How a view sees bars: the frame it projects them through, with its cut
plane (`near`) and depth (`far`) and, in a section, its line's ends; the
clipping planes computed once.

*Some fields are private.*

**Methods**

- `pub(crate) fn of(project: &Project, view: &View) -> Option<Self>`

  The range of `view`: a floor plan from its cut height down to the
  level below (no limit under the lowest), a section from its line to
  its depth, an elevation and a ceiling plan everything (a ceiling plan
  as seen from above, as bar tags drew it); none for other views.


<a id="cc_views-rebar_view-draw_set"></a>

### fn `draw_set`

```rust
pub(crate) fn draw_set(d: &mut Drawing2D, set: &RebarGeom, range: &BarRange, k: f64, id: ElementId)
```

Draw the bars of `set` as `range` sees them, at `k` meters per paper
millimeter, tagged with `id`.

<a id="cc_views-rebar_view-draw_all"></a>

### fn `draw_all`

```rust
pub(crate) fn draw_all(d: &mut Drawing2D, project: &Project, geom: &ModelGeometry, view: &View)
```

Draw every reinforcement set of the model in `view`, when the view
shows reinforcement (`View::rebar`).

<a id="mod-cc_views-region"></a>

## `cc_views::region`

<sub>`crates/cc_views/src/region.rs`</sub>

Filled and masking regions in the view they belong to (see
`cc_core::region`), in id order, over the model's linework and under
the view's annotations: a filled region as its type's fill (a solid
color, or a clear background under pattern lines), a masking region
opaque white; then the boundary in its line style, when it has one. A
region with openings is one keyhole ring
(`cc_geom::polygon::keyhole`), or triangles where no ring could be
made. Revision clouds are drawn the same way with scalloped edges and
their revision's number in a triangle.

**Items:** [`MASK`](#cc_views-region-mask) · [`regions`](#cc_views-region-regions) · [`base_color`](#cc_views-region-base_color) · [`draw_filled`](#cc_views-region-draw_filled) · [`draw_masking`](#cc_views-region-draw_masking) · [`draw_cloud`](#cc_views-region-draw_cloud)

<a id="cc_views-region-mask"></a>

### const `MASK`

```rust
pub const MASK: [u8; 4]
```

Opaque white: masking regions.

<a id="cc_views-region-regions"></a>

### fn `regions`

```rust
pub fn regions(d: &mut Drawing2D, project: &Project, view: ViewId, scale: u32)
```

The regions of `view`, at `1:scale`.

<a id="cc_views-region-base_color"></a>

### fn `base_color`

```rust
pub fn base_color(fill: &PatternFill) -> [u8; 4]
```

The color under a fill's pattern lines: a solid pattern's color, else
clear.

<a id="cc_views-region-draw_filled"></a>

### fn `draw_filled`

```rust
pub fn draw_filled(d: &mut Drawing2D, r: &Region, fill: &PatternFill, styles: &LineStyles, patterns: &cc_core::fill_pattern::FillPatterns, scale: u32, id: Option<ElementId>)
```

Draw a filled region with `fill`.

<a id="cc_views-region-draw_masking"></a>

### fn `draw_masking`

```rust
pub fn draw_masking(d: &mut Drawing2D, r: &Region, styles: &LineStyles, id: Option<ElementId>)
```

Draw a masking region.

<a id="cc_views-region-draw_cloud"></a>

### fn `draw_cloud`

```rust
pub fn draw_cloud(d: &mut Drawing2D, r: &Region, number: Option<&str>, scale: u32, element: Option<ElementId>)
```

Draw a revision cloud: scallops bulging out of the outline (and into
its openings), and the revision's `number` in a triangle at the
outline's top right corner.

<a id="mod-cc_views-room_colors"></a>

## `cc_views::room_colors`

<sub>`crates/cc_views/src/room_colors.rs`</sub>

Rooms colored by a value in floor plans, and their legend (see
`cc_core::room_colors`): each enclosed room of the plan's level is
filled in the color of its value, under the model's linework, and the
legend lists the values with their colors, room counts and areas.

**Items:** [`Entry`](#cc_views-room_colors-entry) · [`entries`](#cc_views-room_colors-entries) · [`fills`](#cc_views-room_colors-fills) · [`default_legend_at`](#cc_views-room_colors-default_legend_at) · [`legend`](#cc_views-room_colors-legend)

<a id="cc_views-room_colors-entry"></a>

### struct `Entry`

```rust
pub struct Entry
```

One value of a plan's rooms: its key, the text the legend writes, its
color, and how many rooms (enclosed ones) and how much area have it.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `key: String`
- `label: String`
- `color: [u8; 3]`
- `count: usize`
- `area: f64`

<a id="cc_views-room_colors-entries"></a>

### fn `entries`

```rust
pub fn entries(project: &Project, geom: &ModelGeometry, view: &View, label: &dyn Fn(&str) -> String) -> Vec<Entry>
```

The values of the plan's rooms, in the legend's order (areas by range,
texts alphabetically); empty when the plan colors no rooms.

<a id="cc_views-room_colors-fills"></a>

### fn `fills`

```rust
pub fn fills(project: &Project, geom: &ModelGeometry, view: &View) -> Vec<Prim>
```

The fills of the plan's colored rooms, to lay under its linework.

<a id="cc_views-room_colors-default_legend_at"></a>

### fn `default_legend_at`

```rust
pub fn default_legend_at(project: &Project, geom: &ModelGeometry, view: &View) -> Option<DVec2>
```

Where the legend's top left corner goes by default: to the right of the
plan's rooms, or inside the crop when that would fall outside it.

<a id="cc_views-room_colors-legend"></a>

### fn `legend`

```rust
pub fn legend(d: &mut Drawing2D, project: &Project, geom: &ModelGeometry, view: &View, label: &dyn Fn(&str) -> String)
```

Draw the legend of the plan's room colors: a title, then a row per
value with its swatch, its text, the number of rooms and their area.

<a id="mod-cc_views-schedule"></a>

## `cc_views::schedule`

<sub>`crates/cc_views/src/schedule.rs`</sub>

Schedules: one row per element of a category, one column per field of the
schedule definition, with filtering, sorting and totals.

**Items:** [`Cell`](#cc_views-schedule-cell) · [`TableNote`](#cc_views-schedule-tablenote) · [`Table`](#cc_views-schedule-table) · [`Row`](#cc_views-schedule-row) · [`totaled_by_default`](#cc_views-schedule-totaled_by_default) · [`cell_text`](#cc_views-schedule-cell_text) · [`field_value`](#cc_views-schedule-field_value) · [`schedule`](#cc_views-schedule-schedule) · [`schedule_where`](#cc_views-schedule-schedule_where) · [`csv_line`](#cc_views-schedule-csv_line) · [`to_csv`](#cc_views-schedule-to_csv) · [`MAX_DRAWN_ROWS`](#cc_views-schedule-max_drawn_rows) · [`SPLIT_GAP`](#cc_views-schedule-split_gap) · [`Split`](#cc_views-schedule-split) · [`drawing_split`](#cc_views-schedule-drawing_split)

<a id="cc_views-schedule-cell"></a>

### enum `Cell`

```rust
pub enum Cell
```

A cell: plain text, or a translation key for the application to resolve.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Variants**

- `Text(String)`
- `Key(&'static str)`

**Methods**

- `pub fn raw(&self) -> &str`

  The text, or the key itself for untranslated cells.


<a id="cc_views-schedule-tablenote"></a>

### enum `TableNote`

```rust
pub enum TableNote
```

A structured note printed under a schedule table, rendered in the active
language and project units when drawn or exported.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Variants**

- `FinishMeasurement(cc_core::finish::FinishMeasurement)`

  The room-finish measurement convention.


**Methods**

- `pub fn key(&self) -> &'static str`

  The translation key describing this note for unlabeled drawings.


<a id="cc_views-schedule-table"></a>

### struct `Table`

```rust
pub struct Table
```

A computed schedule. Headers are translation keys.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `headers: Vec<&'static str>`
- `rows: Vec<Row>`
- `totals: Vec<String>`

  Totals row aligned with `headers` (the first cell holds the row count,
  unless its column is totaled); empty when totals are hidden.

- `summary: Option<Box<Table>>`

  A table under this one (a bending schedule's summary per diameter).

- `note: Option<TableNote>`

  A note printed under the table (e.g. the finish quantity basis).

- `caption: Option<&'static str>`

  The title of a table drawn under another (a translation key).

- `titles: Vec<Option<String>>`

  A column's own heading, where the schedule gives one instead of the
  header's translation (aligned with `headers`; shorter: none).

- `align: Vec<cc_core::ColumnAlign>`

  Where each column's texts stand (aligned with `headers`; shorter: automatic).

- `appearance: cc_core::ScheduleAppearance`

  How the table looks on paper.

- `sketch_row: Option<f64>`

  Height of every row with a sketch on paper, millimeters (none: each
  as its sketch needs, `crate::bending::sketch_row_height`).

- `fields: Vec<cc_core::ScheduleField>`

  The field each shown column holds (aligned with `headers`; empty when
  the table is not a field schedule, as a bending summary).


**Methods**

- `pub fn header_texts(&self, label: &dyn Fn(&str) -> String) -> Vec<String>`

  The headings of the columns: each its own title, else `label` of its header key.


<a id="cc_views-schedule-row"></a>

### struct `Row`

```rust
pub struct Row
```

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `element: cc_core::ElementId`
- `cells: Vec<Cell>`
- `heading: bool`

  A group's heading (its first cell names the group, across the row)
  rather than a row of values.

- `sketch: Option<(usize, crate::bending::BarSketch)>`

  A bar's shape drawn in cell `.0` instead of its text (bending schedules).

- `footer: bool`

  A group's footer: how many elements it holds in its first cell (unless
  that column is totaled), and its totals in the totaled columns.


**Methods**

- `pub fn new(element: cc_core::ElementId, cells: Vec<Cell>) -> Self`

  A row of values of `element`.

- `pub fn heading(element: cc_core::ElementId, text: Cell, columns: usize) -> Self`

  A group's heading (or, with no text, a blank line) across `columns` cells.


<a id="cc_views-schedule-totaled_by_default"></a>

### fn `totaled_by_default`

```rust
pub fn totaled_by_default(field: ScheduleField) -> bool
```

Whether a schedule adds the column of `field` up unless its format says otherwise.

<a id="cc_views-schedule-cell_text"></a>

### fn `cell_text`

```rust
pub fn cell_text(project: &Project, geom: &ModelGeometry, e: &Element, field: ScheduleField, label: &dyn Fn(&str) -> String) -> String
```

A field's value for `e` written as a schedule cell writes it, keys
translated by `label`; empty when the element has none.

<a id="cc_views-schedule-field_value"></a>

### fn `field_value`

```rust
pub fn field_value(project: &Project, geom: &ModelGeometry, e: &Element, field: ScheduleField) -> Option<(String, Option<f64>)>
```

A field's value for view filters: its text (keys reduced to their last
word, e.g. `yes`, `exterior`) and, for quantities, its number in SI
units (meters, square and cubic meters; yes/no as 1/0; diameters in
meters; slopes as rise over run). `None` when the element has no value.

<a id="cc_views-schedule-schedule"></a>

### fn `schedule`

```rust
pub fn schedule(project: &Project, geom: &ModelGeometry, category: Category, def: &ScheduleDef) -> Table
```

<a id="cc_views-schedule-schedule_where"></a>

### fn `schedule_where`

```rust
pub fn schedule_where(project: &Project, geom: &ModelGeometry, category: Category, def: &ScheduleDef, keep: &mut dyn FnMut(&Element) -> bool) -> Table
```

A schedule of the elements `keep` accepts (those a schedule view's
phase and phase filter show, see `crate::graphics::PhaseView`).

<a id="cc_views-schedule-csv_line"></a>

### fn `csv_line`

```rust
pub fn csv_line(cells: &[String]) -> String
```

One line of a CSV file, ended: the cells quoted where they need it, with
`;` between them when the decimal separator is a comma.

<a id="cc_views-schedule-to_csv"></a>

### fn `to_csv`

```rust
pub fn to_csv(table: &Table, header: impl Fn(&str) -> String, cell: impl Fn(&Cell) -> String, note: impl Fn(&TableNote) -> String) -> String
```

The table as CSV: `;`-separated when the decimal separator is a comma, so
spreadsheets in those locales open it directly. `header` and `cell`
translate keys.

<a id="cc_views-schedule-max_drawn_rows"></a>

### const `MAX_DRAWN_ROWS`

```rust
pub const MAX_DRAWN_ROWS: usize
```

Most element rows drawn; the rest are counted in a last row.

<a id="cc_views-schedule-split_gap"></a>

### const `SPLIT_GAP`

```rust
pub const SPLIT_GAP: f64
```

Space between the columns of a schedule split on a sheet, millimeters.

<a id="cc_views-schedule-split"></a>

### struct `Split`

```rust
pub struct Split
```

How a schedule placed on a sheet splits into columns side by side
(`cc_core::Viewport::max_height`, `columns`): none of either draws it
whole.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Default`

**Fields**

- `max_height: Option<f64>`

  Tallest column, paper millimeters (the title and headers included).

- `columns: Option<u32>`

  The rows balanced over this many columns (more when a column would
  be taller than `max_height`).


**Methods**

- `pub fn is_none(&self) -> bool`

  Whether it splits nothing.


<a id="cc_views-schedule-drawing_split"></a>

### fn `drawing_split`

```rust
pub fn drawing_split(table: &Table, title: &str, scale: u32, label: &dyn Fn(&str) -> String, note: &dyn Fn(&TableNote) -> String, split: Split) -> crate::Drawing2D
```

A schedule as a drawing, for sheets: a title row, the headers, one row
per element and the totals, ruled like a table, then any table under it
(a bending schedule's summary) with its caption. Sizes are paper
millimeters at the view's `scale` (as the panel diagrams), so a sheet
places it at its printed size; numbers are right-aligned, and `label`
translates the headers and the key cells. Group headings run across
their row; rows with a bar's sketch are as tall as it needs.
Split into columns side by side as `split` says (whole by default): the rows
that do not fit a column continue at the top of the next one to the
right, `SPLIT_GAP` apart, each column with the title and the headers;
the totals and the table under it (the bending summary) end the last
column. A group heading stays with the row after it, and a column holds
at least one row however low it may be.

<a id="mod-cc_views-shadow"></a>

## `cc_views::shadow`

<sub>`crates/cc_views/src/shadow.rs`</sub>

The shadows a view's sun casts in projected views and plans, as exact
polygons (see `crate::projected::render`).
Every opaque face of the model that is not edge-on to the sun casts; a
face turned to the sun catches. The shadow on a face is the union of the
casters standing in front of its plane, slid along the sun's rays onto
that plane and kept within the face (`cc_geom::region::covered`); the
ground catches them the same way on a level plane. A closed convex
solid (a box, a round column) casts as one polygon, the hull of its
points.
Which faces catch them is the view's (`Catch`), as drawings are read:

- Elevations and 3D views: everything casts on everything shown.
- Floor plans read the site. The whole model the view shows casts, what
  stands above the cut plane too (upper storeys, roofs, eaves, the beams
  of a pergola), on every face seen from above and on the ground, as
  the sun does: under an eave, a porch or a pergola too. Only what is
  indoors catches nothing (`Indoors`): the part of a face, or of the
  ground, within a space indoors and under a floor, roof or ceiling, is
  taken out of its shadows (`region::covered_except`), so the rooms
  keep their plain shading. Ceiling plans draw no shadows.
- Sections: what the section cuts away (the model in front of its line)
  casts nothing, the rest casts as it is drawn, closed by its cut; and
  the faces indoors catch nothing, by the same rule, so the rooms cut
  show their plain shading while the fronts, roofs and ground seen
  beyond keep their shadows, an eave's on the wall under it among them.
Bounded: a grid over the casters seen from the sun finds those whose
boxes reach a face, and the faces that cast, the casters tested and
looked at, the points of one union and the points of a whole view are
limited. Past the limit of one union only its face goes without
shadows; past a limit over the view the faces after it do (those found
stay); past the casters' limit the view gets none. The drawing says
when shadows were left out (`crate::Drawing2D::shadows_left_out`).

**Items:** [`MAX_CASTERS`](#cc_views-shadow-max_casters) · [`MAX_UNION_POINTS`](#cc_views-shadow-max_union_points) · [`MAX_POINTS`](#cc_views-shadow-max_points) · [`MAX_LOOKS`](#cc_views-shadow-max_looks) · [`MAX_TESTS`](#cc_views-shadow-max_tests) · [`FACE_PROBE`](#cc_views-shadow-face_probe) · [`TEXTURES_AMBIENT`](#cc_views-shadow-textures_ambient) · [`Skip`](#cc_views-shadow-skip) · [`Shadows`](#cc_views-shadow-shadows) · [`Catch`](#cc_views-shadow-catch) · [`OPEN_AIR`](#cc_views-shadow-open_air) · [`Indoors`](#cc_views-shadow-indoors) · [`Storey`](#cc_views-shadow-storey) · [`point_within`](#cc_views-shadow-point_within) · [`textures_light`](#cc_views-shadow-textures_light) · [`veil`](#cc_views-shadow-veil) · [`ground_veil`](#cc_views-shadow-ground_veil) · [`Scene`](#cc_views-shadow-scene)

<a id="cc_views-shadow-max_casters"></a>

### const `MAX_CASTERS`

```rust
pub const MAX_CASTERS: usize
```

Most faces that cast in one view.

<a id="cc_views-shadow-max_union_points"></a>

### const `MAX_UNION_POINTS`

```rust
pub const MAX_UNION_POINTS: usize
```

Most points of the casters over one face (or the ground). The most
shaded face of a two-storey house's elevation (issue #731) unites 70,000
in about half a second.

<a id="cc_views-shadow-max_points"></a>

### const `MAX_POINTS`

```rust
pub const MAX_POINTS: usize
```

Most points of the casters over all the faces of one view.

<a id="cc_views-shadow-max_looks"></a>

### const `MAX_LOOKS`

```rust
pub const MAX_LOOKS: usize
```

Most casters looked at (those whose boxes reach a face) over all the
faces of one view. The elevation of a two-storey house of 130,000
casting faces (issue #731) looks at about 10 million.

<a id="cc_views-shadow-max_tests"></a>

### const `MAX_TESTS`

```rust
pub const MAX_TESTS: usize
```

Most casters tested against the boxes of faces (those over the cells a
face spans, and the large ones) over all the faces of one view; a test
costs far less than a look. That elevation tests about 85 million.

<a id="cc_views-shadow-face_probe"></a>

### const `FACE_PROBE`

```rust
pub(crate) const FACE_PROBE: f64
```

A face is indoors when the point this far in front of it is, meters.

<a id="cc_views-shadow-textures_ambient"></a>

### const `TEXTURES_AMBIENT`

```rust
pub(crate) const TEXTURES_AMBIENT: f64
```

The light a face of the textures style keeps turned away from the sun
at the default shading (a face square to it is fully lit).

<a id="cc_views-shadow-skip"></a>

### struct `Skip`

```rust
pub struct Skip
```

The elements a view's graphics keep out of its shadows.

**Traits:** `Debug`, `Clone`, `Default`, `PartialEq`, `Eq`

**Fields**

- `hidden: BTreeSet<ElementId>`

  Hidden in the view (by category, filter, element, phase, design
  option or temporarily): they neither cast nor catch shadows.

- `clear: BTreeSet<ElementId>`

  Made see-through by the view's graphics: they cast none.


<a id="cc_views-shadow-shadows"></a>

### struct `Shadows`

```rust
pub struct Shadows<'a>
```

The shadows the sun of a view casts.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `ground: Option<f64>`

  The height of the level plane that catches them around the model
  (see `cc_core::Project::sun_ground_height`); `None`: no ground.

- `skip: Option<&'a Skip>`

  The elements left out of them.

- `catch: Catch<'a>`

  The faces that catch them.


<a id="cc_views-shadow-catch"></a>

### enum `Catch`

```rust
pub enum Catch<'a>
```

Which faces of a view catch its sun's shadows, and what casts them.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Default`

**Variants**

- `All`

  Every face shown; what the view cuts away casts nothing
  (elevations, 3D views).

- `Site(&'a Indoors)`

  A floor plan's reading of the site: the whole model shown casts,
  above the cut plane too, on every face and on the ground; what is
  indoors of them catches nothing.

- `Outdoors(&'a Indoors)`

  A section's: what it cuts away casts nothing, and the faces indoors
  catch nothing.


<a id="cc_views-shadow-open_air"></a>

### static `OPEN_AIR`

```rust
pub static OPEN_AIR: Indoors
```

No space indoors: everything catches the sun's shadows.

<a id="cc_views-shadow-indoors"></a>

### struct `Indoors`

```rust
pub struct Indoors
```

The spaces of a model that are indoors, storey by storey, for the
shadows of floor plans and sections.
A storey runs from a level up to the next one (the last one without
end), and its walls are those standing `STOREY_PROBE` above its level
(halfway up a lower storey). The spaces their outlines close, the walls'
own bodies among them (`RoomArrangement::spaces`: rooms, whether or
not a room was placed in them), are indoors when floors, roofs and
ceilings above cover more than `INDOORS_COVER` of them; a storey keeps
them united, as the outlines of what is indoors on it. So a room is
indoors; a courtyard, a walled garden with the eaves over its edge and a
terrace behind a parapet are not, nor is a porch or a garage that walls
do not close.
A point is indoors when it is in one of the spaces of the storey at its
height (`Indoors::holds`) and a floor, roof or ceiling of another
element lies above it (`Scene::above`, `Scene::covers`): the top of
a roof is not, whatever the storey it falls in. A section takes a face
whole, by the point `FACE_PROBE` in front of it, so the face of an
outer wall under an eave, which looks onto the open, keeps the eave's
shadow; a floor plan takes the part of each face seen from above that
is indoors, in the storey `PLAN_PROBE` above it. Spaces closed by
something other than walls (columns, components) are not found: their
faces catch shadows.

**Traits:** `Debug`, `Clone`, `Default`, `PartialEq`

**Fields**

- `storeys: Vec<Storey>`

  The storeys, from the lowest up.

- `failed: bool`

  A limit was passed finding them: the view draws no shadows.


**Methods**

- `pub fn of(project: &Project, geom: &ModelGeometry, skip: Option<&Skip>, detail: DetailLevel) -> Self`

  The spaces indoors of `geom` (the geometry a view shows, at its
  `detail` level, less what `skip` hides: hidden walls close nothing,
  hidden and see-through slabs cover nothing).

- `pub fn holds(&self, p: DVec3) -> bool`

  Whether `p` is in a space indoors of the storey at its height.

- `pub fn is_empty(&self) -> bool`

  Whether no space is indoors.


<a id="cc_views-shadow-storey"></a>

### struct `Storey`

```rust
pub struct Storey
```

A storey and its spaces indoors.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `z: (f64, f64)`

  From this height up to this one, meters (the second not included).

- `spaces: Vec<Vec<DVec2>>`

  The outlines of what is indoors on it, in plan: its spaces indoors
  united (rings that do not overlap, see `region::covered`).


<a id="cc_views-shadow-point_within"></a>

### fn `point_within`

```rust
pub(crate) fn point_within(verts: &[DVec3], normal: DVec3) -> Option<DVec3>
```

A point of the face `verts` (with unit `normal`): the mean of its
corners, or when that lies outside it (a face that is not convex), the
middle of its largest triangle.

<a id="cc_views-shadow-textures_light"></a>

### fn `textures_light`

```rust
pub(crate) fn textures_light(shading: &ShadingSettings, facing: f64) -> f64
```

The light of a face of the textures style at `facing` (the cosine of
its angle to the light): `TEXTURES_AMBIENT` turned away and full
square to it at the default shading; a view's ambient light moves the
first as it moves the shaded style's grey (up to full light at 1).

<a id="cc_views-shadow-veil"></a>

### fn `veil`

```rust
pub fn veil(style: VisualStyle, facing: f64, shading: &ShadingSettings) -> u8
```

The opacity (0 to 255) of the black veil that a cast shadow lays on a
face of `style` at `facing` (the cosine of its angle to the sun), so
that 2D views match the 3D view: in the shaded style the face shows
the shadow's grey (`ShadingSettings::shadow_grey`) under it, in the
textures style it loses the sun's light and darkens as much as the
shaded style's shadow does from its ambient light, in consistent colors
it darkens as the 3D view's unlit faces do. The shadow fades out where
the face turns edge-on to the sun, as in the 3D view. No shadows in the
other styles.

<a id="cc_views-shadow-ground_veil"></a>

### fn `ground_veil`

```rust
pub fn ground_veil(shading: &ShadingSettings) -> u8
```

The opacity (0 to 255) of the black veil of a shadow on the ground:
`GROUND_SHADOW` at the default shading, none to black with the view's
shadow intensity.

<a id="cc_views-shadow-scene"></a>

### struct `Scene`

```rust
pub(crate) struct Scene<'a>
```

What casts shadows in a view, seen from its sun.

*Some fields are private.*

**Methods**

- `pub fn new(geom: &'a ModelGeometry, sun: DVec3, skip: Option<&Skip>, shown: &dyn Fn(&Solid) -> bool, cut: Option<(DVec3, DVec3)>) -> Option<Self>`

  The casters of `geom` under a sun towards unit `sun`: the faces of
  the solids `shown` that `skip` leaves in, opaque and not edge-on to
  the sun, those of a closed convex solid together as one unit; with
  a `cut` plane (a point and the direction kept), only what lies
  beyond it, closed by the cut's caps. `None` when the sun is not a
  finite direction or more than `MAX_CASTERS` faces cast.

- `pub fn covers(geom: &'a ModelGeometry, skip: Option<&Skip>, shown: &dyn Fn(&Solid) -> bool, cut: Option<(DVec3, DVec3)>) -> Option<Self>`

  What covers the faces of `geom` from the sky: the floors, roofs and
  ceilings among the solids `shown` that `skip` leaves in, opaque, as
  the casters of a sun straight overhead. What they lay on a face is
  the part of it that lies under them, and they stand "towards the
  sun" of the points they lie above (see `Scene::above`).

- `pub fn failed(&self) -> bool`

  Whether a limit over the whole view was passed: the faces after it
  catch no shadows, those before keep theirs.

- `pub fn left_out(&self) -> usize`

  How many faces (and the ground) were left without the shadows they
  catch: past a limit, or where their union failed.

- `pub fn above(&self, p: DVec3, apart_from: Option<ElementId>) -> bool`

  Whether a caster stands over the point `p`, towards the sun (for
  `Scene::covers`: whether a floor, roof or ceiling lies above it),
  leaving out everything of the element `apart_from`.

- `pub fn on_face(&mut self, verts: &[DVec3], normal: DVec3, own: (usize, usize), indoors: Option<(&mut Scene<'_>, &Indoors, ElementId)>) -> Vec<Vec<DVec3>>`

  The shadows cast on the face `own` (its solid and face in the
  geometry) with outline `verts` and unit `normal`: rings in its
  plane (see `region::covered`). None on a face turned away from the
  sun or edge-on to it.
  With what is `indoors` (a floor plan's faces, seen from above): the
  scene of what covers from the sky (`Scene::covers`), the spaces
  indoors and the face's element, the part of the face that is
  indoors catches nothing: it is taken out of its shadows. A limit
  passed by the cover is passed by this scene too.

- `pub fn on_ground(&mut self, z: f64, bounds: (DVec3, DVec3), indoors: Option<(&mut Scene<'_>, &Indoors)>) -> Vec<Vec<DVec3>>`

  The shadows cast on the level plane at height `z` around a model
  within `bounds`: rings at that height, no farther from the model
  than the shadows of a sun `MIN_GROUND_ALTITUDE_DEG` up reach.
  With what is `indoors` (the scene of what covers from the sky,
  `Scene::covers`, and the spaces indoors), none where the plane is
  indoors: within a space and under a floor, roof or ceiling.


<a id="mod-cc_views-shaping"></a>

## `cc_views::shaping`

<sub>`crates/cc_views/src/shaping.rs`</sub>

Where the glyphs of a line of text go: one glyph per character, each
after the other by its advance, except in the runs that need shaping
(text with combining marks, Thai, Lao), which the font's OpenType layout
(GSUB and GPOS, applied by `harfrust`) sets: marks are placed on their
bases and on each other (a Thai tone mark over an upper vowel, issue
#641), and glyphs are replaced where the script asks for it.
Text without such characters is laid out as it always was (no kerning,
no ligatures), so its width and its output do not change. Text is set
left to right: right-to-left scripts are not handled.

**Items:** [`needs_shaping`](#cc_views-shaping-needs_shaping) · [`Char`](#cc_views-shaping-char) · [`Placed`](#cc_views-shaping-placed) · [`Shapers`](#cc_views-shaping-shapers) · [`layout`](#cc_views-shaping-layout)

<a id="cc_views-shaping-needs_shaping"></a>

### fn `needs_shaping`

```rust
pub fn needs_shaping(c: char) -> bool
```

Whether `c` is only right when its run is shaped: a combining mark, or
a character of a script whose marks stack (Thai, Lao).

<a id="cc_views-shaping-char"></a>

### struct `Char`

```rust
pub struct Char
```

A character with the face (an index among the caller's faces) and the
glyph its character map gives it.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `c: char`
- `face: usize`
- `glyph: GlyphId`

<a id="cc_views-shaping-placed"></a>

### struct `Placed`

```rust
pub struct Placed
```

A glyph of a laid out line. Lengths are in the caller's unit (see `layout`).

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `face: usize`
- `glyph: GlyphId`
- `x: f64`

  Where the glyph is drawn from the pen, along the line and above it.

- `y: f64`
- `advance: f64`

  How far the pen moves after it.

- `text: String`

  The characters the glyph stands for: its own, or those of its whole
  cluster on the cluster's first glyph when glyphs and characters do
  not pair up (the others then have none).

- `shaped: bool`

  Set by shaping (its run is written glyph by glyph).


<a id="cc_views-shaping-shapers"></a>

### struct `Shapers`

```rust
pub struct Shapers(RefCell<BTreeMap<usize, Rc<harfrust::ShaperData>>>)
```

The shaping data of the faces in use, made once per face.

**Traits:** `Default`

<a id="cc_views-shaping-layout"></a>

### fn `layout`

```rust
pub fn layout<'a>(chars: &[Char], font: &dyn Fn(usize) -> Option<FontRef<'a>>, advance: &dyn Fn(usize, GlyphId) -> f64, em: f64, shapers: &Shapers) -> Vec<Placed>
```

The glyphs of `chars` in order, with their places. `font` gives a face's
font and `advance` a glyph's advance in the caller's unit, of which an
em is `em` long (1000 for thousandths of an em, the text height for
lengths on paper). Consecutive characters of one face form a run; a run
with a character that `needs_shaping` is shaped, the others (and a run
whose shaping fails) take one glyph per character.

<a id="mod-cc_views-sheet"></a>

## `cc_views::sheet`

<sub>`crates/cc_views/src/sheet.rs`</sub>

Sheet composition: the title block and the placed viewports, as one
drawing in paper millimeters (origin at the bottom-left corner). The
title block is a component type (`ComponentKind::TitleBlock`) whose 2D
pieces draw the border and the block; its texts' `{fields}` are filled
in from the sheet and the project. The application paints the result
and the exporters write it, so the screen and the PDF/SVG files match.

**Items:** [`MARGIN`](#cc_views-sheet-margin) · [`SheetEnv`](#cc_views-sheet-sheetenv) · [`PlacedViewport`](#cc_views-sheet-placedviewport) · [`PlacedCrop`](#cc_views-sheet-placedcrop) · [`PlacedTitle`](#cc_views-sheet-placedtitle) · [`Sheet`](#cc_views-sheet-sheet) · [`compose`](#cc_views-sheet-compose) · [`title_block_drawing`](#cc_views-sheet-title_block_drawing)

<a id="cc_views-sheet-margin"></a>

### const `MARGIN`

```rust
pub const MARGIN: f64
```

The margin of the standard title block's border, millimeters.

<a id="cc_views-sheet-sheetenv"></a>

### struct `SheetEnv`

```rust
pub struct SheetEnv
```

What a sheet's fields read besides the model.

**Traits:** `Debug`, `Clone`

**Fields**

- `today: (i32, u32, u32)`

  Today's date (year, month, day), for `{date}` without an issue date.

- `format_date: fn(i32, u32, u32) -> String`

  Writes a date the way the interface language does.

- `as_indicated: String`

  "As indicated", translated (`{sheet_scale}` with several scales).


<a id="cc_views-sheet-placedviewport"></a>

### struct `PlacedViewport`

```rust
pub struct PlacedViewport
```

A viewport resolved on the sheet (for selection and dragging).

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `index: usize`
- `view: ViewId`
- `center: DVec2`

  Center and half extents of the drawing on the sheet, in millimeters.

- `half: DVec2`
- `title: Option<PlacedTitle>`

  Its title as drawn (schedules, whose title is a row, have none).

- `crop: Option<PlacedCrop>`

  The crop its sides are dragged by on the sheet (issue #655), when
  the view is cropped by a plain rectangle (not turned, edited into a
  polygon or broken; not a 3D view or a schedule).


**Methods**

- `pub fn outline(&self) -> (DVec2, DVec2)`

  The box around the drawing and its title, millimeters (what a
  selected or hovered viewport is outlined by).


<a id="cc_views-sheet-placedcrop"></a>

### struct `PlacedCrop`

```rust
pub struct PlacedCrop
```

The crop of a placed view, as its sides are dragged on the sheet: the
view's crop, or for a view without one the extents of its drawing.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `model: CropBox`

  In the view's coordinates, meters.

- `paper: CropBox`

  On the sheet, millimeters.


**Methods**

- `pub fn k(&self) -> f64`

  Millimeters on the sheet per meter of the view.

- `pub fn to_paper(&self, p: DVec2) -> DVec2`

  Where a point of the view lands on the sheet.


<a id="cc_views-sheet-placedtitle"></a>

### struct `PlacedTitle`

```rust
pub struct PlacedTitle
```

A viewport's title on the sheet, millimeters: where it is picked and dragged.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `origin: DVec2`

  The left end of the line under the title (where the name starts).

- `line_end: DVec2`

  The right end of that line: its length grip.

- `min: DVec2`

  The box around the name, the scale and the line.

- `max: DVec2`

**Methods**

- `pub fn contains(&self, p: DVec2) -> bool`

<a id="cc_views-sheet-sheet"></a>

### struct `Sheet`

```rust
pub struct Sheet
```

A composed sheet.

**Traits:** `Debug`, `Clone`, `Default`

**Fields**

- `paper: DVec2`
- `drawing: Drawing2D`
- `viewports: Vec<PlacedViewport>`

<a id="cc_views-sheet-compose"></a>

### fn `compose`

```rust
pub fn compose(project: &Project, sheet: &View, env: &SheetEnv, mut drawing_of: impl FnMut(&Viewport) -> Option<Rc<Drawing2D>>) -> Option<Sheet>
```

Compose `sheet`; `drawing_of` returns the drawing of a placed view as
its viewport shows it, as printed: a turned view turned (see
`crate::turned`), a schedule split into columns (see
`crate::schedule_on_sheet`). A viewport's extent is its whole drawing,
every column of a split schedule.

<a id="cc_views-sheet-title_block_drawing"></a>

### fn `title_block_drawing`

```rust
pub fn title_block_drawing(pieces: &SheetPieces, expand: &dyn Fn(&str) -> String) -> Drawing2D
```

The drawing of a title block's resolved pieces (paper millimeters),
each text passed through `expand` (the editor fills fields or shows them raw).

<a id="mod-cc_views-sheet_fields"></a>

## `cc_views::sheet_fields`

<sub>`crates/cc_views/src/sheet_fields.rs`</sub>

`{fields}` in title block texts: sheet, project and date values, and
the title block's per-sheet parameters. Unknown keys stay as written.

**Items:** [`KEYS`](#cc_views-sheet_fields-keys) · [`FieldCtx`](#cc_views-sheet_fields-fieldctx) · [`expand`](#cc_views-sheet_fields-expand) · [`expand_with`](#cc_views-sheet_fields-expand_with) · [`value`](#cc_views-sheet_fields-value)

<a id="cc_views-sheet_fields-keys"></a>

### const `KEYS`

```rust
pub const KEYS: [&str; 15]
```

The fixed keys, in the order the editor's menu lists them.

<a id="cc_views-sheet_fields-fieldctx"></a>

### struct `FieldCtx`

```rust
pub struct FieldCtx<'a>
```

What the fields read from.

**Fields**

- `project: &'a Project`
- `sheet: &'a View`
- `def: Option<&'a ComponentDef>`

  The title block definition (for `param:` defaults), if any.

- `today: (i32, u32, u32)`
- `format_date: fn(i32, u32, u32) -> String`
- `as_indicated: &'a str`

  "As indicated", translated.

- `sheets: OnceCell<Vec<ViewId>>`

  The project's sheets in order, worked out on first use (`Default::default()`).


<a id="cc_views-sheet_fields-expand"></a>

### fn `expand`

```rust
pub fn expand(text: &str, ctx: &FieldCtx) -> String
```

Replaces each `{key}` of `text` with its value; `{{` and `}}` are literal
braces, and unknown keys and braces without a match stay as written
(see `field_parts`).

<a id="cc_views-sheet_fields-expand_with"></a>

### fn `expand_with`

```rust
pub fn expand_with(text: &str, lookup: &dyn Fn(&str) -> Option<String>) -> String
```

`expand` with any lookup (the title block editor's sample values).

<a id="cc_views-sheet_fields-value"></a>

### fn `value`

```rust
pub fn value(key: &str, ctx: &FieldCtx) -> Option<String>
```

The value of one field, or `None` for an unknown key.

<a id="mod-cc_views-sun_path"></a>

## `cc_views::sun_path`

<sub>`crates/cc_views/src/sun_path.rs`</sub>

The sun path diagram of a view with a sun (`cc_core::View::sun` with
`show_path`): a compass ring turned to true north on the ground, the
sky dome's path of the sun over the day shown (and, over several days,
over the first and last), its whole hours, sunrise, sunset and the date,
and the sun where it stands.
`diagram` builds it in world coordinates, view-independent and purely
geometric, so it can be drawn over any projection (2D views here, the
live 3D view by the app); `draw` lays it over a view's drawing as an
overlay (`Drawing2D::overlay`): no element, not picked or snapped to,
not cropped, but fitted.

**Items:** [`MIN_RADIUS`](#cc_views-sun_path-min_radius) · [`MAX_RADIUS`](#cc_views-sun_path-max_radius) · [`MAX_POINTS`](#cc_views-sun_path-max_points) · [`SunLineKind`](#cc_views-sun_path-sunlinekind) · [`SunLine`](#cc_views-sun_path-sunline) · [`SunText`](#cc_views-sun_path-suntext) · [`SunLabelKind`](#cc_views-sun_path-sunlabelkind) · [`SunLabel`](#cc_views-sun_path-sunlabel) · [`SunDiagram`](#cc_views-sun_path-sundiagram) · [`diagram`](#cc_views-sun_path-diagram) · [`GRID_COLOR`](#cc_views-sun_path-grid_color) · [`GRID_WEIGHT`](#cc_views-sun_path-grid_weight) · [`BAND_COLOR`](#cc_views-sun_path-band_color) · [`PATH_COLOR`](#cc_views-sun_path-path_color) · [`PATH_WEIGHT`](#cc_views-sun_path-path_weight) · [`RANGE_WEIGHT`](#cc_views-sun_path-range_weight) · [`DOT_RADIUS_MM`](#cc_views-sun_path-dot_radius_mm) · [`SUN_FILL`](#cc_views-sun_path-sun_fill) · [`SUN_OUTLINE`](#cc_views-sun_path-sun_outline) · [`SUN_OUTLINE_WEIGHT`](#cc_views-sun_path-sun_outline_weight) · [`MIN_SUN_RADIUS_MM`](#cc_views-sun_path-min_sun_radius_mm) · [`CARDINAL_SIZE`](#cc_views-sun_path-cardinal_size) · [`TIME_SIZE`](#cc_views-sun_path-time_size) · [`DATE_SIZE`](#cc_views-sun_path-date_size) · [`LABEL_GAP_MM`](#cc_views-sun_path-label_gap_mm) · [`label_anchor`](#cc_views-sun_path-label_anchor) · [`on_horizon`](#cc_views-sun_path-on_horizon) · [`stacked_on`](#cc_views-sun_path-stacked_on) · [`half_extent`](#cc_views-sun_path-half_extent) · [`text_width`](#cc_views-sun_path-text_width) · [`time_text`](#cc_views-sun_path-time_text) · [`date_text`](#cc_views-sun_path-date_text) · [`label_text`](#cc_views-sun_path-label_text) · [`draw`](#cc_views-sun_path-draw)

<a id="cc_views-sun_path-min_radius"></a>

### const `MIN_RADIUS`

```rust
pub const MIN_RADIUS: f64
```

Smallest and largest radius of the diagram, meters.

<a id="cc_views-sun_path-max_radius"></a>

### const `MAX_RADIUS`

```rust
pub const MAX_RADIUS: f64
```

<a id="cc_views-sun_path-max_points"></a>

### const `MAX_POINTS`

```rust
pub const MAX_POINTS: usize
```

Most points a diagram holds (lines, dots and labels together).

<a id="cc_views-sun_path-sunlinekind"></a>

### enum `SunLineKind`

```rust
pub enum SunLineKind
```

What a line of the diagram is.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Ring`

  A circle of the compass ring (the inner at the radius, then the outer).

- `Tick`

  A tick of the compass every 15 degrees.

- `Axis`

  The north-south and east-west axes.

- `Path`

  The sun's path over the day shown.

- `PathRange`

  The path over the first or last day of a study over several days.


<a id="cc_views-sun_path-sunline"></a>

### struct `SunLine`

```rust
pub struct SunLine
```

A polyline of the diagram, world coordinates.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `pts: Vec<DVec3>`
- `closed: bool`
- `kind: SunLineKind`

<a id="cc_views-sun_path-suntext"></a>

### enum `SunText`

```rust
pub enum SunText
```

What a label says, to be written in the reader's language.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Variants**

- `Key(&'static str)`

  A translation key (the cardinal points).

- `Time(f64)`

  A time of day, minutes after local midnight.

- `Date(SunDate)`

  A date.


<a id="cc_views-sun_path-sunlabelkind"></a>

### enum `SunLabelKind`

```rust
pub enum SunLabelKind
```

What a label marks.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Cardinal`
- `Sunrise`
- `Sunset`
- `Date`
- `Now`

  The time of the sun shown.


<a id="cc_views-sun_path-sunlabel"></a>

### struct `SunLabel`

```rust
pub struct SunLabel
```

A label of the diagram at `pos`, pushed away from it along `out` (a
unit direction in world coordinates, or zero).

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `pos: DVec3`
- `text: SunText`
- `kind: SunLabelKind`
- `out: DVec3`

<a id="cc_views-sun_path-sundiagram"></a>

### struct `SunDiagram`

```rust
pub struct SunDiagram
```

A sun path diagram in world coordinates (see the module's documentation).

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `center: DVec3`

  The center of the compass, on the ground plane.

- `radius: f64`

  The radius of the compass ring and of the sky dome.

- `lines: Vec<SunLine>`
- `dots: Vec<DVec3>`

  Whole hours on the day's path, and the frames of a study on that day.

- `labels: Vec<SunLabel>`
- `sun: Option<DVec3>`

  The sun's place on the dome (`None` below the horizon).

- `sun_radius: f64`

  The radius of the sun's disc, meters.


**Methods**

- `pub fn point_count(&self) -> usize`

  How many points it holds (lines, dots, labels and the sun).


<a id="cc_views-sun_path-diagram"></a>

### fn `diagram`

```rust
pub fn diagram(project: &Project, geom: &ModelGeometry, view: &View) -> Option<SunDiagram>
```

The sun path diagram of `view`: `None` unless it takes a sun, has one and
shows its path. Centered on the plan center of the model's extents in
`geom` (the geometry the view shows; the origin for an empty model), on
the ground level's plane (else the bottom of the extents), with a radius
of three quarters of the extents' plan diagonal within
`MIN_RADIUS`..=`MAX_RADIUS`. Every point is finite, and there are at
most `MAX_POINTS`.

<a id="cc_views-sun_path-grid_color"></a>

### const `GRID_COLOR`

```rust
pub const GRID_COLOR: [u8; 3]
```

Lines of the compass: neutral grey-blue (RGB; weights are pen weights, mm).

<a id="cc_views-sun_path-grid_weight"></a>

### const `GRID_WEIGHT`

```rust
pub const GRID_WEIGHT: f64
```

<a id="cc_views-sun_path-band_color"></a>

### const `BAND_COLOR`

```rust
pub const BAND_COLOR: [u8; 4]
```

The band between the two circles of the ring (RGBA).

<a id="cc_views-sun_path-path_color"></a>

### const `PATH_COLOR`

```rust
pub const PATH_COLOR: [u8; 3]
```

The sun's path: amber.

<a id="cc_views-sun_path-path_weight"></a>

### const `PATH_WEIGHT`

```rust
pub const PATH_WEIGHT: f64
```

<a id="cc_views-sun_path-range_weight"></a>

### const `RANGE_WEIGHT`

```rust
pub const RANGE_WEIGHT: f64
```

<a id="cc_views-sun_path-dot_radius_mm"></a>

### const `DOT_RADIUS_MM`

```rust
pub const DOT_RADIUS_MM: f64
```

Radius of an hour's dot on paper, mm.

<a id="cc_views-sun_path-sun_fill"></a>

### const `SUN_FILL`

```rust
pub const SUN_FILL: [u8; 4]
```

The sun's disc (RGBA) and its outline.

<a id="cc_views-sun_path-sun_outline"></a>

### const `SUN_OUTLINE`

```rust
pub const SUN_OUTLINE: [u8; 3]
```

<a id="cc_views-sun_path-sun_outline_weight"></a>

### const `SUN_OUTLINE_WEIGHT`

```rust
pub const SUN_OUTLINE_WEIGHT: f64
```

<a id="cc_views-sun_path-min_sun_radius_mm"></a>

### const `MIN_SUN_RADIUS_MM`

```rust
pub const MIN_SUN_RADIUS_MM: f64
```

Smallest radius of the sun's disc on paper, mm.

<a id="cc_views-sun_path-cardinal_size"></a>

### const `CARDINAL_SIZE`

```rust
pub const CARDINAL_SIZE: f64
```

Text heights on paper, mm.

<a id="cc_views-sun_path-time_size"></a>

### const `TIME_SIZE`

```rust
pub const TIME_SIZE: f64
```

<a id="cc_views-sun_path-date_size"></a>

### const `DATE_SIZE`

```rust
pub const DATE_SIZE: f64
```

<a id="cc_views-sun_path-label_gap_mm"></a>

### const `LABEL_GAP_MM`

```rust
pub const LABEL_GAP_MM: f64
```

Gap between a label and its point on paper, mm.

<a id="cc_views-sun_path-label_anchor"></a>

### fn `label_anchor`

```rust
pub fn label_anchor(d: &SunDiagram, l: &SunLabel) -> DVec3
```

The point a label is laid out from, world coordinates: a label on the
horizon (see `on_horizon`) stands past the compass's ticks along its
`out`, clear of the ring; the others at their point.

<a id="cc_views-sun_path-on_horizon"></a>

### fn `on_horizon`

```rust
pub fn on_horizon(d: &SunDiagram, l: &SunLabel) -> bool
```

Whether `l` marks a point on the horizon: a sunrise, a sunset, or a
date at the sunrise (a polar day's date stands on the path, above it).

<a id="cc_views-sun_path-stacked_on"></a>

### fn `stacked_on`

```rust
pub fn stacked_on(d: &SunDiagram, index: usize) -> Option<usize>
```

The label that the label at `index` stacks beyond, further from the
ring: a date on the sunrise's time at the same point.

<a id="cc_views-sun_path-half_extent"></a>

### fn `half_extent`

```rust
pub fn half_extent(dir: DVec2, width: f64, height: f64) -> f64
```

Half the extent along the unit direction `dir` of a text box `width`
wide and `height` tall (axis aligned).

<a id="cc_views-sun_path-text_width"></a>

### fn `text_width`

```rust
pub fn text_width(text: &str, size: f64) -> f64
```

The approximate width of `text` written `size` tall (wide characters,
such as CJK ones, a full size; others six tenths of it).

<a id="cc_views-sun_path-time_text"></a>

### fn `time_text`

```rust
pub fn time_text(minutes: f64) -> String
```

A time of day as `HH:MM` (minutes after midnight, any day).

<a id="cc_views-sun_path-date_text"></a>

### fn `date_text`

```rust
pub fn date_text(date: SunDate, label: &dyn Fn(&str) -> String) -> String
```

`date` in the reader's language: the pattern `label` gives for
`DATE_PATTERN_KEY`, else ISO `YYYY-MM-DD`.

<a id="cc_views-sun_path-label_text"></a>

### fn `label_text`

```rust
pub fn label_text(text: SunText, label: &dyn Fn(&str) -> String) -> String
```

The text of a label in the reader's language.

<a id="cc_views-sun_path-draw"></a>

### fn `draw`

```rust
pub fn draw(d: &mut Drawing2D, project: &Project, geom: &ModelGeometry, view: &View, label: &dyn Fn(&str) -> String)
```

Lay `view`'s sun path diagram over `d` (nothing when it has none), last
and counted in `Drawing2D::overlay`: plans in plan coordinates, the
other views through their frame (`crate::projected::view_frame`),
with no hidden lines removed and no element.

<a id="mod-cc_views-tag"></a>

## `cc_views::tag`

<sub>`crates/cc_views/src/tag.rs`</sub>

Tags of elements in plans (see `cc_core::tag`): each target finds its
tag's default spot (`TagSpot`), and `draw` draws the tag there as
its type's style says, moved, turned, retyped or hidden as the view's
placement for the element says. Every primitive belongs to the element,
so a tag hides and highlights with it.
The text lines are laid out on a pitch of 1.44 times the largest text
(3.6 mm for 2.5 mm text); an empty line is not drawn but keeps its place.

**Items:** [`TagCtx`](#cc_views-tag-tagctx) · [`Align`](#cc_views-tag-align) · [`TagSpot`](#cc_views-tag-tagspot) · [`Tag`](#cc_views-tag-tag) · [`style_of`](#cc_views-tag-style_of) · [`prepare`](#cc_views-tag-prepare) · [`expand_line`](#cc_views-tag-expand_line) · [`expand`](#cc_views-tag-expand) · [`field`](#cc_views-tag-field) · [`readable`](#cc_views-tag-readable) · [`draw`](#cc_views-tag-draw) · [`draw_fitting`](#cc_views-tag-draw_fitting) · [`symbol_outline`](#cc_views-tag-symbol_outline) · [`draw_symbol_component`](#cc_views-tag-draw_symbol_component) · [`fill_fields`](#cc_views-tag-fill_fields)

<a id="cc_views-tag-tagctx"></a>

### struct `TagCtx`

```rust
pub struct TagCtx<'a>
```

What tags are drawn with in one view.

**Fields**

- `project: &'a Project`
- `geom: &'a ModelGeometry`
- `scale: u32`
- `placements: &'a BTreeMap<ElementId, TagPlacement>`

  The view's adjustments, by element.

- `types: &'a BTreeMap<TagTarget, ElementTypeId>`

  The view's tag type per target.

- `label: &'a dyn Fn(&str) -> String`

  Translates the keys some fields give (yes/no, kinds).


**Methods**

- `pub fn mm(&self) -> f64`

  Model meters per paper millimeter.


<a id="cc_views-tag-align"></a>

### enum `Align`

```rust
pub enum Align
```

How a tag's box sits on its spot's point.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Center`

  Centered on it (doors, windows).

- `LeftBottom`

  Its bottom-left corner on it (columns, footings).

- `CenterBottom`

  Its bottom middle on it, along the spot's direction (beams).

- `FirstBaseline`

  The first line's baseline 0.4 mm above it, the lines centered under
  one another (rooms); a symbol is centered on it.


<a id="cc_views-tag-tagspot"></a>

### struct `TagSpot`

```rust
pub struct TagSpot
```

Where a target puts its tag before the view moves it.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `point: DVec2`
- `anchor: DVec2`

  The point of the element a leader runs to.

- `host_dir: Option<DVec2>`

  The host's direction, for tags that turn with it (already readable).

- `align: Align`

<a id="cc_views-tag-tag"></a>

### struct `Tag`

```rust
pub struct Tag<'a>
```

A tag ready to draw: its style and expanded lines.

**Fields**

- `element: ElementId`
- `style: Cow<'a, TagStyle>`
- `lines: Vec<(String, f64)>`

  Each line's text (empty lines keep their place) and size.

- `placement: TagPlacement`

**Methods**

- `pub fn half(&self, align: Align, mm: f64) -> DVec2`

  Half the size of the tag's box at `align`, meters (unturned).


<a id="cc_views-tag-style_of"></a>

### fn `style_of`

```rust
pub fn style_of<'a>(ctx: &TagCtx<'a>, e: &Element, target: TagTarget) -> Cow<'a, TagStyle>
```

The style `ctx`'s view tags `e` (of `target`) with.

<a id="cc_views-tag-prepare"></a>

### fn `prepare`

```rust
pub fn prepare<'a>(ctx: &TagCtx<'a>, e: &Element, target: TagTarget) -> Option<Tag<'a>>
```

The tag of `e` in `ctx`'s view, or `None` when it is hidden or writes nothing.

<a id="cc_views-tag-expand_line"></a>

### fn `expand_line`

```rust
pub fn expand_line(ctx: &TagCtx, e: &Element, template: &str) -> String
```

`template` with its fields filled in for `e`, trimmed, its runs of
whitespace made single spaces, except two or more spaces the template
itself writes between two words, kept as two ("ES Ø100  i = 1 %").

<a id="cc_views-tag-expand"></a>

### fn `expand`

```rust
pub fn expand(ctx: &TagCtx, e: &Element, template: &str) -> String
```

`template` with each `{Field}` replaced by `e`'s value (unknown fields by nothing).

<a id="cc_views-tag-field"></a>

### fn `field`

```rust
pub fn field(ctx: &TagCtx, e: &Element, key: &str) -> String
```

The value of the field `key` for `e`, as a tag writes it.

<a id="cc_views-tag-readable"></a>

### fn `readable`

```rust
pub fn readable(mut dir: DVec2) -> DVec2
```

Make `dir` read left to right or bottom to top.

<a id="cc_views-tag-draw"></a>

### fn `draw`

```rust
pub fn draw(d: &mut Drawing2D, ctx: &TagCtx, tag: &Tag, spot: TagSpot, crossed: bool)
```

Draw `tag` at `spot` (moved by its placement's offset), with a leader
back to the element when its leader mode says so, and record its box so
it can be dragged and turned (a click on a room's tag still picks the
room). `crossed` crosses the tag out (a room not enclosed, when the
style says so).

<a id="cc_views-tag-draw_fitting"></a>

### fn `draw_fitting`

```rust
pub fn draw_fitting(d: &mut Drawing2D, ctx: &TagCtx, key: String, tag: &Tag, spot: TagSpot)
```

`draw` for the label of a fitting, recorded under its `key` (see
`cc_core::tag::fitting_key`) instead of as its element's tag.

<a id="cc_views-tag-symbol_outline"></a>

### fn `symbol_outline`

```rust
pub(crate) fn symbol_outline(symbol: TagSymbol, lo: DVec2, hi: DVec2) -> Vec<DVec2>
```

The points of a symbol filling the box `lo`..`hi` in the tag's frame
(the two ends of an underline).

<a id="cc_views-tag-draw_symbol_component"></a>

### fn `draw_symbol_component`

```rust
pub fn draw_symbol_component(d: &mut Drawing2D, p: &Project, type_id: ElementTypeId, (center, angle, scale): (DVec2, f64, u32), element: Option<ElementId>, fill: &dyn Fn(&str) -> String)
```

The detail component `type_id` drawn as a symbol (a tag, a grid bubble,
a view mark) at `center`, turned `angle`, at 1:`scale`: its meters are
paper millimeters times 1000, its texts written by `fill`. Nothing is
drawn when the type is not a detail component.

<a id="cc_views-tag-fill_fields"></a>

### fn `fill_fields`

```rust
pub fn fill_fields(template: &str, value: &dyn Fn(&str) -> Option<String>) -> String
```

`template` with each `{Field}` replaced by what `value` gives for its
key (`None`: nothing).

<a id="mod-cc_views-text_fonts"></a>

## `cc_views::text_fonts`

<sub>`crates/cc_views/src/text_fonts.rs`</sub>

The fonts a text style can choose (`cc_core::TextFont`): the bundled
families, then those installed on this computer, found by family name.
Text with no chosen font does not come here: it is drawn as it always
was. Text with one is drawn, measured and exported with the same face
everywhere. Characters the face lacks come from Inter, then from the
system's fonts for other scripts (`crate::fonts::fallbacks`).
Font files are data from outside: an unreadable one is left out of the
list, or stood in for by Inter, and never stops anything.

**Items:** [`CHAR_WIDTH`](#cc_views-text_fonts-char_width) · [`INTER`](#cc_views-text_fonts-inter) · [`Family`](#cc_views-text_fonts-family) · [`Styles`](#cc_views-text_fonts-styles) · [`bundled`](#cc_views-text_fonts-bundled) · [`installed`](#cc_views-text_fonts-installed) · [`styles`](#cc_views-text_fonts-styles) · [`Face`](#cc_views-text_fonts-face) · [`face`](#cc_views-text_fonts-face) · [`stand_in`](#cc_views-text_fonts-stand_in) · [`file_name`](#cc_views-text_fonts-file_name) · [`missing`](#cc_views-text_fonts-missing) · [`faces_for`](#cc_views-text_fonts-faces_for) · [`baseline`](#cc_views-text_fonts-baseline) · [`width`](#cc_views-text_fonts-width) · [`widest`](#cc_views-text_fonts-widest) · [`name_image`](#cc_views-text_fonts-name_image)

<a id="cc_views-text_fonts-char_width"></a>

### const `CHAR_WIDTH`

```rust
pub const CHAR_WIDTH: f64
```

Average character width, as a fraction of the text size, of text with no
chosen font (whose width is estimated).

<a id="cc_views-text_fonts-inter"></a>

### const `INTER`

```rust
pub const INTER: &str
```

The family that stands in for one that is missing.

<a id="cc_views-text_fonts-family"></a>

### struct `Family`

```rust
pub struct Family
```

An installed family: where each of its faces is.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `name: String`

*Some fields are private.*

<a id="cc_views-text_fonts-styles"></a>

### struct `Styles`

```rust
pub struct Styles
```

Which styles a family has besides its regular one.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Fields**

- `bold: bool`
- `italic: bool`

<a id="cc_views-text_fonts-bundled"></a>

### fn `bundled`

```rust
pub fn bundled() -> impl Iterator<Item = &'static str>
```

The names of the bundled families, in the order they are offered.

<a id="cc_views-text_fonts-installed"></a>

### fn `installed`

```rust
pub fn installed() -> &'static [Family]
```

The families installed on this computer, by name, without those that
are bundled. Read from the font folders the first time.

<a id="cc_views-text_fonts-styles"></a>

### fn `styles`

```rust
pub fn styles(name: &str) -> Option<Styles>
```

The styles of the family `name`; `None` when this computer lacks it.

<a id="cc_views-text_fonts-face"></a>

### struct `Face`

```rust
pub struct Face
```

A face ready to use.

**Fields**

- `font: FontRef<'static>`
- `data: &'static [u8]`

  Its file and its index in it.

- `index: u32`
- `missing: bool`

  The family is not on this computer, or its file cannot be read: the
  face is Inter's.


*Some fields are private.*

<a id="cc_views-text_fonts-face"></a>

### fn `face`

```rust
pub fn face(font: &TextFont) -> Option<&'static Face>
```

The face of `font` (the default font reads as Inter's). Each one is read
once and kept: a project uses a handful.

<a id="cc_views-text_fonts-stand_in"></a>

### fn `stand_in`

```rust
pub fn stand_in(font: &TextFont) -> Option<&'static Face>
```

Inter in the style of `font`, for the characters its own face lacks.

<a id="cc_views-text_fonts-file_name"></a>

### fn `file_name`

```rust
pub fn file_name(font: &TextFont) -> String
```

The name of the file of `font`, for programs that look for it by that
(one this computer lacks is guessed from its family).

<a id="cc_views-text_fonts-missing"></a>

### fn `missing`

```rust
pub fn missing<'a>(fonts: impl IntoIterator<Item = &'a TextFont>) -> Vec<String>
```

The families of `fonts` this computer lacks, by name.

<a id="cc_views-text_fonts-faces_for"></a>

### fn `faces_for`

```rust
pub fn faces_for(text: &str, font: &TextFont) -> Vec<FontRef<'static>>
```

The faces the characters of `text` come from: `font`'s, Inter's and,
when neither has them all, the system's fonts for other scripts.

<a id="cc_views-text_fonts-baseline"></a>

### fn `baseline`

```rust
pub fn baseline(anchor: crate::Anchor) -> f64
```

How far above a text's point its baseline is, in text heights: with
the bottom at the point, the letters' tails reach down to it.

<a id="cc_views-text_fonts-width"></a>

### fn `width`

```rust
pub fn width(text: &str, size: f64, font: &TextFont) -> f64
```

Width of one line of `text`, `size` high, in the unit of `size`: as
`font` sets it or, with the default font, estimated from its characters.

<a id="cc_views-text_fonts-widest"></a>

### fn `widest`

```rust
pub fn widest<'a>(lines: impl IntoIterator<Item = &'a str>, size: f64, font: &TextFont) -> f64
```

The widest of `lines`, as `width`.

<a id="cc_views-text_fonts-name_image"></a>

### fn `name_image`

```rust
pub fn name_image(family: &str, height: u32) -> Option<crate::raster::Rgba>
```

The name of `family` written in itself, as an image `height` pixels
high (white, with the letters in its alpha). `None` when the font cannot
write its name (symbol fonts) or cannot be read. The file is not kept.

<a id="mod-cc_views-topography"></a>

## `cc_views::topography`

<sub>`crates/cc_views/src/topography.rs`</sub>

Terrain in floor plans: contour lines (majors heavier) and the boundary
below the cut plane; where the cut plane crosses the surface, the earth
above it hatched in the type's material and outlined as cut.
Building pads: their outline with their elevation, ticks across their
slopes (long and short in turn, the short ones from the top of the
slope), the daylight line, and the existing ground's contours dashed
where the pads changed it.

**Items:** [`draw`](#cc_views-topography-draw)

<a id="cc_views-topography-draw"></a>

### fn `draw`

```rust
pub(crate) fn draw(d: &mut Drawing2D, project: &Project, geom: &ModelGeometry, level: LevelId, cut_z: f64, scale: u32)
```

The terrain surfaces of `level` in its floor plan cut at `cut_z`.

<a id="mod-cc_views-trench"></a>

## `cc_views::trench`

<sub>`crates/cc_views/src/trench.rs`</sub>

Trenches (`cc_geom::trench`): their outline in plans and their profile,
filled layer by layer, in sections.

**Items:** [`plan`](#cc_views-trench-plan) · [`section`](#cc_views-trench-section)

<a id="cc_views-trench-plan"></a>

### fn `plan`

```rust
pub(crate) fn plan(d: &mut Drawing2D, project: &Project, geom: &ModelGeometry, level: LevelId, seen: impl Fn(f64) -> bool)
```

The trenches of `level`, and those `seen` says reach under its floor:
the edge at the ground and, dashed, the bottom's where the sides slope.

<a id="cc_views-trench-section"></a>

### fn `section`

```rust
pub(crate) fn section(d: &mut Drawing2D, project: &Project, geom: &ModelGeometry, frame: &Frame, scale: u32)
```

Where the section plane of `frame` cuts the trenches: over the earth
they are dug in, under what lies in them.

{% endraw %}
