# `cc_geom` API

{% raw %}
[← API reference](index.md) · Generated from the source by `cargo run -p api_doc`; edit the doc comments, not this page.

Derived geometry for ConstructCraft.
`ModelGeometry::build` turns a `cc_core::Project` into boundary
representation `Solid`s (planar polygon faces) that feed the 3D renderer,
elevations and sections, plus `WallGeom` and `BeamGeom` data used by plan views.

## Modules

| Module | Items | Summary |
|---|---|---|
| [`cc_geom`](#mod-cc_geom) | 0 | Derived geometry for ConstructCraft. |
| [`cc_geom::analytical`](#mod-cc_geom-analytical) | 5 | The analytical model: columns and beams as center lines (members) between shared points (nodes), for structural analysis programs. |
| [`cc_geom::bar_marks`](#mod-cc_geom-bar_marks) | 9 | Bar marks: the mark of every bar of every reinforcement set (see `cc_core::bar_marks`), resolved by a pure, deterministic function of the project and its bars. |
| [`cc_geom::bar_shape`](#mod-cc_geom-bar_shape) | 3 | The shape of a bar as a bending schedule describes it: open or closed, its legs in order with their lengths, the radii and turns of arc legs and the bends between legs, read from the bar's center line (and the hooks that close a stirrup or end a tie, as legs marked `hook`). |
| [`cc_geom::beam`](#mod-cc_geom-beam) | 7 | Structural framing joins: a beam end inside a structural column stops at the column's face, and beam ends meet other beams the way walls do (a mitered L corner, a butt T against the side of a beam, a collinear pair running through a junction of three or more). |
| [`cc_geom::build`](#mod-cc_geom-build) | 16 |  |
| [`cc_geom::buried`](#mod-cc_geom-buried) | 2 | The ground over a run in plan (issue #691): its profile along the line, and the fewest points that follow it, for pipes laid at a cover depth. |
| [`cc_geom::cap_rebar`](#mod-cc_geom-cap_rebar) | 4 | Pile cap reinforcement: the bars of a cap's sets, laid out from its layout and outline when the geometry is built, so they follow its type. |
| [`cc_geom::clash`](#mod-cc_geom-clash) | 2 | Clash detection: the elements of one set whose bodies run into those of another (see `cc_core::clash`). |
| [`cc_geom::component`](#mod-cc_geom-component) | 6 | Component pieces as solids: the definition's pieces resolved with their parameter values, and the void pieces cut out of the solid pieces they overlap. |
| [`cc_geom::connection`](#mod-cc_geom-connection) | 17 | Steel and timber connections (see `cc_core::connection`): the plates and bolts of each, derived from its member's geometry on every build, so they follow the member. |
| [`cc_geom::coplanar`](#mod-cc_geom-coplanar) | 1 | Coplanar faces of an imported mesh merged into polygons: the triangles a file splits a flat face into come back as one face, so views draw no diagonals across it and the piece holds fewer faces. |
| [`cc_geom::csg`](#mod-cc_geom-csg) | 3 | Boolean operations on closed polygon meshes with binary space partitioning trees (the classic BSP-tree CSG algorithm: each solid's polygons are clipped against the other's tree). |
| [`cc_geom::curtain`](#mod-cc_geom-curtain) | 6 | Curtain walls in the world: the panels and mullions of a wall's grid (see `cc_core::curtain`). |
| [`cc_geom::cut`](#mod-cc_geom-cut) | 2 | Plane cuts used by sections and plan views. |
| [`cc_geom::faces`](#mod-cc_geom-faces) | 9 | The faces of a column's section, a given distance inside it: where its longitudinal bars stand and its stirrups run. |
| [`cc_geom::finish`](#mod-cc_geom-finish) | 2 | Derived room-finish quantities of a room: floor and ceiling plan area, wall face area with opening deductions, and base/skirting run length. |
| [`cc_geom::fitting_catalog`](#mod-cc_geom-fitting_catalog) | 20 | Fittings matched to the catalog of their pipes' series. |
| [`cc_geom::hydraulics`](#mod-cc_geom-hydraulics) | 15 | Steady flow in a branched pressure network (issue #689): the flow in each pipe from what its outlets take, the head lost in it by friction and at its fittings and valves, and the pressure left at every node. |
| [`cc_geom::level_mark`](#mod-cc_geom-level_mark) | 6 | The levels a level mark writes: measured from the floors under its point unless the mark sets them. |
| [`cc_geom::lightning`](#mod-cc_geom-lightning) | 4 | Lightning protection in the model: where an air terminal stands on a roof, and a simplified coverage check of the roofs by the air termination (air terminals and roof conductors). |
| [`cc_geom::link`](#mod-cc_geom-link) | 2 | Linked models (see `cc_core::link`) as the views of the host take them: the linked project and its geometry, read by the engine and attached to the host's `ModelGeometry::links`, with where the link places them. |
| [`cc_geom::mass`](#mod-cc_geom-mass) | 4 | Conceptual masses: the body of a mass (an extrusion, or a loft between two outlines) and its mass floors, the sections at the levels it lists. |
| [`cc_geom::mep`](#mod-cc_geom-mep) | 16 | Pipes, conduits and cable trays: each pipe or conduit segment is a cylinder of its type's diameter along its center line, each cable tray an open channel (or a ladder) of its type's section around it, colored by its system. |
| [`cc_geom::mep_net`](#mod-cc_geom-mep_net) | 7 | The networks formed by pipes, conduits and cable trays: where runs meet (their ends within a centimeter, or an end on another run), the fittings there, the valves on pipes (each a node on its pipe's run) and the fixtures and devices attached to the networks' nodes. |
| [`cc_geom::mesh`](#mod-cc_geom-mesh) | 5 | Plan drawings of polyhedral meshes (component pieces imported from IFC): the edges seen from above and the section at the cut plane. |
| [`cc_geom::pad`](#mod-cc_geom-pad) | 10 | Building pads (`cc_core::pad`) graded into their terrain's surface. |
| [`cc_geom::paint`](#mod-cc_geom-paint) | 9 | Painted faces on the built solids: finding the face a paint (`cc_core::paint::FacePaint`) refers to after a rebuild, and the surface it covers. |
| [`cc_geom::pile`](#mod-cc_geom-pile) | 9 | Piles and pile caps (see `cc_core::pile`): their bodies, plans and exact quantities. |
| [`cc_geom::pile_rebar`](#mod-cc_geom-pile_rebar) | 2 | Pile reinforcement: longitudinal bars around a pile's section from a length below its head up into its cap, and a spiral or closed ties around them over that length, laid out from the pile when the geometry is built, so they follow it when its cap's type changes. |
| [`cc_geom::plan_cover`](#mod-cc_geom-plan_cover) | 1 | Hidden lines of plans. |
| [`cc_geom::polygon`](#mod-cc_geom-polygon) | 15 | 2D polygon helpers. |
| [`cc_geom::profile_sweep`](#mod-cc_geom-profile_sweep) | 5 | The solid of a swept profile: its type's profile carried along its path in plan, at the level's elevation plus its base offset, mitered at the corners (and around a closed path). |
| [`cc_geom::ramp`](#mod-cc_geom-ramp) | 4 | Ramp geometry: the sloped flights and flat landings of a ramp element laid out from its shape, its slab solids and the paths its railings follow. |
| [`cc_geom::rebar`](#mod-cc_geom-rebar) | 16 | Reinforcing bars: the center lines of each set of bars in its beam or column, from the host's body, the cover and the bar diameters. |
| [`cc_geom::region`](#mod-cc_geom-region) | 2 | Regions covered by polygons: the union of simple polygons in a plane, optionally less what other polygons cover and kept within another polygon, as rings a painter can fill. |
| [`cc_geom::roof_framing`](#mod-cc_geom-roof_framing) | 5 | Roof framing: the purlins, rafters and battens under a roof's sloped faces, from its type's framing and covering (see `cc_core::roofing`). |
| [`cc_geom::roof_join`](#mod-cc_geom-roof_join) | 9 | Roof joins (issue #381): a roof joined to another (`cc_core::Roof::join_to`, a cross wing or a bay against a main roof) runs on into it, or is cut, until it meets the other roof's surface, forming valleys, and the other roof is cut away under it. |
| [`cc_geom::roofs`](#mod-cc_geom-roofs) | 19 | Pitched roofs (gable and hip) over any footprint, courtyards included: every sloped eave raises a plane and every gable edge a vertical plane; the weighted straight skeleton (`crate::skeleton`) gives the part of each plane over the footprint, with its hips, valleys and ridges. |
| [`cc_geom::rooms`](#mod-cc_geom-rooms) | 5 | Room boundaries: the region enclosed by room-bounding walls around a point. |
| [`cc_geom::section`](#mod-cc_geom-section) | 7 | Cross-sections of columns and beams: type sections at each detail level, placed column bodies with smooth arc facets, and the legacy section shapes as rectangles and outlines (legends and IFC export). |
| [`cc_geom::section_box`](#mod-cc_geom-section_box) | 9 | Cutting geometry by a 3D view's section box (see `cc_core::section_box`): what lies outside the box is taken away, for the views and renderers that work on the solids themselves (the GPU viewport discards the outside per pixel instead). |
| [`cc_geom::sizing`](#mod-cc_geom-sizing) | 11 | Sizing of building services from their networks, with simplified tables of common Brazilian practice (from public sources): |
| [`cc_geom::skeleton`](#mod-cc_geom-skeleton) | 7 | Weighted straight skeleton of a polygon with holes, for roofs. |
| [`cc_geom::slab_rebar`](#mod-cc_geom-slab_rebar) | 4 | Slab reinforcement: the bars of floors and foundation slabs. |
| [`cc_geom::solid`](#mod-cc_geom-solid) | 9 |  |
| [`cc_geom::stair`](#mod-cc_geom-stair) | 15 | Stair geometry: the treads, landings and winders of a stair element laid out from its shape, the solids of its construction (solid, cast in place, assembled) and the paths its railings follow. |
| [`cc_geom::strip`](#mod-cc_geom-strip) | 1 | Arc strip footings: the body of a strip (a ground beam) that follows an arc, a band between concentric arcs either side of its centerline, its ends cut where it meets other strips. |
| [`cc_geom::strip_rebar`](#mod-cc_geom-strip_rebar) | 2 | Strip footing reinforcement: bars across the footing slab (radial in an arc strip), bars along it (ring bars), and the bars of a beam for the beam on top of a haunched strip (or the whole section of a plain one). |
| [`cc_geom::topography`](#mod-cc_geom-topography) | 11 | Terrain surfaces (`cc_core::topography`): a constrained Delaunay triangulation (`spade`) of the measured points inside the boundary, with the boundary's edges as constraints, so non-convex boundaries keep no triangle outside. |
| [`cc_geom::trench`](#mod-cc_geom-trench) | 6 | Trenches (`cc_core::trench`, issue #690): where they run, how wide and deep they are, and their volumes, from the pipes in them and the ground over them. |
| [`cc_geom::wall`](#mod-cc_geom-wall) | 15 |  |
| [`cc_geom::wall_rebar`](#mod-cc_geom-wall_rebar) | 5 | Wall reinforcement: horizontal bars (ring bars in an arc wall) and vertical bars near each face of a wall's structure, and ties between the faces. |

<a id="mod-cc_geom"></a>

## `cc_geom`

<sub>`crates/cc_geom/src/lib.rs`</sub>

**Re-exports**

- `pub use beam::{BeamEnd, BeamGeom}`
- `pub use build::{ BoxPart, FRAME_COLOR, FoundationGeom, HostedPart, ModelGeometry, OpeningSymbol, WorldConnector, column_outline, component_connectors, component_parts, hosted_parts, mirror_parts, opening_parts, rect_outline, }`
- `pub use component::{instance_errors, resolve_component, resolve_component_in, resolve_instance, resolve_pieces}`
- `pub use cut::{clip_polygon, face_plane_segments}`
- `pub use mep::{SegmentGeom, TraySection, ValveGeom, segment_geom, valve_geom}`
- `pub use mesh::{MeshPlan, mesh_plan, plan_edges, top_edges}`
- `pub use plan_cover::PlanCover`
- `pub use ramp::{RampGeom, RampPiece, ramp_geom}`
- `pub use rooms::{BoundaryEdge, RoomArrangement, boundary_edges, outer_boundary, room_boundary}`
- `pub use solid::{Face, Look, Ray, Solid, join_pieces, plane_axes}`
- `pub use stair::{ Flight, LandingRect, Pieces, StairGeom, StairLanding, StairStep, StepKind, add_railing, railing_length, railing_path, railing_pieces, stair_geom, }`
- `pub use strip::StripArc`
- `pub use wall::{Band, Column, EndPull, LayerGap, Lin, Opening, RECESS_MIN_BACK, Recess, WallGeom}`
- `pub use wall_rebar::flipped_vertical_offset`
- `pub use glam::{DVec2, DVec3}`

<a id="mod-cc_geom-analytical"></a>

## `cc_geom::analytical`

<sub>`crates/cc_geom/src/analytical.rs`</sub>

The analytical model: columns and beams as center lines (members) between
shared points (nodes), for structural analysis programs. A beam framed
into a column, or running on over one it passes, ends on the column's
axis, a beam ending on another beam ends on that beam's line, a column
standing on or under a beam (a truss's vertical between its chords) ends
on the beam's line, and a member is split wherever another member ends
on it, so connected members share their nodes. An arc beam's members
follow its arc: each carries the bulge of its own part of the arc, nodes
where other members connect lie on the arc, and its length is the arc's;
`AnalyticalModel::split_arcs` turns them into straight members for
programs that only take those. An arc beam framed into (or running over)
a column whose axis is off its arc keeps its arc: it ends at the point of
the arc nearest the axis, and a rigid link (`MemberKind::Link`) joins
that point to the column's node. The axis of an annular-sector column is
its section's centroid, off its insertion point (the middle of the
section's box); other columns stand on their insertion point. A column whose top only beams
frame into, within their depth, ends on the highest beam's axis, so no
piece of column is left standing above the joint.

**Items:** [`MemberKind`](#cc_geom-analytical-memberkind) · [`Node`](#cc_geom-analytical-node) · [`Member`](#cc_geom-analytical-member) · [`AnalyticalModel`](#cc_geom-analytical-analyticalmodel) · [`analytical_model`](#cc_geom-analytical-analytical_model)

<a id="cc_geom-analytical-memberkind"></a>

### enum `MemberKind`

```rust
pub enum MemberKind
```

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Column`
- `Beam`
- `Link`

  A rigid link: the eccentricity between the end of an arc beam, on
  its arc, and the axis of the column it frames into. Its element is
  the beam's.


<a id="cc_geom-analytical-node"></a>

### struct `Node`

```rust
pub struct Node
```

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `id: usize`
- `position: DVec3`
- `support: Option<BaseSupport>`

  The base of a column, where the structure rests on a support, and
  what holds it there.


<a id="cc_geom-analytical-member"></a>

### struct `Member`

```rust
pub struct Member
```

A member between two nodes, straight or (part of an arc beam) a circular
arc in plan; an element split by connections gives several members.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `id: usize`
- `element: ElementId`
- `kind: MemberKind`
- `start: usize`
- `end: usize`
- `bulge: f64`

  The bulge (`cc_core::arc`, `tan(sweep / 4)`) of the member's plan arc
  from its start node to its end node: 0 for a straight member.


<a id="cc_geom-analytical-analyticalmodel"></a>

### struct `AnalyticalModel`

```rust
pub struct AnalyticalModel
```

**Traits:** `Debug`, `Clone`, `Default`, `PartialEq`

**Fields**

- `nodes: Vec<Node>`
- `members: Vec<Member>`

**Methods**

- `pub fn line(&self, member: &Member) -> Option<(DVec3, DVec3)>`

  The two end points of a member.

- `pub fn arc(&self, member: &Member) -> Option<Arc>`

  The plan arc of a curved member, from its start node to its end node
  (`None` for a straight one). Its height runs evenly along it from the
  start node's to the end node's.

- `pub fn length(&self, member: &Member) -> Option<f64>`

  The length of a member: along its arc for a curved one.

- `pub fn points(&self, member: &Member, max_step: f64) -> Vec<DVec3>`

  The member as a polyline: its two ends, or its arc in chords at most
  `max_step` radians apart.

- `pub fn split_arcs(&mut self, segments: usize)`

  Replace every curved member by `segments` straight members (at least
  one) between new nodes on its arc, evenly spaced along it, for
  programs that take only straight members. Members are numbered again
  in order; the existing nodes keep their ids.


<a id="cc_geom-analytical-analytical_model"></a>

### fn `analytical_model`

```rust
pub fn analytical_model(project: &Project, geom: &ModelGeometry) -> AnalyticalModel
```

Build the analytical model of the structural columns and the beams.

<a id="mod-cc_geom-bar_marks"></a>

## `cc_geom::bar_marks`

<sub>`crates/cc_geom/src/bar_marks.rs`</sub>

Bar marks: the mark of every bar of every reinforcement set (see
`cc_core::bar_marks`), resolved by a pure, deterministic function of
the project and its bars.
A mark names one shape: the same diameter, steel grade and
`ShapeSummary` within the project's length tolerance and
`ANGLE_TOLERANCE_DEG` (read from either end, mirrored, a closed bar
from any corner). In order:

1. a set with a `bar_mark` override gives all its bars that mark (bars of
   different shapes make one `Mark` each, of the same text);
2. a bar whose shape matches an entry of the frozen marks table takes the
   first such entry's mark;
3. the shapes left are numbered with the prefix after the highest frozen
   number (from `start`, skipping marks already used), in the stable order
   partition, diameter descending, length descending, shape; a bar joins
   the first numbered shape it matches.
The marks come sorted naturally (N2 before N10), each with its count,
total length (the exact sum of its bars) and weight.

**Items:** [`MarkSource`](#cc_geom-bar_marks-marksource) · [`Mark`](#cc_geom-bar_marks-mark) · [`BarMarks`](#cc_geom-bar_marks-barmarks) · [`resolve`](#cc_geom-bar_marks-resolve) · [`natural`](#cc_geom-bar_marks-natural) · [`canonical`](#cc_geom-bar_marks-canonical) · [`to_mark_shape`](#cc_geom-bar_marks-to_mark_shape) · [`from_mark_shape`](#cc_geom-bar_marks-from_mark_shape) · [`resolve_with`](#cc_geom-bar_marks-resolve_with)

<a id="cc_geom-bar_marks-marksource"></a>

### enum `MarkSource`

```rust
pub enum MarkSource
```

Where a mark comes from.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`

**Variants**

- `Frozen(usize)`

  An entry of the frozen marks table (its index).

- `Override`

  A set's `bar_mark` override.

- `Numbered`

  Numbered for a shape no frozen entry holds.


<a id="cc_geom-bar_marks-mark"></a>

### struct `Mark`

```rust
pub struct Mark
```

One mark: a text naming bars of one diameter, grade and shape.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `mark: String`
- `diameter: f64`
- `grade: String`
- `shape: ShapeSummary`

  The shape, in its canonical form (see `canonical`).

- `source: MarkSource`
- `first: Option<(ElementId, usize)>`

  The first bar of the mark (set, index among its bars); none for a
  frozen entry no bar uses.

- `count: usize`

  How many bars have the mark.

- `total_length: f64`

  Their lengths added up, meters.

- `weight: f64`

  Their weight, kilograms (each set's mass per meter).

- `longest: f64`

  The longest of them, meters.

- `sets: Vec<ElementId>`

  The sets with bars of the mark, in id order.


**Methods**

- `pub fn unit_length(&self) -> f64`

  Mean length of one bar (the shape's when no bar uses the mark).

- `pub fn frozen(&self) -> bool`

<a id="cc_geom-bar_marks-barmarks"></a>

### struct `BarMarks`

```rust
pub struct BarMarks
```

The marks of a project's bars.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `marks: Vec<Mark>`

  Sorted naturally by mark, then diameter (largest first).

- `bars: BTreeMap<ElementId, Vec<usize>>`

  Per set: the index in `marks` of each of its bars, in the bars' order.


**Methods**

- `pub fn of_bar(&self, set: ElementId, index: usize) -> Option<&Mark>`

  The mark of bar `index` of set `set`.

- `pub fn of_set(&self, set: ElementId) -> Vec<&Mark>`

  The marks of set `set`'s bars, each once, in the order its bars first have them.


<a id="cc_geom-bar_marks-resolve"></a>

### fn `resolve`

```rust
pub fn resolve(project: &Project, rebar: &BTreeMap<ElementId, RebarGeom>) -> BarMarks
```

The marks of `rebar` (the model's bars, `ModelGeometry::rebar`) with the
project's marking and the sets' overrides.

<a id="cc_geom-bar_marks-natural"></a>

### fn `natural`

```rust
pub fn natural(a: &str, b: &str) -> Ordering
```

Natural order of marks: runs of digits compare as numbers (N2 before N10).

<a id="cc_geom-bar_marks-canonical"></a>

### fn `canonical`

```rust
pub fn canonical(s: &ShapeSummary) -> ShapeSummary
```

The canonical reading of a shape: of the readings from either end,
mirrored and (closed bars of up to 64 legs) from any corner, the one with
the least `key`. Shapes that match read the same, up to the tolerance.

<a id="cc_geom-bar_marks-to_mark_shape"></a>

### fn `to_mark_shape`

```rust
pub fn to_mark_shape(s: &ShapeSummary) -> Option<MarkShape>
```

A shape as the frozen marks table keeps it (turns in degrees); none for
shapes of more than `MAX_MARK_LEGS` legs or that are not usable.

<a id="cc_geom-bar_marks-from_mark_shape"></a>

### fn `from_mark_shape`

```rust
pub fn from_mark_shape(m: &MarkShape) -> ShapeSummary
```

The summary of a frozen shape.

<a id="cc_geom-bar_marks-resolve_with"></a>

### fn `resolve_with`

```rust
pub fn resolve_with(project: &Project, rebar: &BTreeMap<ElementId, RebarGeom>, marking: &BarMarking, overrides: bool) -> BarMarks
```

`resolve` with `marking` instead of the project's, and the sets'
overrides left out unless `overrides`.

<a id="mod-cc_geom-bar_shape"></a>

## `cc_geom::bar_shape`

<sub>`crates/cc_geom/src/bar_shape.rs`</sub>

The shape of a bar as a bending schedule describes it: open or closed,
its legs in order with their lengths, the radii and turns of arc legs
and the bends between legs, read from the bar's center line (and the
hooks that close a stirrup or end a tie, as legs marked `hook`). Independent
of where the bar lies, so bars of one shape compare equal wherever they
are (`ShapeSummary::matches`).

**Items:** [`LegSummary`](#cc_geom-bar_shape-legsummary) · [`ShapeSummary`](#cc_geom-bar_shape-shapesummary) · [`summary`](#cc_geom-bar_shape-summary)

<a id="cc_geom-bar_shape-legsummary"></a>

### struct `LegSummary`

```rust
pub struct LegSummary
```

One leg of a `ShapeSummary`.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `length: f64`

  Length along the leg, meters (a stirrup's hook leg: its straight end).

- `radius: Option<f64>`

  Center-line radius of an arc leg; none for a straight one.

- `sweep: f64`

  Angle an arc leg turns through, radians (0 for a straight leg),
  signed like the bends.

- `bend: f64`

  Turn at the corner after this leg, radians: positive the way the bar
  first turns (along an arc or at a corner), negative the other way; 0
  after the last leg of an open bar (a closed bar's last leg ends at
  its closing corner). Bars that do not lie in a plane take the sign
  of the turn's axis against the first.

- `hook: bool`

  The leg is part of a hook.

- `pitch: f64`

  The rise per turn of a coiled leg (a spiral, whose sweep is its
  turns), meters; 0 for a leg in a plane.


<a id="cc_geom-bar_shape-shapesummary"></a>

### struct `ShapeSummary`

```rust
pub struct ShapeSummary
```

The shape of a bar: see the module.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `closed: bool`
- `legs: Vec<LegSummary>`

**Methods**

- `pub fn length(&self) -> f64`

  Length of the bar.

- `pub fn is_straight(&self) -> bool`

  Whether the bar is one straight leg.

- `pub fn reversed(&self) -> ShapeSummary`

  The same shape read from its other end.

- `pub fn matches(&self, other: &ShapeSummary, length_tol: f64, angle_tol: f64) -> bool`

  Whether `other` is the same shape: as many legs, of lengths within
  `length_tol` and radii alike, turns within `angle_tol`, read from
  either end, either way round (mirrored), and a closed bar from any
  corner.

- `pub fn hooked_loop(&self) -> Option<(ShapeSummary, [LegSummary; 2])>`

  The loop a stirrup's hooks close, when the shape is one (a hook leg,
  legs of no hook that close on themselves, a hook leg): those legs as
  a closed shape, the turn at its closing corner being what the others
  leave of a whole turn; and the two hook legs, each with the bend of
  its hook as `bend`.

- `pub fn hooked_ends(&self) -> Option<(ShapeSummary, [LegSummary; 2])>`

  The bar a tie's hooks end, when the shape is one (a hook leg, legs of
  no hook that do not close, a hook leg): those legs as an open shape,
  its last leg bent no more; and the two hook legs, each with the bend
  of its hook as `bend`.


<a id="cc_geom-bar_shape-summary"></a>

### fn `summary`

```rust
pub fn summary(bar: &Bar) -> ShapeSummary
```

The shape of `bar`, read from its center line. Points in a line make one
straight leg; equal chords turning evenly by a small angle make one arc
leg, with the radius and the length of the arc through their points. A
bar whose true length differs from its center line's (the hooks of a
tie, counted but not drawn) has the difference spread over its legs. A
loop closed by hooks (a stirrup's `Bar::hooks`) is read from the corner
they close it at, and opened there by a hook leg at each end. A spiral
(`Bar::helix`) is one coiled leg: its radius, its turns as the sweep,
its pitch and its exact length. An open bar with hooks at its ends
(`Bar::end_hooks`, a tie) has a hook leg before and after its center
line's legs.

<a id="mod-cc_geom-beam"></a>

## `cc_geom::beam`

<sub>`crates/cc_geom/src/beam.rs`</sub>

Structural framing joins: a beam end inside a structural column stops at
the column's face, and beam ends meet other beams the way walls do (a
mitered L corner, a butt T against the side of a beam, a collinear pair
running through a junction of three or more).

**Items:** [`BeamEnd`](#cc_geom-beam-beamend) · [`BeamGeom`](#cc_geom-beam-beamgeom) · [`box_section`](#cc_geom-beam-box_section) · [`beam_section`](#cc_geom-beam-beam_section) · [`BeamInput`](#cc_geom-beam-beaminput) · [`ColumnInput`](#cc_geom-beam-columninput) · [`resolve_beams`](#cc_geom-beam-resolve_beams)

<a id="cc_geom-beam-beamend"></a>

### enum `BeamEnd`

```rust
pub enum BeamEnd
```

What a beam end is framed into.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Free`

  Free: the end is square at its location point.

- `Column(ElementId)`

  Cut back to the face of a structural column.

- `Beam`

  Mitered or butted against other beams.


<a id="cc_geom-beam-beamgeom"></a>

### struct `BeamGeom`

```rust
pub struct BeamGeom
```

Resolved beam geometry: frame, section and the ends after joins.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `element: ElementId`
- `origin: DVec2`
- `dir: DVec2`
- `normal: DVec2`

  Left normal (+v).

- `length: f64`

  Length between the location points.

- `half: f64`
- `z_range: (f64, f64)`

  Bottom and top elevations at the start location point (`u = 0`).

- `slope: f64`

  Rise per meter along the axis (sloped beams).

- `section: SectionOutline`

  The section, square to the plan axis: `x` across the beam (`v`,
  centered on its box), `y` up from the bottom of the section.

- `curved: bool`

  Whether the section has arcs (their facets are drawn smooth).

- `start_ext: (f64, f64)`

  Axial extents `(left, right)` of the start/end faces after joins.

- `end_ext: (f64, f64)`
- `start: BeamEnd`
- `end: BeamEnd`
- `arc: Option<Arc>`

  The centerline arc of an arc beam or arc strip footing (`dir` and
  `normal` are then its frame at the start, `u` runs along the arc and
  `v` to its left). `Self::footprint` gives only the four corners:
  `Self::outline` follows the arc.


**Methods**

- `pub fn world(&self, u: f64, v: f64) -> DVec2`

  World plan position of beam-local `(u, v)`.

- `pub fn dir_at(&self, u: f64) -> DVec2`

  Unit direction of the axis at `u` (the tangent of an arc beam).

- `pub fn locate(&self, p: DVec2) -> f64`

  Position of the plan point `p` along the axis.

- `pub fn axis(&self) -> Vec<DVec2>`

  The axis between the location points: its two ends, or the chords of an arc.

- `pub fn local_footprint(&self) -> [DVec2; 4]`

  The footprint corners in beam-local `(u, v)`, counter-clockwise.

- `pub fn footprint(&self) -> [DVec2; 4]`

  Plan footprint of the body, counter-clockwise.

- `pub fn outline(&self) -> Vec<DVec2>`

  Plan outline of the body, counter-clockwise: the footprint, with the
  faces of an arc beam as short chords.

- `pub fn line(&self, v: f64) -> Vec<DVec2>`

  The line `v` across the body from its start face to its end face
  (chords along an arc): an edge of its section in plan.

- `pub fn cut_length(&self) -> f64`

  Length of the body along its (sloped) axis, the mean of its two sides.

- `pub fn stretch(&self) -> f64`

  Length along the slope per meter in plan.

- `pub fn z_at(&self, u: f64) -> (f64, f64)`

  Bottom and top elevations at `u` along the axis.

- `pub fn z_bounds(&self) -> (f64, f64)`

  Lowest and highest elevations of the body.

- `pub(crate) fn face_u(&self, at_end: bool, v: f64) -> f64`

  Where the start (`at_end` false) or end face crosses the line `v`.

- `pub fn add_to(&self, s: &mut crate::Solid)`

  Add the body to `s`: the section swept between the start and end
  faces, following the slope. Faces are the cap triangles (start, then
  end, for each triangle), then one side per edge of each ring (per
  chord along an arc beam); sides on the arcs of a curved section, and
  the curved sides of an arc beam, are smooth. Nothing when the
  section makes no cap triangles.

- `pub fn section_at_start(&self) -> Vec<Vec<DVec3>>`

  The start cap in world space: the outline, then the holes (as
  `Self::add_to` winds them).

- `pub fn is_square(&self) -> bool`

  Whether both end faces are square to the axis.

- `pub fn volume(&self) -> f64`

  Volume of the body: each cap triangle swept between the end faces,
  exact since the faces' offsets are linear across the beam (and, along
  an arc, the path of each point grows linearly with its radius: the
  arcs as arcs, not as the chords of the solid).


<a id="cc_geom-beam-box_section"></a>

### fn `box_section`

```rust
pub(crate) fn box_section(width: f64, height: f64) -> SectionOutline
```

A `width` x `height` box section: centered across, up from 0.

<a id="cc_geom-beam-beam_section"></a>

### fn `beam_section`

```rust
pub(crate) fn beam_section(section: &SectionOutline) -> (SectionOutline, f64)
```

A type's section as a beam sweeps it: centered across on its box, its
bottom at 0 (`x` across, `y` up). Returns the section and its half width.

<a id="cc_geom-beam-beaminput"></a>

### struct `BeamInput`

```rust
pub(crate) struct BeamInput
```

A beam as seen by the join resolution.

**Traits:** `Debug`, `Clone`

**Fields**

- `element: ElementId`
- `start: DVec2`
- `end: DVec2`
- `half: f64`
- `z_range: (f64, f64)`

  Bottom and top elevations at the start.

- `slope: f64`
- `section: SectionOutline`
- `curved: bool`
- `join_start: bool`
- `join_end: bool`
- `bulge: f64`

  Bulge of the centerline: 0 when straight; arc beams and arc strip
  footings bend (see `cc_core::arc`).


<a id="cc_geom-beam-columninput"></a>

### struct `ColumnInput`

```rust
pub(crate) struct ColumnInput
```

A structural column as seen by the join resolution.

**Traits:** `Debug`, `Clone`

**Fields**

- `element: ElementId`
- `outline: Vec<DVec2>`

  Plan outline: the convex hull of its section, counter-clockwise.

- `z_range: (f64, f64)`

<a id="cc_geom-beam-resolve_beams"></a>

### fn `resolve_beams`

```rust
pub(crate) fn resolve_beams(beams: &[BeamInput], columns: &[ColumnInput]) -> Vec<BeamGeom>
```

Resolve the joins of every beam: column faces first, then beam to beam
among beams whose depths overlap.

<a id="mod-cc_geom-build"></a>

## `cc_geom::build`

<sub>`crates/cc_geom/src/build.rs`</sub>

**Items:** [`FRAME_COLOR`](#cc_geom-build-frame_color) · [`HostedPart`](#cc_geom-build-hostedpart) · [`opening_parts`](#cc_geom-build-opening_parts) · [`hosted_parts`](#cc_geom-build-hosted_parts) · [`OpeningSymbol`](#cc_geom-build-openingsymbol) · [`ModelGeometry`](#cc_geom-build-modelgeometry) · [`SolidIndex`](#cc_geom-build-solidindex) · [`FoundationGeom`](#cc_geom-build-foundationgeom) · [`BoxPart`](#cc_geom-build-boxpart) · [`column_outline`](#cc_geom-build-column_outline) · [`support_input`](#cc_geom-build-support_input) · [`rect_outline`](#cc_geom-build-rect_outline) · [`component_parts`](#cc_geom-build-component_parts) · [`WorldConnector`](#cc_geom-build-worldconnector) · [`component_connectors`](#cc_geom-build-component_connectors) · [`mirror_parts`](#cc_geom-build-mirror_parts)

<a id="cc_geom-build-frame_color"></a>

### const `FRAME_COLOR`

```rust
pub const FRAME_COLOR: [u8; 3]
```

Shading color of door and window frames.

<a id="cc_geom-build-hostedpart"></a>

### struct `HostedPart`

```rust
pub struct HostedPart
```

One box of a door or window, in opening-local coordinates: `x` along the
wall from the start jamb, `y` across the wall (positive on its left), `z`
up from the sill.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `min: DVec3`
- `max: DVec3`
- `panel: bool`

  Leaf or glazing (colored with the type material) rather than frame.


<a id="cc_geom-build-opening_parts"></a>

### fn `opening_parts`

```rust
pub fn opening_parts(project: &Project, element: &cc_core::Element, width: f64, height: f64, half: f64) -> Vec<cc_core::component::ComponentPart>
```

The pieces of the door or window `element` (of `width` x `height`, in a
wall of half thickness `half`) in opening-local coordinates like
`HostedPart`s: `x` along the wall from the start jamb, `y` across it
(positive on its left), `z` up from the sill. A door or window component
is resolved with the wall's thickness, centered in the opening and
mirrored by the element's flips; other types give their boxes, frames
with no material and panels of the type's material.

<a id="cc_geom-build-hosted_parts"></a>

### fn `hosted_parts`

```rust
pub fn hosted_parts(data: &TypeData, width: f64, height: f64, half: f64) -> Vec<HostedPart>
```

The boxes making up a door or window of `width` x `height` in a wall of
half thickness `half`. Empty for non-hosted types.

<a id="cc_geom-build-openingsymbol"></a>

### struct `OpeningSymbol`

```rust
pub struct OpeningSymbol
```

A window's elevation symbol on one face of its wall (see
`cc_core::WindowOperation::elevation_lines`): the opening's outline
just off the face, facing out along `normal`, and the symbol's lines on
it, drawn by elevations and sections where nothing stands in front.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `element: ElementId`
- `outline: [DVec3; 4]`
- `normal: DVec3`
- `lines: Vec<(DVec3, DVec3, cc_core::SymbolLine)>`

<a id="cc_geom-build-modelgeometry"></a>

### struct `ModelGeometry`

```rust
pub struct ModelGeometry
```

All derived geometry of a project.

**Traits:** `Debug`, `Clone`, `Default`

**Fields**

- `solids: Vec<Solid>`
- `walls: BTreeMap<ElementId, WallGeom>`
- `beams: BTreeMap<ElementId, BeamGeom>`

  Beams with their ends framed into columns and other beams.

- `rebar: BTreeMap<ElementId, crate::rebar::RebarGeom>`

  Reinforcement sets: their bars, placed in their hosts.

- `connections: BTreeMap<ElementId, crate::connection::ConnectionGeom>`

  Connections: their plates and bolts, from their members' geometry.

- `segments: BTreeMap<ElementId, crate::mep::SegmentGeom>`

  Pipes, conduits and cable trays: their center lines and sections.

- `valves: BTreeMap<ElementId, crate::mep::ValveGeom>`

  Valves placed on their pipes.

- `mep: crate::mep_net::MepNetwork`

  Where pipes, conduits and cable trays meet: nodes, fittings, valves and attached fixtures and devices.

- `pipe_cuts: BTreeMap<ElementId, f64>`

  Cut length of each pipe, conduit and lightning conductor run: its
  length less the laying lengths of the catalog fittings on it
  (`Self::pipe_cut_length`).

- `foundations: BTreeMap<ElementId, FoundationGeom>`

  Foundations: plan outline and elevations (strips meet at corners like beams).

- `rooms: BTreeMap<ElementId, Vec<DVec2>>`

  Boundary of each enclosed room (missing when the room is not enclosed).

- `areas: BTreeMap<ElementId, Vec<DVec2>>`

  Boundary of each enclosed area of an area scheme (missing when its
  scheme's lines do not enclose it; see `ModelGeometry::area_lines`).

- `roof_ridges: BTreeMap<ElementId, Vec<(DVec2, DVec2)>>`

  Ridge and hip lines of pitched roofs, in plan.

- `join_deductions: BTreeMap<ElementId, f64>`

  Volume a joined wall shares with the elements that cut it, taken
  off its quantity (a wall's body stays whole; see `Self::volume`).

- `components: BTreeMap<ElementId, Vec<cc_core::component::ComponentPart>>`

  Solid pieces of each placed component in the world, voids cut out.

- `opening_fills: BTreeMap<ElementId, Vec<cc_core::component::ComponentPart>>`

  Pieces of each door and window in the world (see `opening_parts`).

- `opening_symbols: Vec<OpeningSymbol>`

  The elevation symbols of windows that open, on both faces of their walls.

- `masses: BTreeMap<ElementId, crate::mass::MassGeom>`

  Conceptual masses: body, volume and mass floors.

- `roof_framing: BTreeMap<ElementId, crate::roof_framing::RoofFramingGeom>`

  Roofs: their framing members and covering figures.

- `roof_joins: BTreeMap<ElementId, crate::roof_join::RoofJoinGeom>`

  Roofs joined to others, and the roofs they cut: what each join made
  of them (see `crate::roof_join`).

- `topographies: BTreeMap<ElementId, crate::topography::TopoGeom>`

  Terrain surfaces: triangles, elevations, area and volume.

- `pads: BTreeMap<ElementId, crate::pad::PadGeom>`

  Building pads graded into their terrains (see `crate::pad`).

- `trenches: BTreeMap<ElementId, crate::trench::TrenchGeom>`

  Trenches: their legs, outlines and volumes (see `crate::trench`).

- `curved_volumes: BTreeMap<ElementId, f64>`

  Exact volumes of floors sketched with arcs, circles or ellipses, whose
  solids mesh the curves with chords (see `Self::volume`).

- `piles: BTreeMap<ElementId, crate::pile::PileGeom>`

  Piles: axis, section and elevations (see `crate::pile`).

- `solid_index: SolidIndex`

  Where each element's solids are in `solids`, made at the end of a
  build (see `SolidIndex`).

- `links: Vec<crate::link::LinkedModel>`

  The linked models the engine read for the project (see
  `crate::link`); a build leaves them empty.


**Methods**

- `pub fn build(project: &Project) -> Self`

  Geometry of the model as views without a design option choice show
  it: the main model plus the primary (or active) option of each set,
  so elements of other options neither join nor bound rooms (see
  `cc_core::design_option`).

- `pub fn shared_volume(&self, a: ElementId, b: ElementId) -> f64`

  Volume the bodies of `a` and `b` share (0 when they only touch). Bodies
  already cut by a join have lost what they shared.

- `pub fn bounding_footprints(&self, project: &Project, level: cc_core::LevelId, phase: Option<usize>) -> Vec<Vec<DVec2>>`

  What bounds the rooms of `level`: the footprints of its
  room-bounding walls and its room separation lines (each as its two
  ends); with a phase (an index into the project's phases), only the
  walls standing at its end (built by then and not demolished in it or
  before). Separation lines belong to no phase.

- `pub fn room_at(&self, project: &Project, level: cc_core::LevelId, point: DVec2, phase: Option<cc_core::PhaseId>) -> Option<Vec<DVec2>>`

  Boundary of the room that would enclose `point` on `level`, in
  `phase` (unknown: the last phase).

- `pub fn room_edges_at(&self, project: &Project, level: cc_core::LevelId, point: DVec2, phase: Option<cc_core::PhaseId>) -> Option<Vec<crate::BoundaryEdge>>`

  The boundary of the space around `point` on `level` in `phase` (see
  `ModelGeometry::room_at`) as edges that name the wall each lies on.

- `pub fn area_lines(project: &Project, level: cc_core::LevelId, scheme: cc_core::AreaSchemeId) -> Vec<Vec<DVec2>>`

  The area boundary lines of `scheme` on `level`, each as a footprint
  of two points (walls do not bound areas).

- `pub fn area_at(project: &Project, level: cc_core::LevelId, scheme: cc_core::AreaSchemeId, point: DVec2) -> Option<Vec<DVec2>>`

  Boundary of the area of `scheme` that would enclose `point` on `level`.

- `pub fn build_phase(project: &Project, phase: usize, full: &ModelGeometry) -> Self`

  Geometry of the model as a view of phase number `phase` shows it:
  only the elements standing in it or built in it, so doors of later
  phases do not open existing walls and walls join only with walls of
  the phase. Rooms of earlier phases keep their boundaries from `full`
  (the geometry of the whole model).

- `pub fn build_view(project: &Project, phase: Option<usize>, options: &std::collections::BTreeSet<cc_core::OptionId>, full: &ModelGeometry) -> Self`

  Geometry of the model as a view shows it: in phase number `phase`
  (see `ModelGeometry::build_phase`; `None`: every phase) and with
  the main model plus the design options `options` only, so elements
  of other options neither join, open walls nor bound rooms. `full` is
  the geometry of `ModelGeometry::build`.

- `pub fn solids_of(&self, id: ElementId) -> impl Iterator<Item = &Solid>`
- `pub fn body_of(&self, id: ElementId) -> impl Iterator<Item = &Solid>`

  The solids of an element's body: its solids without secondary parts
  such as a roof's framing.

- `pub fn bounds(&self) -> Option<(DVec3, DVec3)>`
- `pub fn plan_edges(&self, id: ElementId) -> Vec<(DVec2, DVec2)>`

  The vertical faces of an element seen from above: each one is a plan
  segment (the sides of a column, the faces of a component).

- `pub fn nearest_plan_edge(&self, id: ElementId, p: DVec2) -> Option<(DVec2, DVec2)>`

  The plan segment of an element's vertical faces nearest to `p` (see `Self::plan_edges`).

- `pub fn volume(&self, id: ElementId) -> f64`

  Volume of an element's main body (frames/glass excluded for openings).

- `pub fn pick_where(&self, ray: Ray, shown: &mut dyn FnMut(ElementId) -> bool) -> Option<(ElementId, f64)>`

  The nearest solid along `ray` among the elements `shown` accepts.

- `pub fn pick(&self, ray: Ray, hidden: &[Category]) -> Option<(ElementId, f64)>`

  Closest element hit by `ray`, skipping categories in `hidden`.

- `pub fn holes(&self) -> impl Iterator<Item = Solid> + '_`

  The boxes the plain wall openings empty through their walls (see
  `WallGeom::hole_solid`): drawn by nothing, picked in their place.

- `pub fn hole_of(&self, id: ElementId) -> Option<(&WallGeom, &crate::wall::Opening)>`

  The hole of plain wall opening `id` and the wall it is in.

- `pub fn linked_solids(&self) -> Vec<Solid>` *(in `cc_geom::link`)*

  The solids of the visible linked models, placed in the host.

- `pub(crate) fn build_mep(&mut self, project: &Project)` *(in `cc_geom::mep`)*
- `pub fn pipe_cut_length(&self, id: ElementId) -> Option<f64>` *(in `cc_geom::mep`)*

  The cut length of pipe `id`: its length less the laying lengths of
  the catalog fittings on it (None when it is not a pipe run).

- `pub(crate) fn build_trenches(&mut self, project: &Project)` *(in `cc_geom::trench`)*

  The trenches, after the terrains and their pads.


<a id="cc_geom-build-solidindex"></a>

### struct `SolidIndex`

```rust
pub struct SolidIndex
```

The positions of each element's solids in `ModelGeometry::solids`, in
order, so that finding an element's solids does not scan them all. It is
used only while `solids` has the length it was made for; geometry put
together by hand (or changed after the build) is scanned instead.

**Traits:** `Debug`, `Clone`, `Default`

*Some fields are private.*

<a id="cc_geom-build-foundationgeom"></a>

### struct `FoundationGeom`

```rust
pub struct FoundationGeom
```

A foundation's body: a vertical prism.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `element: ElementId`
- `footprint: Vec<DVec2>`

  Plan outline, counter-clockwise (an arc strip's arcs as short chords).

- `z_range: (f64, f64)`

  Bottom and top elevations.

- `arc: Option<crate::StripArc>`

  An arc strip footing's exact plan (`None` for straight strips, pads and slabs).

- `drawn_area: Option<f64>`

  The plan area of a slab drawn with arcs or circles, which its
  footprint follows with chords.

- `strip: Option<BeamGeom>`

  A strip's frame, section and ends after joins (`None` for pads and slabs).

- `holes: Vec<Vec<DVec2>>`

  Holes through the footprint (a ring pile cap's), counter-clockwise.

- `cap: Option<crate::pile::CapGeom>`

  A pile cap's frame, plan and piles (`None` for other foundations).


**Methods**

- `pub fn area(&self) -> f64`

  Plan area, exact for arc strips and slabs drawn with curves.

- `pub fn body(&self) -> Option<&BeamGeom>`

  The body of a haunched strip (an inverted T): its section swept
  along the strip, straight or arc. `None` for plain bodies, which are
  their footprint extruded.

- `pub fn volume(&self) -> f64`

  Volume, exact for arc strips, haunched strips and slabs drawn with curves.


<a id="cc_geom-build-boxpart"></a>

### struct `BoxPart`

```rust
pub struct BoxPart
```

An axis-aligned box in a horizontal frame: `origin`, plan axes `u`/`v`
(unit, perpendicular) and extents along them and in absolute Z.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `origin: DVec2`
- `u: DVec2`
- `v: DVec2`
- `u_range: (f64, f64)`
- `v_range: (f64, f64)`
- `z_range: (f64, f64)`

**Methods**

- `pub fn add_to(&self, s: &mut Solid)`

<a id="cc_geom-build-column_outline"></a>

### fn `column_outline`

```rust
pub fn column_outline(project: &Project, data: &TypeData, position: DVec2, rotation_deg: f64) -> Vec<DVec2>
```

Plan outline of a column type's section (counter-clockwise), placed at
`position` and turned by `rotation_deg`: the outer boundary of its
profile. Empty for other types or a section that fails.

<a id="cc_geom-build-support_input"></a>

### fn `support_input`

```rust
pub(crate) fn support_input(project: &Project, e: &cc_core::Element) -> Option<ColumnInput>
```

What beam ends frame into, as the joins see it: a structural column (the
convex hull of its section: the box of an I, C or L) or a pile cap that
is not a ring, with its plan outline and its bottom and top elevations.

<a id="cc_geom-build-rect_outline"></a>

### fn `rect_outline`

```rust
pub fn rect_outline(width: f64, depth: f64, position: DVec2, rotation_deg: f64) -> Vec<DVec2>
```

A `width` x `depth` rectangle (counter-clockwise) centered at `position`,
turned by `rotation_deg`: the footprint of a pad footing.

<a id="cc_geom-build-component_parts"></a>

### fn `component_parts`

```rust
pub fn component_parts(project: &Project, element: &cc_core::Element, component: &cc_core::Component) -> Vec<cc_core::component::ComponentPart>
```

Solid pieces of a placed component in world coordinates (voids cut
out): footprints rotated and moved to the insertion point, elevations
absolute. Pieces whose expressions fail are left out (the component
editor reports them). `ModelGeometry::components` holds them for every
component of the model.

<a id="cc_geom-build-worldconnector"></a>

### struct `WorldConnector`

```rust
pub struct WorldConnector
```

A component's connector in the world: where a run joins it (`point`, its
z the absolute elevation) and the way the run leaves (`direction`).

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `index: usize`
- `name: String`
- `system: cc_core::SystemKind`
- `point: DVec3`
- `direction: DVec3`
- `vertical: bool`

  Whether the run leaves vertically (down or up).

- `diameter: Option<f64>`

<a id="cc_geom-build-component_connectors"></a>

### fn `component_connectors`

```rust
pub fn component_connectors(project: &Project, element: &cc_core::Element) -> Vec<WorldConnector>
```

The connectors of a placed component, in the world.

<a id="cc_geom-build-mirror_parts"></a>

### fn `mirror_parts`

```rust
pub fn mirror_parts(parts: Vec<cc_core::component::ComponentPart>) -> Vec<cc_core::component::ComponentPart>
```

Pieces in a component's frame flipped across its X axis (y negated), the
outlines and faces walked the other way so they keep their orientation.

<a id="mod-cc_geom-buried"></a>

## `cc_geom::buried`

<sub>`crates/cc_geom/src/buried.rs`</sub>

The ground over a run in plan (issue #691): its profile along the line,
and the fewest points that follow it, for pipes laid at a cover depth.

**Items:** [`ground_profile`](#cc_geom-buried-ground_profile) · [`simplified`](#cc_geom-buried-simplified)

<a id="cc_geom-buried-ground_profile"></a>

### fn `ground_profile`

```rust
pub fn ground_profile(triangles: &[[DVec3; 3]], a: DVec2, b: DVec2) -> Option<Vec<(f64, f64)>>
```

The surface `triangles` along the plan line from `a` to `b`: points
`(distance from a, elevation)` in order, one at each triangle edge
crossed. `None` when part of the line is off the surface, or it has no
length and no surface at `a`.

<a id="cc_geom-buried-simplified"></a>

### fn `simplified`

```rust
pub fn simplified(profile: &[(f64, f64)], tolerance: f64) -> Vec<(f64, f64)>
```

The points of `profile` that a polyline needs to stay within `tolerance`
of it (its ends always kept).

<a id="mod-cc_geom-cap_rebar"></a>

## `cc_geom::cap_rebar`

<sub>`crates/cc_geom/src/cap_rebar.rs`</sub>

Pile cap reinforcement: the bars of a cap's sets, laid out from its
layout and outline when the geometry is built, so they follow its type.
Each family is laid out by its role for whatever the cap is now, so a
set stays meaningful when the type's layout changes:

- bottom bars (`CapBottom`) over the piles: in a cap of three piles a
  band between each two (along the triangle's sides); in a cap of four a
  band along each side of the square, and with `diagonals` one across each
  diagonal; each band `count` bars spread over a pile's width, centered on
  the line through the two piles' axes. In a cap of two piles or of a line
  of them, `count` bars along the line of the piles spread across the
  cap's width (a beam's bottom bars). In a cap of one pile, a round cap and
  a ring, a mesh `spacing` apart both ways (ring bars cut by the hole).
  Bands that cross lie one on the other, a bar diameter apart, in the
  order above (a mesh's first direction, along the cap, lowest);
- the top mesh (`CapTop`), both ways under the top, the first direction
  highest;
- side bars (`CapSides`): closed loops around the outline (around both
  faces of a ring) between the bottom and the top bars;
- stirrups (`Stirrups`): across a cap of two piles or of a line, as a
  beam's; other caps have no conventional stirrups, and lay out none.
Bars run to the outline less the cover and the bars outside them: the
stirrups lie the cover inside the faces, the side loops inside the
stirrups, the bottom and top bars inside both, and their ends turn up
(bottom) or down (top) the side faces by `bend`, at most to the other
face less the cover. The bottom bars lie on the piles' heads: the lowest
bar is the embedment (at least the cover) above the cap's bottom.

**Items:** [`CapInput`](#cc_geom-cap_rebar-capinput) · [`is_beam_like`](#cc_geom-cap_rebar-is_beam_like) · [`cap_bars`](#cc_geom-cap_rebar-cap_bars) · [`room_problem`](#cc_geom-cap_rebar-room_problem)

<a id="cc_geom-cap_rebar-capinput"></a>

### struct `CapInput`

```rust
pub(crate) struct CapInput<'a>
```

A pile cap as its bars see it.

**Fields**

- `cap: &'a CapGeom`

  The cap's frame, plan and piles.

- `layout: PileLayout`

  The layout of its type's piles.

- `z: (f64, f64)`

  Elevations of its bottom and its top.

- `embedment: f64`

  How far the piles' heads enter it.

- `pile_size: f64`

  The piles' diameter (or side).

- `stirrup: f64`

  The largest diameter of the cap's stirrups (0: none, or a cap that lays
  out none) and of its side loops (0: none): the other bars lie inside them.

- `skin: f64`

<a id="cc_geom-cap_rebar-is_beam_like"></a>

### fn `is_beam_like`

```rust
pub(crate) fn is_beam_like(layout: PileLayout, piles: usize) -> bool
```

Whether a cap of `layout` with `piles` piles is a beam over a line of
piles (two, or a line), whose stirrups are laid out.

<a id="cc_geom-cap_rebar-cap_bars"></a>

### fn `cap_bars`

```rust
pub(crate) fn cap_bars(c: &CapInput, r: &Rebar, d: f64) -> Vec<Bar>
```

The bars of the set `r` (bars `d` thick) in the cap `c`.

<a id="cc_geom-cap_rebar-room_problem"></a>

### fn `room_problem`

```rust
pub(crate) fn room_problem(outline: &CapOutline, thickness: f64, embedment: f64, cover: f64) -> Option<&'static str>
```

Why a cap of `outline`, `thickness` deep, whose piles enter it by
`embedment`, has no room for bars `cover` inside its faces (`None` when
it has room for bars of up to 2 cm).

<a id="mod-cc_geom-clash"></a>

## `cc_geom::clash`

<sub>`crates/cc_geom/src/clash.rs`</sub>

Clash detection: the elements of one set whose bodies run into those of
another (see `cc_core::clash`). Bounding boxes sorted along X find the
pairs that may touch; the common part of their solids
(`crate::csg::intersect`) says whether they overlap, how deep and by
how much.

**Items:** [`MAX_CANDIDATES`](#cc_geom-clash-max_candidates) · [`find`](#cc_geom-clash-find)

<a id="cc_geom-clash-max_candidates"></a>

### const `MAX_CANDIDATES`

```rust
pub const MAX_CANDIDATES: usize
```

The most candidate pairs of solids one run checks.

<a id="cc_geom-clash-find"></a>

### fn `find`

```rust
pub fn find(project: &Project, geom: &ModelGeometry, a: &ClashSet, b: &ClashSet, tolerance: f64) -> (Vec<Clash>, bool)
```

The clashes of set `a` with set `b` (each pair once, the element of `a`
first; an element in both sets is not checked against itself), deeper
than `tolerance` (meters). They come with status `New` and no uid: see
`cc_core::clash::ClashTest::merge_run`. The second value is whether the
run stopped at `MAX_CANDIDATES`.

<a id="mod-cc_geom-component"></a>

## `cc_geom::component`

<sub>`crates/cc_geom/src/component.rs`</sub>

Component pieces as solids: the definition's pieces resolved with their
parameter values, and the void pieces cut out of the solid pieces they
overlap. Script pieces run through the process's shared script cache
(`cc_script::shared`).

**Items:** [`resolve_component`](#cc_geom-component-resolve_component) · [`resolve_component_in`](#cc_geom-component-resolve_component_in) · [`resolve_pieces`](#cc_geom-component-resolve_pieces) · [`resolve_instance`](#cc_geom-component-resolve_instance) · [`instance_errors`](#cc_geom-component-instance_errors) · [`faces_of`](#cc_geom-component-faces_of)

<a id="cc_geom-component-resolve_component"></a>

### fn `resolve_component`

```rust
pub fn resolve_component(def: &ComponentDef, overrides: &BTreeMap<String, f64>) -> Vec<ComponentPart>
```

The solid pieces of `def` with `overrides`, in the component's frame,
voids cut out. A piece a void reaches becomes faces; past the boolean
budget it stays whole. Pieces whose expressions fail are left out.

<a id="cc_geom-component-resolve_component_in"></a>

### fn `resolve_component_in`

```rust
pub fn resolve_component_in(def: &ComponentDef, overrides: &BTreeMap<String, f64>, extra: &[(&str, f64)]) -> Vec<ComponentPart>
```

`resolve_component` with `extra` names defined (a door's wall thickness).

<a id="cc_geom-component-resolve_pieces"></a>

### fn `resolve_pieces`

```rust
pub fn resolve_pieces(def: &ComponentDef, overrides: &BTreeMap<String, f64>, extra: &[(&str, f64)]) -> (Vec<ComponentPart>, Vec<(usize, PartError)>)
```

Every piece of `def` and the errors of those that fail (script pieces
run), without cutting voids: for editors and checks.

<a id="cc_geom-component-resolve_instance"></a>

### fn `resolve_instance`

```rust
pub fn resolve_instance(ty: &ElementType, def: &ComponentDef, element: &cc_core::Element, component: Option<&cc_core::Component>, extra: &[(&str, f64)]) -> Vec<ComponentPart>
```

The solid pieces of a placed component of type `ty` (its instance
values, text values and moved hotspots), voids cut out. A failing script
shows the last pieces that worked for this element.

<a id="cc_geom-component-instance_errors"></a>

### fn `instance_errors`

```rust
pub fn instance_errors(ty: &ElementType, def: &ComponentDef, element: &cc_core::Element, component: Option<&cc_core::Component>) -> Vec<(usize, PartError)>
```

The errors of a placed component's pieces (a failing script's among them).

<a id="cc_geom-component-faces_of"></a>

### fn `faces_of`

```rust
pub fn faces_of(part: &ComponentPart) -> Vec<Vec<DVec3>>
```

The closed faces of a piece (a prism's are built from its footprint).

<a id="mod-cc_geom-connection"></a>

## `cc_geom::connection`

<sub>`crates/cc_geom/src/connection.rs`</sub>

Steel and timber connections (see `cc_core::connection`): the plates
and bolts of each, derived from its member's geometry on every build, so
they follow the member. Plates are oriented boxes (`Block`), bolts and
washers cylinders (`Rod`). A connection whose member is missing, or
whose member end is not framed as its kind needs, builds nothing and
carries a `ConnectionWarning`.

**Items:** [`BOLT_EXTRA`](#cc_geom-connection-bolt_extra) · [`WASHER_RATIO`](#cc_geom-connection-washer_ratio) · [`FIN_HEIGHT`](#cc_geom-connection-fin_height) · [`HANGER_SIDE`](#cc_geom-connection-hanger_side) · [`STEEL_COLOR`](#cc_geom-connection-steel_color) · [`Block`](#cc_geom-connection-block) · [`Rod`](#cc_geom-connection-rod) · [`Bolt`](#cc_geom-connection-bolt) · [`Plate`](#cc_geom-connection-plate) · [`ConnectionWarning`](#cc_geom-connection-connectionwarning) · [`ConnectionGeom`](#cc_geom-connection-connectiongeom) · [`beam_end_join`](#cc_geom-connection-beam_end_join) · [`suits`](#cc_geom-connection-suits) · [`steel_material`](#cc_geom-connection-steel_material) · [`solid`](#cc_geom-connection-solid) · [`connection_geom`](#cc_geom-connection-connection_geom) · [`build_connections`](#cc_geom-connection-build_connections)

<a id="cc_geom-connection-bolt_extra"></a>

### const `BOLT_EXTRA`

```rust
pub const BOLT_EXTRA: f64
```

End and fin plate bolts are the plate's thickness plus this (nut and head), meters.

<a id="cc_geom-connection-washer_ratio"></a>

### const `WASHER_RATIO`

```rust
pub const WASHER_RATIO: f64
```

Washer diameter per bolt diameter.

<a id="cc_geom-connection-fin_height"></a>

### const `FIN_HEIGHT`

```rust
pub const FIN_HEIGHT: f64
```

A fin plate's height per section height.

<a id="cc_geom-connection-hanger_side"></a>

### const `HANGER_SIDE`

```rust
pub const HANGER_SIDE: f64
```

A hanger's sides per beam height.

<a id="cc_geom-connection-steel_color"></a>

### const `STEEL_COLOR`

```rust
pub const STEEL_COLOR: [u8; 3]
```

Connections drawn without a metal material in the project.

<a id="cc_geom-connection-block"></a>

### struct `Block`

```rust
pub struct Block
```

A box: its center, two square unit axes `x` and `y` (the third is
`x × y`) and its size along the three.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `center: DVec3`
- `x: DVec3`
- `y: DVec3`
- `size: DVec3`

**Methods**

- `pub fn z(&self) -> DVec3`
- `pub fn volume(&self) -> f64`
- `pub fn faces(&self) -> Vec<Vec<DVec3>>`

  The six faces, wound outward.


<a id="cc_geom-connection-rod"></a>

### struct `Rod`

```rust
pub struct Rod
```

A cylinder from `a` to `b`.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `a: DVec3`
- `b: DVec3`
- `diameter: f64`

**Methods**

- `pub fn length(&self) -> f64`

<a id="cc_geom-connection-bolt"></a>

### struct `Bolt`

```rust
pub struct Bolt
```

A bolt (or anchor bolt) and its washers.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `shank: Rod`
- `washers: Vec<Rod>`

<a id="cc_geom-connection-plate"></a>

### struct `Plate`

```rust
pub struct Plate
```

A plate: one box, or several for a bent plate (a hanger's base and sides).

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `blocks: Vec<Block>`

**Methods**

- `pub fn volume(&self) -> f64`

<a id="cc_geom-connection-connectionwarning"></a>

### enum `ConnectionWarning`

```rust
pub enum ConnectionWarning
```

Why a connection built nothing.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `MissingMember`

  Its member is gone.

- `Unsuitable`

  Its member end does not take this kind (or the member's section fails).


**Methods**

- `pub fn code(self) -> &'static str`

<a id="cc_geom-connection-connectiongeom"></a>

### struct `ConnectionGeom`

```rust
pub struct ConnectionGeom
```

The parts of one connection.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `element: ElementId`
- `member: ElementId`
- `kind: ConnectionKind`
- `plates: Vec<Plate>`
- `bolts: Vec<Bolt>`
- `bolt_diameter: f64`
- `warning: Option<ConnectionWarning>`

**Methods**

- `pub fn plate_volume(&self) -> f64`
- `pub fn plate_mass(&self) -> f64`

  Kilograms of steel in the plates.

- `pub fn bolt_count(&self) -> usize`
- `pub fn bolt_length(&self) -> f64`

  The length of one bolt (they are alike); 0 with none.

- `pub fn faces(&self) -> Vec<Vec<DVec3>>`

  The faces of every part.


<a id="cc_geom-connection-beam_end_join"></a>

### fn `beam_end_join`

```rust
pub fn beam_end_join(g: &BeamGeom, end: MemberEnd) -> Option<BeamEnd>
```

How the end `end` of a beam is framed (`None` for a column's base).

<a id="cc_geom-connection-suits"></a>

### fn `suits`

```rust
pub fn suits(kind: ConnectionKind, joined: BeamEnd) -> bool
```

Whether a beam end framed as `joined` takes a connection of `kind`.

<a id="cc_geom-connection-steel_material"></a>

### fn `steel_material`

```rust
pub fn steel_material(project: &Project) -> Option<&str>
```

The material connections are drawn in: the project's first metal.

<a id="cc_geom-connection-solid"></a>

### fn `solid`

```rust
pub fn solid(project: &Project, element: ElementId) -> Solid
```

An empty solid of connection `element`, in steel.

<a id="cc_geom-connection-connection_geom"></a>

### fn `connection_geom`

```rust
pub fn connection_geom(project: &Project, beams: &BTreeMap<ElementId, BeamGeom>, id: ElementId, c: &Connection) -> ConnectionGeom
```

Connection `id` as `c` and its member make it.

<a id="cc_geom-connection-build_connections"></a>

### fn `build_connections`

```rust
pub fn build_connections(project: &Project, beams: &BTreeMap<ElementId, BeamGeom>) -> BTreeMap<ElementId, ConnectionGeom>
```

Every connection of the project, from the resolved beams.

<a id="mod-cc_geom-coplanar"></a>

## `cc_geom::coplanar`

<sub>`crates/cc_geom/src/coplanar.rs`</sub>

Coplanar faces of an imported mesh merged into polygons: the triangles
a file splits a flat face into come back as one face, so views draw no
diagonals across it and the piece holds fewer faces.
Faces grow one neighbor at a time across shared edges (opposite
directions, so the winding agrees), keeping each merged face a simple
polygon: a neighbor joins only when it shares one run of edges with the
face so far and touches it nowhere else, so no hole or pinch can form.
A ring of triangles thus stays two faces or more. Vertices are never
dropped (a point on a straight run may be a corner of a neighbor).

**Items:** [`merge`](#cc_geom-coplanar-merge)

<a id="cc_geom-coplanar-merge"></a>

### fn `merge`

```rust
pub fn merge(vertices: &[[f64; 3]], faces: Vec<Vec<u32>>) -> Vec<Vec<u32>>
```

`faces` (indices into `vertices`) with neighbors in one plane merged.

<a id="mod-cc_geom-csg"></a>

## `cc_geom::csg`

<sub>`crates/cc_geom/src/csg.rs`</sub>

Boolean operations on closed polygon meshes with binary space
partitioning trees (the classic BSP-tree CSG algorithm: each solid's
polygons are clipped against the other's tree). Trees live in arenas and
are walked with explicit stacks, so deep trees cannot overflow the call
stack; operations whose fragments would exceed a budget give up and
return `None`, leaving the caller with the uncut solid.

**Items:** [`subtract`](#cc_geom-csg-subtract) · [`intersect`](#cc_geom-csg-intersect) · [`bounds_overlap`](#cc_geom-csg-bounds_overlap)

<a id="cc_geom-csg-subtract"></a>

### fn `subtract`

```rust
pub fn subtract(a: &[Vec<DVec3>], b: &[Vec<DVec3>]) -> Option<Vec<Vec<DVec3>>>
```

`a` minus `b` (both closed and outward), or `None` past the budget.

<a id="cc_geom-csg-intersect"></a>

### fn `intersect`

```rust
pub fn intersect(a: &[Vec<DVec3>], b: &[Vec<DVec3>]) -> Option<Vec<Vec<DVec3>>>
```

The common part of `a` and `b`, or `None` past the budget.

<a id="cc_geom-csg-bounds_overlap"></a>

### fn `bounds_overlap`

```rust
pub fn bounds_overlap(a: &[Vec<DVec3>], b: &[Vec<DVec3>]) -> bool
```

Whether the bounding boxes of two meshes overlap.

<a id="mod-cc_geom-curtain"></a>

## `cc_geom::curtain`

<sub>`crates/cc_geom/src/curtain.rs`</sub>

Curtain walls in the world: the panels and mullions of a wall's grid
(see `cc_core::curtain`). Panels are flat: in an arc wall each one
spans the chord between its grid lines, and mullions stand square to the
arc on its lines.

**Items:** [`PanelGeom`](#cc_geom-curtain-panelgeom) · [`MullionGeom`](#cc_geom-curtain-mulliongeom) · [`CurtainGeom`](#cc_geom-curtain-curtaingeom) · [`build`](#cc_geom-curtain-build) · [`solids`](#cc_geom-curtain-solids) · [`volume`](#cc_geom-curtain-volume)

<a id="cc_geom-curtain-panelgeom"></a>

### struct `PanelGeom`

```rust
pub struct PanelGeom
```

A panel placed in the world.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `cell: usize`

  Index of its cell in `Layout::panels`.

- `start: DVec2`

  Its ends on the wall's centerline (the chord it spans), at the bottom.

- `end: DVec2`
- `z: (f64, f64)`
- `parts: Vec<ComponentPart>`

  The pieces of a component panel, in the world.


**Methods**

- `pub fn frame(&self) -> (DVec2, DVec2)`

  Unit direction along the panel and its left normal.

- `pub fn width(&self) -> f64`

<a id="cc_geom-curtain-mulliongeom"></a>

### struct `MullionGeom`

```rust
pub struct MullionGeom
```

A mullion piece placed in the world: a vertical prism over `footprint`.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `piece: usize`

  Index of its piece in `Layout::mullions`.

- `footprint: [DVec2; 4]`

  Plan outline, counter-clockwise.

- `z: (f64, f64)`

<a id="cc_geom-curtain-curtaingeom"></a>

### struct `CurtainGeom`

```rust
pub struct CurtainGeom
```

The panels and mullions of a curtain wall.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `layout: Layout`
- `panels: Vec<PanelGeom>`
- `mullions: Vec<MullionGeom>`
- `thickness: f64`

  The thickness of the type (component panels are resolved with it).


**Methods**

- `pub fn cell_at(&self, g: &WallGeom, p: DVec2, z: f64) -> Option<(usize, usize)>`

  The cell `(column, row)` holding plan point `p` at height `z`.


<a id="cc_geom-curtain-build"></a>

### fn `build`

```rust
pub fn build(project: &Project, element: &Element, g: &WallGeom, system: &curtain::CurtainSystem) -> CurtainGeom
```

Lay out the curtain grid of wall `element` (type `system`) over its
geometry `g`: between its ends after joins, from its base to its top.

<a id="cc_geom-curtain-solids"></a>

### fn `solids`

```rust
pub fn solids(project: &Project, element: &Element, c: &CurtainGeom) -> Vec<Solid>
```

The solids of a curtain wall: one per material of its panels and mullions.

<a id="cc_geom-curtain-volume"></a>

### fn `volume`

```rust
pub fn volume(c: &CurtainGeom) -> f64
```

Volume of the glass and solid panels and of the mullions.

<a id="mod-cc_geom-cut"></a>

## `cc_geom::cut`

<sub>`crates/cc_geom/src/cut.rs`</sub>

Plane cuts used by sections and plan views.

**Items:** [`face_plane_segments`](#cc_geom-cut-face_plane_segments) · [`clip_polygon`](#cc_geom-cut-clip_polygon)

<a id="cc_geom-cut-face_plane_segments"></a>

### fn `face_plane_segments`

```rust
pub fn face_plane_segments(face: &Face, point: DVec3, normal: DVec3) -> Vec<(DVec3, DVec3)>
```

Segments where `face` crosses the plane through `point` with `normal`.

<a id="cc_geom-cut-clip_polygon"></a>

### fn `clip_polygon`

```rust
pub fn clip_polygon(verts: &[DVec3], point: DVec3, normal: DVec3) -> Vec<DVec3>
```

Sutherland–Hodgman clip keeping the part with `(p - point)·normal >= 0`.

<a id="mod-cc_geom-faces"></a>

## `cc_geom::faces`

<sub>`crates/cc_geom/src/faces.rs`</sub>

The faces of a column's section, a given distance inside it: where its
longitudinal bars stand and its stirrups run. A face is a straight side,
a run of the chords of a curve, or (for an annular sector) a true arc;
faces meet at corners, in counter-clockwise order.

**Items:** [`SectionFace`](#cc_geom-faces-sectionface) · [`sector_faces`](#cc_geom-faces-sector_faces) · [`outline_faces`](#cc_geom-faces-outline_faces) · [`FaceBar`](#cc_geom-faces-facebar) · [`face_bars`](#cc_geom-faces-face_bars) · [`rectangles`](#cc_geom-faces-rectangles) · [`face_loop`](#cc_geom-faces-face_loop) · [`nearest_face`](#cc_geom-faces-nearest_face) · [`across`](#cc_geom-faces-across)

<a id="cc_geom-faces-sectionface"></a>

### struct `SectionFace`

```rust
pub struct SectionFace
```

One face of a section.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `points: Vec<DVec2>`

  Points along the face from its first corner to its last (at least 2).

- `arc: Option<Arc>`

  The circle the face lies on when it is a true arc (its points are on it).


**Methods**

- `pub fn is_curved(&self) -> bool`

  Whether the face is curved (an arc, or the chords of a curve).

- `pub fn is_closed(&self) -> bool`

  Whether the face runs all around a section without corners (a circle).

- `pub fn length(&self) -> f64`

  Length along the face: the arc's, else its chords'.

- `pub fn distance(&self, p: DVec2) -> f64`

  Distance from `p` to the face (its chords, an arc's drawn close).

- `pub fn at(&self, t: f64) -> (DVec2, DVec2)`

  The point the fraction `t` of the way along the face, and the unit
  normal into the section there (to the left of the way round).


<a id="cc_geom-faces-sector_faces"></a>

### fn `sector_faces`

```rust
pub fn sector_faces(s: &SectorPlacement, inset: f64) -> Vec<SectionFace>
```

The faces of an annular sector `inset` inside it, exact: the outer arc,
the left radial side, the inner arc and the right radial side (a
circular sector, or one whose radial sides meet before the inner arc,
has no inner arc: its radial sides meet at a point). Empty when nothing
is left inside the inset.

<a id="cc_geom-faces-outline_faces"></a>

### fn `outline_faces`

```rust
pub fn outline_faces(outline: &[DVec2], inset: f64) -> Vec<SectionFace>
```

The faces of a section's `outline` moved `inset` inside it: its
corners are where it turns sharply, or where the lengths of its sides
jump (a straight side beside the chords of a fillet); the sides between
two corners are one face. A circle is one closed face. Empty when the
outline does not survive the inset.

<a id="cc_geom-faces-facebar"></a>

### struct `FaceBar`

```rust
pub struct FaceBar
```

A longitudinal bar in the section: where it stands, the normal into the
section there, and whether it stands at a corner.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `at: DVec2`
- `inward: DVec2`
- `corner: bool`

<a id="cc_geom-faces-face_bars"></a>

### fn `face_bars`

```rust
pub fn face_bars(faces: &[SectionFace], spec: &[FaceBars], count: usize) -> Vec<FaceBar>
```

The bars on `faces`: one at every corner, and between the corners of
each face what its entry of `spec` says; without a `spec`, `count` bars,
the corners first and each of the others on the face with the widest
gap. A closed face (a circle) takes its bars evenly around.

<a id="cc_geom-faces-rectangles"></a>

### fn `rectangles`

```rust
pub fn rectangles(outline: &[DVec2]) -> Vec<(DVec2, DVec2)>
```

The closed loop around `faces` (a stirrup's center line) and its true
length, arcs as arcs.
The largest rectangles `(min, max)` inside an outline whose sides all
run along its own X or Y axis: two in an L or a T, three in a U, one in a
rectangle. Together they cover it, overlapping where its parts meet.
Empty for any other outline, or one with too many corners.

<a id="cc_geom-faces-face_loop"></a>

### fn `face_loop`

```rust
pub fn face_loop(faces: &[SectionFace]) -> (Vec<DVec2>, f64)
```

<a id="cc_geom-faces-nearest_face"></a>

### fn `nearest_face`

```rust
pub fn nearest_face(faces: &[SectionFace], p: DVec2) -> Option<usize>
```

The index of the face of `faces` nearest to `p` (none without faces).

<a id="cc_geom-faces-across"></a>

### fn `across`

```rust
pub fn across(faces: &[SectionFace], from: DVec2, inward: DVec2, clear: f64) -> Option<DVec2>
```

Where a cross-tie from `from` (on a face whose normal into the section
is `inward`) meets the face opposite, at least `clear` away: straight
across, or square to the bisector of that face and a straight face that
leans towards it (the radial sides of a sector); whichever leaves and
arrives nearest to square, and within 45° of both faces' normals.

<a id="mod-cc_geom-finish"></a>

## `cc_geom::finish`

<sub>`crates/cc_geom/src/finish.rs`</sub>

Derived room-finish quantities of a room: floor and ceiling plan area,
wall face area with opening deductions, and base/skirting run length.
Quantities are computed from geometry under the project's
`cc_core::finish::FinishMeasurement`; nothing is stored on assignments.

**Items:** [`RoomFinishQuantities`](#cc_geom-finish-roomfinishquantities) · [`room_finish_quantities`](#cc_geom-finish-room_finish_quantities)

<a id="cc_geom-finish-roomfinishquantities"></a>

### struct `RoomFinishQuantities`

```rust
pub struct RoomFinishQuantities
```

Measured quantities of one room's surfaces. `None` from
`room_finish_quantities` means the room cannot be measured
(unmeasured, never zero).

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Default`

**Fields**

- `floor: f64`

  Floor plan area, m².

- `ceiling: f64`

  Ceiling plan area, m².

- `wall: f64`

  Wall face area (length of the wall-backed edges × clear height less
  qualifying openings), m².

- `base_length: f64`

  Base/skirting run length (length of the wall-backed edges less
  floor-level doors), m.


<a id="cc_geom-finish-room_finish_quantities"></a>

### fn `room_finish_quantities`

```rust
pub fn room_finish_quantities(project: &Project, geom: &ModelGeometry, e: &Element, room: &Room) -> Option<RoomFinishQuantities>
```

Measure the room element `e` from its own boundary, edges, walls and
hosted openings. Edges without a wall (room separation lines) carry no
wall or base finish, and only openings standing at the end of the room's
phase are deducted. `None` when the room is not enclosed, or when its
gross outline cannot be built under the gross area basis (unmeasured).

<a id="mod-cc_geom-fitting_catalog"></a>

## `cc_geom::fitting_catalog`

<sub>`crates/cc_geom/src/fitting_catalog.rs`</sub>

Fittings matched to the catalog of their pipes' series.
A derived fitting (`crate::mep_net::Fitting`) whose branches are all
pipes of one `PipeSeries` is matched to the fitting rows sold for that
series (`CatalogFitting`):

- **Matched:** one row. An elbow takes the nearest catalog angle within
  `ANGLE_TOL`; a tee or wye matches by main and branch size; a
  coupling, reducer or cross by its sizes.
- **Composite:** a reducing tee that is not sold is a tee plus reducers on
  the branch, a tee whose run ends differ gets reducers on the smaller
  end, and a reducer that skips sizes is a chain of reducers (at most
  `MAX_CHAIN` on one branch). Each piece is its own row.
- **Between series:** where pipes of two or more series meet, the fitting
  is of the one with a `cc_core::Transition` to each of the others (the
  one with the largest pipe when several have), sized by the sizes the
  transitions join, and an adapter ends each branch of another series;
  two pipes in line of joined sizes take the adapter alone.
- **Missing:** no row fits (a 60° elbow, a size the series lacks…), with a
  `MissingReason`.
The pieces carry their bodies (a cylinder per branch from the center to
the socket's mouth) and each branch the distance from the center to where
its pipe ends (the laying length), which shortens the pipe's cut length.
Dimensions no source gives come from rules on the outside diameter
(`rule_socket`, `rule_z`, `RULE_BODY`).

**Items:** [`ANGLE_TOL`](#cc_geom-fitting_catalog-angle_tol) · [`MAX_CHAIN`](#cc_geom-fitting_catalog-max_chain) · [`RULE_BODY`](#cc_geom-fitting_catalog-rule_body) · [`NEAR_SIZE`](#cc_geom-fitting_catalog-near_size) · [`TRANSITION_KEY`](#cc_geom-fitting_catalog-transition_key) · [`rule_transition`](#cc_geom-fitting_catalog-rule_transition) · [`rule_socket`](#cc_geom-fitting_catalog-rule_socket) · [`rule_z`](#cc_geom-fitting_catalog-rule_z) · [`MissingReason`](#cc_geom-fitting_catalog-missingreason) · [`MatchStatus`](#cc_geom-fitting_catalog-matchstatus) · [`Body`](#cc_geom-fitting_catalog-body) · [`Part`](#cc_geom-fitting_catalog-part) · [`PartInfo`](#cc_geom-fitting_catalog-partinfo) · [`Piece`](#cc_geom-fitting_catalog-piece) · [`FittingMatch`](#cc_geom-fitting_catalog-fittingmatch) · [`english_word`](#cc_geom-fitting_catalog-english_word) · [`kind_key`](#cc_geom-fitting_catalog-kind_key) · [`fitting_name`](#cc_geom-fitting_catalog-fitting_name) · [`corner_back`](#cc_geom-fitting_catalog-corner_back) · [`match_fitting`](#cc_geom-fitting_catalog-match_fitting)

<a id="cc_geom-fitting_catalog-angle_tol"></a>

### const `ANGLE_TOL`

```rust
pub const ANGLE_TOL: f64
```

How far an elbow's (or a wye branch's) angle may be from a catalog angle, degrees.

<a id="cc_geom-fitting_catalog-max_chain"></a>

### const `MAX_CHAIN`

```rust
pub const MAX_CHAIN: usize
```

Most reducers chained on one branch.

<a id="cc_geom-fitting_catalog-rule_body"></a>

### const `RULE_BODY`

```rust
pub const RULE_BODY: f64
```

A body's diameter by rule: the outside diameter times this.

<a id="cc_geom-fitting_catalog-near_size"></a>

### const `NEAR_SIZE`

```rust
pub const NEAR_SIZE: f64
```

How far apart the outside diameters of two series' sizes may be for an
adapter to join them when the transition does not say which it joins, as
a share of the diameter.

<a id="cc_geom-fitting_catalog-transition_key"></a>

### const `TRANSITION_KEY`

```rust
pub const TRANSITION_KEY: &str
```

Translation key of the name of an adapter between two series.

<a id="cc_geom-fitting_catalog-rule_transition"></a>

### fn `rule_transition`

```rust
pub fn rule_transition(de: f64) -> f64
```

Distance between the pipe ends in an adapter by rule.

<a id="cc_geom-fitting_catalog-rule_socket"></a>

### fn `rule_socket`

```rust
pub fn rule_socket(de: f64) -> f64
```

Socket depth by rule.

<a id="cc_geom-fitting_catalog-rule_z"></a>

### fn `rule_z`

```rust
pub fn rule_z(kind: FittingRowKind, angle: Option<f64>, de: f64) -> f64
```

Laying length by rule: half the outside diameter at a tee, a wye or a
cross, and at an elbow of `angle` the same scaled by tan(angle/2) (a
90° elbow gives de/2); a coupling's ends nearly touch, a reducer is a
quarter diameter long on each side.

<a id="cc_geom-fitting_catalog-missingreason"></a>

### enum `MissingReason`

```rust
pub enum MissingReason
```

Why a fitting has no catalog row.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Angle`

  The series sells this kind of fitting in this size, but not at this angle.

- `Size`

  The series sells no fitting of this kind in this size.

- `Sizes`

  The series has no fitting (or chain of reducers) between these sizes.

- `Series`

  Pipes of different series meet and none has a transition to the others.


**Methods**

- `pub fn key(self) -> &'static str`

  Translation key of the reason.

- `pub fn code(self) -> &'static str`

<a id="cc_geom-fitting_catalog-matchstatus"></a>

### enum `MatchStatus`

```rust
pub enum MatchStatus
```

How a fitting matched its series' catalog.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Matched`
- `Composite`
- `Missing(MissingReason)`

**Methods**

- `pub fn code(self) -> &'static str`

<a id="cc_geom-fitting_catalog-body"></a>

### struct `Body`

```rust
pub struct Body
```

A cylinder of a fitting's body, in world coordinates.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `a: DVec3`
- `b: DVec3`
- `radius: f64`

<a id="cc_geom-fitting_catalog-part"></a>

### enum `Part`

```rust
pub enum Part
```

What a piece of a matched fitting is.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`

**Variants**

- `Row(usize)`

  The row of this index in the series' `fittings`.

- `Transition { index: usize, size: String, size2: String }`

  The adapter of the transition of this index in the series'
  `transitions`, from its `size` to `size2` of the other series.


**Methods**

- `pub fn row<'a>(&self, series: &'a PipeSeries) -> Option<&'a CatalogFitting>`

  The catalog row of the piece; `None` for an adapter.

- `pub fn info(&self, series: &PipeSeries, word: impl Fn(&'static str) -> String) -> Option<PartInfo>`

  How the piece, of a fitting of `series`, is listed; `word` gives the
  words for the translation keys `kind_key` and `TRANSITION_KEY`.
  `None` when the series has no such row or transition.


<a id="cc_geom-fitting_catalog-partinfo"></a>

### struct `PartInfo`

```rust
pub struct PartInfo
```

How a piece is listed: its name, kind (`elbow`…, `transition`) and sizes.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`

**Fields**

- `name: String`
- `kind: &'static str`
- `size: String`
- `size2: Option<String>`

<a id="cc_geom-fitting_catalog-piece"></a>

### struct `Piece`

```rust
pub struct Piece
```

One piece of a matched fitting: a catalog fitting or an adapter.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `part: Part`
- `at: DVec3`

  Where the piece is: the fitting's center (the main piece) or, for a
  reducer or an adapter on a branch, its end nearest the center.

- `bodies: Vec<Body>`

  The piece's body.


<a id="cc_geom-fitting_catalog-fittingmatch"></a>

### struct `FittingMatch`

```rust
pub struct FittingMatch
```

A fitting's catalog match.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `series: PipeSeriesId`
- `status: MatchStatus`
- `pieces: Vec<Piece>`

  The main piece first, then the reducers and adapters; empty when missing.

- `laying: Vec<f64>`

  Per branch of the fitting: the distance from its center to where the
  branch's pipe ends (0 when missing).


**Methods**

- `pub fn is_missing(&self) -> bool`
- `pub fn main_row<'a>(&self, series: &'a PipeSeries) -> Option<&'a CatalogFitting>`

  The main row (the first piece's).


<a id="cc_geom-fitting_catalog-english_word"></a>

### fn `english_word`

```rust
pub fn english_word(key: &str) -> &'static str
```

The English word of a `kind_key` or `TRANSITION_KEY` (IFC and other
exports without a language).

<a id="cc_geom-fitting_catalog-kind_key"></a>

### fn `kind_key`

```rust
pub fn kind_key(kind: FittingRowKind) -> &'static str
```

Translation key of a fitting row kind (`fitting-elbow`…).

<a id="cc_geom-fitting_catalog-fitting_name"></a>

### fn `fitting_name`

```rust
pub fn fitting_name(word: &str, row: &CatalogFitting, series: &PipeSeries) -> String
```

The name of a catalog row: `word`, the angle (elbows and wyes), the
series' short name (else its name) and the sizes, as
"Joelho 90° PVC soldável 25 mm" or "Tee PVC Sch 40 1\" × 3/4\"".

<a id="cc_geom-fitting_catalog-corner_back"></a>

### fn `corner_back`

```rust
pub fn corner_back(turn: f64, radius: f64) -> f64
```

How far behind the center the body of each end of an elbow turning
`turn` degrees starts, so the two bodies close the outer corner instead
of leaving a notch: `radius · tan(turn / 2)`, at most the radius.

<a id="cc_geom-fitting_catalog-match_fitting"></a>

### fn `match_fitting`

```rust
pub fn match_fitting(project: &Project, kind: crate::mep_net::FittingKind, point: DVec3, dirs: &[DVec3], runs: &[ElementId]) -> Option<FittingMatch>
```

Match a pipe fitting at `point` of `kind`, whose branches leave along
`dirs` from the runs `runs` (one per branch), to the catalog of the runs'
series. None when a run is not a pipe of a series.

<a id="mod-cc_geom-hydraulics"></a>

## `cc_geom::hydraulics`

<sub>`crates/cc_geom/src/hydraulics.rs`</sub>

Steady flow in a branched pressure network (issue #689): the flow in
each pipe from what its outlets take, the head lost in it by friction
and at its fittings and valves, and the pressure left at every node.
SI units throughout: m³/s, meters of water column, Pa.

**Items:** [`DENSITY`](#cc_geom-hydraulics-density) · [`VISCOSITY`](#cc_geom-hydraulics-viscosity) · [`GRAVITY`](#cc_geom-hydraulics-gravity) · [`Friction`](#cc_geom-hydraulics-friction) · [`hazen_c`](#cc_geom-hydraulics-hazen_c) · [`roughness`](#cc_geom-hydraulics-roughness) · [`speed`](#cc_geom-hydraulics-speed) · [`friction_slope`](#cc_geom-hydraulics-friction_slope) · [`Emitters`](#cc_geom-hydraulics-emitters) · [`Demand`](#cc_geom-hydraulics-demand) · [`PipeFlow`](#cc_geom-hydraulics-pipeflow) · [`Hydraulics`](#cc_geom-hydraulics-hydraulics) · [`HydraulicError`](#cc_geom-hydraulics-hydraulicerror) · [`bore`](#cc_geom-hydraulics-bore) · [`solve`](#cc_geom-hydraulics-solve)

<a id="cc_geom-hydraulics-density"></a>

### const `DENSITY`

```rust
pub const DENSITY: f64
```

Water at 20 °C: density (kg/m³) and kinematic viscosity (m²/s).

<a id="cc_geom-hydraulics-viscosity"></a>

### const `VISCOSITY`

```rust
pub const VISCOSITY: f64
```

<a id="cc_geom-hydraulics-gravity"></a>

### const `GRAVITY`

```rust
pub const GRAVITY: f64
```

<a id="cc_geom-hydraulics-friction"></a>

### enum `Friction`

```rust
pub enum Friction
```

How friction is worked out.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Variants**

- `HazenWilliams(Option<f64>)`

  By each material's roughness coefficient C, or this one for all.

- `DarcyWeisbach(Option<f64>)`

  By each material's absolute roughness in meters, or this one for all.


<a id="cc_geom-hydraulics-hazen_c"></a>

### fn `hazen_c`

```rust
pub fn hazen_c(m: Option<PipeMaterial>) -> f64
```

The usual Hazen-Williams C of a material (plastic when unknown).

<a id="cc_geom-hydraulics-roughness"></a>

### fn `roughness`

```rust
pub fn roughness(m: Option<PipeMaterial>) -> f64
```

The usual absolute roughness of a material, meters (plastic when unknown).

<a id="cc_geom-hydraulics-speed"></a>

### fn `speed`

```rust
pub fn speed(flow: f64, d: f64) -> f64
```

Mean speed of `flow` in a pipe `d` inside, m/s.

<a id="cc_geom-hydraulics-friction_slope"></a>

### fn `friction_slope`

```rust
pub fn friction_slope(friction: Friction, material: Option<PipeMaterial>, flow: f64, d: f64) -> f64
```

Head lost per meter of pipe `d` inside carrying `flow`, m/m.

<a id="cc_geom-hydraulics-emitters"></a>

### struct `Emitters`

```rust
pub struct Emitters
```

Outlets at even spacing along a pipe (a drip line).

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `spacing: f64`
- `flow: f64`

  Each one's flow, m³/s.


<a id="cc_geom-hydraulics-demand"></a>

### struct `Demand`

```rust
pub struct Demand
```

What the network is worked out with.

**Traits:** `Debug`, `Clone`

**Fields**

- `source: usize`

  The node the water comes in at.

- `outlets: BTreeMap<usize, f64>`

  Flow taken at nodes, m³/s.

- `emitters: BTreeMap<ElementId, Emitters>`

  Pipes with outlets all along.

- `friction: Friction`
- `fittings: bool`

  Count the losses at fittings and valves.


<a id="cc_geom-hydraulics-pipeflow"></a>

### struct `PipeFlow`

```rust
pub struct PipeFlow
```

One pipe (a piece between two nodes), in the direction of the flow.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `run: ElementId`
- `from: usize`
- `to: usize`
- `length: f64`
- `inside: f64`
- `flow: f64`

  Flow coming in, m³/s (what emitters along it take is in it).

- `speed: f64`
- `friction: f64`

  Head lost by friction, and at the fitting or valve it starts from, meters.

- `local: f64`

<a id="cc_geom-hydraulics-hydraulics"></a>

### struct `Hydraulics`

```rust
pub struct Hydraulics
```

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `pipes: Vec<PipeFlow>`

  The pipes the water reaches, from the source on.

- `lost: BTreeMap<usize, f64>`

  Head lost from the source to each node reached, meters.


<a id="cc_geom-hydraulics-hydraulicerror"></a>

### enum `HydraulicError`

```rust
pub enum HydraulicError
```

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Variants**

- `Loop(usize)`

  The network closes on itself at this node: its flows are not set by the outlets alone.

- `Unreached(usize)`

  An outlet the water does not reach.


<a id="cc_geom-hydraulics-bore"></a>

### fn `bore`

```rust
pub fn bore(project: &Project, run: ElementId) -> Option<(f64, Option<PipeMaterial>)>
```

The inside diameter and the material of pipe `run`.

<a id="cc_geom-hydraulics-solve"></a>

### fn `solve`

```rust
pub fn solve(project: &Project, net: &MepNetwork, demand: &Demand) -> Result<Hydraulics, HydraulicError>
```

Work out the network from `demand.source`.

<a id="mod-cc_geom-level_mark"></a>

## `cc_geom::level_mark`

<sub>`crates/cc_geom/src/level_mark.rs`</sub>

The levels a level mark writes: measured from the floors under its point
unless the mark sets them.
In a plan the finished level is the top of the highest floor of the
plan's level under the point (the level itself where there is none); in
elevations and sections it is the height of the point. The raw level is
the top of that floor's structure (below its finish layers): in sections
from the floor whose top the point lies on, on the cut line.
With the model's geometry, a plan reads the top of any surface of its
level under the point (`SURFACES`: floors, roofs, terrain, pads,
stairs and ramps), sloped or not, and its slope (`surface_at`).

**Items:** [`SURFACES`](#cc_geom-level_mark-surfaces) · [`Surface`](#cc_geom-level_mark-surface) · [`surface_at`](#cc_geom-level_mark-surface_at) · [`coordinates`](#cc_geom-level_mark-coordinates) · [`MarkLevels`](#cc_geom-level_mark-marklevels) · [`levels`](#cc_geom-level_mark-levels)

<a id="cc_geom-level_mark-surfaces"></a>

### const `SURFACES`

```rust
pub const SURFACES: [Category; 6]
```

The categories whose tops spot dimensions read in plans.

<a id="cc_geom-level_mark-surface"></a>

### struct `Surface`

```rust
pub struct Surface
```

The top of a surface under a plan point.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `element: ElementId`

  The element whose top it is.

- `top: f64`

  Its height there (an elevation of the project).

- `normal: DVec3`

  The face's normal there, pointing up.


**Methods**

- `pub fn slope(&self) -> f64`

  The slope there (rise over run; 0 on a level face).

- `pub fn downhill(&self) -> Option<DVec2>`

  The plan direction down the slope (unit; none on a level face).


<a id="cc_geom-level_mark-surface_at"></a>

### fn `surface_at`

```rust
pub fn surface_at(project: &Project, geom: &ModelGeometry, level: Option<LevelId>, p: DVec2) -> Option<Surface>
```

The highest top of a surface of `level` (or of any level) under the plan point `p`.

<a id="cc_geom-level_mark-coordinates"></a>

### fn `coordinates`

```rust
pub fn coordinates(project: &Project, origin: [f64; 2], p: DVec2) -> (f64, f64)
```

The east and north coordinates of the plan point `p`: from `origin` (the
project origin's), along the site's true north (the project's +Y without a site).

<a id="cc_geom-level_mark-marklevels"></a>

### struct `MarkLevels`

```rust
pub struct MarkLevels
```

Levels to write, as elevations of the project (the type's datum not added).

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `finished: f64`
- `raw: Option<f64>`

  The raw level, when the mark writes one.


<a id="cc_geom-level_mark-levels"></a>

### fn `levels`

```rust
pub fn levels(project: &Project, geom: Option<&ModelGeometry>, view: &View, mark: &LevelMark) -> Option<MarkLevels>
```

The levels `mark` writes in `view` (none in views without levels: 3D,
legends, diagrams…).

<a id="mod-cc_geom-lightning"></a>

## `cc_geom::lightning`

<sub>`crates/cc_geom/src/lightning.rs`</sub>

Lightning protection in the model: where an air terminal stands on a
roof, and a simplified coverage check of the roofs by the air
termination (air terminals and roof conductors).
The check samples the exposed upward faces of roofs (and of floors above
the lowest level that nothing covers) and asks, for each point, whether
one air termination point protects it by itself: the point lies inside
the protected volume of a single rod under the rolling sphere method,
over a horizontal reference plane at the lowest point of the element's
exposed faces (its eaves). On flat parts (slope up to 1:10) a point
within half the class's mesh width of a roof conductor is protected as
by the mesh method. Mutual protection between terminals (the sphere
sagging between two rods) and the shielding by the building are left
out, which errs on the safe side.

**Items:** [`surface_top`](#cc_geom-lightning-surface_top) · [`air_points`](#cc_geom-lightning-air_points) · [`Coverage`](#cc_geom-lightning-coverage) · [`check`](#cc_geom-lightning-check)

<a id="cc_geom-lightning-surface_top"></a>

### fn `surface_top`

```rust
pub fn surface_top(geom: &ModelGeometry, p: DVec2) -> Option<f64>
```

The world height of the highest roof or floor surface over plan point
`p` (`None` where there is none).

<a id="cc_geom-lightning-air_points"></a>

### fn `air_points`

```rust
pub fn air_points(project: &Project, geom: &ModelGeometry) -> Vec<(ElementId, DVec3)>
```

The points of the air termination: the tip of each air terminal (the
top of its solids) and points along each roof (air) conductor, at most
`step` meters apart.

<a id="cc_geom-lightning-coverage"></a>

### struct `Coverage`

```rust
pub struct Coverage
```

The result of a coverage check.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `class: LpsClass`
- `radius: f64`

  Rolling sphere radius and mesh width used, meters.

- `mesh: f64`
- `spacing: f64`

  Distance between the sampled points, meters.

- `air_points: usize`

  Air termination points (terminal tips and conductor samples).

- `checked: usize`

  Roof points checked and how many of them are protected.

- `protected: usize`
- `roofs: Vec<ElementId>`

  The roof elements checked.

- `unprotected: Vec<(ElementId, DVec3)>`

  The points left unprotected, with their element.


**Methods**

- `pub fn ratio(&self) -> f64`

  Share of the checked points that are protected (1 with nothing to check).


<a id="cc_geom-lightning-check"></a>

### fn `check`

```rust
pub fn check(project: &Project, geom: &ModelGeometry, class: LpsClass, spacing: f64) -> Coverage
```

Check how the air termination covers the roofs for `class`, sampling
the roofs about `spacing` meters apart (more when they are large).

<a id="mod-cc_geom-link"></a>

## `cc_geom::link`

<sub>`crates/cc_geom/src/link.rs`</sub>

Linked models (see `cc_core::link`) as the views of the host take them:
the linked project and its geometry, read by the engine and attached to
the host's `ModelGeometry::links`, with where the link places them.

**Items:** [`LINKED_ELEMENT`](#cc_geom-link-linked_element) · [`LinkedModel`](#cc_geom-link-linkedmodel)

<a id="cc_geom-link-linked_element"></a>

### const `LINKED_ELEMENT`

```rust
pub const LINKED_ELEMENT: ElementId
```

The element the solids of linked models carry in the host: none of the
host's elements has it, so they draw in their own colors and cannot be
picked, selected or changed.

<a id="cc_geom-link-linkedmodel"></a>

### struct `LinkedModel`

```rust
pub struct LinkedModel
```

A linked model read from its file.

**Traits:** `Debug`, `Clone`

**Fields**

- `link: ModelLink`

  The link, as the host keeps it.

- `project: Arc<Project>`
- `geom: Arc<ModelGeometry>`

**Methods**

- `pub fn host_solids(&self) -> impl Iterator<Item = Solid> + '_`

  The linked model's solids placed in the host, carrying
  `LINKED_ELEMENT` (their category, colors and materials kept).


<a id="mod-cc_geom-mass"></a>

## `cc_geom::mass`

<sub>`crates/cc_geom/src/mass.rs`</sub>

Conceptual masses: the body of a mass (an extrusion, or a loft between
two outlines) and its mass floors, the sections at the levels it lists.

**Items:** [`MassGeom`](#cc_geom-mass-massgeom) · [`mass_geom`](#cc_geom-mass-mass_geom) · [`face_at`](#cc_geom-mass-face_at) · [`face_outline`](#cc_geom-mass-face_outline)

<a id="cc_geom-mass-massgeom"></a>

### struct `MassGeom`

```rust
pub struct MassGeom
```

A mass's body and floors.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `faces: Vec<Vec<DVec3>>`

  Faces of the closed body.

- `z_range: (f64, f64)`

  Elevations of the base and the top.

- `volume: f64`
- `floors: Vec<MassFloor>`

  Mass floors from the lowest up: one per listed level the mass spans
  (at or above its base, below its top).


**Methods**

- `pub fn floor_area(&self) -> f64`

  Total area of the mass floors (the gross floor area).


<a id="cc_geom-mass-mass_geom"></a>

### fn `mass_geom`

```rust
pub fn mass_geom(project: &Project, e: &Element, m: &Mass) -> Option<MassGeom>
```

The body and floors of mass `m` (element `e`), or `None` when it is degenerate.

<a id="cc_geom-mass-face_at"></a>

### fn `face_at`

```rust
pub fn face_at(m: &Mass, g: &MassGeom, p: DVec3) -> Option<cc_core::mass::MassFace>
```

The face of mass `m` (built as `g`) at `p`, a point on its body: the top
or bottom, or the side over the nearest edge of an extrusion's outline
(a loft's sides are not pushed).

<a id="cc_geom-mass-face_outline"></a>

### fn `face_outline`

```rust
pub fn face_outline(m: &Mass, g: &MassGeom, face: cc_core::mass::MassFace) -> Option<(Vec<DVec3>, DVec3)>
```

The outline of a face of `m` in the world, and its outward normal.

<a id="mod-cc_geom-mep"></a>

## `cc_geom::mep`

<sub>`crates/cc_geom/src/mep.rs`</sub>

Pipes, conduits and cable trays: each pipe or conduit segment is a
cylinder of its type's diameter along its center line, each cable tray an
open channel (or a ladder) of its type's section around it, colored by
its system. Valves sit on their pipes as a body, a stem and a handwheel
or lever.

**Items:** [`TraySection`](#cc_geom-mep-traysection) · [`SegmentGeom`](#cc_geom-mep-segmentgeom) · [`ValveGeom`](#cc_geom-mep-valvegeom) · [`segment_geom`](#cc_geom-mep-segment_geom) · [`valve_geom`](#cc_geom-mep-valve_geom) · [`stem`](#cc_geom-mep-stem) · [`frustum`](#cc_geom-mep-frustum) · [`cylinder`](#cc_geom-mep-cylinder) · [`corrugated`](#cc_geom-mep-corrugated) · [`section_frame`](#cc_geom-mep-section_frame) · [`tray_sheet`](#cc_geom-mep-tray_sheet) · [`tray_profile`](#cc_geom-mep-tray_profile) · [`tray`](#cc_geom-mep-tray) · [`valve`](#cc_geom-mep-valve) · [`pipe_cut_lengths`](#cc_geom-mep-pipe_cut_lengths) · [`pipe_pieces`](#cc_geom-mep-pipe_pieces)

<a id="cc_geom-mep-traysection"></a>

### struct `TraySection`

```rust
pub struct TraySection
```

The section of a cable tray run.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `width: f64`
- `height: f64`
- `style: TrayStyle`

<a id="cc_geom-mep-segmentgeom"></a>

### struct `SegmentGeom`

```rust
pub struct SegmentGeom
```

A pipe, conduit or cable tray run in the world.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `element: ElementId`
- `a: DVec3`

  Center line ends.

- `b: DVec3`
- `diameter: f64`

  Outside diameter (cable trays: their width).

- `tray: Option<TraySection>`

  Cable trays: their section.


**Methods**

- `pub fn length(&self) -> f64`

<a id="cc_geom-mep-valvegeom"></a>

### struct `ValveGeom`

```rust
pub struct ValveGeom
```

A valve in the world.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `element: ElementId`
- `host: ElementId`

  The pipe it sits on.

- `kind: ValveKind`
- `point: DVec3`

  Its center, on the pipe's center line.

- `dir: DVec3`

  Unit direction of the pipe (start to end).

- `up: DVec3`

  Unit direction of the stem, square to the pipe: `section_frame`'s
  up turned about the pipe by the valve's rotation.

- `diameter: f64`

  The pipe's diameter.


<a id="cc_geom-mep-segment_geom"></a>

### fn `segment_geom`

```rust
pub fn segment_geom(project: &Project, e: &Element) -> Option<SegmentGeom>
```

The run of a pipe, conduit or cable tray element (`None` for other
elements or a degenerate run).

<a id="cc_geom-mep-valve_geom"></a>

### fn `valve_geom`

```rust
pub fn valve_geom(project: &Project, e: &Element) -> Option<ValveGeom>
```

The valve element `e` placed on its pipe (`None` for other elements, or
when its pipe has no run).

<a id="cc_geom-mep-stem"></a>

### fn `stem`

```rust
pub fn stem(dir: DVec3, rotation_deg: f64) -> DVec3
```

The direction of the stem of a valve on a pipe along `dir` (a unit
vector), turned `rotation_deg` about it: counterclockwise seen against
the pipe's direction, from straight up (from +Y on a riser).

<a id="cc_geom-mep-frustum"></a>

### fn `frustum`

```rust
pub fn frustum(a: DVec3, b: DVec3, ra: f64, rb: f64) -> Vec<Vec<DVec3>>
```

The faces of a closed frustum from `a` (radius `ra`) to `b` (radius `rb`).

<a id="cc_geom-mep-cylinder"></a>

### fn `cylinder`

```rust
pub fn cylinder(a: DVec3, b: DVec3, radius: f64) -> Vec<Vec<DVec3>>
```

The faces of a closed cylinder of `radius` from `a` to `b`.

<a id="cc_geom-mep-corrugated"></a>

### fn `corrugated`

```rust
pub fn corrugated(a: DVec3, b: DVec3, diameter: f64, ribs: usize) -> Vec<Vec<DVec3>>
```

The faces of a corrugated conduit from `a` to `b`: a closed cylinder with
`ribs` grooves around it, evenly spaced.

<a id="cc_geom-mep-section_frame"></a>

### fn `section_frame`

```rust
pub fn section_frame(axis: DVec3) -> (DVec3, DVec3)
```

A frame across `axis`: `side` to the left of a horizontal run and `up`
above it (`side × up = axis`); vertical runs take the X axis as side.

<a id="cc_geom-mep-tray_sheet"></a>

### fn `tray_sheet`

```rust
pub fn tray_sheet(height: f64) -> f64
```

Thickness of a tray's sheet for a section `height` tall.

<a id="cc_geom-mep-tray_profile"></a>

### fn `tray_profile`

```rust
pub fn tray_profile(t: TraySection) -> Vec<glam::DVec2>
```

The section of a tray as an open channel, counter-clockwise in
(`side`, `up`) coordinates of `section_frame` around its center line.

<a id="cc_geom-mep-tray"></a>

### fn `tray`

```rust
pub fn tray(a: DVec3, b: DVec3, t: TraySection) -> Vec<Vec<DVec3>>
```

The faces of a cable tray of section `t` from `a` to `b` (center line in
the middle of the section): two side rails and a bottom, or rungs for a
ladder.

<a id="cc_geom-mep-valve"></a>

### fn `valve`

```rust
pub fn valve(v: &ValveGeom) -> Vec<Vec<DVec3>>
```

The faces of a valve: a body narrowing to its middle along the pipe and,
except for check valves, a stem with a handwheel (or a lever on ball valves).

<a id="cc_geom-mep-pipe_cut_lengths"></a>

### fn `pipe_cut_lengths`

```rust
pub fn pipe_cut_lengths(net: &crate::mep_net::MepNetwork, segments: &std::collections::BTreeMap<ElementId, SegmentGeom>) -> std::collections::BTreeMap<ElementId, f64>
```

Each pipe run's length less the laying lengths of the matched (or
composite) catalog fittings at its ends and on its middle, never below
zero. Pipe bodies still run to the nodes; only the takeoff changes.

<a id="cc_geom-mep-pipe_pieces"></a>

### fn `pipe_pieces`

```rust
pub fn pipe_pieces(net: &crate::mep_net::MepNetwork, segments: &std::collections::BTreeMap<ElementId, SegmentGeom>) -> std::collections::BTreeMap<ElementId, Vec<f64>>
```

The pieces each pipe run is cut into: the stretches between the fittings
on its middle (tees, crosses), each less the laying lengths of the catalog
fittings at its ends. They add up to `pipe_cut_lengths`.

<a id="mod-cc_geom-mep_net"></a>

## `cc_geom::mep_net`

<sub>`crates/cc_geom/src/mep_net.rs`</sub>

The networks formed by pipes, conduits and cable trays: where runs meet
(their ends within a centimeter, or an end on another run), the fittings
there, the valves on pipes (each a node on its pipe's run) and the
fixtures and devices attached to the networks' nodes.
Pipes connect only to pipes of the same system; conduits connect to any
conduit (they meet in boxes), cable trays to any cable tray. Fittings
are derived like wall joins: an elbow where two runs turn, a coupling
(or a reducer, between diameters or tray widths) where they continue
straight, a tee where three branches meet (a wye where a pipe branch meets
the run at 45°) and a cross from four. Pipe fittings whose runs are all of
one pipe series are matched to its catalog (`crate::fitting_catalog`).

**Items:** [`TOL`](#cc_geom-mep_net-tol) · [`ATTACH`](#cc_geom-mep_net-attach) · [`FittingKind`](#cc_geom-mep_net-fittingkind) · [`Fitting`](#cc_geom-mep_net-fitting) · [`NetNode`](#cc_geom-mep_net-netnode) · [`NetEdge`](#cc_geom-mep_net-netedge) · [`MepNetwork`](#cc_geom-mep_net-mepnetwork)

<a id="cc_geom-mep_net-tol"></a>

### const `TOL`

```rust
pub const TOL: f64
```

Ends closer than this meet (1 cm).

<a id="cc_geom-mep_net-attach"></a>

### const `ATTACH`

```rust
pub const ATTACH: f64
```

A fixture or device is attached to a node within this distance in plan.

<a id="cc_geom-mep_net-fittingkind"></a>

### enum `FittingKind`

```rust
pub enum FittingKind
```

What a fitting is.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Variants**

- `Elbow { angle: f64, }`

  Two runs turning by `angle` degrees.

- `Coupling`

  Two runs of one diameter continuing straight.

- `Reducer`

  Two runs of different diameters continuing straight.

- `Tee`
- `Wye`

  Three pipes where the branch meets the run at 45° (± `crate::fitting_catalog::ANGLE_TOL`).

- `Cross`

**Methods**

- `pub fn key(&self) -> &'static str`
- `pub fn nominal_angle(&self) -> Option<f64>`

  The angle of an elbow rounded to the usual 45° or 90° (other angles to the degree).


<a id="cc_geom-mep_net-fitting"></a>

### struct `Fitting`

```rust
pub struct Fitting
```

A fitting at a node.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `kind: FittingKind`
- `category: Category`
- `node: usize`
- `point: DVec3`
- `level: LevelId`
- `system: Option<SystemId>`
- `runs: Vec<ElementId>`

  Runs meeting there (one per end; a run passing through counts once).

- `branches: Vec<(DVec3, f64)>`

  Unit direction and diameter of each branch leaving the node.

- `branch_runs: Vec<ElementId>`

  The run of each branch.

- `catalog: Option<crate::fitting_catalog::FittingMatch>`

  The match in the catalog of the runs' pipe series (None when the
  runs are not all pipes of one series).


**Methods**

- `pub fn diameters(&self) -> Vec<f64>`

  Diameters of the branches, largest first, without repeats.

- `pub fn diameter(&self) -> f64`

<a id="cc_geom-mep_net-netnode"></a>

### struct `NetNode`

```rust
pub struct NetNode
```

A point where runs end or meet.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `point: DVec3`
- `category: Category`
- `system: Option<SystemId>`
- `level: LevelId`

<a id="cc_geom-mep_net-netedge"></a>

### struct `NetEdge`

```rust
pub struct NetEdge
```

A piece of a run between two consecutive nodes along it.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `run: ElementId`
- `a: usize`
- `b: usize`
- `length: f64`

<a id="cc_geom-mep_net-mepnetwork"></a>

### struct `MepNetwork`

```rust
pub struct MepNetwork
```

The pipe, conduit and cable tray networks of a project.

**Traits:** `Debug`, `Clone`, `Default`, `PartialEq`

**Fields**

- `nodes: Vec<NetNode>`
- `edges: Vec<NetEdge>`
- `fittings: Vec<Fitting>`
- `valves: Vec<(ElementId, usize)>`

  Valves, each on the node of its pipe where it sits.

- `attached: Vec<(ElementId, usize)>`

  Fixtures (on pipe nodes), devices (on conduit nodes) and air terminals
  and earth electrodes (on lightning conductor nodes) attached to the networks.


**Methods**

- `pub fn build(project: &Project, segments: &BTreeMap<ElementId, SegmentGeom>, valves: &BTreeMap<ElementId, ValveGeom>) -> Self`
- `pub fn adjacency(&self) -> Vec<Vec<(usize, usize)>>`

  Edges at each node: (edge index, the node at its other end).


<a id="mod-cc_geom-mesh"></a>

## `cc_geom::mesh`

<sub>`crates/cc_geom/src/mesh.rs`</sub>

Plan drawings of polyhedral meshes (component pieces imported from IFC):
the edges seen from above and the section at the cut plane.

**Items:** [`UP`](#cc_geom-mesh-up) · [`MeshPlan`](#cc_geom-mesh-meshplan) · [`plan_edges`](#cc_geom-mesh-plan_edges) · [`top_edges`](#cc_geom-mesh-top_edges) · [`mesh_plan`](#cc_geom-mesh-mesh_plan)

<a id="cc_geom-mesh-up"></a>

### const `UP`

```rust
pub(crate) const UP: f64
```

Faces with a normal Z component above this face upwards.

<a id="cc_geom-mesh-meshplan"></a>

### struct `MeshPlan`

```rust
pub struct MeshPlan
```

What a mesh shows in a plan cut at `cut_z`.

**Traits:** `Debug`, `Clone`, `Default`, `PartialEq`

**Fields**

- `cut: Vec<(DVec2, DVec2)>`

  Section of the mesh by the cut plane.

- `below: Vec<(DVec3, DVec3)>`

  Edges seen from above at or below the cut plane, in the model (their
  heights tell what hides them, see `crate::PlanCover`).

- `above: Vec<(DVec2, DVec2)>`

  Edges above the cut plane.


<a id="cc_geom-mesh-plan_edges"></a>

### fn `plan_edges`

```rust
pub fn plan_edges(faces: &[Vec<DVec3>]) -> Vec<(DVec3, DVec3)>
```

Edges of `faces` that read in a view from above: outlines of upward
faces where they meet faces turned away, open boundaries and sharp
creases (shared edges of smooth or flat regions are left out).

<a id="cc_geom-mesh-top_edges"></a>

### fn `top_edges`

```rust
pub fn top_edges(faces: &[Vec<DVec3>], smooth: &[bool]) -> Vec<(DVec3, DVec3)>
```

Edges of the closed piece `faces` seen from above, as views draw a
solid: the outlines of its faces turned up where they meet a face in
another plane, and between the facets of a curved surface only the
silhouette, where a facet turned up meets one turned away (the edges
between facets that both face up are never drawn, nor the pieces of
facets a boolean split). `smooth` flags the facets of curved surfaces,
one per face (see `crate::Solid::smooth_curved`); with any other
length they are found here. Each edge comes once, in a stable order.

<a id="cc_geom-mesh-mesh_plan"></a>

### fn `mesh_plan`

```rust
pub fn mesh_plan(faces: &[Vec<DVec3>], smooth: &[bool], cut_z: f64) -> MeshPlan
```

Plan of a mesh cut at `cut_z`, its edges as `top_edges` finds them
(`smooth`: its curved surfaces' facets, or empty).

<a id="mod-cc_geom-pad"></a>

## `cc_geom::pad`

<sub>`crates/cc_geom/src/pad.rs`</sub>

Building pads (`cc_core::pad`) graded into their terrain's surface.
For a pad at absolute elevation `z_p`, with `d` the plan distance from its
outline (0 inside), the graded surface is `F = max(L, min(T, C))`, where
`T` is the surface before the pad, `C = z_p + d / cut` the cut slope and
`L = z_p - d / fill` the fill slope. Pads apply one after another.
Only the surface's triangles near the pad (within the farthest distance a
slope can reach) are rebuilt: a constrained Delaunay triangulation of
their vertices, with their edges as constraints (split where the new ones
cross them), plus samples along rays out of the outline, the daylight
points where the slopes meet the ground (found by bisection) and the
outline and daylight lines as constraints. Every new triangle lies inside
one old triangle, so the old surface is linear on it, and its vertices
take `F`: cut and fill volumes are integrated exactly between the two.

**Items:** [`MAX_RINGS`](#cc_geom-pad-max_rings) · [`MAX_PAD_VERTICES`](#cc_geom-pad-max_pad_vertices) · [`PadWarning`](#cc_geom-pad-padwarning) · [`SlopeRay`](#cc_geom-pad-sloperay) · [`PadGeom`](#cc_geom-pad-padgeom) · [`Surface`](#cc_geom-pad-surface) · [`PadInput`](#cc_geom-pad-padinput) · [`grade`](#cc_geom-pad-grade) · [`pad_at`](#cc_geom-pad-pad_at) · [`mesh_boundary`](#cc_geom-pad-mesh_boundary)

<a id="cc_geom-pad-max_rings"></a>

### const `MAX_RINGS`

```rust
pub const MAX_RINGS: usize
```

Most offset rings (sample distances along each ray, doubling from `FIRST_RING`).

<a id="cc_geom-pad-max_pad_vertices"></a>

### const `MAX_PAD_VERTICES`

```rust
pub const MAX_PAD_VERTICES: usize
```

Most vertices a pad adds to the surface: past it, the slopes are sampled more coarsely.

<a id="cc_geom-pad-padwarning"></a>

### enum `PadWarning`

```rust
pub enum PadWarning
```

Something about a pad the user should know (shown with the element).

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Coarse`

  The slopes were sampled more coarsely than usual (a large pad or long slopes).

- `Failed`

  The grading failed; the terrain is left as it was before this pad.

- `OffTerrain`

  The pad or its slopes reach past the terrain's boundary, where they stop.


**Methods**

- `pub fn code(self) -> &'static str`

  A stable code (engine output and translation keys `pad-warning-<code>`).


<a id="cc_geom-pad-sloperay"></a>

### struct `SlopeRay`

```rust
pub struct SlopeRay
```

A slope sample: from a point of the outline out to where its slope meets
the ground (or the terrain's edge).

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `origin: DVec2`
- `end: DVec2`
- `cut: bool`

  The ground stands above the pad here (else it lies below or level).

- `edge: Option<usize>`

  The outline edge it leaves from (`None` at a corner).


<a id="cc_geom-pad-padgeom"></a>

### struct `PadGeom`

```rust
pub struct PadGeom
```

A graded pad.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `outline: Vec<DVec2>`

  The outline, counter-clockwise.

- `z: f64`

  Absolute elevation.

- `cut: f64`

  Volume of earth removed and added.

- `fill: f64`
- `area: f64`

  Area in plan.

- `daylight: Vec<Vec<DVec2>>`

  Where the slopes meet the ground.

- `rays: Vec<SlopeRay>`

  The slope samples, in order around the outline.

- `warnings: Vec<PadWarning>`

<a id="cc_geom-pad-surface"></a>

### struct `Surface`

```rust
pub struct Surface
```

A surface being graded: triangles (absolute z, counter-clockwise from
above) and the elevation the original ground had at each of their vertices.

**Traits:** `Debug`, `Clone`, `Default`

**Fields**

- `triangles: Vec<[DVec3; 3]>`
- `original: Vec<[f64; 3]>`

**Methods**

- `pub fn new(triangles: Vec<[DVec3; 3]>) -> Self`
- `pub fn changed(&self) -> Vec<[DVec3; 3]>`

  The original ground where grading changed it (triangles at its elevations).


<a id="cc_geom-pad-padinput"></a>

### struct `PadInput`

```rust
pub struct PadInput<'a>
```

What a pad grades: its outline, absolute elevation and slope ratios.

**Traits:** `Debug`, `Clone`

**Fields**

- `outline: &'a [DVec2]`
- `z: f64`
- `cut_slope: f64`
- `fill_slope: f64`

<a id="cc_geom-pad-grade"></a>

### fn `grade`

```rust
pub fn grade(surface: &mut Surface, pad: &PadInput) -> PadGeom
```

Grade `pad` into `surface`. A failure leaves the surface as it was, with a warning.

<a id="cc_geom-pad-pad_at"></a>

### fn `pad_at`

```rust
pub fn pad_at(project: &cc_core::Project, terrain: cc_core::ElementId, p: DVec2) -> Option<cc_core::ElementId>
```

The pad of terrain `terrain` whose outline holds plan point `p` (the last
applied wins), so a click on the graded earth picks the pad there.

<a id="cc_geom-pad-mesh_boundary"></a>

### fn `mesh_boundary`

```rust
pub fn mesh_boundary(triangles: &[[DVec3; 3]]) -> Option<Vec<DVec3>>
```

The boundary of `triangles` (their unshared edges) as one loop,
counter-clockwise, or `None` when they do not make exactly one.

<a id="mod-cc_geom-paint"></a>

## `cc_geom::paint`

<sub>`crates/cc_geom/src/paint.rs`</sub>

Painted faces on the built solids: finding the face a paint
(`cc_core::paint::FacePaint`) refers to after a rebuild, and the
surface it covers.
The rule: among the faces of the element's body (framing and other
secondary parts left out) whose normal is within
`cc_core::paint::NORMAL_TOLERANCE_DEG` of the paint's, the one that
passes nearest the paint's point; then, from it, the faces that touch it
in the same plane (a wall face split around its openings) and, on a curved
surface, the smooth facets that join it, face after face.

**Items:** [`FaceRef`](#cc_geom-paint-faceref) · [`distance_to_face`](#cc_geom-paint-distance_to_face) · [`nearest_face`](#cc_geom-paint-nearest_face) · [`surface`](#cc_geom-paint-surface) · [`resolve`](#cc_geom-paint-resolve) · [`body_solids`](#cc_geom-paint-body_solids) · [`face_hit`](#cc_geom-paint-face_hit) · [`apply`](#cc_geom-paint-apply) · [`painted_area`](#cc_geom-paint-painted_area)

<a id="cc_geom-paint-faceref"></a>

### type alias `FaceRef`

```rust
pub type FaceRef = (usize, usize)
```

A face of one of an element's solids: the solid's index in the list
searched, and the face's index in it.

<a id="cc_geom-paint-distance_to_face"></a>

### fn `distance_to_face`

```rust
pub fn distance_to_face(face: &Face, p: DVec3) -> f64
```

Distance from `p` to the polygon of `face`.

<a id="cc_geom-paint-nearest_face"></a>

### fn `nearest_face`

```rust
pub fn nearest_face(solids: &[&Solid], point: DVec3, normal: Option<DVec3>) -> Option<(FaceRef, f64)>
```

The face of `solids` nearest `point` (with a normal within the tolerance
of `normal`, when given), and its distance.

<a id="cc_geom-paint-surface"></a>

### fn `surface`

```rust
pub fn surface(solids: &[&Solid], start: FaceRef) -> Vec<FaceRef>
```

The surface of face `start`: it and, face after face, those touching it
in its plane or (from a smooth facet) the smooth facets joining it.

<a id="cc_geom-paint-resolve"></a>

### fn `resolve`

```rust
pub fn resolve(solids: &[&Solid], paint: &FacePaint) -> Vec<FaceRef>
```

The faces `paint` covers among `solids` (none when no face is turned like it).

<a id="cc_geom-paint-body_solids"></a>

### fn `body_solids`

```rust
pub fn body_solids(geom: &ModelGeometry, id: ElementId) -> Vec<&Solid>
```

The faces of an element's body: its solids that are not secondary parts.

<a id="cc_geom-paint-face_hit"></a>

### fn `face_hit`

```rust
pub fn face_hit(geom: &ModelGeometry, id: ElementId, ray: crate::Ray) -> Option<(DVec3, DVec3)>
```

Where `ray` meets the body of element `id`: the point and the normal of
the face it meets first.

<a id="cc_geom-paint-apply"></a>

### fn `apply`

```rust
pub(crate) fn apply(project: &Project, solids: &mut [Solid])
```

Paint the solids of every element with paints (a later paint wins where
two cover the same face).

<a id="cc_geom-paint-painted_area"></a>

### fn `painted_area`

```rust
pub fn painted_area(solids: &[&Solid]) -> BTreeMap<String, f64>
```

Area painted with each material, square meters (the faces each paint covers).

<a id="mod-cc_geom-pile"></a>

## `cc_geom::pile`

<sub>`crates/cc_geom/src/pile.rs`</sub>

Piles and pile caps (see `cc_core::pile`): their bodies, plans and
exact quantities. A round pile is a cylinder of smooth facets, a square
one a prism; a cap is a prism of its outline, a round cap a cylinder and
a ring cap an annulus, their curved faces smooth. Volumes and areas are
exact (circles as circles, not chords).

**Items:** [`circle_segments`](#cc_geom-pile-circle_segments) · [`PileGeom`](#cc_geom-pile-pilegeom) · [`pile_geom`](#cc_geom-pile-pile_geom) · [`CapGeom`](#cc_geom-pile-capgeom) · [`cap_geom`](#cc_geom-pile-cap_geom) · [`cap_room_problem`](#cc_geom-pile-cap_room_problem) · [`cap_is_beam_like`](#cc_geom-pile-cap_is_beam_like) · [`add_cylinder`](#cc_geom-pile-add_cylinder) · [`add_ring`](#cc_geom-pile-add_ring)

<a id="cc_geom-pile-circle_segments"></a>

### fn `circle_segments`

```rust
pub fn circle_segments() -> usize
```

Number of chords of a full circle.

<a id="cc_geom-pile-pilegeom"></a>

### struct `PileGeom`

```rust
pub struct PileGeom
```

A pile in the world.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `element: ElementId`
- `position: DVec2`

  Axis in plan.

- `rotation_deg: f64`

  Rotation of a square section, degrees.

- `section: PileSection`
- `z_range: (f64, f64)`

  Elevations of the toe and the head (cut-off).

- `cap: Option<ElementId>`

  The pile cap it belongs to.


**Methods**

- `pub fn length(&self) -> f64`

  Length from the toe to the head.

- `pub fn volume(&self) -> f64`

  Exact volume.

- `pub fn outline(&self) -> Vec<DVec2>`

  Plan outline, counter-clockwise (a circle as chords).

- `pub fn add_to(&self, s: &mut Solid)`

  Add the body to `s`.


<a id="cc_geom-pile-pile_geom"></a>

### fn `pile_geom`

```rust
pub fn pile_geom(project: &Project, e: &cc_core::Element, p: &cc_core::pile::Pile) -> Option<PileGeom>
```

The pile `e` in the world (`None` when its type is no pile type or it has no length).

<a id="cc_geom-pile-capgeom"></a>

### struct `CapGeom`

```rust
pub struct CapGeom
```

A pile cap's frame and plan, for its geometry and reinforcement.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `position: DVec2`

  Origin of the cap's frame in plan.

- `rotation_deg: f64`

  Direction of the frame's `u` axis, degrees counter-clockwise (`v` to its left).

- `outline: CapOutline`

  The plan in the cap's frame.

- `piles: Vec<DVec2>`

  The piles' axes in the cap's frame, in layout order.


**Methods**

- `pub fn world(&self, local: DVec2) -> DVec2`

  A point of the cap's frame in plan.

- `pub fn loops(&self) -> Vec<Vec<DVec2>>`

  The outer boundary and the holes in plan, counter-clockwise (circles as chords).

- `pub fn add_to(&self, s: &mut Solid, z0: f64, z1: f64)`

  Add the body between `z0` and `z1` to `s`: curved faces as smooth facets.


<a id="cc_geom-pile-cap_geom"></a>

### fn `cap_geom`

```rust
pub fn cap_geom(project: &Project, e: &cc_core::Element) -> Option<CapGeom>
```

The cap `e` in the world (`None` when it is no pile cap).

<a id="cc_geom-pile-cap_room_problem"></a>

### fn `cap_room_problem`

```rust
pub fn cap_room_problem(project: &Project, e: &cc_core::Element, cover: f64) -> Option<&'static str>
```

Why pile cap `e` has no room for reinforcement `cover` inside its faces:
a plan or a depth the cover (and its piles' embedment) leaves nothing
of; `None` when it has room, or it is no pile cap.

<a id="cc_geom-pile-cap_is_beam_like"></a>

### fn `cap_is_beam_like`

```rust
pub fn cap_is_beam_like(layout: cc_core::pile::PileLayout, piles: usize) -> bool
```

Whether the bottom bars of a cap of `layout` with `piles` piles run
along the line of its piles and it takes stirrups, as a beam (two piles,
or a line of them).

<a id="cc_geom-pile-add_cylinder"></a>

### fn `add_cylinder`

```rust
pub(crate) fn add_cylinder(s: &mut Solid, center: DVec2, radius: f64, z0: f64, z1: f64)
```

A vertical cylinder: flat top and bottom, its side as smooth facets.

<a id="cc_geom-pile-add_ring"></a>

### fn `add_ring`

```rust
pub(crate) fn add_ring(s: &mut Solid, center: DVec2, inner: f64, outer: f64, z0: f64, z1: f64)
```

A vertical annulus: flat top and bottom (one quad per chord), its inner
and outer sides as smooth facets.

<a id="mod-cc_geom-pile_rebar"></a>

## `cc_geom::pile_rebar`

<sub>`crates/cc_geom/src/pile_rebar.rs`</sub>

Pile reinforcement: longitudinal bars around a pile's section from a
length below its head up into its cap, and a spiral or closed ties
around them over that length, laid out from the pile when the geometry
is built, so they follow it when its cap's type changes.
The bars stand around the section through `crate::faces` as a
column's do (a round pile's evenly around a circle, a square one's at
its corners and between them), inside the spiral or the ties, the cover
inside the face. They run from `length` below the head (0: the whole
pile, to the cover above its toe) to `projection` above it; under a cap
they reach at most the cap's top less the cover. A spiral is a helix
from the cover below the head down the length, drawn in chords with its
exact length (`sqrt((2πr)² + pitch²)` a turn, for as many turns, not
necessarily whole, as the height takes; no closing turns at its ends);
in a square pile it winds on the circle inside the sides. Ties are
closed loops every `spacing` over the length, closed by their hooks.

**Items:** [`PileInput`](#cc_geom-pile_rebar-pileinput) · [`pile_bars`](#cc_geom-pile_rebar-pile_bars)

<a id="cc_geom-pile_rebar-pileinput"></a>

### struct `PileInput`

```rust
pub(crate) struct PileInput<'a>
```

A pile as its bars see it.

**Fields**

- `pile: &'a PileGeom`
- `cap_top: Option<f64>`

  The top of the pile's cap (none for a free pile): the bars reach at
  most its cover below it.

- `tie: f64`

  The largest diameter of the pile's spiral and ties (0: none): the
  longitudinal bars stand inside them.


<a id="cc_geom-pile_rebar-pile_bars"></a>

### fn `pile_bars`

```rust
pub(crate) fn pile_bars(input: &PileInput, r: &Rebar, d: f64) -> Vec<Bar>
```

The bars of the set `r` (bars `d` thick) in the pile of `input`.

<a id="mod-cc_geom-plan_cover"></a>

## `cc_geom::plan_cover`

<sub>`crates/cc_geom/src/plan_cover.rs`</sub>

Hidden lines of plans. A plan sees what lies below its cut plane from
above: an edge shows only where no face lies over it, so the faces of
the pieces turned up below the cut plane, and their sections at it,
hide the parts of the edges they cover from above.
The test is exact for planar faces: an edge is cut where it crosses the
outline of a face seen from above, and along each stretch inside the
outline the height of the face over the edge varies linearly, so the
stretch is hidden from where the face rises above the edge. A margin
(a line's width on paper) also hides what runs that close along the
outline of a face over it, which would only thicken that outline.

**Items:** [`PlanCover`](#cc_geom-plan_cover-plancover)

<a id="cc_geom-plan_cover-plancover"></a>

### struct `PlanCover`

```rust
pub struct PlanCover
```

What hides edges in a plan cut at `cut_z` (see the module): faces and
sections added, then edges asked about with `PlanCover::visible`.

**Traits:** `Debug`, `Clone`

*Some fields are private.*

**Methods**

- `pub fn new(cut_z: f64) -> Self`
- `pub fn with_margin(mut self, margin: f64) -> Self`

  Hide too the stretches of edges that run within `margin` (in plan)
  of a face of another piece lying over them all along: a line that
  close to the outline of what covers it merges with it on paper, and
  two outlines of one curve drawn with different chords would
  otherwise leave the slivers of the lower one between the chords of
  the upper one. A piece's own faces never hide its edges so (its
  surface rising from its outline is no other outline).

- `pub fn begin_piece(&mut self) -> usize`

  Start a new piece: the faces added from now on belong to it. Returns
  its number, to give `Self::visible` with the piece's own edges.

- `pub fn is_empty(&self) -> bool`
- `pub fn add_faces(&mut self, faces: &[Vec<DVec3>])`

  The faces of a closed piece: those turned up hide what is under
  them, their parts below the cut plane. A face that is not flat (a
  blend's twisted side) hides as its triangles, each in its own plane,
  so it never hides its own edges.

- `pub fn add_section(&mut self, segments: &[(DVec2, DVec2)])`

  A piece's section at the cut plane (its segments, in any order):
  it hides everything under it. Left out unless the segments close.

- `pub fn add_outline(&mut self, outline: &[DVec2], z: f64)`

  A level region at height `z` (a prism's top; at the cut plane when
  it rises through it).

- `pub fn visible(&mut self, a: DVec3, b: DVec3, own: Option<usize>) -> Vec<(DVec2, DVec2)>`

  The parts of the edge `a..b` of piece `own` (see
  `Self::begin_piece`) seen from above (in plan), in order from `a`:
  none where a face lies over it (or, of another piece, within the
  margin of it all along, see `Self::with_margin`).

- `pub fn split(&mut self, a: DVec3, b: DVec3, own: Option<usize>) -> Vec<(DVec2, DVec2, bool)>`

  The edge `a..b` of piece `own` in stretches, in order from `a`, each
  with whether it is seen from above (see `Self::visible`) or hidden
  under a face.


<a id="mod-cc_geom-polygon"></a>

## `cc_geom::polygon`

<sub>`crates/cc_geom/src/polygon.rs`</sub>

2D polygon helpers.

**Items:** [`signed_area`](#cc_geom-polygon-signed_area) · [`area`](#cc_geom-polygon-area) · [`perimeter`](#cc_geom-polygon-perimeter) · [`MAX_HULL_POINTS`](#cc_geom-polygon-max_hull_points) · [`convex_hull`](#cc_geom-polygon-convex_hull) · [`ccw`](#cc_geom-polygon-ccw) · [`offset`](#cc_geom-polygon-offset) · [`contains`](#cc_geom-polygon-contains) · [`triangulate`](#cc_geom-polygon-triangulate) · [`triangulate_with_holes`](#cc_geom-polygon-triangulate_with_holes) · [`keyhole`](#cc_geom-polygon-keyhole) · [`clip_line`](#cc_geom-polygon-clip_line) · [`closest_on_segment`](#cc_geom-polygon-closest_on_segment) · [`line_intersect`](#cc_geom-polygon-line_intersect) · [`segment_meets_rect`](#cc_geom-polygon-segment_meets_rect)

<a id="cc_geom-polygon-signed_area"></a>

### fn `signed_area`

```rust
pub fn signed_area(poly: &[DVec2]) -> f64
```

Signed area (positive for counter-clockwise).

<a id="cc_geom-polygon-area"></a>

### fn `area`

```rust
pub fn area(poly: &[DVec2]) -> f64
```

<a id="cc_geom-polygon-perimeter"></a>

### fn `perimeter`

```rust
pub fn perimeter(poly: &[DVec2]) -> f64
```

<a id="cc_geom-polygon-max_hull_points"></a>

### const `MAX_HULL_POINTS`

```rust
pub const MAX_HULL_POINTS: usize
```

Most points `convex_hull` takes; the rest are left out.

<a id="cc_geom-polygon-convex_hull"></a>

### fn `convex_hull`

```rust
pub fn convex_hull(points: &[DVec2]) -> Vec<DVec2>
```

The convex hull of `points`, counter-clockwise, without collinear points
(Andrew's monotone chain). Non-finite points are skipped; fewer than three
distinct points give them back as they are.

<a id="cc_geom-polygon-ccw"></a>

### fn `ccw`

```rust
pub fn ccw(poly: &[DVec2]) -> Vec<DVec2>
```

Copy of `poly` wound counter-clockwise.

<a id="cc_geom-polygon-offset"></a>

### fn `offset`

```rust
pub fn offset(poly: &[DVec2], d: f64) -> Vec<DVec2>
```

Offset a simple polygon outward by `d` using mitered corners.

<a id="cc_geom-polygon-contains"></a>

### fn `contains`

```rust
pub fn contains(poly: &[DVec2], pt: DVec2) -> bool
```

<a id="cc_geom-polygon-triangulate"></a>

### fn `triangulate`

```rust
pub fn triangulate(poly: &[DVec2]) -> Vec<[usize; 3]>
```

Triangulate a simple polygon; returns index triples (none when a point
is not finite: earcutr panics on such input).

<a id="cc_geom-polygon-triangulate_with_holes"></a>

### fn `triangulate_with_holes`

```rust
pub fn triangulate_with_holes(outer: &[DVec2], holes: &[Vec<DVec2>]) -> Vec<[DVec2; 3]>
```

Triangulate a polygon with holes; triangles keep the winding of `outer`.

<a id="cc_geom-polygon-keyhole"></a>

### fn `keyhole`

```rust
pub fn keyhole(outer: &[DVec2], holes: &[Vec<DVec2>]) -> Option<Vec<DVec2>>
```

One ring covering `outer` less `holes` (simple, inside it, apart): the
outline counter-clockwise with each hole, clockwise, joined to it by a
bridge walked there and back. A single polygon with holes, for painters
and formats that fill one ring (nonzero and even-odd fills both leave
the holes out). `None` when a bridge could not be found within the work
limit or the input is degenerate; callers then fall back to
`triangulate_with_holes`.

<a id="cc_geom-polygon-clip_line"></a>

### fn `clip_line`

```rust
pub fn clip_line(poly: &[DVec2], origin: DVec2, dir: DVec2) -> Vec<(f64, f64)>
```

Parts of the infinite line `origin + t*dir` inside `poly`, as `(t0, t1)` pairs.

<a id="cc_geom-polygon-closest_on_segment"></a>

### fn `closest_on_segment`

```rust
pub fn closest_on_segment(a: DVec2, b: DVec2, p: DVec2) -> (DVec2, f64)
```

Closest point on segment `a`-`b` to `p` and the segment parameter.

<a id="cc_geom-polygon-line_intersect"></a>

### fn `line_intersect`

```rust
pub fn line_intersect(p1: DVec2, d1: DVec2, p2: DVec2, d2: DVec2) -> Option<f64>
```

Intersection of lines `p1 + t*d1` and `p2 + s*d2`, returning `t`.

<a id="cc_geom-polygon-segment_meets_rect"></a>

### fn `segment_meets_rect`

```rust
pub fn segment_meets_rect(a: DVec2, b: DVec2, lo: DVec2, hi: DVec2) -> bool
```

Whether segment `a`–`b` passes through the rectangle `lo`..`hi`
(Liang–Barsky clipping; touching counts).

<a id="mod-cc_geom-profile_sweep"></a>

## `cc_geom::profile_sweep`

<sub>`crates/cc_geom/src/profile_sweep.rs`</sub>

The solid of a swept profile: its type's profile carried along its path
in plan, at the level's elevation plus its base offset, mitered at the
corners (and around a closed path). Along an arc the profile stands
square to the path (radial) at stations every `ARC_STEP`, the sides
between them flat facets marked smooth where the surface they make is
curved; the volume of such a sweep is exact (`exact_volume`).

**Items:** [`sweep_profile`](#cc_geom-profile_sweep-sweep_profile) · [`SweepMesh`](#cc_geom-profile_sweep-sweepmesh) · [`sweep_faces`](#cc_geom-profile_sweep-sweep_faces) · [`sweep_mesh`](#cc_geom-profile_sweep-sweep_mesh) · [`exact_volume`](#cc_geom-profile_sweep-exact_volume)

<a id="cc_geom-profile_sweep-sweep_profile"></a>

### fn `sweep_profile`

```rust
pub fn sweep_profile(project: &Project, element: &Element, sweep: &Sweep) -> Option<Vec<DVec2>>
```

The profile of a sweep's type, on the side the sweep puts it.

<a id="cc_geom-profile_sweep-sweepmesh"></a>

### struct `SweepMesh`

```rust
pub struct SweepMesh
```

The faces of a sweep (outward) and, one per face, whether it is a facet
of a curved surface.

**Traits:** `Debug`, `Clone`, `Default`, `PartialEq`

**Fields**

- `faces: Vec<Vec<DVec3>>`
- `smooth: Vec<bool>`

<a id="cc_geom-profile_sweep-sweep_faces"></a>

### fn `sweep_faces`

```rust
pub fn sweep_faces(project: &Project, element: &Element, sweep: &Sweep) -> Option<Vec<Vec<DVec3>>>
```

The faces of a sweep (outward), or `None` when its path or profile cannot make one.

<a id="cc_geom-profile_sweep-sweep_mesh"></a>

### fn `sweep_mesh`

```rust
pub fn sweep_mesh(project: &Project, element: &Element, sweep: &Sweep) -> Option<SweepMesh>
```

The faces of a sweep with the facets of its curved surfaces marked, or
`None` when its path or profile cannot make one.

<a id="cc_geom-profile_sweep-exact_volume"></a>

### fn `exact_volume`

```rust
pub fn exact_volume(project: &Project, element: &Element, sweep: &Sweep) -> Option<f64>
```

The exact volume of a sweep with arcs: the profile's area times the
length of the path its centroid runs (Pappus), each arc at the
centroid's own radius, each mitered corner taking `2 c tan(θ / 2)` off
it (the centroid `c` to the left, the path turning `θ` to the left).
`None` for a straight path (its mitered solid is exact already) and for
one with a corner so sharp that the solid's miter is cut short.

<a id="mod-cc_geom-ramp"></a>

## `cc_geom::ramp`

<sub>`crates/cc_geom/src/ramp.rs`</sub>

Ramp geometry: the sloped flights and flat landings of a ramp element
laid out from its shape, its slab solids and the paths its railings
follow.
Like stairs, shapes are built in a local frame `(a, b)`: `a` along the
first flight from the middle of its foot, `b` across it towards the side
the ramp turns to; a ramp turning right is the mirror image.

**Items:** [`RampPiece`](#cc_geom-ramp-ramppiece) · [`RampGeom`](#cc_geom-ramp-rampgeom) · [`ramp_geom`](#cc_geom-ramp-ramp_geom) · [`layout_ramp`](#cc_geom-ramp-layout_ramp)

<a id="cc_geom-ramp-ramppiece"></a>

### struct `RampPiece`

```rust
pub struct RampPiece
```

One surface of a ramp: a sloped flight or a flat landing.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `outline: Vec<DVec2>`

  Plan outline (world).

- `z: Vec<f64>`

  Elevation of the walking surface at each outline vertex.

- `landing: bool`

<a id="cc_geom-ramp-rampgeom"></a>

### struct `RampGeom`

```rust
pub struct RampGeom
```

Layout of a ramp element.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `start: DVec2`
- `u: DVec2`
- `v: DVec2`
- `width: f64`
- `base: f64`
- `top: f64`
- `layout: RampLayout`
- `check: RampCheck`
- `landing: f64`

  Landing length along the way.

- `pieces: Vec<RampPiece>`
- `walkline: Vec<DVec3>`

  Walking line from the foot to the top, with elevations.

- `center: Option<DVec2>`

  Center of a spiral ramp.


**Methods**

- `pub fn run(&self) -> f64`

  Plan length of the walking line.

- `pub fn pieces(&self, thickness: f64) -> Pieces`

  The slab of each piece, `thickness` thick square to its slope.
  The slab of each piece, `thickness` thick square to its slope; a
  flight whose underside meets the floor is split there, so the slab
  keeps its thickness above it.

- `pub fn add_to(&self, thickness: f64, solid: &mut crate::Solid)`
- `pub fn railing_path(&self, side: StairSide, inset: f64) -> Vec<DVec3>`

  Path of a railing along `side`, `inset` in from the edge, at the
  height of the walking surface.


<a id="cc_geom-ramp-ramp_geom"></a>

### fn `ramp_geom`

```rust
pub fn ramp_geom(project: &Project, element: &cc_core::Element, ramp: &cc_core::Ramp) -> Option<RampGeom>
```

Layout of a ramp element from its type, constraints and shape.

<a id="cc_geom-ramp-layout_ramp"></a>

### fn `layout_ramp`

```rust
pub fn layout_ramp(start: DVec2, u: DVec2, width: f64, base: f64, top: f64, rules: &RampRules, layout: RampLayout) -> RampGeom
```

Lay out a ramp from its foot `start`, first-flight direction `u`, width
and elevations.

<a id="mod-cc_geom-rebar"></a>

## `cc_geom::rebar`

<sub>`crates/cc_geom/src/rebar.rs`</sub>

Reinforcing bars: the center lines of each set of bars in its beam or
column, from the host's body, the cover and the bar diameters.
Longitudinal bars sit inside the stirrups (cover plus the host's largest
stirrup diameter); stirrups are closed loops `cover` inside the faces,
spaced evenly and centered along the host. Along an arc beam the bars
follow the arc, each at its own radius, and the stirrups are radial. Top
and bottom bars that do not fit side by side go in further layers, side
bars run between them, and bars longer than the stock length are spliced.
A beam's stirrups may have more than two legs (closed loops inside the
outer one), and single-leg ties hold a bottom bar to the top one above it.
Anchored bars of a beam run on into the columns and pile caps its ends
frame into, bending down or up where the straight length does not fit,
and lap inside a support with the bars of a beam carrying on in line.
A column's bars stand around its section (`crate::faces`): a count
spread around it, or so many on each face with the corner bars shared;
its ties follow the section's outline, cross-ties link the bars between
the corners to the bars opposite, and the vertical bars may be cut in
lifts that lap.

**Items:** [`STEEL_DENSITY`](#cc_geom-rebar-steel_density) · [`MAX_BARS`](#cc_geom-rebar-max_bars) · [`Bar`](#cc_geom-rebar-bar) · [`Helix`](#cc_geom-rebar-helix) · [`LoopHooks`](#cc_geom-rebar-loophooks) · [`EndHooks`](#cc_geom-rebar-endhooks) · [`RebarGeom`](#cc_geom-rebar-rebargeom) · [`stations`](#cc_geom-rebar-stations) · [`build_rebar`](#cc_geom-rebar-build_rebar) · [`lap_of`](#cc_geom-rebar-lap_of) · [`run_past`](#cc_geom-rebar-run_past) · [`side_heights`](#cc_geom-rebar-side_heights) · [`beam_bottom_bars`](#cc_geom-rebar-beam_bottom_bars) · [`column_faces`](#cc_geom-rebar-column_faces) · [`column_face_names`](#cc_geom-rebar-column_face_names) · [`from_convex_corner`](#cc_geom-rebar-from_convex_corner)

<a id="cc_geom-rebar-steel_density"></a>

### const `STEEL_DENSITY`

```rust
pub const STEEL_DENSITY: f64
```

Density of steel, kg/m³.

<a id="cc_geom-rebar-max_bars"></a>

### const `MAX_BARS`

```rust
pub(crate) const MAX_BARS: usize
```

At most this many bars in one set, splice pieces included.

<a id="cc_geom-rebar-bar"></a>

### struct `Bar`

```rust
pub struct Bar
```

One bar: its center line, closed for stirrups.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `points: Vec<DVec3>`
- `closed: bool`
- `true_length: Option<f64>`

  The bar's true length when its center line is drawn with chords (a
  bar following an arc): the arc's length at the bar's radius. The
  hooks of a closed bar (`hooks`) come on top of it.

- `hooks: Option<LoopHooks>`

  The hooks that close a closed bar (a stirrup), counted in its length
  but not drawn in its center line.

- `helix: Option<Helix>`

  The coil an open bar winds along when it is a spiral (its center line
  is the coil in chords and `true_length` the coil's exact length).

- `end_hooks: Option<EndHooks>`

  The hooks at the two ends of an open bar (a cross-tie), counted in
  its `true_length` but not drawn in its center line.


**Methods**

- `pub fn new(points: Vec<DVec3>, closed: bool) -> Self`

  A bar along straight segments.

- `pub fn length(&self) -> f64`

  The length of the bar: its center line (or true length) and its hooks.


<a id="cc_geom-rebar-helix"></a>

### struct `Helix`

```rust
pub struct Helix
```

A spiral's coil: its center-line radius, its rise per turn and its
number of turns (meters, and turns not necessarily whole).

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `radius: f64`
- `pitch: f64`
- `turns: f64`

**Methods**

- `pub fn is_valid(&self) -> bool`

  Whether the values are finite and above zero.

- `pub fn length(&self) -> f64`

  The exact length of the coil: each turn `sqrt((2πr)² + pitch²)`.


<a id="cc_geom-rebar-loophooks"></a>

### struct `LoopHooks`

```rust
pub struct LoopHooks
```

The two hooks that close a stirrup, both at its first corner
(`points[0]`), bent into the section the way the loop turns there: each
turns by `angle` radians around a pin, its center line at `radius`, then
runs `tail` straight. The loop's sides are measured to the sharp corner,
and each hook adds its bend and its straight end, as a tie's hooks do.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `angle: f64`
- `radius: f64`
- `tail: f64`

**Methods**

- `pub fn of(hooks: &cc_core::StirrupHooks, d: f64) -> Option<Self>`

  The hooks of a stirrup of bars `d` thick (none for unusable values).

- `pub fn hook_length(&self) -> f64`

  Length of one hook: its bend and its straight end.

- `pub fn length(&self) -> f64`

  Length of the two hooks.


<a id="cc_geom-rebar-endhooks"></a>

### struct `EndHooks`

```rust
pub struct EndHooks
```

The hooks at the ends of an open bar, at its first point (`start`) and
its last (`end`): each turns by its `angle` around a pin and runs its
`tail` straight, as a stirrup's hooks do. Both bend to the same side of
the bar (a C-shaped tie), or to opposite sides when `opposite` (an
S-shaped tie). The bar's center line runs between the bars it ties, and
its `true_length` adds the two hooks.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `start: LoopHooks`
- `end: LoopHooks`
- `opposite: bool`

**Methods**

- `pub fn of_tie(start: f64, end: f64, d: f64, opposite: bool) -> Self`

  The hooks of a tie of bars `d` thick turning by `start` and `end`
  radians: each bent around a pin three bar diameters across, then a
  straight end of five diameters (at least 5 cm).

- `pub fn length(&self) -> f64`

  Length of the two hooks: their bends and their straight ends.


<a id="cc_geom-rebar-rebargeom"></a>

### struct `RebarGeom`

```rust
pub struct RebarGeom
```

The bars of one reinforcement set.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `element: ElementId`
- `host: Option<ElementId>`

  The beam or column the set is laid out in (none for shaped bars).

- `diameter: f64`
- `grade: String`

  The steel grade of the set's type (empty: none).

- `mass_per_meter: Option<f64>`

  The type's mass per meter, kg/m, when it gives one.

- `bars: Vec<Bar>`

**Methods**

- `pub fn mass_per_meter(&self) -> f64`

  Mass of a meter of bar, kilograms: the type's, else a round bar of
  the diameter in steel of `STEEL_DENSITY`.

- `pub fn count(&self) -> usize`
- `pub fn total_length(&self) -> f64`
- `pub fn bar_length(&self) -> f64`

  Mean length of one bar.

- `pub fn weight(&self) -> f64`

  Steel weight in kilograms.


<a id="cc_geom-rebar-stations"></a>

### fn `stations`

```rust
pub(crate) fn stations(a: f64, b: f64, spacing: f64) -> Vec<f64>
```

Positions `spacing` apart filling `[a, b]`, centered.

<a id="cc_geom-rebar-build_rebar"></a>

### fn `build_rebar`

```rust
pub fn build_rebar(project: &Project, beams: &BTreeMap<ElementId, BeamGeom>, walls: &BTreeMap<ElementId, crate::WallGeom>, foundations: &BTreeMap<ElementId, crate::FoundationGeom>, piles: &BTreeMap<ElementId, crate::pile::PileGeom>) -> BTreeMap<ElementId, RebarGeom>
```

Bars of every reinforcement set whose host has a body.

<a id="cc_geom-rebar-lap_of"></a>

### fn `lap_of`

```rust
pub(crate) fn lap_of(r: &Rebar, d: f64) -> f64
```

The lap of the set `r` of bars `d` thick: its splices', else 40 diameters.

<a id="cc_geom-rebar-run_past"></a>

### fn `run_past`

```rust
pub(crate) fn run_past(inside: (f64, f64), cover: f64, past: (f64, f64), scale: f64) -> (f64, f64)
```

The stretch of the axis a bar along its host covers: `inside` is the
stretch the `cover` clear of both end faces, and where the bar runs
`past` an end (a length on its own line, `scale` times the axis's) it
starts that far beyond the face instead.

<a id="cc_geom-rebar-side_heights"></a>

### fn `side_heights`

```rust
pub(crate) fn side_heights(count: u32, spacing: f64, lo: f64, hi: f64) -> Vec<f64>
```

Heights of side bars between `lo` and `hi` (the lowest and highest bar
lines of the section): `count` evenly spread, or with a count of 0 as
many as keep them at most `spacing` apart.

<a id="cc_geom-rebar-beam_bottom_bars"></a>

### fn `beam_bottom_bars`

```rust
pub fn beam_bottom_bars(project: &Project, host: ElementId) -> usize
```

How many bars the lowest layer of a beam's bottom set has: those its
ties may hold, 0 at the left of its axis. 0 for a host that is not a
beam with bottom bars.

<a id="cc_geom-rebar-column_faces"></a>

### fn `column_faces`

```rust
pub fn column_faces(project: &Project, data: &TypeData, inset: f64) -> Vec<SectionFace>
```

The faces of a column type's section `inset` inside it, in the order
bars are given face by face: counter-clockwise, an annular sector's
from its outer arc. Empty for other types and failed sections.

<a id="cc_geom-rebar-column_face_names"></a>

### fn `column_face_names`

```rust
pub fn column_face_names(project: &Project, data: &TypeData) -> Vec<String>
```

The names of a column type's faces, in `column_faces`' order: an
annular sector's `outer_arc`, `end_side` (the radial side its sweep ends
at, counter-clockwise), `inner_arc` and `start_side` (a sector with no
hole: `outer_arc`, `end_side`, `start_side`); a round section's `round`;
otherwise a straight side square to the section's axes by where it
faces, `x_max`, `y_max`, `x_min` or `y_min`, and any other face
`face_N` (N from 1). Names a section repeats are numbered too.

<a id="cc_geom-rebar-from_convex_corner"></a>

### fn `from_convex_corner`

```rust
pub(crate) fn from_convex_corner(outline: Vec<DVec2>) -> Vec<DVec2>
```

`outline` (a closed loop, counter-clockwise) from its sharpest convex
corner, where a stirrup's hooks go: the corner that turns furthest
inward, the first of those alike (a loop without one as it is).

<a id="mod-cc_geom-region"></a>

## `cc_geom::region`

<sub>`crates/cc_geom/src/region.rs`</sub>

Regions covered by polygons: the union of simple polygons in a plane,
optionally less what other polygons cover and kept within another
polygon, as rings a painter can fill.
The polygons' edges are first welded (`weld`): points closer than a
tolerance become one, and every edge is split where another crosses it
or a point lies on it, so the edges meet only at their ends. They go as
constraints into a constrained Delaunay triangulation, every triangle is
in or out of the region by its centroid, and the region's outline is the
edges between a triangle in it and one out of it: always closed loops,
whatever the input. Bounded by the number of points and edges, errors
as values.

**Items:** [`covered`](#cc_geom-region-covered) · [`covered_except`](#cc_geom-region-covered_except)

<a id="cc_geom-region-covered"></a>

### fn `covered`

```rust
pub fn covered(polys: &[Vec<DVec2>], clip: Option<&[DVec2]>, max_points: usize) -> Option<Vec<Vec<DVec2>>>
```

The region covered by any of `polys` (simple polygons of either winding,
which may overlap, touch or cross), within `clip` (a simple polygon) when
given: rings to fill, each a simple polygon running counter-clockwise
around a piece of the region with its holes joined to the outline by
bridges walked there and back (`polygon::keyhole`; a piece whose holes
could not be joined comes as triangles). The rings do not overlap.
`None` when the polygons have more than `max_points` points in all, a
coordinate is not a finite number, the polygons cross one another too
many times (`MAX_EDGES`, `MAX_WELD_WORK`), the triangulation fails or
the outlines found do not make a region (one left open, a hole inside
none of them): never a region that covers more than the polygons do.
Nothing covered is `Some` of no rings.

<a id="cc_geom-region-covered_except"></a>

### fn `covered_except`

```rust
pub fn covered_except(polys: &[Vec<DVec2>], except: &[Vec<DVec2>], clip: Option<&[DVec2]>, max_points: usize) -> Option<Vec<Vec<DVec2>>>
```

The region covered by any of `polys` and by none of `except` (simple
polygons too, of either winding, which may overlap one another and the
others), within `clip` when given: rings as `covered` gives them, and
`None` in the same cases, the points of `except` counting among the
`max_points`.

<a id="mod-cc_geom-roof_framing"></a>

## `cc_geom::roof_framing`

<sub>`crates/cc_geom/src/roof_framing.rs`</sub>

Roof framing: the purlins, rafters and battens under a roof's sloped
faces, from its type's framing and covering (see `cc_core::roofing`).
Each sloped underside of the roof's body is framed on its own: battens
along the eaves at the tile's gauge, right under the roof; rafters down
the slope under the battens; purlins along the eaves under the rafters,
spread evenly from eave to ridge no farther apart than the purlin step.
Steel framing has purlins only, right under the sheets. Members are
boxes with their height across the roof plane. Coplanar faces are framed
together (a face with openings comes as several polygons).

**Items:** [`MemberKind`](#cc_geom-roof_framing-memberkind) · [`TrussPart`](#cc_geom-roof_framing-trusspart) · [`Member`](#cc_geom-roof_framing-member) · [`RoofFramingGeom`](#cc_geom-roof_framing-roofframinggeom) · [`roof_framing`](#cc_geom-roof_framing-roof_framing)

<a id="cc_geom-roof_framing-memberkind"></a>

### enum `MemberKind`

```rust
pub enum MemberKind
```

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`

**Variants**

- `Purlin`
- `Rafter`
- `Batten`
- `Truss`

  A member of a truss: top chord, tie, king post or strut.


<a id="cc_geom-roof_framing-trusspart"></a>

### enum `TrussPart`

```rust
pub enum TrussPart
```

The part of a truss a member is.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`

**Variants**

- `Chord`

  A top chord, along a roof face.

- `Tie`

  The level tie (bottom chord).

- `Post`

  The king post, under the apex.

- `Strut`

  A strut, from the post's foot to a chord.


<a id="cc_geom-roof_framing-member"></a>

### struct `Member`

```rust
pub struct Member
```

A framing member: its axis (along the roof plane), section, the
in-plane direction its width runs along and the direction its height
runs down (away from the roof), with the depth below the roof's
underside where it starts.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `kind: MemberKind`
- `a: DVec3`
- `b: DVec3`
- `size: MemberSize`
- `truss: Option<TrussPart>`

  Which part of its truss, for truss members.


*Some fields are private.*

**Methods**

- `pub fn length(&self) -> f64`
- `pub fn faces(&self) -> Vec<crate::Face>`

  The member's box as polygons, faces turned outward.

- `pub fn add_to(&self, solid: &mut Solid)`

  Add the member's box to `solid`, faces turned outward.


<a id="cc_geom-roof_framing-roofframinggeom"></a>

### struct `RoofFramingGeom`

```rust
pub struct RoofFramingGeom
```

The framing of one roof and the figures of its covering.

**Traits:** `Debug`, `Clone`, `Default`, `PartialEq`

**Fields**

- `members: Vec<Member>`
- `sloped_area: f64`

  True area of the sloped faces (what the covering covers).

- `slopes: Option<(f64, f64)>`

  The gentlest and steepest slopes of the faces, rise over run.

- `trusses: usize`

  How many trusses carry the purlins.


**Methods**

- `pub fn length(&self, kind: MemberKind) -> f64`

  Total length of the members of `kind`.

- `pub fn total_length(&self) -> f64`

  Total length of every member.

- `pub fn volume(&self) -> f64`

  Volume of every member.


<a id="cc_geom-roof_framing-roof_framing"></a>

### fn `roof_framing`

```rust
pub fn roof_framing(roof: &Solid, framing: &RoofFraming, covering: Option<TileKind>) -> RoofFramingGeom
```

The framing under a roof's body `roof` (its solid) for `framing` and
`covering`.

<a id="mod-cc_geom-roof_join"></a>

## `cc_geom::roof_join`

<sub>`crates/cc_geom/src/roof_join.rs`</sub>

Roof joins (issue #381): a roof joined to another (`cc_core::Roof::join_to`,
a cross wing or a bay against a main roof) runs on into it, or is cut,
until it meets the other roof's surface, forming valleys, and the other
roof is cut away under it. Nothing of this is stored: `resolve` works it
out from the roofs as drawn whenever the model is built.
Each roof's slab is a set of `Piece`s, parts of planes in plan (the
faces of its skeleton, see `crate::roofs::RoofBody::pieces`), with its
vertical thickness. The joined roof `L` meets its target `M` along a run
of footprint edges whose middles lie on `M`'s pieces (its domain); one
standing apart from `M` meets it across the gap its nearest edge looks
out over. When both edges beside the run are sloped eaves (the end of a
cross wing), the run is moved far past `M` as a gable with no overhang,
the edges beside it running on: `L` is built over that longer footprint
(a hip wing gets a gable at its joined end). A wing whose edges beside
the run are gables is only cut.
Of each piece of `L`, it keeps what lies outside `M` within its own
outline (the run moved across the gap), and over `M` where its top is
above `M`'s top; of those parts, the ones joined to the part outside `M`
(drops the patches that come up again past `M`'s ridge). Where the kept
pieces' edges run over `M` with both tops at one height are the valleys;
with none, the join does nothing (`L` wholly over or under `M`, or
tucked under its overhang). `M` is then cut away under the kept pieces.
Roofs joined in a chain are resolved from the free end; several wings on
one roof each meet it uncut. Loops of joins and missing targets leave the
roofs as drawn. Region operations are bounded (`region`), and every
failure leaves both roofs as drawn.

**Items:** [`JoinState`](#cc_geom-roof_join-joinstate) · [`Piece`](#cc_geom-roof_join-piece) · [`RoofSurface`](#cc_geom-roof_join-roofsurface) · [`RoofJoinGeom`](#cc_geom-roof_join-roofjoingeom) · [`Resolved`](#cc_geom-roof_join-resolved) · [`joined_group`](#cc_geom-roof_join-joined_group) · [`resolve`](#cc_geom-roof_join-resolve) · [`preview`](#cc_geom-roof_join-preview) · [`add_pieces`](#cc_geom-roof_join-add_pieces)

<a id="cc_geom-roof_join-joinstate"></a>

### enum `JoinState`

```rust
pub enum JoinState
```

How a roof's join turned out.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Joined`

  The roof meets the other along valleys: both are built joined.

- `Apart`

  The roofs do not meet (apart, or one wholly over or under the other):
  both are built as drawn.

- `Failed`

  The join could not be worked out: both are built as drawn.

- `Cycle`

  The roof is on a loop of joins.

- `Missing`

  The roof it is joined to is not in the model (or not shown).


**Methods**

- `pub fn name(self) -> &'static str`

  The state's name in commands' results.


<a id="cc_geom-roof_join-piece"></a>

### struct `Piece`

```rust
pub struct Piece
```

A part of a roof's slab over one plane: its outline in plan
(counter-clockwise; openings joined to it by bridges walked there and
back, see `polygon::keyhole`) and its underside `z = c + g · p`.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `plan: Vec<DVec2>`
- `c: f64`
- `g: DVec2`

**Methods**

- `pub fn z(&self, p: DVec2) -> f64`

  The underside's height at `p`.

- `pub fn area(&self) -> f64`

  Plan area.

- `pub fn sloped_area(&self) -> f64`

  True area of its plane.


<a id="cc_geom-roof_join-roofsurface"></a>

### struct `RoofSurface`

```rust
pub struct RoofSurface
```

A roof's slab as pieces of planes, with its vertical thickness and its
ridges, hips and valleys in plan.

**Traits:** `Debug`, `Clone`, `Default`, `PartialEq`

**Fields**

- `pieces: Vec<Piece>`
- `thickness: f64`
- `lines: Vec<(DVec2, DVec2)>`

<a id="cc_geom-roof_join-roofjoingeom"></a>

### struct `RoofJoinGeom`

```rust
pub struct RoofJoinGeom
```

What joins made of a roof: one joined to another, or one that joined
roofs cut (`crate::ModelGeometry::roof_joins`).

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `to: Option<ElementId>`

  The roof it is joined to.

- `state: Option<JoinState>`

  How its own join turned out (`None` when it is joined to none).

- `cut_by: Vec<ElementId>`

  The roofs joined to it that cut it.

- `outline_edges: Vec<(DVec2, DVec2)>`

  Its outline in plan as the joins left it, the valleys left out (in
  `valleys`); empty when no join changed it.

- `valleys: Vec<(DVec3, DVec3)>`

  Where it meets the roof it is joined to and the roofs that cut it,
  along their tops.

- `area: f64`

  Plan area within the footprints of it and the roofs it is joined
  with (the schedules' Area).

- `plan_area: f64`

  Plan area covered.

- `sloped_area: f64`

  True area of its planes.


**Methods**

- `pub fn active(&self) -> bool`

  Whether the roof is built from its joins: joined itself, or cut by a
  roof joined to it.

- `pub fn valley_length(&self) -> f64`

  Length of the valleys.


<a id="cc_geom-roof_join-resolved"></a>

### struct `Resolved`

```rust
pub struct Resolved
```

Every roof join of a model: the slabs of the roofs they change, and what
they made of each roof joined or cut.

**Traits:** `Debug`, `Clone`, `Default`

**Fields**

- `surfaces: BTreeMap<ElementId, RoofSurface>`

  The roofs built from their joins.

- `joins: BTreeMap<ElementId, RoofJoinGeom>`

<a id="cc_geom-roof_join-joined_group"></a>

### fn `joined_group`

```rust
pub fn joined_group(joins: &BTreeMap<ElementId, RoofJoinGeom>, id: ElementId) -> BTreeSet<ElementId>
```

Roof `id` and the roofs joined with it by joins that are built,
directly or through others, either way.

<a id="cc_geom-roof_join-resolve"></a>

### fn `resolve`

```rust
pub fn resolve(project: &Project) -> Resolved
```

The roof joins of `project`.

<a id="cc_geom-roof_join-preview"></a>

### fn `preview`

```rust
pub fn preview(project: &Project, roof: ElementId, to: ElementId) -> JoinState
```

How joining roof `roof` to roof `to` would turn out, the model otherwise
as it is.

<a id="cc_geom-roof_join-add_pieces"></a>

### fn `add_pieces`

```rust
pub fn add_pieces(solid: &mut Solid, pieces: &[Piece], thickness: f64)
```

Add the closed slab of `pieces`, `thickness` thick (vertically), to
`solid`: each piece's top and underside, and a vertical face along every
part of their outline no other piece runs back along.

<a id="mod-cc_geom-roofs"></a>

## `cc_geom::roofs`

<sub>`crates/cc_geom/src/roofs.rs`</sub>

Pitched roofs (gable and hip) over any footprint, courtyards included:
every sloped eave raises a plane and every gable edge a vertical plane;
the weighted straight skeleton (`crate::skeleton`) gives the part of
each plane over the footprint, with its hips, valleys and ridges.
The older construction, kept as a fallback when the skeleton fails,
takes the lowest of the planes rising from each sloped eave: right for
convex footprints only.
The roof's base is the underside at the tips of its eaves when every
edge has the roof's `overhang`: each sloped plane passes through its
wall line (the footprint edge) at `base + slope * overhang`. An edge
with an overhang of its own (`Roof::edge_overhangs`) keeps that plane
and moves its eave along it: `slope * (overhang - own)` above the base
(below it when it reaches further out). The skeleton starts such an edge
late (see `crate::skeleton::skeleton_with_starts`) and the base drops
to the lowest eave (`eave_starts`).

**Items:** [`Eave`](#cc_geom-roofs-eave) · [`clip_half_plane`](#cc_geom-roofs-clip_half_plane) · [`edge_slopes`](#cc_geom-roofs-edge_slopes) · [`ccw_edge_slopes`](#cc_geom-roofs-ccw_edge_slopes) · [`ccw_edge_overhangs`](#cc_geom-roofs-ccw_edge_overhangs) · [`RoofOutline`](#cc_geom-roofs-roofoutline) · [`outline`](#cc_geom-roofs-outline) · [`eave_starts`](#cc_geom-roofs-eave_starts) · [`shed_low`](#cc_geom-roofs-shed_low) · [`raise_eaves`](#cc_geom-roofs-raise_eaves) · [`sloped_eaves`](#cc_geom-roofs-sloped_eaves) · [`roof_regions`](#cc_geom-roofs-roof_regions) · [`ridge_lines`](#cc_geom-roofs-ridge_lines) · [`add_pitched_roof`](#cc_geom-roofs-add_pitched_roof) · [`RoofBody`](#cc_geom-roofs-roofbody) · [`body`](#cc_geom-roofs-body) · [`plan_area`](#cc_geom-roofs-plan_area) · [`eave_weights`](#cc_geom-roofs-eave_weights) · [`add_skeleton_roof`](#cc_geom-roofs-add_skeleton_roof)

<a id="cc_geom-roofs-eave"></a>

### struct `Eave`

```rust
pub struct Eave
```

One plane of a pitched roof: rises with `slope` from the eave through
`a` (counter-clockwise footprint, so the inside is on the left).

**Traits:** `Debug`, `Clone`, `Copy`

**Fields**

- `a: DVec2`
- `normal: DVec2`
- `slope: f64`

**Methods**

- `pub fn height(&self, p: DVec2) -> f64`

  Height above the eave of the plane at `p`.


<a id="cc_geom-roofs-clip_half_plane"></a>

### fn `clip_half_plane`

```rust
pub(crate) fn clip_half_plane(poly: &[DVec2], w: DVec2, c: f64) -> Vec<DVec2>
```

Keep the part of `poly` where `p · w <= c`.

<a id="cc_geom-roofs-edge_slopes"></a>

### fn `edge_slopes`

```rust
pub fn edge_slopes(pts: &[DVec2], slope: f64, ridge: Option<DVec2>, own: &[Option<f64>]) -> Vec<f64>
```

The slope of each edge of a counter-clockwise loop: its own slope when
`own` sets one (0 = a gable end), else `slope` on a hip roof (no
`ridge`) or on edges within 45° of the ridge direction, 0 on the others.

<a id="cc_geom-roofs-ccw_edge_slopes"></a>

### fn `ccw_edge_slopes`

```rust
pub fn ccw_edge_slopes(r: &cc_core::Roof) -> Vec<Option<f64>>
```

A roof's own edge slopes in the order of its counter-clockwise outline
(`polygon::ccw` reverses a clockwise footprint, and with it the edges).

<a id="cc_geom-roofs-ccw_edge_overhangs"></a>

### fn `ccw_edge_overhangs`

```rust
pub fn ccw_edge_overhangs(r: &cc_core::Roof) -> Vec<Option<f64>>
```

A roof's own edge overhangs in the order of its counter-clockwise
outline, as `ccw_edge_slopes`.

<a id="cc_geom-roofs-roofoutline"></a>

### struct `RoofOutline`

```rust
pub struct RoofOutline
```

A roof's outline, the footprint grown by the overhang of each edge,
counter-clockwise, with what belongs to each of its edges.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `points: Vec<DVec2>`
- `own: Vec<Option<f64>>`

  Per edge (from point `i` to `i + 1`): the slope the roof sets on it,
  like `ccw_edge_slopes` (a step between collinear edges of
  different overhangs is a gable, `Some(0.0)`).

- `overhangs: Vec<f64>`

  Per edge: its overhang.

- `seeds: Vec<crate::skeleton::CornerSeed>`

  Corners where an eave of no length starts late (see
  `crate::skeleton::CornerSeed`), for the skeleton.


<a id="cc_geom-roofs-outline"></a>

### fn `outline`

```rust
pub fn outline(r: &cc_core::Roof) -> RoofOutline
```

The outline of a roof's slab in plan: its footprint grown by the
overhang of each edge (mitered corners, as `polygon::offset`, which
gives it exactly when no edge has an overhang of its own and no corner
is cut).
A corner where a notch cut into a sloped eave runs right up to it (a
convex corner between two gables on the eave's line) is grown as if an
eave of no length were there, moved out by that eave's overhang: the
outline is cut along the eave's moved line, with two points on it where
the moved gable lines cross it, and the piece between is a piece of
that eave. Where those points come out the other way round (the eave
reaches further out than the gables' miter), that piece has no length
left: the corner keeps its miter, and the eave's plane starts there
late, once its wavefront gets there (a `crate::skeleton::CornerSeed`).

<a id="cc_geom-roofs-eave_starts"></a>

### fn `eave_starts`

```rust
pub fn eave_starts(slopes: &[f64], overhangs: &[f64], overhang: f64, openings: bool) -> (Vec<f64>, f64)
```

Where each sloped plane of a roof outline starts (see
`crate::skeleton::skeleton_with_starts`): the height of its eave above
the lowest eave, and that lowest eave's height above the roof's base.
`slopes` holds the slope of each outline edge (see `edge_slopes`) and
`overhangs` its overhang; `overhang`, the roof's own, fixes the planes;
`openings` says whether opening edges, whose eaves lie at the base, count.

<a id="cc_geom-roofs-shed_low"></a>

### fn `shed_low`

```rust
pub fn shed_low(r: &cc_core::Roof, d: DVec2) -> f64
```

Where a shed roof's plane starts, along its rise direction `d`: the low
eave of the footprint grown by the roof's own overhang (edges with an
overhang of their own leave the plane where it is).

<a id="cc_geom-roofs-raise_eaves"></a>

### fn `raise_eaves`

```rust
pub fn raise_eaves(eaves: &mut [Eave], footprint: &[DVec2], slopes: &[f64], starts: &[f64])
```

Move the eaves `sloped_eaves` gave for `footprint` and `slopes` out to
where their planes reach the base, given the height each starts at
(see `eave_starts`).

<a id="cc_geom-roofs-sloped_eaves"></a>

### fn `sloped_eaves`

```rust
pub fn sloped_eaves(footprint: &[DVec2], slopes: &[f64]) -> Vec<Eave>
```

The sloped eaves of a counter-clockwise footprint, given the slope of
each edge (see `edge_slopes`); edges of slope 0 are gables.

<a id="cc_geom-roofs-roof_regions"></a>

### fn `roof_regions`

```rust
pub fn roof_regions(footprint: &[DVec2], eaves: &[Eave]) -> Vec<(usize, Vec<DVec2>)>
```

Part of the footprint owned by each eave's plane (empty parts are skipped).

<a id="cc_geom-roofs-ridge_lines"></a>

### fn `ridge_lines`

```rust
pub fn ridge_lines(footprint: &[DVec2], regions: &[(usize, Vec<DVec2>)]) -> Vec<(DVec2, DVec2)>
```

Ridge and hip lines in plan: region edges that are not on the footprint boundary.

<a id="cc_geom-roofs-add_pitched_roof"></a>

### fn `add_pitched_roof`

```rust
pub fn add_pitched_roof(solid: &mut Solid, footprint: &[DVec2], eaves: &[Eave], base: f64, thickness: f64)
```

Add the closed solid of a pitched roof of vertical thickness `thickness`
whose underside is at `base` along the eaves.

<a id="cc_geom-roofs-roofbody"></a>

### enum `RoofBody`

```rust
pub enum RoofBody
```

How a roof's slab is built: its outline, openings and planes, from the
roof, its level's elevation and its type's thickness (see `body`).

**Traits:** `Debug`, `Clone`

**Variants**

- `Prism { outline: Vec<DVec2>, holes: Vec<Vec<DVec2>>, base: f64, thickness: f64 }`

  A slab of `thickness` over the outline less its openings, its
  underside at `base` (flat roofs, and pitched ones with no sloped edge
  or whose skeleton failed round openings).

- `Shed { outline: Vec<DVec2>, holes: Vec<Vec<DVec2>>, base: f64, slope: f64, dir: DVec2, low: f64, thickness: f64 }`

  A shed roof's plane, its underside `base + slope * (p · dir - low)`,
  `thickness` measured vertically.

- `Skeleton { sk: crate::skeleton::Skeleton, base: f64, thickness: f64 }`

  A pitched roof from its skeleton (see `add_skeleton_roof`).

- `Planes { outline: Vec<DVec2>, eaves: Vec<Eave>, base: f64, thickness: f64 }`

  A pitched roof from the lowest planes of its outline, should the
  skeleton fail (see `add_pitched_roof`).


**Methods**

- `pub fn add_to(&self, solid: &mut Solid)`

  Add the roof's closed slab to `solid`.

- `pub fn lines(&self) -> Option<Vec<(DVec2, DVec2)>>`

  The ridges, hips and valleys in plan, of pitched roofs.

- `pub fn thickness(&self) -> f64`

  The slab's thickness, measured vertically.

- `pub fn pieces(&self) -> Vec<crate::roof_join::Piece>`

  The slab's underside as pieces of planes (see
  `crate::roof_join::Piece`): each face of the skeleton (a face round
  openings as one ring, the openings joined to its outline, or in
  triangles), each flat top, each region of the fallback's planes, or
  the outline less its openings.


<a id="cc_geom-roofs-body"></a>

### fn `body`

```rust
pub fn body(r: &cc_core::Roof, level_z: f64, thk: f64) -> RoofBody
```

How roof `r` on a level at `level_z`, its type `thk` thick, is built:
the outline grown by each edge's overhang (`outline`), openings shrunk
by the overhang and shafts' cuts, and its planes.

<a id="cc_geom-roofs-plan_area"></a>

### fn `plan_area`

```rust
pub fn plan_area(r: &cc_core::Roof) -> f64
```

Plan area covered by a roof: its outline grown by the overhangs, less
its openings shrunk by the roof's.

<a id="cc_geom-roofs-eave_weights"></a>

### fn `eave_weights`

```rust
pub fn eave_weights(loops: &[Vec<DVec2>], slope: f64, ridge: Option<DVec2>, own: &[Option<f64>]) -> Vec<Vec<f64>>
```

Edge weights of a footprint's loops for the skeleton: sloped eaves move
in by `1 / slope` per unit of height, gables (see `edge_slopes`) stay.
`own` holds the outline's own edge slopes; openings follow the shape.

<a id="cc_geom-roofs-add_skeleton_roof"></a>

### fn `add_skeleton_roof`

```rust
pub fn add_skeleton_roof(solid: &mut Solid, sk: &crate::skeleton::Skeleton, base: f64, thickness: f64)
```

Add the closed solid of a roof from its skeleton: each plane's part
lifted from `base` (its underside) with `thickness` measured vertically,
flat tops where the planes never close, and vertical faces along the
eaves and the gables.

<a id="mod-cc_geom-rooms"></a>

## `cc_geom::rooms`

<sub>`crates/cc_geom/src/rooms.rs`</sub>

Room boundaries: the region enclosed by room-bounding walls around a point.
The wall footprints form a planar arrangement once their edges are split
where they meet. A ray from the room point finds the nearest edge, and the
face containing the point is traced by turning as far left as possible at
every vertex. Openings do not break the boundary (footprints are full walls).
A room separation line is a footprint of two points: one edge that splits
the space it crosses, and a spur left out of the boundary where it ends
short of a wall.

**Items:** [`room_boundary`](#cc_geom-rooms-room_boundary) · [`RoomArrangement`](#cc_geom-rooms-roomarrangement) · [`outer_boundary`](#cc_geom-rooms-outer_boundary) · [`BoundaryEdge`](#cc_geom-rooms-boundaryedge) · [`boundary_edges`](#cc_geom-rooms-boundary_edges)

<a id="cc_geom-rooms-room_boundary"></a>

### fn `room_boundary`

```rust
pub fn room_boundary(walls: &[Vec<DVec2>], point: DVec2) -> Option<Vec<DVec2>>
```

Boundary (counter-clockwise) of the region enclosed by `walls` (wall
footprints) that contains `point`, or `None` if the point is not enclosed.

<a id="cc_geom-rooms-roomarrangement"></a>

### struct `RoomArrangement`

```rust
pub struct RoomArrangement
```

The arrangement of a set of wall footprints, made once to find the
boundaries of many rooms among the same walls (see `room_boundary`).

*Some fields are private.*

**Methods**

- `pub fn new(walls: Vec<Vec<DVec2>>) -> Self`
- `pub fn room_boundary(&self, point: DVec2) -> Option<Vec<DVec2>>`

  `room_boundary` among these walls.

- `pub fn spaces(&self) -> Vec<Vec<DVec2>>`

  Every space the walls' outlines close, their own bodies among them:
  the bounded faces of the arrangement, each counter-clockwise (a face
  around others, such as a room around a free-standing wall, as its
  outer boundary alone). Whatever lies in none of them is open to the
  outside. Each face is traced once.


<a id="cc_geom-rooms-outer_boundary"></a>

### fn `outer_boundary`

```rust
pub fn outer_boundary(lines: &[Vec<DVec2>]) -> Option<Vec<DVec2>>
```

The outer boundary (counter-clockwise) of the arrangement of `lines`
(open polylines, such as wall location lines): the loop around the
largest enclosed area, with lines inside it and lines hanging off it left
out. `None` when the lines enclose nothing.

<a id="cc_geom-rooms-boundaryedge"></a>

### struct `BoundaryEdge`

```rust
pub struct BoundaryEdge
```

A stretch of a space's boundary and the wall whose face it lies on
(`None`: a room separation line, or a face no wall of the list has).

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `a: DVec2`
- `b: DVec2`
- `wall: Option<cc_core::ElementId>`

<a id="cc_geom-rooms-boundary_edges"></a>

### fn `boundary_edges`

```rust
pub fn boundary_edges(boundary: &[DVec2], walls: &[(cc_core::ElementId, Vec<DVec2>)]) -> Vec<BoundaryEdge>
```

The edges of `boundary` (as `room_boundary` gives it) with the wall of
`walls` (footprints by id) each lies on. A side of the boundary that
runs along several walls in line is cut where they change.

<a id="mod-cc_geom-section"></a>

## `cc_geom::section`

<sub>`crates/cc_geom/src/section.rs`</sub>

Cross-sections of columns and beams: type sections at each detail level,
placed column bodies with smooth arc facets, and the legacy section
shapes as rectangles and outlines (legends and IFC export).

**Items:** [`shape_rects`](#cc_geom-section-shape_rects) · [`shape_loops`](#cc_geom-section-shape_loops) · [`detailed`](#cc_geom-section-detailed) · [`detailed_section`](#cc_geom-section-detailed_section) · [`column_body`](#cc_geom-section-column_body) · [`smooth_sides`](#cc_geom-section-smooth_sides) · [`add_column_body`](#cc_geom-section-add_column_body)

<a id="cc_geom-section-shape_rects"></a>

### fn `shape_rects`

```rust
pub fn shape_rects(shape: SectionShape, width: f64, depth: f64) -> Vec<(DVec2, DVec2)>
```

The solid parts of a profile in its `width` x `depth` box centered at the
origin, as `(min, max)` rectangles that do not overlap.

<a id="cc_geom-section-shape_loops"></a>

### fn `shape_loops`

```rust
pub fn shape_loops(shape: SectionShape, width: f64, depth: f64) -> Vec<Vec<DVec2>>
```

The outlines of a profile (outer boundary, then holes), counter-clockwise.

<a id="cc_geom-section-detailed"></a>

### fn `detailed`

```rust
pub fn detailed(project: &Project, data: &TypeData, detail: DetailLevel) -> Option<SectionOutline>
```

The section of a column or beam type at a detail level: Fine the outline
with radii, Medium without (arcs replaced by their chords' corners:
rebuild the profile with r/ri/ro = 0), Coarse its bounding rectangle.

<a id="cc_geom-section-detailed_section"></a>

### fn `detailed_section`

```rust
pub fn detailed_section(project: &Project, data: &TypeData, detail: DetailLevel) -> Option<TypeSection>
```

`detailed` with whether the outline has arcs.

<a id="cc_geom-section-column_body"></a>

### fn `column_body`

```rust
pub fn column_body(section: &SectionOutline, position: DVec2, rotation_deg: f64) -> (Vec<DVec2>, Vec<Vec<DVec2>>)
```

Solid parts of a column (outline + holes) placed in plan.

<a id="cc_geom-section-smooth_sides"></a>

### fn `smooth_sides`

```rust
pub fn smooth_sides(ring: &[DVec2]) -> Vec<bool>
```

Whether each side of a closed ring (from point `i` to `i + 1`) is a facet
of an arc: the ring turns by less than `SMOOTH_TURN_DEG` at both ends,
and the side is at most `SMOOTH_LENGTH_RATIO` times as long as the
shorter of its neighbors (so a long flat side between two fillets stays
flat).

<a id="cc_geom-section-add_column_body"></a>

### fn `add_column_body`

```rust
pub fn add_column_body(s: &mut Solid, outer: &[DVec2], holes: &[Vec<DVec2>], base: f64, top: f64, curved: bool)
```

Add a column body from `base` to `top` to `s`; the sides of a `curved`
section that are facets of its arcs are smooth.

<a id="mod-cc_geom-section_box"></a>

## `cc_geom::section_box`

<sub>`crates/cc_geom/src/section_box.rs`</sub>

Cutting geometry by a 3D view's section box (see
`cc_core::section_box`): what lies outside the box is taken away, for
the views and renderers that work on the solids themselves (the GPU
viewport discards the outside per pixel instead).

**Items:** [`clip_face`](#cc_geom-section_box-clip_face) · [`clip_solid`](#cc_geom-section_box-clip_solid) · [`caps_of`](#cc_geom-section_box-caps_of) · [`cap_solids`](#cc_geom-section_box-cap_solids) · [`clip_geometry`](#cc_geom-section_box-clip_geometry) · [`shown`](#cc_geom-section_box-shown) · [`ray_span`](#cc_geom-section_box-ray_span) · [`pick`](#cc_geom-section_box-pick) · [`fit`](#cc_geom-section_box-fit)

<a id="cc_geom-section_box-clip_face"></a>

### fn `clip_face`

```rust
pub fn clip_face(face: &Face, planes: &[(DVec3, f64); 6]) -> Option<Face>
```

A face's part inside the box, `None` when nothing (with any area) is.

<a id="cc_geom-section_box-clip_solid"></a>

### fn `clip_solid`

```rust
pub fn clip_solid(solid: &Solid, b: &SectionBox) -> Option<Solid>
```

The part of a solid inside the box: `None` when none of it is. Painted
faces keep their paint on what is left of them; where a side cuts
through a closed solid, faces in its color close the cut.

<a id="cc_geom-section_box-caps_of"></a>

### fn `caps_of`

```rust
pub fn caps_of(solid: &Solid, b: &SectionBox, inset: f64) -> Option<Solid>
```

The faces of `solid` that close the cuts of the box, `inset` inside it,
as a solid of their own (`None` when the box cuts nothing closed).

<a id="cc_geom-section_box-cap_solids"></a>

### fn `cap_solids`

```rust
pub fn cap_solids(geom: &ModelGeometry, b: &SectionBox, inset: f64) -> Vec<Solid>
```

The cap solids of every solid of `geom` the box cuts, `inset` inside it
(for a viewport that cuts the rest itself; see `caps_of`).

<a id="cc_geom-section_box-clip_geometry"></a>

### fn `clip_geometry`

```rust
pub fn clip_geometry(geom: &ModelGeometry, b: &SectionBox) -> ModelGeometry
```

The geometry with every solid cut by the box (solids wholly outside it
left out); the rest of the geometry is kept as it is.

<a id="cc_geom-section_box-shown"></a>

### fn `shown`

```rust
pub fn shown<'a>(geom: &'a ModelGeometry, b: Option<&SectionBox>) -> std::borrow::Cow<'a, ModelGeometry>
```

The geometry a view shows through its section box: `geom` cut by it
when it is on, else `geom` itself.

<a id="cc_geom-section_box-ray_span"></a>

### fn `ray_span`

```rust
pub fn ray_span(b: &SectionBox, ray: Ray) -> Option<(f64, f64)>
```

Where `ray` runs inside the box: the distances along it (its direction
a unit vector or not) at which it enters and leaves, the entry not
before its origin; `None` when it misses the box.

<a id="cc_geom-section_box-pick"></a>

### fn `pick`

```rust
pub fn pick(geom: &ModelGeometry, ray: Ray, b: &SectionBox, shown: &mut dyn FnMut(cc_core::ElementId) -> bool) -> Option<(cc_core::ElementId, f64)>
```

The nearest element `shown` accepts that `ray` hits inside the box, and
the distance along the ray: what lies outside the box is cut away, so
it neither is hit nor hides what is behind it.

<a id="cc_geom-section_box-fit"></a>

### fn `fit`

```rust
pub fn fit(geom: &ModelGeometry, elements: impl IntoIterator<Item = cc_core::ElementId>) -> Option<SectionBox>
```

An unturned box around the solids of `elements` with `FIT_MARGIN`
on every side; `None` when none of them has a solid.

<a id="mod-cc_geom-sizing"></a>

## `cc_geom::sizing`

<sub>`crates/cc_geom/src/sizing.rs`</sub>

Sizing of building services from their networks, with simplified tables
of common Brazilian practice (from public sources):

- **Sanitary drainage**: each run carries the fixture units of the
  fixtures upstream (towards the network's highest ends; the outlet is
  its lowest node); the diameter follows the usual table of branches
  (40 mm up to 3 units, 50 up to 6, 75 up to 20, 100 up to 160, 150 up
  to 620), at least 100 mm downstream of a toilet.
- **Cold and hot water**: the flow of a run is 0.3 √ΣP l/s from the
  relative weights of the fixtures it feeds (the source is the network's
  highest node); the diameter is the smallest PVC pipe keeping the speed
  at most 3 m/s.
- **Circuits**: the design current is the load over the voltage; the
  breaker is the next standard rating; the copper conductor is the
  smallest whose capacity (two loaded conductors in conduit, PVC 70 °C)
  covers the breaker, at least 1.5 mm² for lighting and 2.5 mm² for
  power, and larger until the voltage drop to the farthest device
  (along the conduits, else straight) is at most 4 %.
A run whose type is a size of a pipe series is sized within that series:
its speed is measured in the row's inside diameter, a supply run needs
the smallest row whose inside diameter keeps the speed at most
`MAX_SPEED`, and a drain the smallest row as wide as the nominal
diameter (within 2 mm, as some DN 40 pipes are 38 mm outside).

**Items:** [`MAX_SPEED`](#cc_geom-sizing-max_speed) · [`MAX_DROP`](#cc_geom-sizing-max_drop) · [`PipeSizing`](#cc_geom-sizing-pipesizing) · [`CircuitSizing`](#cc_geom-sizing-circuitsizing) · [`drain_diameter`](#cc_geom-sizing-drain_diameter) · [`water_flow`](#cc_geom-sizing-water_flow) · [`water_diameter`](#cc_geom-sizing-water_diameter) · [`series_supply_row`](#cc_geom-sizing-series_supply_row) · [`series_drain_row`](#cc_geom-sizing-series_drain_row) · [`size_pipes`](#cc_geom-sizing-size_pipes) · [`size_circuits`](#cc_geom-sizing-size_circuits)

<a id="cc_geom-sizing-max_speed"></a>

### const `MAX_SPEED`

```rust
pub const MAX_SPEED: f64
```

Maximum speed in water pipes, m/s.

<a id="cc_geom-sizing-max_drop"></a>

### const `MAX_DROP`

```rust
pub const MAX_DROP: f64
```

Maximum voltage drop of a circuit, percent.

<a id="cc_geom-sizing-pipesizing"></a>

### struct `PipeSizing`

```rust
pub struct PipeSizing
```

The sizing of one pipe run.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `run: ElementId`
- `system: SystemId`
- `kind: SystemKind`
- `load: f64`

  Fixture units (drains) or the sum of weights (water) it carries.

- `flow: Option<f64>`

  Water flow, l/s.

- `speed: Option<f64>`

  Water speed in the current pipe, m/s.

- `diameter: f64`

  Current and required outside diameters, m.

- `required: f64`
- `size: Option<String>`

  The required row's label, for a run whose type is a size of a series.


**Methods**

- `pub fn ok(&self) -> bool`

<a id="cc_geom-sizing-circuitsizing"></a>

### struct `CircuitSizing`

```rust
pub struct CircuitSizing
```

The sizing of one circuit.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `system: SystemId`
- `power: f64`

  Installed load, VA.

- `voltage: f64`
- `current: f64`

  Design current, A.

- `breaker: f64`

  Breaker rating, A.

- `conductor: f64`

  Conductor section, mm².

- `length: Option<f64>`

  Length to the farthest device, m (none without a board).

- `drop: Option<f64>`

  Voltage drop there, percent.


**Methods**

- `pub fn ok(&self) -> bool`

<a id="cc_geom-sizing-drain_diameter"></a>

### fn `drain_diameter`

```rust
pub fn drain_diameter(units: f64, toilet: bool) -> f64
```

The required drain diameter (m) for `units` fixture units.

<a id="cc_geom-sizing-water_flow"></a>

### fn `water_flow`

```rust
pub fn water_flow(weights: f64) -> f64
```

Flow (l/s) from the sum of relative weights.

<a id="cc_geom-sizing-water_diameter"></a>

### fn `water_diameter`

```rust
pub fn water_diameter(flow: f64) -> f64
```

The smallest PVC water pipe (outside diameter, m) for `flow` l/s.

<a id="cc_geom-sizing-series_supply_row"></a>

### fn `series_supply_row`

```rust
pub fn series_supply_row(series: &PipeSeries, flow: f64) -> Option<&PipeSize>
```

The smallest row of `series` whose inside diameter carries `flow` l/s at
most `MAX_SPEED`, else its largest.

<a id="cc_geom-sizing-series_drain_row"></a>

### fn `series_drain_row`

```rust
pub fn series_drain_row(series: &PipeSeries, nominal: f64) -> Option<&PipeSize>
```

The smallest row of `series` at least `nominal` m across (within 2 mm),
else its largest.

<a id="cc_geom-sizing-size_pipes"></a>

### fn `size_pipes`

```rust
pub fn size_pipes(project: &Project, geom: &ModelGeometry) -> Vec<PipeSizing>
```

Sizes the drains and water pipes of every plumbing system.

<a id="cc_geom-sizing-size_circuits"></a>

### fn `size_circuits`

```rust
pub fn size_circuits(project: &Project, geom: &ModelGeometry) -> Vec<CircuitSizing>
```

Sizes every electrical circuit.

<a id="mod-cc_geom-skeleton"></a>

## `cc_geom::skeleton`

<sub>`crates/cc_geom/src/skeleton.rs`</sub>

Weighted straight skeleton of a polygon with holes, for roofs.
Every edge of the footprint is the eave of a roof plane rising inwards;
its weight is how far the plane's line moves inwards per unit of height
(`1 / slope`), and 0 for a gable (a vertical plane that stays put). The
skeleton follows the textbook wavefront simulation: the edges move in
at their speeds, each vertex along the line where its two planes meet,
and the topology changes at two kinds of events:

* an *edge event*, when an edge shrinks to nothing and its neighbors meet;
* a *split event*, when a reflex vertex runs into another edge, which
  splits a wavefront loop in two (or joins a hole to the loop around it).
Time is height above the eaves. Between events the wavefront moves
linearly, so each edge sweeps quads of its own roof plane; these are
merged into one polygon per plane (with the openings a plane runs all
the way round). Eaves on one line rising alike are one plane: their
wavefront edges join where they meet (around a notch or an opening),
with no line between them. A convex corner between two gables that lies
on the line of a sloped eave, past a notch cut into that eave right up
to the corner, starts a wavefront edge of that eave's plane, as a piece
of the eave of no length would. Vertex paths are the hips and
valleys, and loops that collapse leave the ridges. The simulation looks
for the next event among all vertices and edges at each step
(quadratic per event, cubic overall: footprints have tens of edges),
merges points closer than a tolerance relative to the footprint size,
and gives up with an error after a bounded number of events.
An edge may also start late (`skeleton_with_starts`): its eave lies
above the others (a roof edge with less overhang, its plane fixed by the
wall line), so it stands still like a gable until the wavefront reaches
its height, then moves in at its speed (a *start event*).

**Items:** [`SkeletonError`](#cc_geom-skeleton-skeletonerror) · [`Plane`](#cc_geom-skeleton-plane) · [`Skeleton`](#cc_geom-skeleton-skeleton) · [`CornerSeed`](#cc_geom-skeleton-cornerseed) · [`skeleton`](#cc_geom-skeleton-skeleton) · [`skeleton_with_starts`](#cc_geom-skeleton-skeleton_with_starts) · [`skeleton_with_seeds`](#cc_geom-skeleton-skeleton_with_seeds)

<a id="cc_geom-skeleton-skeletonerror"></a>

### enum `SkeletonError`

```rust
pub enum SkeletonError
```

Why a skeleton could not be computed.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Invalid`

  Fewer than three distinct points, or numbers that are not finite.

- `Budget`

  The simulation did not finish within its event budget.


<a id="cc_geom-skeleton-plane"></a>

### struct `Plane`

```rust
pub struct Plane
```

One roof plane: its eave line, inward normal and speed.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `origin: DVec2`

  A point of the eave and its direction (unit), interior on the left.

- `dir: DVec2`
- `length: f64`

  Length of the eave.

- `weight: f64`

  Inward horizontal distance per unit of height (0: a vertical gable).

- `start: f64`

  Height of its eave, where it starts moving in (0 for most edges).


**Methods**

- `pub fn height(&self, p: DVec2) -> f64`

  Height above the eaves of the plane at `p` (meaningless for gables).


<a id="cc_geom-skeleton-skeleton"></a>

### struct `Skeleton`

```rust
pub struct Skeleton
```

The skeleton of a footprint.

**Traits:** `Debug`, `Clone`, `Default`, `PartialEq`

**Fields**

- `planes: Vec<Plane>`

  The planes, one per input edge (loops in order, edge `i` from point `i` to `i + 1`).

- `faces: Vec<(usize, Vec<DVec2>)>`

  The part of each sloped plane over the footprint: `(plane, polygon)`,
  counter-clockwise in plan. Eaves in one plane share one index (the
  first of them).

- `face_holes: Vec<(usize, Vec<DVec2>)>`

  Openings in those parts, where a plane runs all the way round other
  faces or a hole of the footprint: `(face, polygon)`, `face` an index
  into `faces`, the polygon clockwise.

- `lines: Vec<(DVec2, DVec2)>`

  Ridges, hips and valleys in plan.

- `gables: Vec<(DVec2, f64, DVec2, f64, DVec2)>`

  Where sloped planes end at a gable: segments along gable eaves with
  their heights, and the horizontal direction away from the sloped
  plane (the outside of the roof there).

- `flats: Vec<(f64, Vec<DVec2>)>`

  Horizontal tops where the planes never close (all edges around them gables): `(height, polygon)`.

- `late_eaves: Vec<(usize, DVec2, DVec2, f64)>`

  The eaves of planes that start late (see `Plane::start`): the
  pieces of the wavefront each one starts from, at its height.


**Methods**

- `pub fn face_height(&self, plane: usize, p: DVec2) -> f64`

  Height above the eaves at a point of face `i`.


<a id="cc_geom-skeleton-cornerseed"></a>

### struct `CornerSeed`

```rust
pub struct CornerSeed
```

A corner of the outer loop where a sloped plane starts late, as an eave
of no length that comes into being once that plane's wavefront reaches
the corner: a convex corner between two gables lying inside the eave's
line (see `skeleton_with_seeds`). `corner` is the corner's point, and
the eave the sloped edge whose line passes through `eave` along `dir`.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `corner: DVec2`
- `eave: DVec2`
- `dir: DVec2`

<a id="cc_geom-skeleton-skeleton"></a>

### fn `skeleton`

```rust
pub fn skeleton(loops: &[Vec<DVec2>], weights: &[Vec<f64>]) -> Result<Skeleton, SkeletonError>
```

The weighted straight skeleton of `loops` (the outer boundary
counter-clockwise, holes clockwise: the interior on the left of every
edge), with `weights[l][i]` the inward speed of edge `i` of loop `l`
per unit of height (0 for a gable).

<a id="cc_geom-skeleton-skeleton_with_starts"></a>

### fn `skeleton_with_starts`

```rust
pub fn skeleton_with_starts(loops: &[Vec<DVec2>], weights: &[Vec<f64>], starts: &[Vec<f64>]) -> Result<Skeleton, SkeletonError>
```

`skeleton` with edges that start late: `starts[l][i]` is the height
at which edge `i` of loop `l` starts moving in (missing: 0; negative or
not finite: refused), standing still until then.

<a id="cc_geom-skeleton-skeleton_with_seeds"></a>

### fn `skeleton_with_seeds`

```rust
pub fn skeleton_with_seeds(loops: &[Vec<DVec2>], weights: &[Vec<f64>], starts: &[Vec<f64>], seeds: &[CornerSeed]) -> Result<Skeleton, SkeletonError>
```

`skeleton_with_starts` with corners of the outer loop where a sloped
plane comes into being late (`CornerSeed`): where an eave of no length
would be, had the outline been grown from a footprint with one there
(roofs with an overhang, see `crate::roofs::outline`). A seed that is
not such a corner is ignored.

<a id="mod-cc_geom-slab_rebar"></a>

## `cc_geom::slab_rebar`

<sub>`crates/cc_geom/src/slab_rebar.rs`</sub>

Slab reinforcement: the bars of floors and foundation slabs. Straight
bars of a mesh, ring and radial bars, and trimming bars around openings
lie in the slab's top or bottom layer, `cover` inside its faces, edge and
openings. Each bar is clipped to the region the cover leaves, so every
bar has its own length; where the boundary was drawn with arcs or
circles the bars end on the true curve, not on its chords.

**Items:** [`Slab`](#cc_geom-slab_rebar-slab) · [`Region`](#cc_geom-slab_rebar-region) · [`Stretch`](#cc_geom-slab_rebar-stretch) · [`slab_bars`](#cc_geom-slab_rebar-slab_bars)

<a id="cc_geom-slab_rebar-slab"></a>

### struct `Slab`

```rust
pub(crate) struct Slab
```

A slab as its bars see it.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `outline: Vec<DVec2>`

  Boundary, counter-clockwise.

- `holes: Vec<Vec<DVec2>>`
- `circles: Vec<(DVec2, f64)>`

  The circles its boundary and openings were drawn on (center, radius).

- `z: (f64, f64)`

  Bottom and top of its structure.


**Methods**

- `pub fn of(project: &Project, e: &Element) -> Option<Slab>`

  The slab of a floor or a foundation slab; `None` for other elements.


<a id="cc_geom-slab_rebar-region"></a>

### struct `Region`

```rust
pub(crate) struct Region
```

Where bars may lie: inside the boundary and outside the openings, the
cover clear of both.

*Some fields are private.*

**Methods**

- `pub fn new(slab: &Slab, cover: f64) -> Region`

  The region `cover` inside `slab`. Empty when the cover leaves nothing.

- `pub fn is_empty(&self) -> bool`
- `pub fn stretches(&self, origin: DVec2, dir: DVec2) -> Vec<Stretch>`

  The stretches of the line through `origin` along the unit `dir` that lie inside the region.

- `pub fn contains(&self, p: DVec2) -> bool`

  Whether `p` lies inside the region.

- `pub fn arcs(&self, center: DVec2, radius: f64) -> Vec<(f64, f64)>`

  The parts of the circle around `center` inside the region, as
  `(start angle, sweep)`; a whole turn is one part with a sweep of τ.


<a id="cc_geom-slab_rebar-stretch"></a>

### struct `Stretch`

```rust
pub(crate) struct Stretch
```

A stretch of a line inside the region, and whether each end lies on the slab's own edge.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `from: f64`
- `to: f64`
- `edge: (bool, bool)`

<a id="cc_geom-slab_rebar-slab_bars"></a>

### fn `slab_bars`

```rust
pub(crate) fn slab_bars(slab: &Slab, r: &Rebar, d: f64, other: f64) -> Vec<Bar>
```

The bars of the set `r` (bars `d` thick) in `slab`; `other` is the
largest bar of the other sets of its layer, which an `inner` set lies inside.

<a id="mod-cc_geom-solid"></a>

## `cc_geom::solid`

<sub>`crates/cc_geom/src/solid.rs`</sub>

**Items:** [`Face`](#cc_geom-solid-face) · [`SMOOTH_COS`](#cc_geom-solid-smooth_cos) · [`Solid`](#cc_geom-solid-solid) · [`plane_axes`](#cc_geom-solid-plane_axes) · [`Look`](#cc_geom-solid-look) · [`Ray`](#cc_geom-solid-ray) · [`curved_facets`](#cc_geom-solid-curved_facets) · [`join_pieces`](#cc_geom-solid-join_pieces) · [`ray_box`](#cc_geom-solid-ray_box)

<a id="cc_geom-solid-face"></a>

### struct `Face`

```rust
pub struct Face
```

A planar polygon face with an outward normal.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `verts: Vec<DVec3>`
- `normal: DVec3`
- `smooth: bool`

  A facet of a curved surface: edges shared with neighboring smooth
  facets are not outlines (only silhouettes, see `Solid::smooth_edges`).


**Methods**

- `pub fn new(verts: Vec<DVec3>, normal: DVec3) -> Self`
- `pub fn of_polygon(verts: Vec<DVec3>) -> Option<Self>`

  A polygon with the normal of its winding (Newell's method); `None`
  when it has fewer than three points or no area.

- `pub(crate) fn basis(&self) -> (DVec3, DVec3)`

  Orthonormal in-plane basis `(u, v)`.

- `pub fn triangulate(&self) -> Vec<[usize; 3]>`

  Triangles as index triples into `verts`.

- `pub fn centroid(&self) -> DVec3`
- `pub fn area(&self) -> f64`

  Area of the planar polygon.


<a id="cc_geom-solid-smooth_cos"></a>

### const `SMOOTH_COS`

```rust
pub(crate) const SMOOTH_COS: f64
```

Smooth facets meeting at less than this angle (cosine) read as one surface.

<a id="cc_geom-solid-solid"></a>

### struct `Solid`

```rust
pub struct Solid
```

Boundary representation of one element (or a part of one).

**Traits:** `Debug`, `Clone`

**Fields**

- `element: ElementId`
- `category: Category`
- `color: [u8; 3]`
- `transparency: f64`

  0 (opaque) to 1 (invisible), from the material.

- `faces: Vec<Face>`
- `secondary: bool`

  A part the element carries that is not its body (a roof's framing):
  drawn, but left out of its volume, joins and exported body.

- `detail: cc_core::component::DetailLevels`

  The detail levels of the views that draw it (a component's piece).

- `appearance: [u8; 3]`

  The material's appearance color and surface pattern (the textures style).

- `surface: cc_core::PatternFill`
- `material: Option<String>`

  The material the solid is made of (its texture in the textures style).

- `painted: std::collections::BTreeMap<usize, Look>`

  Faces painted with another material, by face index (see `crate::paint`).

- `joined: Vec<Face>`

  Faces of the pieces this one runs on into (see `join_pieces`). They
  are not its own and no view draws them, but they hide the edges it
  shares with them, and shade and make silhouettes with its facets, as
  its own faces do.

- `ribbed: bool`

  A ribbed surface (a corrugated conduit): the creases between its
  smooth facets shade but draw no lines, so it does not turn black from afar.


**Methods**

- `pub fn add_part(&mut self, part: &ComponentPart)` *(in `cc_geom::component`)*

  Append the faces of a component piece (a prism's built from its
  footprint), the facets of its curved surfaces smooth: as the piece
  says (see `resolve_instance`), else found here.

- `pub fn new(element: ElementId, category: Category, color: [u8; 3]) -> Self`
- `pub fn inner_faces(&self) -> Vec<bool>`

  Which faces lie against the face of a joined piece (see
  `join_pieces`): they are inside the body the pieces make, so a view
  has nothing of them to draw.

- `pub fn of_material(element: ElementId, category: Category, project: &cc_core::Project, name: &str) -> Self`

  An empty solid colored and made transparent like material `name`.

- `pub fn set_appearance(&mut self, project: &cc_core::Project, name: &str)`

  Take the appearance color and surface pattern of material `name`
  (what the textures style shows).

- `pub fn look(&self) -> Look`

  How the solid's own material shows (its faces that are not painted).

- `pub fn paint_of(&self, face: usize) -> Option<&Look>`

  The paint of face `face`, if it is painted.

- `pub fn raycast_face(&self, ray: Ray) -> Option<(f64, usize)>`

  The nearest face along `ray`: its distance and index.

- `pub fn bounds(&self) -> Option<(DVec3, DVec3)>`
- `pub fn volume(&self) -> f64`

  Volume via the divergence theorem (faces must be closed and outward).

- `pub fn feature_edges(&self) -> Vec<Vec<(DVec3, DVec3)>>`

  Visible outline edges grouped by face: the parts of each face boundary
  not shared with a coplanar neighbor face (so split faces read as one),
  of the solid or of the pieces it is joined to (`Self::joined`).

- `pub fn vertex_normals(&self) -> Vec<Vec<DVec3>>`

  The shading normal at each vertex of each face: a flat face's own
  normal, and on a smooth facet the average of the normals of the
  smooth facets meeting at that point (those that read as one surface
  with it), each weighted by its angle there, so a curved surface
  shades without steps however its facets were split.

- `pub fn facet_shifts(&self) -> Vec<[f64; 2]>`

  What to add to the plane coordinates of each face (see `plane_axes`)
  so they run on from one facet of a curved surface to the next: every
  facet has its own axes, so without it patterns and textures would
  start again at each one. Facets are reached from the first of their
  surface across shared edges and agree with the facet they were reached
  from at the middle of that edge (exactly along it when it runs up the
  surface, as on an arc wall); a surface that closes on itself keeps one
  seam.

- `pub fn smooth_neighbors(&self) -> Vec<Vec<(usize, DVec3)>>`

  Per face, the smooth facets that read as one surface with it across a
  shared edge, each with that edge's midpoint (none for a flat face).

- `pub fn smooth_edges(&self) -> Vec<Vec<(DVec3, DVec3, DVec3)>>`

  Edges between smooth facets (hidden by `Self::feature_edges`), per
  face, with the neighbor's normal: a view draws one as a silhouette
  where the face is seen and its neighbor is not.

- `pub fn raycast(&self, ray: Ray) -> Option<f64>`

  Nearest hit distance along `ray`, if any.

- `pub fn raycast_within(&self, ray: Ray, limit: f64) -> Option<f64>`

  Like `Self::raycast`, for a caller that already has a hit at
  `limit`: faces whose boxes the ray meets beyond it are skipped (a
  result beyond `limit` is not then the nearest).

- `pub fn shear(&mut self, base_z: f64, lean: DVec2)`

  Append planar polygons, each with the normal of its winding (Newell's
  method); degenerate polygons are dropped.
  Shears the solid in plan: each point moves `lean * (z - base_z)`
  (a slanted wall's lean, see `cc_core::wall_slant`). Planes stay
  planes and the volume is kept; normals are carried by the inverse
  transpose of the shear.

- `pub fn slide(&mut self, to: impl Fn(DVec3) -> DVec3)`

  Moves each point of the solid to where `to` puts it; the faces that
  change take the normal of their new plane, on the side they faced. The caller keeps the
  faces flat (see `crate::WallGeom::to_solid`).

- `pub fn add_polygons(&mut self, polygons: impl IntoIterator<Item = Vec<DVec3>>)`
- `pub fn smooth_curved(&mut self, from: usize)`

  Mark smooth the facets of curved surfaces among the faces from index
  `from` on (see `curved_facets`), for solids whose builder does not
  know which they are (component pieces, imported meshes).

- `pub fn add_box(&mut self, origin: DVec2, u: DVec2, v: DVec2, u0: f64, u1: f64, v0: f64, v1: f64, z0: f64, z1: f64)`

  Append an axis-aligned (in the local frame) box.
  `origin` is the frame origin, `u`/`v` horizontal unit axes, Z is up.

- `pub fn add_prism_with_holes(&mut self, footprint: &[DVec2], holes: &[Vec<DVec2>], bottom: impl Fn(DVec2) -> f64, top: impl Fn(DVec2) -> f64)`

  Append a prism like `Self::add_prism` with openings: `holes` are
  outlines inside `footprint` (either winding).
  Faces are pushed caps first (top and bottom triangles), then one side
  per edge, last: the edges of `polygon::ccw(footprint)`, then those of
  each hole of three points or more, in the given order, as
  `polygon::ccw(hole)` reversed (clockwise). Without holes it is
  `Self::add_prism`. `section::add_column_body` relies on this order.

- `pub fn add_prism(&mut self, footprint: &[DVec2], bottom: impl Fn(DVec2) -> f64, top: impl Fn(DVec2) -> f64)`

  Append a prism between two copies of a polygon: `bottom(p)`/`top(p)` give
  the z of each footprint vertex (planar surfaces only).
  Faces are pushed top, bottom, then one side per edge, last, in the
  order of the footprint wound counter-clockwise (`polygon::ccw`).


<a id="cc_geom-solid-plane_axes"></a>

### fn `plane_axes`

```rust
pub fn plane_axes(n: DVec3) -> (DVec3, DVec3)
```

The axes a texture is laid along on a face with normal `n`: plan X and Y
on faces turned up or down, else level across the face (to the right,
seen from outside) and up its slope. A point's plane coordinates are its
dot products with them, in meters (see `Solid::facet_shifts`).

<a id="cc_geom-solid-look"></a>

### struct `Look`

```rust
pub struct Look
```

How a material shows on a face: shading color, appearance color, surface
pattern and transparency, and the material's name (for its texture).

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `material: Option<String>`
- `color: [u8; 3]`
- `appearance: [u8; 3]`
- `surface: cc_core::PatternFill`
- `transparency: f64`

**Methods**

- `pub fn of(project: &cc_core::Project, name: &str) -> Option<Self>`

  The look of material `name`; `None` when the project has no such material.


<a id="cc_geom-solid-ray"></a>

### struct `Ray`

```rust
pub struct Ray
```

**Traits:** `Debug`, `Clone`, `Copy`

**Fields**

- `origin: DVec3`
- `dir: DVec3`

<a id="cc_geom-solid-curved_facets"></a>

### fn `curved_facets`

```rust
pub fn curved_facets(polygons: &[Vec<DVec3>]) -> Vec<bool>
```

Which of `polygons` (the faces of one closed piece, such as a component
piece) are facets of curved surfaces (see `Solid::smooth_curved`), one
flag per polygon; degenerate polygons are not.

<a id="cc_geom-solid-join_pieces"></a>

### fn `join_pieces`

```rust
pub fn join_pieces(solids: &mut [Solid])
```

Let the pieces that are slices of one curved body read as that body.
Pieces of one element, alike in material and detail levels, that lie
against each other on a whole face (the same points, turned against each
other) are joined when the body they make bends at one of those seams:
faces of the two pieces meet along it at less than the angle of
`SMOOTH_COS` without lying in one plane, as the slices of an oval lid
do. Every piece reached over such seams from a bent one is joined too
(the straight stretches of the body). Pieces that only stand side by
side (boards, doors, tiles) meet in one plane everywhere and keep the
lines between them.
Joined pieces keep their own faces. Each gets in `Solid::joined` the
faces of its neighbors at the seams, so no view draws the seams, and the
faces that bend there become smooth.

<a id="cc_geom-solid-ray_box"></a>

### fn `ray_box`

```rust
pub(crate) fn ray_box(ray: Ray, lo: DVec3, hi: DVec3) -> Option<f64>
```

Distance along `ray` at which it enters the box `lo`-`hi` (grown by a
small margin; 0 from inside), if it meets the box ahead.

<a id="mod-cc_geom-stair"></a>

## `cc_geom::stair`

<sub>`crates/cc_geom/src/stair.rs`</sub>

Stair geometry: the treads, landings and winders of a stair element laid
out from its shape, the solids of its construction (solid, cast in place,
assembled) and the paths its railings follow.
Shapes are built in a local frame `(a, b)`: `a` along the first flight
from the foot of the first riser, `b` across it towards the side the stair
turns to; a stair turning right is the mirror image.

**Items:** [`StepKind`](#cc_geom-stair-stepkind) · [`StairStep`](#cc_geom-stair-stairstep) · [`Flight`](#cc_geom-stair-flight) · [`StairLanding`](#cc_geom-stair-stairlanding) · [`LandingRect`](#cc_geom-stair-landingrect) · [`Spiral`](#cc_geom-stair-spiral) · [`StairGeom`](#cc_geom-stair-stairgeom) · [`Pieces`](#cc_geom-stair-pieces) · [`add_wedge`](#cc_geom-stair-add_wedge) · [`stair_geom`](#cc_geom-stair-stair_geom) · [`layout_stair`](#cc_geom-stair-layout_stair) · [`railing_path`](#cc_geom-stair-railing_path) · [`railing_length`](#cc_geom-stair-railing_length) · [`add_railing`](#cc_geom-stair-add_railing) · [`railing_pieces`](#cc_geom-stair-railing_pieces)

<a id="cc_geom-stair-stepkind"></a>

### enum `StepKind`

```rust
pub enum StepKind
```

What a stair step is.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Tread`
- `Winder`

  A tapered tread turning a corner (winders, spiral treads).

- `Landing`

<a id="cc_geom-stair-stairstep"></a>

### struct `StairStep`

```rust
pub struct StairStep
```

One walking surface of a stair: a tread, winder or landing.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `outline: Vec<DVec2>`

  Plan outline (world).

- `along: Vec<f64>`

  Position of each outline vertex from the front of the step (0) to its
  back (1), along the way up: the pitch of soffits and stringers.

- `front: [DVec2; 2]`

  Front edge (the riser line), in plan.

- `z: f64`

  Elevation of the walking surface.

- `kind: StepKind`

<a id="cc_geom-stair-flight"></a>

### struct `Flight`

```rust
pub struct Flight
```

A straight flight: its treads go up along `dir` from `origin` (the
middle of its first riser).

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `origin: DVec2`
- `dir: DVec2`
- `left: DVec2`

  Unit vector to the left of `dir`.

- `treads: usize`
- `z0: f64`

  Elevation of the first tread and of the floor under its riser.

- `floor: f64`
- `landing_ahead: f64`

  Depth of the landing its last riser rises to (0: it ends on the floor above).


<a id="cc_geom-stair-stairlanding"></a>

### struct `StairLanding`

```rust
pub struct StairLanding
```

The frame of a landing: its center, the unit vectors along the flight
arriving at it and across it (to the side the stair turns to), its half
sizes along them and the center lines of the flights it joins. Landing
coordinates `(x, y)` are along and across from the center.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `center: DVec2`
- `along: DVec2`
- `across: DVec2`
- `half: DVec2`

  Half its depth along and of its width across.

- `z: f64`

  Elevation of its walking surface.

- `arrive: f64`

  Offset across of the arriving flight's center line.

- `leave: DVec2`

  Direction of the leaving flight in landing coordinates, and the
  offset of its center line (across when it goes along, else along).

- `leave_at: f64`

**Methods**

- `pub fn point(&self, p: DVec2) -> DVec2`

  World point of landing coordinates `p`.

- `pub fn outline(&self, [x0, x1, y0, y1]: LandingRect) -> Vec<DVec2>`

  World plan outline of a rectangle in landing coordinates.

- `pub fn beams(&self, stringers: Stringers, beams: LandingBeams, width: f64) -> Vec<LandingRect>`

  Plan rectangles (landing coordinates) of the beams under it, `width`
  wide: a frame round the edge for side stringers, the stringers'
  lines carried across it (as `beams` says) for a central one. Beams
  that cross are split at the one carried through, so none overlap.

- `pub fn post_spots(&self, stringers: Stringers, beams: LandingBeams) -> Vec<(PostAt, DVec2)>`

  Where posts can stand under it, on its edge (landing coordinates):
  the corners of a frame, the ends of a central stringer's beams.

- `pub fn post_outline(&self, spot: DVec2, width: f64) -> Vec<DVec2>`

  Plan outline of a square post `width` wide at `spot` on its edge,
  pushed in so it stands under the landing.


<a id="cc_geom-stair-landingrect"></a>

### type alias `LandingRect`

```rust
pub type LandingRect = [f64; 4]
```

A rectangle `[x0, x1, y0, y1]` in landing coordinates.

<a id="cc_geom-stair-spiral"></a>

### struct `Spiral`

```rust
pub struct Spiral
```

A spiral stair's circle.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `center: DVec2`
- `inner: f64`
- `outer: f64`

<a id="cc_geom-stair-stairgeom"></a>

### struct `StairGeom`

```rust
pub struct StairGeom
```

Layout of a stair element.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `start: DVec2`
- `u: DVec2`

  Direction of the first flight and the perpendicular to its left.

- `v: DVec2`
- `width: f64`
- `risers: usize`
- `riser: f64`
- `tread: f64`

  Tread depth (on the walking line).

- `base: f64`
- `top: f64`
- `layout: StairLayout`
- `steps: Vec<StairStep>`
- `flights: Vec<Flight>`
- `landings: Vec<StairLanding>`

  The landings, up the stair.

- `spiral: Option<Spiral>`
- `walkline: Vec<DVec3>`

  Walking line from the foot of the stair to its top, with elevations.

- `parts: Vec<Vec<DVec2>>`

  Plan outlines of the flights and landings (for snapping).

- `check: StairCheck`

*Some fields are private.*

**Methods**

- `pub fn run(&self) -> f64`

  Plan length of the walking line.

- `pub fn number_spots(&self) -> Vec<(DVec2, i32)>`

  Where the step numbers go in plan, with each number: one in every
  tread and winder up the stair (landings are not numbered) from
  `layout.number_start`, then one on the floor the stair arrives at, a
  tread beyond its last riser. Each sits a quarter of the step's width
  to the left of its middle, walking up (to the right, or in the middle,
  when that falls outside the step), clear of the walking line's arrow.

- `pub fn railing_path(&self, side: StairSide, inset: f64) -> Vec<DVec3>`

  Path of a railing along `side`, `inset` in from the edge, at the
  height of the nosings (from the first nosing to the top).

- `pub fn add_to(&self, build: &StairBuild, solid: &mut Solid)`

  Add the stair's solids, built as `build` says.

- `pub fn pieces(&self, build: &StairBuild) -> Pieces`

  The stair's solids as closed pieces (treads, landings, stringers...), built as `build` says.

- `pub(crate) fn stringer_profiles(&self, f: &Flight, lift: f64, depth: f64, landing_depth: f64) -> Vec<Vec<(f64, f64)>>`

  Side profiles, in `(s, z)` along flight `f`, of a stringer whose top
  runs `lift` above the nosings, `depth` deep measured plumb: a band
  parallel to the pitch, cut level where it stands (the floor, or the
  underside of the landing the flight leaves, `landing_depth` below
  its top) and, where the flight rises to a landing, carried on under
  it up to the landing's underside, so it bears on the landing instead
  of touching its edge.


<a id="cc_geom-stair-pieces"></a>

### type alias `Pieces`

```rust
pub type Pieces = Vec<Vec<Vec<DVec3>>>
```

Closed solids, each a list of planar polygons wound outward.

<a id="cc_geom-stair-add_wedge"></a>

### fn `add_wedge`

```rust
pub(crate) fn add_wedge(s: &mut Pieces, outline: &[DVec2], bottom: &[f64], top: &[f64])
```

A prism over `outline` with an elevation per vertex at the bottom and the
top; uneven faces are split into triangles.

<a id="cc_geom-stair-stair_geom"></a>

### fn `stair_geom`

```rust
pub fn stair_geom(project: &Project, element: &cc_core::Element, stair: &cc_core::Stair) -> Option<StairGeom>
```

Layout of a stair element from its type, constraints and shape.

<a id="cc_geom-stair-layout_stair"></a>

### fn `layout_stair`

```rust
pub fn layout_stair(start: DVec2, u: DVec2, width: f64, base: f64, top: f64, max_riser: f64, tread: f64, rules: &StairRules, mut layout: StairLayout) -> StairGeom
```

Lay out a stair from its foot `start`, first-flight direction `u`, width
and elevations.

<a id="cc_geom-stair-railing_path"></a>

### fn `railing_path`

```rust
pub fn railing_path(project: &Project, element: &cc_core::Element, railing: &cc_core::Railing) -> Vec<DVec3>
```

Path of a railing with elevations: along its stair's or ramp's side when it has
one, else its own path at its base.

<a id="cc_geom-stair-railing_length"></a>

### fn `railing_length`

```rust
pub fn railing_length(project: &Project, element: &cc_core::Element, railing: &cc_core::Railing) -> f64
```

Length of a railing along its (sloped) path.

<a id="cc_geom-stair-add_railing"></a>

### fn `add_railing`

```rust
pub fn add_railing(project: &Project, element: &cc_core::Element, railing: &cc_core::Railing, solid: &mut Solid)
```

Add a railing's solids: a top rail its type's height above the path and
posts at the path's corners and every `post_spacing` along it.

<a id="cc_geom-stair-railing_pieces"></a>

### fn `railing_pieces`

```rust
pub fn railing_pieces(project: &Project, element: &cc_core::Element, railing: &cc_core::Railing) -> Pieces
```

The rail and posts of a railing as closed pieces.

<a id="mod-cc_geom-strip"></a>

## `cc_geom::strip`

<sub>`crates/cc_geom/src/strip.rs`</sub>

Arc strip footings: the body of a strip (a ground beam) that follows an
arc, a band between concentric arcs either side of its centerline, its
ends cut where it meets other strips. Plans draw it as short chords of
the arcs; its area and volume are exact.

**Items:** [`StripArc`](#cc_geom-strip-striparc)

<a id="cc_geom-strip-striparc"></a>

### struct `StripArc`

```rust
pub struct StripArc
```

The plan of an arc strip: `half` either side of the centerline `arc`,
in strip-local `(u, v)` (along the arc from its start, and to its left);
the left face spans `left` and the right face `right` along the arc.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `arc: Arc`
- `half: f64`
- `left: (f64, f64)`
- `right: (f64, f64)`

**Methods**

- `pub fn world(&self, u: f64, v: f64) -> DVec2`

  World plan position of strip-local `(u, v)`.

- `pub fn outline(&self) -> Vec<DVec2>`

  Plan outline, counter-clockwise: the arcs as short chords.

- `pub fn area(&self) -> f64`

  Exact plan area (the arcs as arcs).

- `pub(crate) fn add_to(&self, s: &mut Solid, z0: f64, z1: f64)`

  Add the body between `z0` and `z1` to `s`: the curved faces as smooth facets.


<a id="mod-cc_geom-strip_rebar"></a>

## `cc_geom::strip_rebar`

<sub>`crates/cc_geom/src/strip_rebar.rs`</sub>

Strip footing reinforcement: bars across the footing slab (radial in an
arc strip), bars along it (ring bars), and the bars of a beam for the
beam on top of a haunched strip (or the whole section of a plain one).
Top bars follow the top of the footing: up its slopes and flat between
the faces of its beam.

**Items:** [`StripSection`](#cc_geom-strip_rebar-stripsection) · [`strip_bars`](#cc_geom-strip_rebar-strip_bars)

<a id="cc_geom-strip_rebar-stripsection"></a>

### struct `StripSection`

```rust
pub(crate) struct StripSection
```

A strip's section as its bars see it: its width, the footing's thickness
at the beam, and the beam on top, when it has one.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `width: f64`
- `thickness: f64`
- `haunch: Option<StripHaunch>`

**Methods**

- `pub fn top(&self, v: f64) -> f64`

  Height of the top of the footing slab above its bottom, `v` across it.

- `pub fn beam_half(&self) -> f64`

  Half the width of the beam part: the beam on top, or the whole strip.


<a id="cc_geom-strip_rebar-strip_bars"></a>

### fn `strip_bars`

```rust
pub(crate) fn strip_bars(g: &BeamGeom, section: &StripSection, r: &Rebar, d: f64, other: f64, past: (f64, f64)) -> Vec<Bar>
```

The bars of the strip's own set `r` (bars `d` thick): `other` is the
largest bar of the sets of the same layer that run the other way, which
the bars along the strip lie inside. The bars along the strip run `past`
its start and end by those lengths instead of stopping the cover short.

<a id="mod-cc_geom-topography"></a>

## `cc_geom::topography`

<sub>`crates/cc_geom/src/topography.rs`</sub>

Terrain surfaces (`cc_core::topography`): a constrained Delaunay
triangulation (`spade`) of the measured points inside the boundary, with
the boundary's edges as constraints, so non-convex boundaries keep no
triangle outside. Boundary vertices take the elevation all the points
give them, those beyond the boundary too (linear over the points'
triangulation, the nearest point's beyond it). The surface closes down to a flat base into a solid; contours cut it
at multiples of an interval. The terrain's building pads then grade the
surface (`crate::pad`), in id order.

**Items:** [`MAX_CONTOURS`](#cc_geom-topography-max_contours) · [`TopoWarning`](#cc_geom-topography-topowarning) · [`TopoGeom`](#cc_geom-topography-topogeom) · [`Contour`](#cc_geom-topography-contour) · [`topo_geom`](#cc_geom-topography-topo_geom) · [`topo_geom_with_pads`](#cc_geom-topography-topo_geom_with_pads) · [`add_solid`](#cc_geom-topography-add_solid) · [`contours`](#cc_geom-topography-contours) · [`contours_of`](#cc_geom-topography-contours_of) · [`slice`](#cc_geom-topography-slice) · [`chain`](#cc_geom-topography-chain)

<a id="cc_geom-topography-max_contours"></a>

### const `MAX_CONTOURS`

```rust
pub const MAX_CONTOURS: usize
```

Most contour lines drawn for one surface: the interval doubles until fewer are left.

<a id="cc_geom-topography-topowarning"></a>

### enum `TopoWarning`

```rust
pub enum TopoWarning
```

Something about a surface the user should know (shown with the element).

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `FewPoints`

  Fewer than three points inside the boundary: the surface is flat or a plane through them.

- `Collinear`

  The points inside the boundary lie on one line.

- `BoundaryCrossing`

  Some boundary edges cross others and were left out of the surface.

- `Failed`

  The triangulation failed; the surface is flat at the level.


**Methods**

- `pub fn code(self) -> &'static str`

  A stable code (engine output and translation keys `topo-warning-<code>`).


<a id="cc_geom-topography-topogeom"></a>

### struct `TopoGeom`

```rust
pub struct TopoGeom
```

A built terrain surface, in absolute elevations.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `triangles: Vec<[DVec3; 3]>`

  Surface triangles (graded by the terrain's pads), counter-clockwise seen from above.

- `existing: Vec<[DVec3; 3]>`

  The existing ground where pads changed it.

- `boundary: Vec<DVec3>`

  The boundary, counter-clockwise, with each vertex's elevation.

- `min_z: f64`

  Lowest and highest points of the graded and existing surfaces.

- `max_z: f64`
- `base_z: f64`

  Elevation of the flat base.

- `area: f64`

  Area in plan.

- `volume: f64`

  Volume between the surface and the base.

- `warnings: Vec<TopoWarning>`

<a id="cc_geom-topography-contour"></a>

### struct `Contour`

```rust
pub struct Contour
```

A contour line: the surface cut at elevation `z`.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `z: f64`
- `major: bool`

  Every `major_every`-th contour (elevations that are multiples of the major interval).

- `points: Vec<DVec2>`

  Plan points; closed when the first and last coincide.


<a id="cc_geom-topography-topo_geom"></a>

### fn `topo_geom`

```rust
pub fn topo_geom(project: &Project, e: &Element, t: &Topography) -> Option<TopoGeom>
```

The surface of terrain `t` of element `e`, or `None` when its boundary is invalid.

<a id="cc_geom-topography-topo_geom_with_pads"></a>

### fn `topo_geom_with_pads`

```rust
pub fn topo_geom_with_pads(project: &Project, e: &Element, t: &Topography) -> Option<(TopoGeom, Vec<(ElementId, crate::pad::PadGeom)>)>
```

The surface of terrain `t` of element `e` graded by its pads, and each pad's figures.

<a id="cc_geom-topography-add_solid"></a>

### fn `add_solid`

```rust
pub fn add_solid(s: &mut Solid, g: &TopoGeom)
```

The closed solid: the surface on top, a flat base, sides along the boundary.

<a id="cc_geom-topography-contours"></a>

### fn `contours`

```rust
pub fn contours(g: &TopoGeom, interval: f64, major_every: u32, max: usize) -> Vec<Contour>
```

Contour lines of `g` every `interval` (doubled until at most `max`
remain), every `major_every`-th one a major.

<a id="cc_geom-topography-contours_of"></a>

### fn `contours_of`

```rust
pub fn contours_of(triangles: &[[DVec3; 3]], (min_z, max_z): (f64, f64), interval: f64, major_every: u32, max: usize) -> Vec<Contour>
```

Contour lines of `triangles` (elevations within `range`), as `contours`.

<a id="cc_geom-topography-slice"></a>

### fn `slice`

```rust
pub fn slice(triangles: &[[DVec3; 3]], z: f64) -> Vec<(DVec2, DVec2)>
```

Segments where the plane at `z` cuts `triangles` (vertices exactly at
`z` count as just above, so shared edges give no duplicates).

<a id="cc_geom-topography-chain"></a>

### fn `chain`

```rust
pub fn chain(segments: Vec<(DVec2, DVec2)>) -> Vec<Vec<DVec2>>
```

Join segments that share ends into polylines (bounded by the segment count).

<a id="mod-cc_geom-trench"></a>

## `cc_geom::trench`

<sub>`crates/cc_geom/src/trench.rs`</sub>

Trenches (`cc_core::trench`, issue #690): where they run, how wide and
deep they are, and their volumes, from the pipes in them and the ground
over them.
A trench is a set of straight legs. The pipes that run side by side,
near enough for their trenches to overlap, share a leg; a leg ends where
one of them does. Its bottom falls evenly from end to end, below every
pipe in it, and its sides go up to the ground.
Volumes are exact for the terrain's triangles: over a triangle the ground,
the sides and the tops of the layers are planes, so the triangle is cut
where they meet and each piece is a prism. Where two legs of one width
meet at a corner, what they share on the inside of it is what they leave
out on the outside, so the sum of the legs is the trench's; a leg that
branches off another starts at its side.

**Items:** [`TrenchWarning`](#cc_geom-trench-trenchwarning) · [`Volumes`](#cc_geom-trench-volumes) · [`Layer`](#cc_geom-trench-layer) · [`Leg`](#cc_geom-trench-leg) · [`TrenchGeom`](#cc_geom-trench-trenchgeom) · [`trench_geom`](#cc_geom-trench-trench_geom)

<a id="cc_geom-trench-trenchwarning"></a>

### enum `TrenchWarning`

```rust
pub enum TrenchWarning
```

Something about a trench the user should know.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`

**Variants**

- `OffTerrain`

  Part of it is off the terrain: it is measured to its level there.

- `Narrow`

  The bottom is narrower than its pipes and their spacing.

- `Exposed`

  Part of its pipes stands out of the ground.


**Methods**

- `pub fn code(self) -> &'static str`

  A stable code (engine output and translation keys `trench-warning-<code>`).


<a id="cc_geom-trench-volumes"></a>

### struct `Volumes`

```rust
pub struct Volumes
```

Volumes of a trench or of one leg, cubic meters.

**Traits:** `Debug`, `Clone`, `Copy`, `Default`, `PartialEq`

**Fields**

- `excavation: f64`
- `bedding: f64`
- `surround: f64`

  The selected fill beside and over the pipes, without the pipes.

- `backfill: f64`
- `pipes: f64`

  What the pipes take up.


<a id="cc_geom-trench-layer"></a>

### enum `Layer`

```rust
pub enum Layer
```

The layers of a trench, from the bottom up.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Bedding`
- `Surround`
- `Backfill`

**Methods**

- `pub fn material(self, spec: &TrenchSpec) -> &str`

  Its material in trenches of type `spec`.


<a id="cc_geom-trench-leg"></a>

### struct `Leg`

```rust
pub struct Leg
```

A straight piece of a trench. Elevations are given at its two ends.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `start: DVec2`

  Center line of the bottom, in plan.

- `end: DVec2`
- `width: f64`

  Width of the bottom.

- `bottom: [f64; 2]`
- `bedding: [f64; 2]`

  Top of the bedding and of the selected fill over it.

- `surround: [f64; 2]`
- `side_run: f64`

  Horizontal run of the sides per unit of height.

- `pipes: Vec<ElementId>`
- `volumes: Volumes`

*Some fields are private.*

**Methods**

- `pub fn length(&self) -> f64`
- `pub fn cut(&self, a: DVec2, b: DVec2) -> Vec<(Layer, Vec<DVec2>)>`

  Where the vertical plane through the plan line from `a` to `b` cuts
  the leg: each layer's polygons, as distances from `a` and elevations.


<a id="cc_geom-trench-trenchgeom"></a>

### struct `TrenchGeom`

```rust
pub struct TrenchGeom
```

A built trench.

**Traits:** `Debug`, `Clone`, `Default`, `PartialEq`

**Fields**

- `legs: Vec<Leg>`
- `length: f64`

  Length in plan of its legs.

- `width: f64`

  Greatest width of the bottom.

- `depth: f64`

  Greatest depth on the center line.

- `volumes: Volumes`
- `outline: Vec<Vec<DVec2>>`

  The edge of the trench at the ground, and of its bottom where its
  sides slope: closed rings in plan.

- `bottom_outline: Vec<Vec<DVec2>>`
- `top_z: f64`

  Elevation of its highest point at the ground.

- `warnings: Vec<TrenchWarning>`

<a id="cc_geom-trench-trench_geom"></a>

### fn `trench_geom`

```rust
pub fn trench_geom(project: &Project, e: &Element, t: &Trench, surfaces: &[&[[DVec3; 3]]]) -> Option<TrenchGeom>
```

Build trench `t` of element `e` under the terrains `surfaces`; `None`
when it has no pipe that runs in plan.

<a id="mod-cc_geom-wall"></a>

## `cc_geom::wall`

<sub>`crates/cc_geom/src/wall.rs`</sub>

**Re-exports**

- `pub use layers::{Band, Lin}`

**Items:** [`Opening`](#cc_geom-wall-opening) · [`Recess`](#cc_geom-wall-recess) · [`RECESS_MIN_BACK`](#cc_geom-wall-recess_min_back) · [`Column`](#cc_geom-wall-column) · [`WallGeom`](#cc_geom-wall-wallgeom) · [`EndPull`](#cc_geom-wall-endpull) · [`end_pull`](#cc_geom-wall-end_pull) · [`LayerGap`](#cc_geom-wall-layergap) · [`EndJoin`](#cc_geom-wall-endjoin) · [`WallLine`](#cc_geom-wall-wallline) · [`core_through`](#cc_geom-wall-core_through) · [`embedded_in`](#cc_geom-wall-embedded_in) · [`crossing`](#cc_geom-wall-crossing) · [`resolve_join`](#cc_geom-wall-resolve_join) · [`arc_band_area`](#cc_geom-wall-arc_band_area)

<a id="cc_geom-wall-opening"></a>

### struct `Opening`

```rust
pub struct Opening
```

A rectangular hole through a wall, in wall-local coordinates.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `element: ElementId`
- `u0: f64`
- `u1: f64`
- `z0: f64`
- `z1: f64`
- `plain: bool`

  A wall opening (issue #567): a plain hole with no filling, which
  stands for itself in picking by the box it empties (see
  `WallGeom::hole_solid` and `crate::ModelGeometry::pick_where`).


<a id="cc_geom-wall-recess"></a>

### struct `Recess`

```rust
pub struct Recess
```

A recess in one face of a wall (a niche): the wall is open from that
face `depth` in, between `u0` and `u1` along it and `z0` and `z1` in
height, and whole behind it. Unlike an `Opening` it does not split the
wall into columns: the wall stands there for joins, rooms and bars.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `element: ElementId`
- `u0: f64`
- `u1: f64`
- `z0: f64`
- `z1: f64`
- `side: f64`

  The face it is in: +1 the left one, -1 the right one.

- `depth: f64`

**Methods**

- `pub fn across(&self, half: f64) -> (f64, f64)`

  Offsets across a wall `half` thick of the face it opens and of its back.


<a id="cc_geom-wall-recess_min_back"></a>

### const `RECESS_MIN_BACK`

```rust
pub const RECESS_MIN_BACK: f64
```

The least a recess leaves of its wall behind it, meters.

<a id="cc_geom-wall-column"></a>

### struct `Column`

```rust
pub struct Column
```

A vertical slice of a wall between opening boundaries.
Its footprint is a quad whose left (+v) edge spans `left` and right (-v)
edge spans `right` along the wall axis; end columns may be mitered.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `left: (f64, f64)`
- `right: (f64, f64)`
- `solid: Vec<(f64, f64)>`

  Solid z-intervals (absolute elevations), bottom to top.


**Methods**

- `pub fn is_solid_at(&self, z: f64) -> bool`
- `pub fn top(&self) -> Option<f64>`

<a id="cc_geom-wall-wallgeom"></a>

### struct `WallGeom`

```rust
pub struct WallGeom
```

Resolved wall geometry: frame, joins, openings and columns.
Wall-local coordinates are `u`, the distance along the body centerline
from its start, and `v`, the distance to its left. A straight wall's
frame is `origin`, `dir` and `normal`; an arc wall's centerline is `arc`
(`dir` and `normal` are then its frame at the start), and its faces and
layer boundaries are concentric arcs; a spline wall's centerline is
`spline`, a flattened curve (see `cc_core::wall_spline`: `u` runs
along its chords), and its faces and layer boundaries are the polylines
through the offsets of its stations.

**Traits:** `Debug`, `Clone`

**Fields**

- `element: ElementId`
- `origin: DVec2`
- `dir: DVec2`
- `normal: DVec2`

  Left normal (+v).

- `length: f64`
- `half: f64`
- `base_z: f64`
- `top_z: f64`
- `start_ext: (f64, f64)`

  Axial extents `(left, right)` of the start/end faces after joins.

- `end_ext: (f64, f64)`
- `start_joined: bool`
- `end_joined: bool`
- `start_tip: Vec<DVec2>`

  Where three or more walls meet at a point and no pair runs through,
  the polygon between their mitered ends that this wall's end carries
  past its cut: wall-local `(u, v)` points in outline order (from the
  left face's corner to the right face's at the start, the other way
  at the end; both corners left out). Usually empty.

- `end_tip: Vec<DVec2>`
- `openings: Vec<Opening>`
- `recesses: Vec<Recess>`

  Recesses in its faces (niches), apart from each other and from the openings.

- `columns: Vec<Column>`
- `layers: Vec<(f64, f64, String)>`

  Layer boundaries as `(v_from, v_to, material)`, from the left face inward.

- `face_gaps: Vec<(f64, f64, f64)>`

  Stretches of a face where another wall meets it in a T, as
  `(side, u0, u1)` with side +1 for the left face and -1 for the right.

- `core: Option<(f64, f64)>`

  Offsets `(left, right)` of the core's faces, when the type has a
  structure core with other layers beside it.

- `core_ends: [Option<(f64, f64)>; 2]`

  At an end met in a T (`[start, end]`), where the core layers end
  instead: the `u` of the core's left and right faces, through the
  other wall's outer layers to its core.

- `layer_gaps: Vec<LayerGap>`

  Where the cores of walls met in a T pass through this wall's outer layers.

- `arc: Option<Arc>`

  The body centerline of an arc wall.

- `spline: Option<Shared<WallPath>>`

  The body centerline of a spline wall, flattened.

- `top_profile: Vec<(f64, f64, f64, f64)>`

  A top that follows what the wall is attached to, or its elevation
  profile's top chain: segments `(u0, u1, z0, z1)` along the
  centerline, the top running straight from `z0` to `z1` (empty: the
  flat `top_z`).

- `bottom_profile: Vec<(f64, f64, f64, f64)>`

  The bottom chain of an elevation profile, segments like
  `top_profile` (empty: the flat `base_z`).

- `profile: Option<Chains>`

  The wall's elevation profile (see `cc_core::wall_profile`) in
  absolute elevations: its body lies between the chains, from where
  they start to where they end along the centerline. `base_z` stays the
  wall's nominal base and `top_z` is the highest point of the top.

- `curtain: Option<crate::curtain::CurtainGeom>`

  The panels and mullions of a curtain wall (its body instead of layers).

- `layer_extents: Vec<Extent>`

  Each layer's own vertical extent (see `cc_core::layer_extent`), in
  the order of `layers`; empty when every layer spans the whole wall.
  With them the body is stepped across the wall (`Self::bands`).

- `slant: f64`

  A slanted wall's lean (see `cc_core::wall_slant`): how far its body
  moves along `normal` per meter above `base_z` (`tan` of the angle; 0
  upright). Everything else here describes the upright wall, which
  `Self::to_solid` shears; plans cut it where `Self::at_height` puts it.

- `end_pull: [EndPull; 2]`

  How each end (`[start, end]`) follows the wall it is joined to when
  one of the two leans (see `EndPull`); none for the other ends.


**Methods**

- `pub(crate) fn new(element: ElementId, line: WallLine, base_z: f64, top_z: f64, start: Option<EndJoin>, end: Option<EndJoin>, layers: Vec<(f64, f64, String)>) -> Self`
- `pub fn is_pulled(&self) -> bool`

  Whether an end follows the lean of a wall it is joined to (see `EndPull`).

- `pub fn lean_at(&self, z: f64) -> DVec2`

  How far a slanted wall's body has moved in plan at height `z`
  (zero for an upright wall).

- `pub fn at_height(&self, z: f64) -> std::borrow::Cow<'_, Self>`

  The wall as it stands at height `z`, for plans: a slanted wall's
  upright description moved by `Self::lean_at`, and the ends that
  follow a leaning wall where they have slid to (see `EndPull`);
  itself when upright with no such end.

- `pub fn profile_top(&self, mid: f64, u: f64) -> Option<f64>`

  The top of the profile segment that holds `mid`, carried on to `u`
  (the corners of a mitered end lie a little beyond); `None` with a
  flat top.

- `pub fn profile_bottom(&self, mid: f64, u: f64) -> Option<f64>`

  The bottom of an elevation profile at `u`, like `Self::profile_top`;
  `None` with a flat base.

- `pub(crate) fn set_elevation(&mut self, chains: Chains)`

  Follow an elevation profile (absolute elevations; call after
  `Self::set_openings`, with openings that lie inside it): the
  columns split at the points of its chains, so each one's base and top
  are single planes, their solid heights measured at their middles.

- `pub fn is_profiled(&self) -> bool`

  Whether the wall follows an elevation profile.

- `pub fn cut_columns(&self, z: f64) -> Vec<Column>`

  The columns as a level plane at `z` cuts them: with an elevation
  profile, split where its chains cross `z`, each piece's solid
  heights those at its middle, so whether it is solid at `z` holds
  across it; otherwise the columns themselves. A banded wall's are split
  where any layer's bottom or top crosses `z`, their solid heights the
  layers' union.

- `pub fn solid_at(&self, u: f64, z: f64) -> bool`

  Whether the body is solid at `z` at `u` along the centerline.

- `pub fn profile_outline(&self) -> Option<Vec<DVec2>>`

  The outline of an elevation profile in the wall's frame (`u` along
  the centerline, absolute `z`), counter-clockwise, carried on past
  its ends to the corners of mitered ends as the body is: where the
  body runs from `u0` to `u1`.

- `pub(crate) fn set_top_profile(&mut self, profile: Vec<(f64, f64, f64, f64)>)`

  Follow a top profile: the columns split where its segments meet, so
  each one's top is a single plane.

- `pub fn intervals_at(&self, c: &Column, u: f64) -> Vec<(f64, f64)>`

  The solid intervals of column `c` at `u`, its top following the
  profile (and, with an elevation profile, its base too: the lowest
  interval's bottom and the highest's top where they are the chains'
  rather than an opening's). A banded wall's are the union of its
  layers' (see `Self::layer_intervals` for one layer's).

- `pub fn is_curved(&self) -> bool`

  Whether the centerline is an arc or a spline: its faces are curved.

- `pub fn world(&self, u: f64, v: f64) -> DVec2`

  World plan position of wall-local `(u, v)`.

- `pub fn local(&self, p: DVec2) -> (f64, f64)`

  Wall-local `(u, v)` of a plan point (arc walls: along the arc, the
  distance from its start measured to the nearer side of its gap).

- `pub fn tangent(&self, u: f64) -> DVec2`

  Direction of the centerline at `u`.

- `pub fn normal_at(&self, u: f64) -> DVec2`

  Left normal of the centerline at `u`.

- `pub fn frame_at(&self, u: f64) -> (DVec2, DVec2, DVec2)`

  A straight frame `(origin, dir, normal)` matching the wall at `u`:
  `origin + dir * x + normal * y` is the wall point `(x, y)` for `x`
  near `u` (exact for straight walls; the tangent frame for arcs and splines).

- `pub fn path(&self, u0: f64, u1: f64, v: f64) -> Vec<DVec2>`

  The line `v` to the left of the centerline between `u0` and `u1`,
  as a polyline (two points for straight walls, short chords of the
  arc, the chords of a spline wall through its stations).

- `pub fn hole_face(&self, o: &Opening, v: f64) -> [DVec3; 4]`

  The corners of opening `o`'s hole on the face at `v` (`half` on the
  left face, `-half` on the right), as the wall stands (a slanted
  wall's lean applied): from the bottom at `u0` round to the top at `u0`.

- `pub fn hole_solid(&self, o: &Opening) -> Solid`

  The box opening `o` empties through the wall: its faces on both
  faces of the wall, its jambs, sill and head. Nothing is drawn with it;
  a plain wall opening, which has no solid of its own, is picked by it.

- `pub fn inner_range(&self) -> (f64, f64)`

  Range of u where both faces exist (where openings may be placed).

- `pub fn face_segments(&self, side: f64, u0: f64, u1: f64) -> Vec<(f64, f64)>`

  The parts of the face on `side` (+1 left, -1 right) between `u0` and
  `u1` that no T-joined wall covers.

- `pub fn face_segments_at(&self, side: f64, u0: f64, u1: f64, z: f64) -> Vec<(f64, f64)>`

  `Self::face_segments` of the wall cut at height `z`: also open where
  a recess in that face is cut.

- `pub fn boundary_segments(&self, v: f64, u0: f64, u1: f64) -> Vec<(f64, f64)>`

  The parts from `u0` to `u1` of the layer boundary at offset `v` that
  no joining core passes through.

- `pub fn layer_span(&self, c: &Column, i: usize, count: usize, v: f64) -> (f64, f64)`

  The ends along the wall of the layer offset `v` in column `i` (of
  `count`): the column's edges interpolated across the wall, with the
  core reaching on through a T-joined wall's outer layers at the ends.

- `pub fn layer_pieces(&self, v0: f64, v1: f64, a: (f64, f64), b: (f64, f64)) -> Vec<((f64, f64), (f64, f64))>`

  A layer strip from `v0` to `v1`, spanning `a` along the wall at `v0`
  and `b` at `v1`, split where joining cores pass through it: the
  pieces as `(a, b)` pairs.

- `pub fn outline(&self, left: (f64, f64), right: (f64, f64)) -> Vec<DVec2>`

  Plan outline, counter-clockwise, of the part of the wall whose left
  face spans `left` and right face spans `right`.

- `pub fn outline_area(&self, left: (f64, f64), right: (f64, f64)) -> f64`

  Exact plan area of `Self::outline` (arcs included; a spline wall's
  is that of its chords).

- `pub fn column_polygon(&self, c: &Column) -> Vec<DVec2>`

  Plan footprint of a column, counter-clockwise (with the tip of an
  end it reaches, see `Self::start_tip`).

- `pub fn footprint(&self) -> Vec<DVec2>`

  Full plan footprint of the wall.

- `pub fn reaches_end(&self, c: &Column, at_start: bool) -> bool`

  Whether column `c` runs to the wall's start (`at_start`) or end, cut as the wall's end is.

- `pub fn tip_polygon(&self, at_start: bool) -> Option<Vec<DVec2>>`

  The tip of the start (`at_start`) or of the end (see
  `Self::start_tip`) as a plan polygon, counter-clockwise: the end's
  cut and the tip beyond it. `None` without one.

- `pub fn column_tips(&self, c: &Column) -> Vec<Vec<DVec2>>`

  The tips of the ends column `c` reaches, as `Self::tip_polygon`s.

- `pub(crate) fn set_openings(&mut self, mut openings: Vec<Opening>)`

  Cut openings and split the wall into columns.

- `pub(crate) fn set_recesses(&mut self, recesses: Vec<Recess>)`

  Recess the faces (niches): each is kept inside the wall's faces and
  height and no deeper than leaves `RECESS_MIN_BACK` behind it; one
  that overlaps an opening or an earlier recess is left out. Call after
  `Self::set_openings`.

- `pub fn recess_area(&self, r: &Recess) -> f64`

  Exact plan area of a recess (between its face and its back).

- `pub fn recess_volume(&self, r: &Recess) -> f64`

  The volume a recess takes out of the wall.

- `pub fn recess_of(&self, element: ElementId) -> Option<&Recess>`

  The recess of `element`, if it made one.

- `pub fn recesses_at(&self, z: f64) -> impl Iterator<Item = &Recess>`

  The recesses cut by a horizontal plane at `z`.

- `pub fn volume(&self) -> f64`

  Net volume: each column's plan area times its solid height, less the
  recesses. Computed analytically because the body solid omits end caps
  at joins (and meshes arcs with chords). A banded wall's is the sum of
  its layers' (`Self::layer_volumes`). Ends that follow a leaning
  wall (see `EndPull`) add or take what they slide over.

- `pub fn pulled_volume(&self) -> f64`

  What the ends that follow a leaning wall add to the body (negative
  when they take from it): the wall's thickness times how far each end
  slides, summed over its height. The end grows the wall when it slides
  forward, the start when it slides back.

- `pub fn column_at(&self, u: f64) -> Option<&Column>`
- `pub(crate) fn facet_normal(&self, u0: f64, u1: f64, v: f64) -> DVec2`

  The left normal of the facet of the line `v` to the left of the
  centerline between `u0` and `u1`: the wall's normal at its middle (a
  chord of an arc is square to it), or the chord's own in a spline
  wall, whose chords are not.

- `pub(crate) fn steps(&self, c: &Column) -> Vec<(f64, f64)>`

  Where a column is split along the wall to mesh it, as fractions
  `(numerator, denominator)` of the way along it, from 0 to 1: its two
  ends for a straight wall, even steps of an arc, and for a spline
  wall every station of its centerline on either face (an end column's
  faces span different stretches when its end is mitered, so each
  station is taken on both).

- `pub fn to_solid(&self, color: [u8; 3]) -> Solid`

  Exterior faces of the wall body (arc faces as smooth facets). A
  banded wall's is stepped across it (see `Self::bands`).


<a id="cc_geom-wall-endpull"></a>

### struct `EndPull`

```rust
pub struct EndPull
```

How an end of a wall slides along the wall, height by height, so that it
stays on the leaning face of the wall it is joined to (issue #625): a
slanted wall pulls the ends of the walls that meet it, and its own end
slides to stay on the face of a wall it meets askew. The corner is then
closed at every height, as it is at the base, where the join is resolved.
Above their bases the two walls' faces have moved `t (z - base)` along
their normals (`t` the tangent of each lean). The end goes where both
faces still meet, which from where the wall's own lean puts it is
`other (z - other_base) - own (z - base_z)` along its direction.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Default`

**Fields**

- `other: f64`

  The other wall's lean, per meter above its base, over the cosine
  between this wall's direction and the other's normal.

- `other_base: f64`

  The heights the other wall leans over (its lean is held outside them).

- `other_top: f64`
- `own: f64`

  This wall's own lean seen across the other wall, per meter above its base.


**Methods**

- `pub fn is_none(&self) -> bool`
- `pub fn at(&self, z: f64, base_z: f64) -> f64`

  How far along the wall (toward its end) the end has slid at height
  `z`, for a wall whose base is at `base_z`.

- `pub fn over(&self, base_z: f64, top_z: f64) -> f64`

  The slide summed over the heights from `base_z` to `top_z` (an area:
  meters along the wall times meters of height). The slide runs
  straight between the heights where the other wall starts and stops
  leaning, so the sum is exact.


<a id="cc_geom-wall-end_pull"></a>

### fn `end_pull`

```rust
pub(crate) fn end_pull(walls: &[WallLine], me: usize, at_start: bool, host: Option<usize>, slants: &[f64], heights: &[(f64, f64)]) -> EndPull
```

The pull on one end of `walls[me]` (`at_start` selects it), joined there
to `host` in a T or to the walls that end at the same point: `slants` are
the walls' leans (0 upright) and `heights` their bases and tops. None
when neither wall leans, or for curved walls. Among several walls at a
junction, a leaning one that crosses this wall most squarely pulls.

<a id="cc_geom-wall-layergap"></a>

### struct `LayerGap`

```rust
pub struct LayerGap
```

Where the core of a wall met in a T runs through the outer layers of the
wall it meets (layer cleanup): those layers open between the core's faces.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `v_face: f64`

  Offsets of this wall's face and of its core's face on that side.

- `v_core: f64`
- `at_face: (f64, f64)`

  Along this wall, where the joining core's faces cross the face and
  the core's face (each sorted).

- `at_core: (f64, f64)`
- `merge: bool`

  The cores are of one material: no line between them along the core's face.


**Methods**

- `pub fn at(&self, v: f64) -> Option<(f64, f64)>`

  The opening along the wall at offset `v`; `None` outside the outer layers.


<a id="cc_geom-wall-endjoin"></a>

### struct `EndJoin`

```rust
pub(crate) struct EndJoin
```

How one end of a wall is cut by a neighbor.

**Traits:** `Debug`, `Clone`, `Default`

**Fields**

- `ray_left: f64`

  Distance along the ray (pointing into this wall) of the ray-left and ray-right faces.

- `ray_right: f64`
- `host: Option<usize>`

  For a T-join, the wall whose face this end meets.

- `junction: bool`

  At a junction of three or more ends with no pair running through
  (see `junction`): every end there is mitered against its neighbours.

- `tip: Vec<DVec2>`

  The polygon left between the mitered ends of such a junction, which
  this end carries past its cut: plan points from its ray-left face's
  corner to its ray-right face's (both left out), counter-clockwise.


<a id="cc_geom-wall-wallline"></a>

### struct `WallLine`

```rust
pub(crate) struct WallLine
```

Minimal wall description used while resolving joins.

**Traits:** `Debug`, `Clone`

**Fields**

- `start: DVec2`
- `end: DVec2`
- `half: f64`
- `join_start: bool`

  Whether each end may join (a disallowed end stays square and is ignored by neighbors).

- `join_end: bool`
- `bulge: f64`

  Bulge of the centerline (0 for a straight wall; see `cc_core::arc`).

- `drawn: [DVec2; 2]`

  The ends of the line the wall was drawn on (its location line): ends
  meet where these coincide, even when the body centerlines, shifted
  across by the location line, do not.

- `path: Option<Shared<WallPath>>`

  The flattened centerline of a spline wall (`start` and `end` are its
  ends, and there is no bulge).


**Methods**

- `pub(crate) fn arc(&self) -> Option<Arc>`

  The centerline arc, when the wall bulges and both faces keep a positive radius.


<a id="cc_geom-wall-core_through"></a>

### fn `core_through`

```rust
pub(crate) fn core_through(walls: &[WallLine], me: usize, at_start: bool, host: usize, core: (f64, f64), host_core: (f64, f64)) -> Option<((f64, f64), LayerGap)>
```

Layer cleanup at a T: the end of `walls[me]` (core faces at offsets
`core`) runs its core on through the outer layers of `walls[host]` on its
side, to the host's core (faces at `host_core`). Returns the `u` of the
core's left and right faces' ends and the host's gap (`merge` unset).

<a id="cc_geom-wall-embedded_in"></a>

### fn `embedded_in`

```rust
pub(crate) fn embedded_in(wall: &WallLine, host: &WallLine) -> Option<(f64, f64)>
```

Where a straight wall (a curtain wall) lies inside another straight
wall `host`, parallel to it and within its faces: the span `(u0, u1)`
along the host it takes up.

<a id="cc_geom-wall-crossing"></a>

### fn `crossing`

```rust
pub(crate) fn crossing(a: &WallLine, b: &WallLine) -> Option<[[(f64, f64); 2]; 2]>
```

Where two straight walls cross in plan away from their ends (an X, issue
#704): for each wall, the stretches `[left, right]` of its faces (as
`(u0, u1)` along it) inside the other's body, which open in plan so the
junction shows no line through it. `None` unless both walls run on past
each other's faces, every end clear of the other's body by more than a T
reaches (an end in or near the other wall is a T or an L, resolved at the
end), and they cross at an angle.

<a id="cc_geom-wall-resolve_join"></a>

### fn `resolve_join`

```rust
pub(crate) fn resolve_join(walls: &[WallLine], me: usize, at_start: bool) -> Option<EndJoin>
```

Resolve the join at one end of `walls[me]` (`at_start` selects the end).
Faces of arc walls are their true circles; where two faces do not cross
the end is cut along the tangent of the arc at the end instead.

<a id="cc_geom-wall-arc_band_area"></a>

### fn `arc_band_area`

```rust
pub(crate) fn arc_band_area(a: &Arc, half: f64, left: (f64, f64), right: (f64, f64)) -> f64
```

Exact plan area of the band `half` either side of the arc `a` whose left
side spans `left` and right side `right` along the arc, its ends cut
straight across.

<a id="mod-cc_geom-wall_rebar"></a>

## `cc_geom::wall_rebar`

<sub>`crates/cc_geom/src/wall_rebar.rs`</sub>

Wall reinforcement: horizontal bars (ring bars in an arc wall) and
vertical bars near each face of a wall's structure, and ties between
the faces. Bars lie `cover` inside the face of the wall's core (its
whole body when it has no layers), stop at its free ends and around its
openings (horizontal bars run to an end joined to another wall), follow
the arc of an arc wall at their own radius, and are lap spliced past the
stock length.

**Items:** [`WallSets`](#cc_geom-wall_rebar-wallsets) · [`levels`](#cc_geom-wall_rebar-levels) · [`stations`](#cc_geom-wall_rebar-stations) · [`flipped_vertical_offset`](#cc_geom-wall_rebar-flipped_vertical_offset) · [`wall_bars`](#cc_geom-wall_rebar-wall_bars)

<a id="cc_geom-wall_rebar-wallsets"></a>

### struct `WallSets`

```rust
pub(crate) struct WallSets<'a>
```

What a set needs to know of the other sets of its wall.

**Traits:** `Debug`, `Clone`, `Copy`, `Default`

**Fields**

- `other: f64`

  Largest bar of the other family (horizontal or vertical) near the
  same face: an `inner` set lies inside it.

- `horizontal: Option<(&'a Rebar, f64)>`

  The exterior face's horizontal and vertical sets with their bar
  diameters, and the interior face's cover and outer bar diameter:
  what ties are placed by.

- `vertical: Option<(&'a Rebar, f64)>`
- `interior: Option<(f64, f64)>`
- `past: (f64, f64)`

  How far horizontal bars run past the wall's start and end, where
  another wall carries on in the same line (0: they stop at the joint).


<a id="cc_geom-wall_rebar-levels"></a>

### fn `levels`

```rust
pub(crate) fn levels(zones: &[SpacingZone], height: f64, cover: f64) -> Vec<f64>
```

Heights above the base of the horizontal bars of `zones` in a wall
`height` high: the first `cover` up, each next one the spacing of the
zone it starts in further, the last at most `cover` below the top.

<a id="cc_geom-wall_rebar-stations"></a>

### fn `stations`

```rust
pub(crate) fn stations(range: (f64, f64), spacing: f64, offset: f64, cover: f64) -> Vec<f64>
```

Positions along the wall of its vertical bars: every `spacing` from
`offset` after `cover` inside the start, to `cover` inside the end.

<a id="cc_geom-wall_rebar-flipped_vertical_offset"></a>

### fn `flipped_vertical_offset`

```rust
pub fn flipped_vertical_offset(g: &WallGeom, r: &Rebar) -> Option<f64>
```

The `offset` that puts the vertical bars of set `r` (in wall `g`) where
they stand now once the wall is flipped (see `cc_core::wall_flip`): the
set then counts its stations from the other end of the same face, so
its first bar must be the last one now. `None` for other sets and for
sets with no bars. Snapped to the nanometer, so flipping twice gives
back the offset it started from (taken within one spacing).

<a id="cc_geom-wall_rebar-wall_bars"></a>

### fn `wall_bars`

```rust
pub(crate) fn wall_bars(g: &WallGeom, r: &Rebar, d: f64, sets: &WallSets) -> Vec<Bar>
```

The bars of the set `r` (bars `d` thick) in the wall `g`.

{% endraw %}
