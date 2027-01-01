# `cc_engine` API

{% raw %}
[← API reference](index.md) · Generated from the source by `cargo run -p api_doc`; edit the doc comments, not this page.

The ConstructCraft engine: every user-facing operation as a named command
that runs on a `Session` without a GUI.
A command is a struct of typed parameters (deserialized from JSON, with a
JSON Schema generated from the same type) and a `run` method. The
`catalog` lists them; `Session::execute` runs one by name. The
command line (`ccad`), the MCP server and, area by area, the desktop app
all go through this one catalog, so an operation behaves the same
wherever it is called from.
Lengths are in meters, angles in degrees, points are `[x, y]` in plan.
Edits go through `Document::edit`, so each command is one undo step.
Levels, types, views and materials can be named by id or by name;
elements by id.

## Modules

| Module | Items | Summary |
|---|---|---|
| [`cc_engine`](#mod-cc_engine) | 5 | The ConstructCraft engine: every user-facing operation as a named command that runs on a `Session` without a GUI. |
| [`cc_engine::align`](#mod-cc_engine-align) | 6 | The line Align takes of an element: the side, the line or the center nearest to where it was clicked. |
| [`cc_engine::bcf`](#mod-cc_engine-bcf) | 8 | BCF (BIM Collaboration Format) 2.1 files: issues about a model that coordination programs exchange, each a topic with a status, a description, comments and a viewpoint (a camera and the elements it is about, by IFC GlobalId). |
| [`cc_engine::commands`](#mod-cc_engine-commands) | 12 | The commands, by area. |
| [`cc_engine::commands::analytical`](#mod-cc_engine-commands-analytical) | 2 | The analytical model of the structure, for structural analysis programs. |
| [`cc_engine::commands::annotate`](#mod-cc_engine-commands-annotate) | 12 | Dimensions: place (associated with what they measure) and drive by value. |
| [`cc_engine::commands::areas`](#mod-cc_engine-commands-areas) | 8 | Area plans: area schemes, the area boundary lines and areas of a scheme, and area plans (floor plans that show a scheme's areas filled in color). |
| [`cc_engine::commands::auto_dimension`](#mod-cc_engine-commands-auto_dimension) | 3 | Dimensions placed for what is selected (issue #706): the length of walls and detail lines, whole or in segments; and dimensions changed after they are placed: their line moved, or only their text shown. |
| [`cc_engine::commands::bar_marks`](#mod-cc_engine-commands-bar_marks) | 13 | Bar marks, bending schedules, bar tags and the check of bar lengths (see `cc_core::bar_marks`, `cc_core::bar_tag`, `cc_geom::bar_marks` and `cc_views::bending`). |
| [`cc_engine::commands::bracing`](#mod-cc_engine-commands-bracing) | 4 | Parametric bracing: `bracing_create` makes a host that keeps the braces of one bay of a frame in step with its pattern, storeys and brace type. |
| [`cc_engine::commands::browser`](#mod-cc_engine-commands-browser) | 7 | Project browser organization (see `cc_core::browser`): named schemes that group the browser's views by view type, level, discipline or phase. |
| [`cc_engine::commands::buried`](#mod-cc_engine-commands-buried) | 4 | Pipes laid at a cover depth under a terrain (issue #691): each is split where the ground breaks, and laid again when the ground, or the pipe's own line, changes. |
| [`cc_engine::commands::cable_tray`](#mod-cc_engine-commands-cable_tray) | 5 | Cable trays: open rectangular runs carrying electrical circuits, joined like conduits (see `cc_core::mep`, `cc_geom::mep_net`). |
| [`cc_engine::commands::cabling`](#mod-cc_engine-commands-cabling) | 3 | Structured cabling: racks, data outlets and the horizontal cables between them. |
| [`cc_engine::commands::cad`](#mod-cc_engine-commands-cad) | 11 | Imported CAD drawings (DWG, DXF and SVG underlays, and pictures): importing a file into a 2D view and showing or hiding its layers. |
| [`cc_engine::commands::cad_explode`](#mod-cc_engine-commands-cad_explode) | 3 | Exploding an imported drawing (`cad_explode`): its visible primitives become native, editable elements of its view in one undo step. |
| [`cc_engine::commands::callout`](#mod-cc_engine-commands-callout) | 7 | Callouts and detail views (see `cc_core::callout`). |
| [`cc_engine::commands::clash`](#mod-cc_engine-commands-clash) | 10 | Clash detection (see `cc_core::clash` and `cc_geom::clash`) and BCF files (`crate::bcf`): tests of one set of categories against another, their runs, the review of what they found, and issues exchanged with coordination programs. |
| [`cc_engine::commands::component`](#mod-cc_engine-commands-component) | 18 | Editing a component's definition piece by piece: parameters, reference planes and lines, and dimensions between planes that parameters drive (see `cc_core::component_ref`). |
| [`cc_engine::commands::component_connector`](#mod-cc_engine-commands-component_connector) | 6 | Connectors of a component: the points where pipes and conduits join it (a toilet's water inlet and sewer outlet, an outlet's electrical connection), each with the kind of system it takes, a position and a diameter as expressions, and the direction runs leave it. |
| [`cc_engine::commands::component_host`](#mod-cc_engine-commands-component_host) | 5 | Components made for walls and ceilings, and what placed ones hold on to (see `cc_core::component_host`). |
| [`cc_engine::commands::component_piece`](#mod-cc_engine-commands-component_piece) | 11 | Pieces of a component drawn as sketches: an outline on the plan, front or side plane extruded along the plane's normal, revolved about an axis in it, swept along a path or blended into a second outline; solid or void. |
| [`cc_engine::commands::component_script`](#mod-cc_engine-commands-component_script) | 9 | Scripted components: writing a script piece (its declarations become the component's parameters and hotspots), reading and setting parameter values of a type or of placed elements, and moving hotspots. |
| [`cc_engine::commands::connection`](#mod-cc_engine-commands-connection) | 5 | Steel and timber connections (see `cc_core::connection`): placing them on member ends, the checks `element_set` runs on them and the values `element_get` derives. |
| [`cc_engine::commands::create`](#mod-cc_engine-commands-create) | 34 | Creating elements, with the same defaults as the drawing tools. |
| [`cc_engine::commands::curtain`](#mod-cc_engine-commands-curtain) | 7 | Curtain walls: walls of a type with a curtain grid (see `cc_core::curtain`). |
| [`cc_engine::commands::design_options`](#mod-cc_engine-commands-design_options) | 15 | Design options: option sets, their options and primary option, the option elements belong to, the option each view shows and the option being edited (see `cc_core::design_option`). |
| [`cc_engine::commands::detail`](#mod-cc_engine-commands-detail) | 6 | Detail lines: 2D lines, arcs, circles and ellipses drawn in one view (see `cc_core::detail`). |
| [`cc_engine::commands::detail_component`](#mod-cc_engine-commands-detail_component) | 7 | Detail components: reusable 2D components placed in one view (see `cc_core::detail_component`). |
| [`cc_engine::commands::devices`](#mod-cc_engine-commands-devices) | 8 | Device types the engine provides on demand: a project that has no type for a kind of device (a data outlet, a rack, an air terminal, an earth electrode…) gets the built-in one with the first device placed, in the same undo step (see `cc_core::component::device_library`). |
| [`cc_engine::commands::doors`](#mod-cc_engine-commands-doors) | 1 | Door types: swing doors of one or two leaves and French doors (glazed, from the floor), built from the definitions of `cc_core::openings`. |
| [`cc_engine::commands::edit`](#mod-cc_engine-commands-edit) | 4 | Changing element parameters (the Properties panel). |
| [`cc_engine::commands::fill_patterns`](#mod-cc_engine-commands-fill_patterns) | 13 | Fill patterns (hatches): the built-in patterns and the project's own (see `cc_core::fill_pattern`), which materials (cut and surface patterns), filled region types and view overrides use. |
| [`cc_engine::commands::finishes`](#mod-cc_engine-commands-finishes) | 21 | Room finishes catalogue, schemes and room surface assignments (see `cc_core::finish`). |
| [`cc_engine::commands::foundation`](#mod-cc_engine-commands-foundation) | 6 | Foundations: pads under columns, strips (ground beams) under walls and slabs, placed one by one or under existing columns and walls. |
| [`cc_engine::commands::framing`](#mod-cc_engine-commands-framing) | 8 | Bracing and trusses: sloped members between points in space, braces between columns and trusses laid out from a span, a height and a pattern. |
| [`cc_engine::commands::global_params`](#mod-cc_engine-commands-global_params) | 7 | Global parameters: named values of the project that drive element fields, level elevations and locked dimensions (`cc_core::global_param`). |
| [`cc_engine::commands::graph`](#mod-cc_engine-commands-graph) | 8 | Visual programming graphs (see `crate::graph`): run a `.ccgraph`, check it, list the nodes a graph can use, and see or release the elements a graph made. |
| [`cc_engine::commands::graphics`](#mod-cc_engine-commands-graphics) | 28 | View graphics: category visibility and overrides, element overrides and hiding in a view, view filters, view templates and temporary hiding and isolation. |
| [`cc_engine::commands::grid_frame`](#mod-cc_engine-commands-grid_frame) | 3 | A multi-storey grid frame: on every storey of a range of levels, columns at the grid intersections (tops attached to the level above) and beams along the grids on the upper level, plus optional secondary beams, in one undo step. |
| [`cc_engine::commands::hydraulics`](#mod-cc_engine-commands-hydraulics) | 4 | Flow, head loss and pressure in a branched pipe network (see `cc_geom::hydraulics`). |
| [`cc_engine::commands::interior`](#mod-cc_engine-commands-interior) | 5 | Interior elevations: a marker in a space closed by walls and a view of each of its faces, the four sides around it or the walls of the space (see `cc_core::interior` and `cc_views::interior`). |
| [`cc_engine::commands::io`](#mod-cc_engine-commands-io) | 17 | Files: IFC import/export, SketchUp and OBJ import, sheet PDF/SVG, view PNG/SVG/PDF, schedule CSV, component files. |
| [`cc_engine::commands::level_heads`](#mod-cc_engine-commands-level_heads) | 5 | How elevations and sections show the levels: hide a level in one view, choose which ends of its line carry a head, move a head up or down with an elbow so the heads of levels close together do not overlap. |
| [`cc_engine::commands::level_mark`](#mod-cc_engine-commands-level_mark) | 2 | Level marks: the elevation of a point written in a plan, an elevation or a section (see `cc_core::level_mark`). |
| [`cc_engine::commands::levels`](#mod-cc_engine-commands-levels) | 5 | Levels: create (with their plans, also as a storey above or below another), rename, change elevation or storey height, delete. |
| [`cc_engine::commands::lightning`](#mod-cc_engine-commands-lightning) | 7 | Lightning protection: conductors on the roof, down the walls and in the ground (an earth ring), air terminals on the roof, earth electrodes, and a coverage check of the roofs (see `cc_core::lightning`, `cc_geom::lightning`). |
| [`cc_engine::commands::line_style`](#mod-cc_engine-commands-line_style) | 6 | Line styles: the built-in styles and the project's own (see `cc_core::detail`), used by detail lines and region boundaries. |
| [`cc_engine::commands::links`](#mod-cc_engine-commands-links) | 6 | Linked models (see `cc_core::link`): other projects and IFC models shown in this one where a link places them, read from their files by the session (`Session::read_link`). |
| [`cc_engine::commands::macros`](#mod-cc_engine-commands-macros) | 4 | Macros (scripts of `crate::script`): run one whole, check one without running it, and write one in its canonical form. |
| [`cc_engine::commands::mass`](#mod-cc_engine-commands-mass) | 11 | Conceptual masses: creating them (an extrusion, or a loft to another outline) and choosing and reading their mass floors. |
| [`cc_engine::commands::materials`](#mod-cc_engine-commands-materials) | 11 | Materials: create, duplicate, rename, change, delete; the material libraries. |
| [`cc_engine::commands::mep`](#mod-cc_engine-commands-mep) | 23 | Building services: pipes and conduits, plumbing systems and electrical circuits, and what they add up to (lengths, loads, fixture units). |
| [`cc_engine::commands::modify`](#mod-cc_engine-commands-modify) | 36 | Modifying elements: delete, move, copy/array, rotate, mirror, pin, flip, joins, trim/extend, split, offset, align, end points. |
| [`cc_engine::commands::niche`](#mod-cc_engine-commands-niche) | 3 | Niches (issue #304): recesses in one face of a wall, hosted like doors and windows. |
| [`cc_engine::commands::pad`](#mod-cc_engine-commands-pad) | 5 | Building pads: flat areas graded into a terrain, with cut and fill slopes out to the existing ground (see `cc_core::pad`). |
| [`cc_engine::commands::paint`](#mod-cc_engine-commands-paint) | 4 | Painted faces: a material on one surface of an element (see `cc_core::paint` for how a paint finds its face after the model changes). |
| [`cc_engine::commands::parameters`](#mod-cc_engine-commands-parameters) | 11 | Project parameters (see `cc_core::parameter`): defining them, and the values elements and types hold for them. |
| [`cc_engine::commands::phases`](#mod-cc_engine-commands-phases) | 18 | Construction phases: the project's phases, the phases of elements (built, demolished), phase filters and the graphics of each status (see `cc_core::phase`). |
| [`cc_engine::commands::pile_rebar`](#mod-cc_engine-commands-pile_rebar) | 5 | Reinforcement of pile caps and piles: a cap's bottom bars over its piles, its top mesh, its side bars and its stirrups; a pile's bars around its section projecting into the cap, and a spiral or ties around them. |
| [`cc_engine::commands::piles`](#mod-cc_engine-commands-piles) | 12 | Piles and pile caps (see `cc_core::pile`): free piles, pile and pile cap types, caps placed one by one or under columns (their piles made with them), and tie beams between caps. |
| [`cc_engine::commands::pipe_supports`](#mod-cc_engine-commands-pipe_supports) | 5 | Supports along pipes (issue #697): a component on each pipe every so often, as far apart as its series says for its size (see `cc_core::pipe_support`). |
| [`cc_engine::commands::pipe_takeoff`](#mod-cc_engine-commands-pipe_takeoff) | 4 | The pipe takeoff (issue #696): what to buy for the pipes of the model. |
| [`cc_engine::commands::pipe_transition`](#mod-cc_engine-commands-pipe_transition) | 3 | Transitions between pipe series (issue #688): the adapters that join pipes of one series to the fittings of another, declared on the series the fittings are of (see `cc_core::Transition`). |
| [`cc_engine::commands::pipes`](#mod-cc_engine-commands-pipes) | 16 | Pipe series (see `cc_core::pipe_series`): the built-in catalog, the project's series, their files and the pipe types that are sizes of a series. |
| [`cc_engine::commands::plugin_data`](#mod-cc_engine-commands-plugin_data) | 3 | Data plugins keep in the project, per element and per project, namespaced by plugin id (see `cc_core::plugin_data`). |
| [`cc_engine::commands::profiles`](#mod-cc_engine-commands-profiles) | 12 | Structural profiles (see `cc_core::structural_profile`): the named cross-sections column and beam types are drawn and built with. |
| [`cc_engine::commands::project`](#mod-cc_engine-commands-project) | 10 | The session's project: new, open, save, information, undo, units, language. |
| [`cc_engine::commands::project_template`](#mod-cc_engine-commands-project_template) | 5 | Project templates of the user (issue #633): a project's setup kept in a file of its own (`.cctpl`, the project format) that new projects start from. |
| [`cc_engine::commands::property_line`](#mod-cc_engine-commands-property_line) | 8 | Property lines: the boundaries of lots on the site, sketched or entered as a table of courses (see `cc_core::property_line`). |
| [`cc_engine::commands::query`](#mod-cc_engine-commands-query) | 18 | Reading the model: categories, levels, types, elements, views, materials, schedules. |
| [`cc_engine::commands::ramp`](#mod-cc_engine-commands-ramp) | 6 | Ramps: creating them in any shape and checking them against the accessibility rules of their type. |
| [`cc_engine::commands::rebar`](#mod-cc_engine-commands-rebar) | 13 | Reinforcement: sets of bars in beams and columns, and copying a host's sets to others. |
| [`cc_engine::commands::region`](#mod-cc_engine-commands-region) | 7 | Filled and masking regions: 2D areas drawn in one view (see `cc_core::region`), sketched like floors (`curves`: an outline and the loops inside it as openings). |
| [`cc_engine::commands::render`](#mod-cc_engine-commands-render) | 1 | Photorealistic rendering of 3D views (path tracing, `cc_raytracing`). |
| [`cc_engine::commands::revisions`](#mod-cc_engine-commands-revisions) | 15 | Revisions and revision clouds (see `cc_core::revision`): the project's sequence of revisions, the clouds that mark a revision's changes in a view, and the revisions of each sheet. |
| [`cc_engine::commands::roof_join`](#mod-cc_engine-commands-roof_join) | 4 | Roof joins: a cross wing or bay joined to the roof it meets (see `cc_geom::roof_join`, which works out what each roof keeps). |
| [`cc_engine::commands::roofing`](#mod-cc_engine-commands-roofing) | 2 | Roof coverings and framing: checking a roof against its tiles. |
| [`cc_engine::commands::room_colors`](#mod-cc_engine-commands-room_colors) | 2 | Rooms colored by a value in floor plans, with a legend (see `cc_core::room_colors`). |
| [`cc_engine::commands::schedule`](#mod-cc_engine-commands-schedule) | 3 | Schedule definitions (see `cc_core::schedule`): the fields a schedule shows, its filters, its sorting and grouping, how each column is written and how the table looks on paper. |
| [`cc_engine::commands::section_box`](#mod-cc_engine-commands-section_box) | 2 | The section box of 3D views (see `cc_core::section_box`). |
| [`cc_engine::commands::shaft`](#mod-cc_engine-commands-shaft) | 3 | Shaft openings: vertical openings through the floors, ceilings and roofs between their base and top (see `cc_core::shaft`). |
| [`cc_engine::commands::sheets`](#mod-cc_engine-commands-sheets) | 15 | Sheets and their title blocks: paper, title block, fields and issue date of a sheet; title block components and their 2D pieces. |
| [`cc_engine::commands::site`](#mod-cc_engine-commands-site) | 4 | The site location (latitude, longitude, elevation, true north and the postal address) and the map data brought in around it (a site drawing and context masses from OpenStreetMap). |
| [`cc_engine::commands::sketch`](#mod-cc_engine-commands-sketch) | 7 | Sketched outlines: the curves of floors, ceilings, roofs and masses (see `cc_core::sketch`), given to the commands that create them as `curves`, read with `sketch_get` and drawn again with `sketch_set`. |
| [`cc_engine::commands::slab_rebar`](#mod-cc_engine-commands-slab_rebar) | 2 | Slab reinforcement: a mesh, or ring and radial bars, in the top and bottom layers of floors and foundation slabs, and trimming bars around their openings. |
| [`cc_engine::commands::stair`](#mod-cc_engine-commands-stair) | 6 | Stairs: creating them in any shape, checking their steps and adding the railings that follow them. |
| [`cc_engine::commands::steel_building`](#mod-cc_engine-commands-steel_building) | 6 | Parametric steel buildings (see `cc_core::steel_building`): the host element and the catalog types its members get by default. |
| [`cc_engine::commands::strip_rebar`](#mod-cc_engine-commands-strip_rebar) | 2 | Strip footing reinforcement: bars across and along the footing slab, and stirrups, side bars and longitudinal bars for the beam on top. |
| [`cc_engine::commands::structure`](#mod-cc_engine-commands-structure) | 11 | Structural layout from grids: columns at grid intersections and beams between the columns along grid lines or in a given order. |
| [`cc_engine::commands::structure_material`](#mod-cc_engine-commands-structure_material) | 9 | Column and beam types by structural material (concrete, steel, timber): the first type of a material, else a default made from the profile catalog (steel `W200x26,6`, timber `MLC 9x32`) or a 20 x 40 concrete rectangle, in one undo step. |
| [`cc_engine::commands::sun`](#mod-cc_engine-commands-sun) | 13 | The sun of a view (see `cc_core::sun`): its settings as commands show and take them (`view_get`, `view_set`), where it stands, the frames of a study, and the project's named presets. |
| [`cc_engine::commands::sweep`](#mod-cc_engine-commands-sweep) | 4 | Swept profiles: a profile (a closed outline held by the type) carried along a path in plan, for baseboards, crown moldings, fascias, gutters and copings. |
| [`cc_engine::commands::tags`](#mod-cc_engine-commands-tags) | 9 | Tags of elements in plans (see `cc_core::tag`): tag types, and how each floor or ceiling plan adjusts the tag of an element (moved, turned, another type, hidden, its leader). |
| [`cc_engine::commands::topography`](#mod-cc_engine-commands-topography) | 9 | Terrain: topography surfaces from measured points inside a boundary (see `cc_core::topography`). |
| [`cc_engine::commands::trench`](#mod-cc_engine-commands-trench) | 5 | Trenches along buried pipes, or along a path (issue #690): their width, layers and depth come from their type, their quantities from the pipes and the ground (see `cc_geom::trench`). |
| [`cc_engine::commands::types`](#mod-cc_engine-commands-types) | 8 | Types and components: change, duplicate, delete, create components. |
| [`cc_engine::commands::valve`](#mod-cc_engine-commands-valve) | 4 | Valves on pipes: inline accessories hosted by a pipe at a distance along its run (see `cc_core::mep::Valve`). |
| [`cc_engine::commands::view_marks`](#mod-cc_engine-commands-view_marks) | 6 | Marks of sections and elevations in plans (see `cc_core::view_mark`): view mark types, the type a section or an elevation is marked with, and where each floor plan puts the marker of an elevation. |
| [`cc_engine::commands::views`](#mod-cc_engine-commands-views) | 15 | Views and sheets: create, change, duplicate, delete, place on sheets. |
| [`cc_engine::commands::wall_draw`](#mod-cc_engine-commands-wall_draw) | 6 | Walls drawn as shapes (issue #497): the wall tool's lines, rectangles, polygons, circles, arcs, ellipses, splines and picked lines become walls joined end to end, in one undo step. |
| [`cc_engine::commands::wall_framing`](#mod-cc_engine-commands-wall_framing) | 5 | Light steel and wood framing of walls (see `cc_core::wall_framing`): the host element and the catalog types its members get by default. |
| [`cc_engine::commands::wall_opening`](#mod-cc_engine-commands-wall_opening) | 4 | Wall openings (issue #567): plain rectangular holes through a wall (a passage with no door leaf or frame), hosted like doors and windows. |
| [`cc_engine::commands::wall_profile`](#mod-cc_engine-commands-wall_profile) | 8 | Wall elevation profiles (see `cc_core::wall_profile`): the outline of a wall's face in its own elevation plane, `u` meters along its location line from its start and `z` meters above its base, so its base and top need not be level. |
| [`cc_engine::commands::wall_rebar`](#mod-cc_engine-commands-wall_rebar) | 6 | Wall reinforcement: horizontal (ring) and vertical bars near each face of a wall, and ties between the faces. |
| [`cc_engine::commands::wall_slant`](#mod-cc_engine-commands-wall_slant) | 4 | Slanted walls (see `cc_core::wall_slant`): a wall whose whole body leans by an angle from the vertical about its base. |
| [`cc_engine::commands::wall_spline`](#mod-cc_engine-commands-wall_spline) | 5 | Spline walls (see `cc_core::wall_spline`): a wall whose location line is a smooth free-form curve, a chain of cubic Bézier segments. |
| [`cc_engine::commands::zones`](#mod-cc_engine-commands-zones) | 7 | Zones of rooms (see `cc_core::zone`): named groups of rooms with a number, a color and a description, and their area and volume. |
| [`cc_engine::defaults`](#mod-cc_engine-defaults) | 11 | Defaults applied when elements are created (shared by the drawing tools). |
| [`cc_engine::dimensions`](#mod-cc_engine-dimensions) | 3 | Dimensions that follow and drive the model. |
| [`cc_engine::draco`](#mod-cc_engine-draco) | 13 | Draco mesh compression (Google's open bitstream, the glTF extension `KHR_draco_mesh_compression`) over the pure Rust `draco-core` crate: `encode` compresses a triangle mesh with positions, normals and texture coordinates, `decode` reads one back. |
| [`cc_engine::error`](#mod-cc_engine-error) | 3 |  |
| [`cc_engine::extension`](#mod-cc_engine-extension) | 9 | Commands added at run time (plugins). |
| [`cc_engine::files`](#mod-cc_engine-files) | 8 | What files the commands running may read and write (`FileAccess`), and the scope a plugin command or event handler runs in (`PluginScope`). |
| [`cc_engine::gltf`](#mod-cc_engine-gltf) | 3 | glTF 2.0 models (`.glb`, or `.gltf` with its buffers embedded as data URIs or in files next to it) as component types: each node of the scene's root, with everything below it, becomes a type of fixed mesh pieces, one per material, placed by an element at the center of its footprint and the bottom of its extent. |
| [`cc_engine::gltf_export`](#mod-cc_engine-gltf_export) | 4 | glTF 2.0 export (binary `.glb`) of what a 3D view shows, for visualization programs (real-time renderers such as Twinmotion, game engines, web viewers). |
| [`cc_engine::graph`](#mod-cc_engine-graph) | 15 | Visual programming graphs: nodes joined by wires, evaluated as a dataflow over the engine's commands. |
| [`cc_engine::graph::builtin`](#mod-cc_engine-graph-builtin) | 11 | The built-in nodes: input values, math, lists, geometry (as the JSON values commands take: points `[x, y]` and curves) and element parameters. |
| [`cc_engine::graph::eval`](#mod-cc_engine-graph-eval) | 8 | Running a graph: nodes in dataflow order, lists mapped over, the elements edit nodes create bound to their calls. |
| [`cc_engine::graph::lace`](#mod-cc_engine-graph-lace) | 4 | Lacing: a node given lists where it takes single values runs once per item, and its outputs become lists of the same shape. |
| [`cc_engine::graph::ports`](#mod-cc_engine-graph-ports) | 4 | Ports of graph nodes: their types, read from command schemas, and how deep a value runs past what a port takes (the lists a node maps over). |
| [`cc_engine::i18n`](#mod-cc_engine-i18n) | 13 | Localization: a Fluent-compatible subset (`key = value` messages with `{ $var }` placeholders). |
| [`cc_engine::import_material`](#mod-cc_engine-import_material) | 7 | Materials of imported models (SketchUp, OBJ, glTF): name, color, opacity and texture. |
| [`cc_engine::live`](#mod-cc_engine-live) | 8 | The live link between the running app and `ccad mcp`: the app listens on a local TCP port and writes the port and a random token to a discovery file in its data folder (`default_dir`); a client that can read the file (the same user) connects and asks the app to run commands in its open session, so the user sees the changes as they are made. |
| [`cc_engine::obj`](#mod-cc_engine-obj) | 6 | Wavefront OBJ models as component types: each object (`o`, or `g` in a file without objects) becomes a type of fixed mesh pieces, one per material of its `.mtl` library, placed by an element at the center of its footprint and the bottom of its extent. |
| [`cc_engine::osm`](#mod-cc_engine-osm) | 13 | OpenStreetMap data around the project site: the JSON an Overpass query returns, turned into a site drawing (buildings, streets, paths, railways, water, green areas, trees and street names, in project coordinates) and building footprints with heights for context masses; plus the answers of the address search (Nominatim) and of an elevation service. |
| [`cc_engine::reference`](#mod-cc_engine-reference) | 1 | The command reference (`docs/commands.md`), generated from the catalog so it always matches the engine: `ccad reference > docs/commands.md`. |
| [`cc_engine::refs`](#mod-cc_engine-refs) | 33 | Naming model objects in commands: levels, types, views, materials and systems by numeric id or by name; elements by id. |
| [`cc_engine::registry`](#mod-cc_engine-registry) | 4 |  |
| [`cc_engine::rvt`](#mod-cc_engine-rvt) | 2 | The Revit converter that `rvt_import` runs in a child process (feature `rvt`). |
| [`cc_engine::script`](#mod-cc_engine-script) | 20 | Scripts (macros): a list of commands with their arguments, as a JSON array of `{"command": ..., "args": {...}}` objects or one such object per line (`//` lines are comments). |
| [`cc_engine::session`](#mod-cc_engine-session) | 6 |  |
| [`cc_engine::skp`](#mod-cc_engine-skp) | 9 | SketchUp (.skp) models as component types: the geometry of each placed component or group becomes a type of fixed mesh pieces (one per material), placed by an element at the instance's position and plan rotation. |
| [`cc_engine::step`](#mod-cc_engine-step) | 5 | STEP files (ISO 10303-21, the AP203, AP214 and AP242 shapes of mechanical CAD) as one component type: the solids and surface models of the file's shape representations, placed as its assembly structure says, are tessellated within a chord tolerance and scaled from the file's length unit to meters, one mesh piece per surface color. |
| [`cc_engine::step::geom`](#mod-cc_engine-step-geom) | 8 | The curves and surfaces of STEP boundary representations, in the file's length unit: evaluation, the parameter of a point on them and how finely to sample them for a chord tolerance. |
| [`cc_engine::step::tess`](#mod-cc_engine-step-tess) | 3 | Triangles of one face of a boundary representation: its bounding loops are found in the parameters of its surface, closed where they wrap around a periodic surface, and triangulated there (constrained Delaunay) with points inside on a grid fine enough for the tolerance; each triangle then faces the way the face does. |

<a id="mod-cc_engine"></a>

## `cc_engine`

<sub>`crates/cc_engine/src/lib.rs`</sub>

**Re-exports**

- `pub use commands::mep::joined_offset_except`
- `pub use defaults::{ conduit_offset, default_roof_base, default_top, default_wall_face, device_height, drain_slope, next_number, pipe_offset, tray_offset, walls_loop, walls_loop_at, }`
- `pub use error::{EngineError, ErrorCode, Result}`
- `pub use extension::{Event, EventKind, Extension, JobInfo, ModelChange, Outcome}`
- `pub use files::{FileAccess, Grants, PluginScope, ScopeEdits}`
- `pub use refs::{Ref, category_name}`
- `pub use registry::{Command, CommandInfo, CommandKind, catalog, checks_paths, command_kind, describe}`
- `pub use session::{Job, REDRAW_DELAY, Session, new_project, new_project_with}`

**Items:** [`params_of`](#cc_engine-params_of) · [`element_params`](#cc_engine-element_params) · [`params_patch`](#cc_engine-params_patch) · [`value_patch`](#cc_engine-value_patch) · [`element_params_patch`](#cc_engine-element_params_patch)

<a id="cc_engine-params_of"></a>

### fn `params_of`

```rust
pub fn params_of<T: serde::Serialize>(value: &T) -> serde_json::Value
```

The fields of an enum value's variant as `*_get` shows them in `params`.

<a id="cc_engine-element_params"></a>

### fn `element_params`

```rust
pub fn element_params(kind: &cc_core::ElementKind) -> serde_json::Value
```

An element's `params` as `element_get` shows them (an imported drawing
without the drawing itself, which is not a parameter).

<a id="cc_engine-params_patch"></a>

### fn `params_patch`

```rust
pub fn params_patch<T>(old: &T, new: &T) -> serde_json::Value where T: serde::Serialize + serde::de::DeserializeOwned + PartialEq
```

The `params` patch a `*_set` command needs to turn the enum value `old`
(a view kind, type data) into `new`. Unlike `params_of(new)`, it also
clears the fields `new` leaves out of its JSON form (an option set back
to none, a list emptied, a flag turned off), which a merge patch would
otherwise keep.

<a id="cc_engine-value_patch"></a>

### fn `value_patch`

```rust
pub fn value_patch<T>(old: &T, new: &T) -> serde_json::Value where T: serde::Serialize + serde::de::DeserializeOwned + PartialEq
```

The merge patch that turns a whole value `old` (a struct a command takes
as a patch, such as a template's `underlay`) into `new`, clearing the
fields `new` leaves out as `params_patch` does.

<a id="cc_engine-element_params_patch"></a>

### fn `element_params_patch`

```rust
pub fn element_params_patch(old: &cc_core::ElementKind, new: &cc_core::ElementKind) -> serde_json::Value
```

`params_patch` for an element's kind, as `element_set` applies it.

<a id="mod-cc_engine-align"></a>

## `cc_engine::align`

<sub>`crates/cc_engine/src/align.rs`</sub>

The line Align takes of an element: the side, the line or the center
nearest to where it was clicked. The app previews the same line.

**Items:** [`AlignLine`](#cc_engine-align-alignline) · [`in_plan`](#cc_engine-align-in_plan) · [`moved_in_plan`](#cc_engine-align-moved_in_plan) · [`fits`](#cc_engine-align-fits) · [`slide_direction`](#cc_engine-align-slide_direction) · [`in_view`](#cc_engine-align-in_view)

<a id="cc_engine-align-alignline"></a>

### struct `AlignLine`

```rust
pub struct AlignLine
```

What Align takes of an element.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `path: Path`
- `center: bool`

  The middle of the element, not a side or a line of it.


**Methods**

- `pub fn distance(&self, p: DVec2) -> f64`

  How far `p` is from it.


<a id="cc_engine-align-in_plan"></a>

### fn `in_plan`

```rust
pub fn in_plan(project: &Project, geom: &ModelGeometry, drawing: Option<&Drawing2D>, id: ElementId, at: DVec2) -> Option<AlignLine>
```

The line of element `id` that Align uses when it is picked at `at` in
plan: a side (a wall's face, a column's side), its own line (grids,
separators, detail lines) or its center (a wall's middle, the two axes
of a column or a component, the middle of a door or window). An arc
wall or beam gives the arc of its middle or of one of its faces. With
the `drawing` of the view, the lines drawn of elements with no sides in
plan (imported drawings, regions, property lines) are taken too, and the
sides and center of a picture.

<a id="cc_engine-align-moved_in_plan"></a>

### fn `moved_in_plan`

```rust
pub fn moved_in_plan(project: &Project, geom: &ModelGeometry, drawing: Option<&Drawing2D>, id: ElementId, at: DVec2, onto: &Path) -> Option<AlignLine>
```

As `in_plan`, of the element Align moves onto the line `onto`: only
what can go onto it (`fits`), so that what is picked is what moves.

<a id="cc_engine-align-fits"></a>

### fn `fits`

```rust
pub fn fits(project: &Project, id: ElementId, line: &AlignLine, onto: &Path) -> bool
```

Whether Align can put the line `line` of element `id` onto `onto`: a
straight line onto a straight line, an arc of an arc wall or beam onto
a concentric arc. What a wall holds only slides along it, so it must
be a straight wall, the line not along it and `onto` not along it
either.

<a id="cc_engine-align-slide_direction"></a>

### fn `slide_direction`

```rust
pub fn slide_direction(project: &Project, id: ElementId) -> Option<Option<DVec2>>
```

The direction a door, window or opening slides along its wall when it is
aligned: `None` for what no wall holds, `Some(None)` when it cannot
slide (its wall is an arc or a spline, or missing).

<a id="cc_engine-align-in_view"></a>

### fn `in_view`

```rust
pub fn in_view(project: &Project, drawing: &Drawing2D, id: ElementId, at: DVec2) -> Option<AlignLine>
```

The line of element `id` that Align uses when it is picked at `at` in an
elevation or a section: a line drawn of it there, or its middle, across
or up.

<a id="mod-cc_engine-bcf"></a>

## `cc_engine::bcf`

<sub>`crates/cc_engine/src/bcf.rs`</sub>

BCF (BIM Collaboration Format) 2.1 files: issues about a model that
coordination programs exchange, each a topic with a status, a
description, comments and a viewpoint (a camera and the elements it is
about, by IFC GlobalId). `write` makes a `.bcf` (a ZIP archive with a
folder per topic) and `read` takes one apart; neither knows about the
project (see `commands::clash`).

**Items:** [`MAX_FILE`](#cc_engine-bcf-max_file) · [`MAX_TOPICS`](#cc_engine-bcf-max_topics) · [`Camera`](#cc_engine-bcf-camera) · [`Comment`](#cc_engine-bcf-comment) · [`Topic`](#cc_engine-bcf-topic) · [`guid_text`](#cc_engine-bcf-guid_text) · [`write`](#cc_engine-bcf-write) · [`read`](#cc_engine-bcf-read)

<a id="cc_engine-bcf-max_file"></a>

### const `MAX_FILE`

```rust
pub const MAX_FILE: u64
```

The largest `.bcf` file read (bytes).

<a id="cc_engine-bcf-max_topics"></a>

### const `MAX_TOPICS`

```rust
pub const MAX_TOPICS: usize
```

The most topics read from one file.

<a id="cc_engine-bcf-camera"></a>

### struct `Camera`

```rust
pub struct Camera
```

A camera looking at a topic (meters, IFC world coordinates).

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `position: DVec3`
- `direction: DVec3`
- `up: DVec3`
- `field_of_view: f64`

  Field of view in degrees (perspective).


**Methods**

- `pub fn looking_at(target: DVec3, distance: f64) -> Self`

  A camera looking down at `target` from the south-east at `distance`.


<a id="cc_engine-bcf-comment"></a>

### struct `Comment`

```rust
pub struct Comment
```

A comment of a topic.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `date: String`
- `author: String`
- `text: String`

<a id="cc_engine-bcf-topic"></a>

### struct `Topic`

```rust
pub struct Topic
```

An issue.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `guid: String`

  Its GUID (`xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`).

- `title: String`
- `status: String`

  `Open`, `In Progress`, `Closed`… (free text in BCF).

- `topic_type: String`

  `Clash`, `Issue`, `Request`… (free text in BCF).

- `description: String`
- `author: String`
- `date: String`

  ISO 8601 date and time.

- `comments: Vec<Comment>`
- `components: Vec<String>`

  The IFC GlobalIds of the elements it is about.

- `camera: Option<Camera>`

<a id="cc_engine-bcf-guid_text"></a>

### fn `guid_text`

```rust
pub fn guid_text(n: u128) -> String
```

A 128-bit id written as a GUID.

<a id="cc_engine-bcf-write"></a>

### fn `write`

```rust
pub fn write(project_id: &str, project: &str, topics: &[Topic]) -> Vec<u8>
```

A BCF 2.1 file of `topics` for the project named `project` (its id `project_id`).

<a id="cc_engine-bcf-read"></a>

### fn `read`

```rust
pub fn read(data: &[u8]) -> Result<Vec<Topic>, String>
```

The topics of a BCF file (2.0, 2.1 or 3.0), in the order of their
folders. A topic's first viewpoint gives its components and camera.

<a id="mod-cc_engine-commands"></a>

## `cc_engine::commands`

<sub>`crates/cc_engine/src/commands/mod.rs`</sub>

The commands, by area. Each is a parameter struct implementing
`crate::Command`; `crate::catalog` lists them all.

**Items:** [`edit`](#cc_engine-commands-edit) · [`check`](#cc_engine-commands-check) · [`triangles_of`](#cc_engine-commands-triangles_of) · [`add_element`](#cc_engine-commands-add_element) · [`variant`](#cc_engine-commands-variant) · [`merge`](#cc_engine-commands-merge) · [`clearing_patch`](#cc_engine-commands-clearing_patch) · [`patch_variant`](#cc_engine-commands-patch_variant) · [`from_value_strict`](#cc_engine-commands-from_value_strict) · [`patch_value`](#cc_engine-commands-patch_value) · [`created`](#cc_engine-commands-created) · [`ids_json`](#cc_engine-commands-ids_json)

<a id="cc_engine-commands-edit"></a>

### fn `edit`

```rust
pub(crate) fn edit<R>(s: &mut Session, tx: String, f: impl FnOnce(&mut EditCtx) -> Result<R>) -> Result<R>
```

Run an edit as one undo step, kept only if it succeeds and leaves a
project that needs no repair (no dangling references, no invalid numbers).

<a id="cc_engine-commands-check"></a>

### fn `check`

```rust
pub(crate) fn check(p: &Project) -> Result<()>
```

The project is consistent: repairing a copy would change nothing.

<a id="cc_engine-commands-triangles_of"></a>

### fn `triangles_of`

```rust
pub(crate) fn triangles_of(p: &Project, id: ElementId) -> Option<Vec<[glam::DVec3; 3]>>
```

The surface of terrain `id`, graded by its pads.

<a id="cc_engine-commands-add_element"></a>

### fn `add_element`

```rust
pub(crate) fn add_element(e: &mut EditCtx, level: LevelId, type_id: ElementTypeId, kind: ElementKind) -> ElementId
```

Add an element (doors and windows get the next free mark).

<a id="cc_engine-commands-variant"></a>

### fn `variant`

```rust
pub(crate) fn variant(v: Value) -> (String, Value)
```

The fields of an enum value's single variant: `{"Wall": {...}}` gives
`("Wall", {...})`; unit variants give an empty object.

<a id="cc_engine-commands-merge"></a>

### fn `merge`

```rust
pub(crate) fn merge(target: &mut Value, patch: &Value)
```

Merge patch: objects merge key by key, anything else (arrays, numbers,
`null` for an optional value) replaces. Unlike RFC 7396, `null` sets a
field to null rather than removing it (model fields are never absent).
An enum value given as another variant (`{"Round": ..}` over
`{"Rectangular": ..}`) replaces the old one.

<a id="cc_engine-commands-clearing_patch"></a>

### fn `clearing_patch`

```rust
pub(crate) fn clearing_patch(old: &Value, new: &Value, check: &dyn Fn(&Value) -> Option<bool>) -> Value
```

A merge patch from `old` to `new` (two JSON forms of one value, which
leave out empty fields): `new` itself, plus a value clearing each field
`old` has and `new` leaves out. `check` merges a whole patch into the
old value and tells whether the result is valid (`Some`) and is the new
value (`true`). Each missing field takes the first of `null`, `false`,
`[]`, `""` and `0` that keeps the patch valid, or, for an object, its
own fields cleared the same way. When that does not give `new` (a field
cannot be cleared this way), the patch is `new` as before.

<a id="cc_engine-commands-patch_variant"></a>

### fn `patch_variant`

```rust
pub(crate) fn patch_variant<T: serde::Serialize + serde::de::DeserializeOwned>(value: &T, patch: &Value) -> Result<T>
```

Apply a merge patch to the fields of an enum value (keeping its variant).

<a id="cc_engine-commands-from_value_strict"></a>

### fn `from_value_strict`

```rust
pub(crate) fn from_value_strict<T: serde::de::DeserializeOwned>(value: Value, what: &str) -> Result<T>
```

Read `value` as a `T`, refusing a field `T` does not have (at any depth)
instead of dropping it: a patch merged into a value's own fields only
adds unknown ones through the patch, so a typo or a field of another
version is reported, never silently lost.

<a id="cc_engine-commands-patch_value"></a>

### fn `patch_value`

```rust
pub(crate) fn patch_value<T: serde::Serialize + serde::de::DeserializeOwned>(value: &T, patch: &Value) -> Result<T>
```

Apply a merge patch to a whole serializable value.

<a id="cc_engine-commands-created"></a>

### fn `created`

```rust
pub(crate) fn created(s: &mut Session, id: ElementId) -> Value
```

What a created or changed element looks like now.

<a id="cc_engine-commands-ids_json"></a>

### fn `ids_json`

```rust
pub(crate) fn ids_json(ids: &[ElementId]) -> Value
```

<a id="mod-cc_engine-commands-analytical"></a>

## `cc_engine::commands::analytical`

<sub>`crates/cc_engine/src/commands/analytical.rs`</sub>

The analytical model of the structure, for structural analysis programs.

**Items:** [`AnalyticalModelGet`](#cc_engine-commands-analytical-analyticalmodelget) · [`AnalyticalExport`](#cc_engine-commands-analytical-analyticalexport)

<a id="cc_engine-commands-analytical-analyticalmodelget"></a>

### struct `AnalyticalModelGet`

```rust
pub struct AnalyticalModelGet
```

The analytical model of the structure: structural columns and beams as
members along their center lines between shared nodes. Beams framed into
columns end on the column axis, beams ending on beams end on their line,
and members are split where others connect; a column top that only beams
frame into ends on their axis. Support nodes (column bases) carry their
`base_support` (`fixed` or `pinned`, the column's) and `restraint`
(`[ux, uy, uz, rx, ry, rz]`, true where held). Each member carries its
`section`: the profile's name, `shape` and `material`, `width` and `height` (m), `area` (m²), `ix`, `iy` and `j` (m⁴),
about the section axes the document's `axes` describes.
The members of an arc beam follow its arc: each has an `arc` (`bulge`,
`center`, `radius`, `sweep` in degrees) and the arc's `length`. An arc
beam framed into a column whose axis is off its arc ends on the arc
nearest the axis, and a member of `kind` `link` (`rigid`, no section)
joins that end to the column's node. An annular-sector column's node is
its section's centroid (off its insertion point, the middle of its box).
`materials` lists the members' materials with their `modulus`,
`shear_modulus`, `poisson`, `density` and strengths (SI units, null where unknown).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `arc_segments: Option<u32>`

  Split each curved member (part of an arc beam) into this many straight
  members, between new nodes on its arc, for programs that take only
  straight members (1 to 360; default: keep the arcs).


<a id="cc_engine-commands-analytical-analyticalexport"></a>

### struct `AnalyticalExport`

```rust
pub struct AnalyticalExport
```

Write the analytical model (as `analytical_model` returns it) to a JSON file.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `path: PathBuf`

  Path of the .json file to write.

- `arc_segments: Option<u32>`

  Split each curved member (part of an arc beam) into this many straight
  members, between new nodes on its arc, for programs that take only
  straight members (1 to 360; default: keep the arcs).


<a id="mod-cc_engine-commands-annotate"></a>

## `cc_engine::commands::annotate`

<sub>`crates/cc_engine/src/commands/annotate.rs`</sub>

Dimensions: place (associated with what they measure) and drive by value.

**Items:** [`DimensionCreate`](#cc_engine-commands-annotate-dimensioncreate) · [`DimensionChainCreate`](#cc_engine-commands-annotate-dimensionchaincreate) · [`MAX_CHAIN_POINTS`](#cc_engine-commands-annotate-max_chain_points) · [`DimensionOrdinateCreate`](#cc_engine-commands-annotate-dimensionordinatecreate) · [`DimensionSetValue`](#cc_engine-commands-annotate-dimensionsetvalue) · [`DimensionLock`](#cc_engine-commands-annotate-dimensionlock) · [`LeaderArgs`](#cc_engine-commands-annotate-leaderargs) · [`TextCreate`](#cc_engine-commands-annotate-textcreate) · [`TextAddLeader`](#cc_engine-commands-annotate-textaddleader) · [`TextRemoveLeader`](#cc_engine-commands-annotate-textremoveleader) · [`TagMove`](#cc_engine-commands-annotate-tagmove) · [`MAX_TAG_OFFSET`](#cc_engine-commands-annotate-max_tag_offset)

<a id="cc_engine-commands-annotate-dimensioncreate"></a>

### struct `DimensionCreate`

```rust
pub struct DimensionCreate
```

Place a dimension in a 2D view (points in the view's drawing coordinates:
plan X/Y in plans; horizontal position and height in elevations and
sections). Its ends follow the elements (or level lines) their points
lie on, so it keeps measuring them. Aligned dimensions measure from `a`
to `b`, linear ones along a horizontal or vertical `direction`, ordinate
ones from the origin `a` to `b` along that direction (a running
dimension; see `dimension_ordinate_create`), angular ones the angle at
`vertex` between the rays through `a` and `b`, radial and diameter ones
the arc centered at `a` through `b`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `view: Ref`

  View id or name.

- `a: Point`

  First point (center for radial and diameter).

- `b: Point`

  Second point (a point on the arc for radial and diameter).

- `kind: Option<String>`

  `aligned` (default), `linear`, `ordinate`, `angular`, `radial` or `diameter`.

- `offset: Option<f64>`

  Distance of the dimension line from `a` (left of a→b positive), or the arc radius for angular ones (default 1).

- `vertex: Option<Point>`

  Vertex of an angular dimension.

- `direction: Option<String>`

  Linear and ordinate dimensions: `horizontal` or `vertical` (default: the larger extent).

- `type_ref: Option<Ref>`

  Dimension type id or name (default: the default dimension type).


<a id="cc_engine-commands-annotate-dimensionchaincreate"></a>

### struct `DimensionChainCreate`

```rust
pub struct DimensionChainCreate
```

Place a chain of dimensions on one dimension line (continuous
dimensioning): one dimension from each point to the next, all measured
along the same direction and drawn on the same line, in one undo step.
Points are in the view's drawing coordinates, as for `dimension_create`,
and each end follows the element (or level line) it lies on. In an
aligned chain, segments along the direction are aligned dimensions and
the others measure along that direction.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `view: Ref`

  View id or name.

- `points: Vec<Point>`

  The measured points in order (at least 2, at most 500).

- `kind: Option<String>`

  `aligned` (default: along the first two points) or `linear` (horizontal or vertical).

- `offset: Option<f64>`

  Distance of the dimension line from the first point, positive to the left of the direction (default 1).

- `direction: Option<String>`

  Linear chains: `horizontal` or `vertical` (default: the larger extent of the first two points).

- `angle: Option<f64>`

  Direction to measure along, degrees counter-clockwise from the X axis (overrides `direction` and the
  direction of the first two points).

- `type_ref: Option<Ref>`

  Dimension type id or name (default: the default dimension type).


<a id="cc_engine-commands-annotate-max_chain_points"></a>

### const `MAX_CHAIN_POINTS`

```rust
pub(crate) const MAX_CHAIN_POINTS: usize
```

Most points of a dimension chain.

<a id="cc_engine-commands-annotate-dimensionordinatecreate"></a>

### struct `DimensionOrdinateCreate`

```rust
pub struct DimensionOrdinateCreate
```

Place running (ordinate) dimensions on one dimension line: one dimension
from the origin (the first point) to each other point, measured along
the same direction, each showing its running total from the origin, in
one undo step. Points are in the view's drawing coordinates, as for
`dimension_create`, and each end follows the element (or level line) it
lies on, so the totals follow the model; giving one a new value with
`dimension_set_value` moves what its point measures, keeping the origin.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `view: Ref`

  View id or name.

- `points: Vec<Point>`

  The origin, then the measured points (at least 2 in all, at most 500).

- `offset: Option<f64>`

  Distance of the dimension line from the origin, positive to the left of the direction (default 1).

- `direction: Option<String>`

  `horizontal` or `vertical` (default: along the origin and the second point).

- `angle: Option<f64>`

  Direction to measure along, degrees counter-clockwise from the X axis (overrides `direction`).

- `type_ref: Option<Ref>`

  Dimension type id or name (default: the default dimension type).


<a id="cc_engine-commands-annotate-dimensionsetvalue"></a>

### struct `DimensionSetValue`

```rust
pub struct DimensionSetValue
```

Give a dimension a new value (meters; degrees for angular dimensions):
in plans what its moving end measures moves or stretches; between level
lines in elevations and sections the upper level moves. Radial and
diameter dimensions are read-only.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Dimension element id.

- `value: f64`

  New value: meters, or degrees for angular dimensions.


<a id="cc_engine-commands-annotate-dimensionlock"></a>

### struct `DimensionLock`

```rust
pub struct DimensionLock
```

Lock or unlock dimensions (#447). A locked dimension keeps its value:
moving the element at one of its ends moves the element at the other
along it, in the same undo step (and so on along a chain of locked
dimensions); an edit that would still change it, such as moving both
ends apart or one end of a dimension whose other element is pinned, is
refused. Only linear and aligned dimensions in plans whose two ends
follow elements can be locked; `dimension_set_value` gives a locked
dimension its new value. One undo step.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `ids: Vec<u64>`

  Dimension element ids.

- `locked: bool`

  Lock (`true`, the default) or unlock (`false`).


<a id="cc_engine-commands-annotate-leaderargs"></a>

### struct `LeaderArgs`

```rust
pub struct LeaderArgs
```

A leader of a new text note.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Clone`, `Default`

**Fields**

- `end: Point`

  The point the leader points at, where its symbol is drawn.

- `elbow: Option<Point>`

  A bend point that splits the leader in two segments (text → elbow → end).

- `symbol: Option<String>`

  End symbol: `Arrow`, `OpenArrow`, `Triangle`, `Dot`, `Circle`, `Square`, `FilledSquare`, `Tick`
  or `None` (default: the text type's symbol).


<a id="cc_engine-commands-annotate-textcreate"></a>

### struct `TextCreate`

```rust
pub struct TextCreate
```

Place a text note in a 2D view (points in the view's drawing coordinates,
as for dimensions). Without `width` it is single-line text (only line
breaks in `text` break it); with `width` (paper millimeters) it is
multiline text wrapped to that width. Leaders point from the text to
what it describes, each with one segment or two (with an `elbow`).
The text's color is its type's (`type_set` `params.color`).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `view: Ref`

  View id or name.

- `position: Point`

  Top left corner of the text.

- `text: String`

  The text; a line break starts a new line.

- `width: Option<f64>`

  Wrapping width in paper millimeters (multiline text).

- `rotation: Option<f64>`

  Rotation in degrees counter-clockwise.

- `type_ref: Option<Ref>`

  Text type id or name (default: the default text type).

- `leaders: Vec<LeaderArgs>`

  Leaders from the text.


<a id="cc_engine-commands-annotate-textaddleader"></a>

### struct `TextAddLeader`

```rust
pub struct TextAddLeader
```

Add a leader to a text note.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `id: u64`

  Text element id.

- `leader: LeaderArgs`

<a id="cc_engine-commands-annotate-textremoveleader"></a>

### struct `TextRemoveLeader`

```rust
pub struct TextRemoveLeader
```

Remove a leader from a text note.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Text element id.

- `index: usize`

  Index of the leader (from 0, as in `params.leaders`).


<a id="cc_engine-commands-annotate-tagmove"></a>

### struct `TagMove`

```rust
pub struct TagMove
```

Move the tag of an element in a plan (the tag of a door, window, beam,
column or footing): by `delta` from where it is, to `offset` from its
default spot, or back there with `reset`. A tag moved away from its
element gets a leader to it. Each plan keeps its own tag positions.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `view: Ref`

  Plan id or name.

- `id: u64`

  Id of the element the tag names.

- `delta: Option<Point>`

  Move by `[dx, dy]` meters in plan.

- `offset: Option<Point>`

  Place the tag `[dx, dy]` meters from its default spot.

- `reset: bool`

  Put the tag back in its default spot.


<a id="cc_engine-commands-annotate-max_tag_offset"></a>

### const `MAX_TAG_OFFSET`

```rust
pub(crate) const MAX_TAG_OFFSET: f64
```

Farthest a tag may be moved from its default spot, meters.

<a id="mod-cc_engine-commands-areas"></a>

## `cc_engine::commands::areas`

<sub>`crates/cc_engine/src/commands/areas.rs`</sub>

Area plans: area schemes, the area boundary lines and areas of a
scheme, and area plans (floor plans that show a scheme's areas filled in
color). See `cc_core::area`.

**Items:** [`scheme`](#cc_engine-commands-areas-scheme) · [`AreaSchemesList`](#cc_engine-commands-areas-areaschemeslist) · [`AreaSchemeCreate`](#cc_engine-commands-areas-areaschemecreate) · [`AreaSchemeSet`](#cc_engine-commands-areas-areaschemeset) · [`AreaSchemeDelete`](#cc_engine-commands-areas-areaschemedelete) · [`AreaPlanCreate`](#cc_engine-commands-areas-areaplancreate) · [`AreaBoundaryCreate`](#cc_engine-commands-areas-areaboundarycreate) · [`AreaCreate`](#cc_engine-commands-areas-areacreate)

<a id="cc_engine-commands-areas-scheme"></a>

### fn `scheme`

```rust
pub fn scheme(p: &Project, r: &Ref) -> Result<AreaSchemeId>
```

The area scheme `r` names (id or name).

<a id="cc_engine-commands-areas-areaschemeslist"></a>

### struct `AreaSchemesList`

```rust
pub struct AreaSchemesList
```

The project's area schemes: id, name, description, and how many areas,
boundary lines and area plans each has.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="cc_engine-commands-areas-areaschemecreate"></a>

### struct `AreaSchemeCreate`

```rust
pub struct AreaSchemeCreate
```

Add an area scheme: a way of measuring areas (gross, rentable, usable,
by a code's rules…) with its own boundary lines, areas and area plans.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: String`

  Its name, unique in the project.

- `description: String`

  What it measures.


<a id="cc_engine-commands-areas-areaschemeset"></a>

### struct `AreaSchemeSet`

```rust
pub struct AreaSchemeSet
```

Rename an area scheme or change its description.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `scheme: Ref`

  The scheme: id or name.

- `name: Option<String>`

  A new name, unique in the project.

- `description: Option<String>`

  A new description.


<a id="cc_engine-commands-areas-areaschemedelete"></a>

### struct `AreaSchemeDelete`

```rust
pub struct AreaSchemeDelete
```

Delete an area scheme with its areas, boundary lines and area plans.
Returns how many of each went.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `scheme: Ref`

  The scheme: id or name.


<a id="cc_engine-commands-areas-areaplancreate"></a>

### struct `AreaPlanCreate`

```rust
pub struct AreaPlanCreate
```

Make an area plan of a level: a floor plan that shows the areas and
boundary lines of an area scheme, the areas filled in color with their
name and area. A project with no area scheme gets the default ones
(gross building and rentable). With `from_walls` (the default) and no
boundary line of the scheme on the level yet, lines are drawn along the
outside of the level's walls, and one area is placed inside them.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `scheme: Option<Ref>`

  The area scheme: id or name (default: the first).

- `name: Option<String>`

  The view's name (default: the scheme's and the level's).

- `from_walls: bool`

  Draw boundary lines along the outside of the level's walls when the
  scheme has none there yet.


<a id="cc_engine-commands-areas-areaboundarycreate"></a>

### struct `AreaBoundaryCreate`

```rust
pub struct AreaBoundaryCreate
```

Draw an area boundary line from `start` to `end` on a level, in an area
scheme: the areas of the scheme on either side stop at it. Walls do not
bound areas; only these lines do.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `start: Point`

  Start point.

- `end: Point`

  End point.

- `scheme: Ref`

  The area scheme: id or name.

- `level: Option<Ref>`

  Level id or name (default: the lowest level).


<a id="cc_engine-commands-areas-areacreate"></a>

### struct `AreaCreate`

```rust
pub struct AreaCreate
```

Place an area of a scheme at a point its boundary lines enclose on a
level, with a name and a number (default: the next free number of the
scheme).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `point: Point`

  A point inside the area.

- `scheme: Ref`

  The area scheme: id or name.

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `name: Option<String>`

  Default: the area default name.

- `number: Option<String>`

  Default: the next free number among the scheme's areas.


<a id="mod-cc_engine-commands-auto_dimension"></a>

## `cc_engine::commands::auto_dimension`

<sub>`crates/cc_engine/src/commands/auto_dimension.rs`</sub>

Dimensions placed for what is selected (issue #706): the length of walls
and detail lines, whole or in segments; and dimensions changed after they
are placed: their line moved, or only their text shown.

**Items:** [`DimensionAuto`](#cc_engine-commands-auto_dimension-dimensionauto) · [`DimensionLineMove`](#cc_engine-commands-auto_dimension-dimensionlinemove) · [`DimensionTextOnly`](#cc_engine-commands-auto_dimension-dimensiontextonly)

<a id="cc_engine-commands-auto_dimension-dimensionauto"></a>

### struct `DimensionAuto`

```rust
pub struct DimensionAuto
```

Dimension walls and detail lines without picking points: each element
gets its whole length as one dimension, or a chain of dimensions with
`segments`. The segments of a wall (in a plan) are its stretches between
the doors, windows, niches and wall openings the view shows and the width
of each of them; those of a detail line run between its crossings with the other detail lines
of its view. Walls are measured on the face the dimension line is beside,
corner to corner, and the dimensions follow the walls and openings as
hand-placed ones do. Only straight walls and lines have them. One undo step.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `ids: Vec<u64>`

  Wall and detail line ids.

- `view: Option<Ref>`

  Plan (id or name) the dimensions of walls go in; detail lines are dimensioned in their own view.

- `segments: bool`

  A chain along the segments instead of the whole length (default false).

- `offset: Option<f64>`

  Distance of the dimension line from the wall's face or the line, positive to the left of its direction
  (a wall's exterior side) and negative to the right (default: 10 mm on paper at the view's scale).

- `type_ref: Option<Ref>`

  Dimension type id or name (default: the default dimension type).


<a id="cc_engine-commands-auto_dimension-dimensionlinemove"></a>

### struct `DimensionLineMove`

```rust
pub struct DimensionLineMove
```

Move the lines of placed dimensions and keep what they measure: each
dimension line goes by the part of `delta` that leads away from its
measured points (an angle's arc by the part along its middle), and the
ends stay where they are, with or without elements to follow. Radius and
diameter dimensions have no such line and are left (`skipped`), as pinned
ones are (`pinned_skipped`). One undo step.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `ids: Vec<u64>`

  Dimension element ids.

- `delta: Point`

  Displacement `[dx, dy]` in the view's drawing coordinates, meters.


<a id="cc_engine-commands-auto_dimension-dimensiontextonly"></a>

### struct `DimensionTextOnly`

```rust
pub struct DimensionTextOnly
```

Show only the text of dimensions, without their dimension and witness
lines and marks, or the whole dimension again. One undo step.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `ids: Vec<u64>`

  Dimension element ids.

- `text_only: bool`

  Only the text (`true`, the default) or the whole dimension (`false`).


<a id="mod-cc_engine-commands-bar_marks"></a>

## `cc_engine::commands::bar_marks`

<sub>`crates/cc_engine/src/commands/bar_marks.rs`</sub>

Bar marks, bending schedules, bar tags and the check of bar lengths (see
`cc_core::bar_marks`, `cc_core::bar_tag`, `cc_geom::bar_marks` and
`cc_views::bending`).

**Items:** [`shape_json`](#cc_engine-commands-bar_marks-shape_json) · [`mark_json`](#cc_engine-commands-bar_marks-mark_json) · [`BarMarksList`](#cc_engine-commands-bar_marks-barmarkslist) · [`BarMarksUpdate`](#cc_engine-commands-bar_marks-barmarksupdate) · [`BarMarksRenumber`](#cc_engine-commands-bar_marks-barmarksrenumber) · [`BarMarkingSet`](#cc_engine-commands-bar_marks-barmarkingset) · [`BarLengthCheck`](#cc_engine-commands-bar_marks-barlengthcheck) · [`BendingScheduleCreate`](#cc_engine-commands-bar_marks-bendingschedulecreate) · [`takes_tags`](#cc_engine-commands-bar_marks-takes_tags) · [`TagParts`](#cc_engine-commands-bar_marks-tagparts) · [`BarTagCreate`](#cc_engine-commands-bar_marks-bartagcreate) · [`check_tag`](#cc_engine-commands-bar_marks-check_tag) · [`tag_text`](#cc_engine-commands-bar_marks-tag_text)

<a id="cc_engine-commands-bar_marks-shape_json"></a>

### fn `shape_json`

```rust
pub(crate) fn shape_json(s: &ShapeSummary) -> Value
```

A shape as the queries show it: lengths in meters, turns in degrees.

<a id="cc_engine-commands-bar_marks-mark_json"></a>

### fn `mark_json`

```rust
pub(crate) fn mark_json(m: &Mark) -> Value
```

A mark as the queries show it.

<a id="cc_engine-commands-bar_marks-barmarkslist"></a>

### struct `BarMarksList`

```rust
pub struct BarMarksList
```

Every bar mark of the model, sorted naturally (N2 before N10): its
diameter and grade, its shape (`code`, e.g. `L 30-470`, and the legs),
the length of one bar (`unit_length`, the mean of its bars), how many
bars have it, their total length and weight, the longest bar, the sets
using it, and where it comes from (`source`: `frozen`, `override` or
`numbered`). Frozen marks no bar uses are listed with a count of 0.
Also the marking settings. A mark names one shape: the same diameter,
grade, legs and bends within the length tolerance (default 5 mm)
and 1 degree, read from either end or mirrored. Lengths in meters,
angles in degrees, weights in kilograms.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="cc_engine-commands-bar_marks-barmarksupdate"></a>

### struct `BarMarksUpdate`

```rust
pub struct BarMarksUpdate
```

Freeze the bar marks: the marks numbered for shapes the frozen marks
table does not hold yet are added to it, so they stay when the model
changes (entries already there are kept, overrides stay on their sets).
With `drop_unused`, entries no bar uses any more are dropped. Changes
nothing (and makes no undo step) when there is nothing to freeze or drop.
`bar_marks_list` shows the result.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `drop_unused: bool`

  Drop frozen marks that no bar uses (default false).


<a id="cc_engine-commands-bar_marks-barmarksrenumber"></a>

### struct `BarMarksRenumber`

```rust
pub struct BarMarksRenumber
```

Number the bar marks afresh: the frozen marks table is cleared, and so
are the sets' `bar_mark` overrides unless `keep_overrides`; then every
shape is numbered from `start` (default: the current one) with `prefix`
(default: the current one) in the stable order (partition, diameter
descending, length descending, shape) and the numbering is frozen. One
undo step; returns the new marks.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `prefix: Option<String>`

  Text before the numbers (e.g. "N"; at most 40 characters).

- `start: Option<u32>`

  First number (0 to 1000000).

- `keep_overrides: bool`

  Keep the marks the sets set themselves (default false: they are cleared).


<a id="cc_engine-commands-bar_marks-barmarkingset"></a>

### struct `BarMarkingSet`

```rust
pub struct BarMarkingSet
```

Change how bars are marked: the `prefix` and `start` of numbered marks
(used by marks numbered from now on; `bar_marks_renumber` renumbers the
frozen ones), the length tolerance within which bars are one shape, and
the stock length bars are bought in (`bar_length_check` and bending
schedules flag longer bars). One undo step.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `prefix: Option<String>`

  Text before the numbers (at most 40 characters).

- `start: Option<u32>`

  First number (0 to 1000000).

- `length_tolerance: Option<f64>`

  Legs of bars of one mark differ by at most this, meters (0.0001 to 0.05; default 0.005).

- `stock_length: Option<f64>`

  Length bars are bought in, meters (1 to 100; default 12).


<a id="cc_engine-commands-bar_marks-barlengthcheck"></a>

### struct `BarLengthCheck`

```rust
pub struct BarLengthCheck
```

Bars longer than `max_length` (default: the project's stock length, 12 m
unless `bar_marking_set` changed it): the bars that need splices, listed
by set and mark with how many there are and the longest. A set with a
`max_length` of its own cuts its bars into lapped pieces, which then pass.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `max_length: Option<f64>`

  Longest bar allowed, meters (default: the stock length).


<a id="cc_engine-commands-bar_marks-bendingschedulecreate"></a>

### struct `BendingScheduleCreate`

```rust
pub struct BendingScheduleCreate
```

Create a bending schedule: a reinforcement schedule view with one row
per bar mark (mark, diameter, grade, a sketch of the shape with its
dimensions, the length of one bar in centimeters, the count, the total
length and the weight, from the type's mass per meter or the diameter;
rows of bars longer than the stock length noted) and, under it, a
summary per diameter and grade (total length and weight; with
`waste_percent`, the weight with the waste added). Totals add the bars
exactly. It is placed on sheets, exported (`view_export`) and written to
CSV (`schedule_export_csv`, shapes as codes such as `L 30-470`) like any
schedule; on sheets each row with a sketch is as tall as its shape
needs (a straight bar's row compact) unless `row_height` gives one
height; `schedule_set` (`bending`) or `view_set` change its options later.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: Option<String>`

  View name (default: the language's).

- `partitions: Vec<String>`

  Only the sets of these partitions (default: every set; "" stands for sets without one).

- `group_by_partition: bool`

  Rows under a heading per partition, each partition's marks counted on their own (default false).

- `waste_percent: Option<f64>`

  Waste added in the summary, percent (0 to 100; default: no waste columns).

- `hide_totals: bool`

  Hide the totals row of the marks (default false).

- `row_height: Option<f64>`

  Height of every row with a sketch on sheets, millimeters (4 to 50;
  default: each row as its sketch needs, a straight bar's compact).


<a id="cc_engine-commands-bar_marks-takes_tags"></a>

### fn `takes_tags`

```rust
pub(crate) fn takes_tags(view: &View) -> bool
```

Whether `view` takes bar tags: plans, elevations and sections.

<a id="cc_engine-commands-bar_marks-tagparts"></a>

### struct `TagParts`

```rust
pub struct TagParts
```

The parts of a tag's text to write.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Clone`, `Copy`

**Fields**

- `count: Option<bool>`

  The number of bars (default true).

- `mark: Option<bool>`

  The bar mark (default true).

- `diameter: Option<bool>`

  The diameter in millimeters (default true).

- `spacing: Option<bool>`

  The spacing in centimeters, for sets with one (default true).

- `length: Option<bool>`

  The length of one bar in centimeters (default true).


<a id="cc_engine-commands-bar_marks-bartagcreate"></a>

### struct `BarTagCreate`

```rust
pub struct BarTagCreate
```

Tag a reinforcement set in a plan, an elevation or a section: a text
such as `25 N1 Ø12.5 c/12 C=500` (the count, the mark, the diameter in
millimeters, the spacing in centimeters for sets with one, the length of
one bar in centimeters, `C=var` when they differ; a set of several marks
shows its first and `+`, or with `marks: all` every mark, runs joined:
`N25, N35–N48`), derived from the set each time; `multiplier` writes
`2x` first for a set repeated on both faces, and `prefix` and `suffix`
frame the text (`INF … `, `… SUP`) to tell layers apart. The view draws the
set's bars as thin lines (dots where seen end-on), so the tag points at
them. The tag goes with its view and its set. A project gets a bar tag
type (2.5 mm text) with its first tag; `element_get` gives the text
(`derived.text`) and `element_set` changes the tag's `params`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `view: Ref`

  View id or name: a floor or ceiling plan, an elevation or a section.

- `set: u64`

  The reinforcement set (or shaped bars) to tag.

- `position: Point`

  Where the text starts (its left end, on the baseline), in the view's drawing coordinates.

- `leader: Option<Point>`

  Where a leader from the text points (default: no leader).

- `multiplier: Option<u32>`

  How many times the set is repeated: 2 writes `2x` first (1 to 100; default 1).

- `rotation_deg: Option<f64>`

  Angle of the text, degrees counter-clockwise (default 0).

- `parts: Option<TagParts>`

  The parts of the text to write, `{count, mark, diameter, spacing, length}`, each true or false (default: all).

- `marks: Option<String>`

  The marks of a set with several: `first` (the first and `+`, the default) or `all`
  (every mark, runs of consecutive numbers joined: `N25, N35–N48`).

- `prefix: Option<String>`

  Text written first, such as `INF` (one line, at most 32 characters).

- `suffix: Option<String>`

  Text written last, such as `SUP` (one line, at most 32 characters).

- `type_ref: Option<Ref>`

  Bar tag type id or name (default: the default bar tag type).


<a id="cc_engine-commands-bar_marks-check_tag"></a>

### fn `check_tag`

```rust
pub(crate) fn check_tag(p: &cc_core::Project, tag: &BarTag) -> Result<()>
```

Refuse a changed tag a view or set would not take, or with bad values.

<a id="cc_engine-commands-bar_marks-tag_text"></a>

### fn `tag_text`

```rust
pub(crate) fn tag_text(s: &mut Session, tag: &BarTag) -> Option<String>
```

The text of tag `tag` as its view writes it.

<a id="mod-cc_engine-commands-bracing"></a>

## `cc_engine::commands::bracing`

<sub>`crates/cc_engine/src/commands/bracing.rs`</sub>

Parametric bracing: `bracing_create` makes a host that keeps the braces
of one bay of a frame in step with its pattern, storeys and brace type.

**Items:** [`brace_row`](#cc_engine-commands-bracing-brace_row) · [`new_bracing_type`](#cc_engine-commands-bracing-new_bracing_type) · [`BracingCreate`](#cc_engine-commands-bracing-bracingcreate) · [`derived`](#cc_engine-commands-bracing-derived)

<a id="cc_engine-commands-bracing-brace_row"></a>

### fn `brace_row`

```rust
pub fn brace_row(m: StructuralMaterial) -> Option<(&'static str, &'static str)>
```

The catalog row the braces of a material get by default: (series,
designation); `None` for concrete (give a beam type).

<a id="cc_engine-commands-bracing-new_bracing_type"></a>

### fn `new_bracing_type`

```rust
pub fn new_bracing_type(id: ElementTypeId) -> ElementType
```

The type a project gets with its first bracing.

<a id="cc_engine-commands-bracing-bracingcreate"></a>

### struct `BracingCreate`

```rust
pub struct BracingCreate
```

Brace one bay of a frame, storey by storey: the bay runs from `start` to
`end` in plan (the axes of its two columns), or between two `columns`,
whose level, base and height it then takes. `pattern` is `x` (default:
both diagonals), `diagonal` (one, rising toward `end`; `flip` turns it,
`alternate` turns every other storey), `v` (from the top corners down to
the middle of the bay), `chevron` (from the bottom corners up to the
middle, an inverted V) or `k` (from the mid-height of each column to the
middle of the bay at the top and at the bottom of the storey). `stories`
storeys of `height` are braced one above the other from `base_offset`.
The braces are ordinary beams the bracing keeps in step with its
parameters (`element_set` regenerates them, keeping their ids); a brace
edited or deleted by hand is detached and left alone. The default brace
type comes from the profile catalog for the `material` (steel:
`SHS 100x100x4`; timber: `Peça 6x12`), made when missing; concrete needs
a `type`. Out-of-range values are refused. One undo step; returns the
bracing's `id` and its `members`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `start: Option<Point>`

  One column axis of the bay in plan (not with `columns`).

- `end: Option<Point>`

  The other column axis, 0.5 to 200 m from the start (not with `columns`).

- `columns: Vec<u64>`

  The two column ids of the bay, instead of `start` and `end`.

- `pattern: Option<String>`

  `x` (default), `diagonal`, `v`, `chevron` or `k`.

- `height: Option<f64>`

  One storey, meters, 0.5 to 50 (default: the columns' common height over `stories`, else the level's height).

- `stories: Option<u32>`

  Storeys braced one above the other, 1 to 100 (default 1).

- `base_offset: Option<f64>`

  The foot of the lowest storey above the level, meters (default: the columns' base, else 0).

- `flip: bool`

  A `diagonal` rises toward the start instead of the end.

- `alternate: bool`

  `diagonal` braces change direction storey by storey.

- `level: Option<Ref>`

  Level id or name (default: the first column's level, else the lowest level).

- `type_ref: Option<Ref>`

  Beam type of the braces, id or name (default: the material's catalog row).

- `material: Option<String>`

  `steel` (default) or `timber`: the catalog row of the brace type when `type` is not given.


<a id="cc_engine-commands-bracing-derived"></a>

### fn `derived`

```rust
pub(crate) fn derived(b: &Bracing, out: &mut serde_json::Map<String, Value>)
```

`element_get`'s derived values of a bracing: its brace ids, how many
roles are detached, the bay width and the height of all its storeys.

<a id="mod-cc_engine-commands-browser"></a>

## `cc_engine::commands::browser`

<sub>`crates/cc_engine/src/commands/browser.rs`</sub>

Project browser organization (see `cc_core::browser`): named schemes
that group the browser's views by view type, level, discipline or phase.
The schemes and the one in use are project settings, changed in one undo
step each; `browser_tree` gives the tree the browser shows.

**Items:** [`NEW_SCHEME`](#cc_engine-commands-browser-new_scheme) · [`BrowserSchemesList`](#cc_engine-commands-browser-browserschemeslist) · [`BrowserSchemeCreate`](#cc_engine-commands-browser-browserschemecreate) · [`BrowserSchemeSet`](#cc_engine-commands-browser-browserschemeset) · [`BrowserSchemeDelete`](#cc_engine-commands-browser-browserschemedelete) · [`BrowserSchemeUse`](#cc_engine-commands-browser-browserschemeuse) · [`BrowserTree`](#cc_engine-commands-browser-browsertree)

<a id="cc_engine-commands-browser-new_scheme"></a>

### const `NEW_SCHEME`

```rust
pub const NEW_SCHEME: [GroupBy; 2]
```

The criteria a new scheme groups by when none are given.

<a id="cc_engine-commands-browser-browserschemeslist"></a>

### struct `BrowserSchemesList`

```rust
pub struct BrowserSchemesList
```

The project browser's organization schemes: each with its name and the
criteria it groups the views by, outermost first, and whether it is in
use. `in_use` is null while the browser lists the views by type alone
(the default), and `criteria` are the names `group_by` takes.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="cc_engine-commands-browser-browserschemecreate"></a>

### struct `BrowserSchemeCreate`

```rust
pub struct BrowserSchemeCreate
```

Create a project browser organization scheme: a named way to group the
browser's views. `group_by` lists the criteria from the outermost group
in (`view_type`, `level`, `discipline`, `phase`); a view without a value
for one (a section has no level) stays beside that criterion's groups.
The new scheme is put in use unless `use_it` is false.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: String`

  Name (unique among the schemes).

- `group_by: Option<Vec<String>>`

  Criteria, outermost first: `view_type`, `level`, `discipline`,
  `phase` (default: `["view_type", "level"]`).

- `use_it: Option<bool>`

  Make the browser follow the new scheme (default true).


<a id="cc_engine-commands-browser-browserschemeset"></a>

### struct `BrowserSchemeSet`

```rust
pub struct BrowserSchemeSet
```

Change a project browser organization scheme: its name or the criteria
it groups the views by. The browser follows at once when it is in use.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `scheme: Ref`

  Scheme id or name.

- `name: Option<String>`

  New name.

- `group_by: Option<Vec<String>>`

  New criteria, outermost first: `view_type`, `level`, `discipline`, `phase`.


<a id="cc_engine-commands-browser-browserschemedelete"></a>

### struct `BrowserSchemeDelete`

```rust
pub struct BrowserSchemeDelete
```

Delete a project browser organization scheme. When it was in use the
browser goes back to listing the views by type.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `scheme: Ref`

  Scheme id or name.


<a id="cc_engine-commands-browser-browserschemeuse"></a>

### struct `BrowserSchemeUse`

```rust
pub struct BrowserSchemeUse
```

Choose the scheme the project browser follows. Without `scheme` (or
with null) the browser lists the views by type alone, the default.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `scheme: Option<Ref>`

  Scheme id or name; omitted or null for the default list by view type.


<a id="cc_engine-commands-browser-browsertree"></a>

### struct `BrowserTree`

```rust
pub struct BrowserTree
```

The project browser's tree: the views grouped as the scheme in use (or
`scheme`, or the criteria in `group_by`) says. A group row has `group`
(its criterion), `name`, `value` (the view type, level id, discipline or
phase id), how many `views` it holds and its `children`; a view row has
`view` (its id) and `name`. Plans come in the order of their levels.
`search` keeps only the views whose name contains the text (any letter
case), every view of a group whose name does, and the groups around them.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `scheme: Option<Ref>`

  Scheme id or name (default: the scheme in use).

- `group_by: Option<Vec<String>>`

  Criteria to group by instead of a scheme's, outermost first:
  `view_type`, `level`, `discipline`, `phase`.

- `search: Option<String>`

  Text to find in the names of views and groups.


<a id="mod-cc_engine-commands-buried"></a>

## `cc_engine::commands::buried`

<sub>`crates/cc_engine/src/commands/buried.rs`</sub>

Pipes laid at a cover depth under a terrain (issue #691): each is split
where the ground breaks, and laid again when the ground, or the pipe's
own line, changes.

**Items:** [`TOLERANCE`](#cc_engine-commands-buried-tolerance) · [`MAX_COVER`](#cc_engine-commands-buried-max_cover) · [`follow`](#cc_engine-commands-buried-follow) · [`PipeBury`](#cc_engine-commands-buried-pipebury)

<a id="cc_engine-commands-buried-tolerance"></a>

### const `TOLERANCE`

```rust
pub const TOLERANCE: f64
```

How far a pipe may stray from the ground's profile, meters.

<a id="cc_engine-commands-buried-max_cover"></a>

### const `MAX_COVER`

```rust
pub const MAX_COVER: f64
```

Deepest cover, meters.

<a id="cc_engine-commands-buried-follow"></a>

### fn `follow`

```rust
pub(crate) fn follow(e: &mut EditCtx)
```

Lay again the buried pipes this edit touched: those under a terrain it
changed (its points, outline, level or pads), those whose own line it
changed and the drains that go on from any of them. One given other elevations by hand is no longer kept at its
cover, nor one whose terrain is gone; one now partly off the terrain
stays as it is.

<a id="cc_engine-commands-buried-pipebury"></a>

### struct `PipeBury`

```rust
pub struct PipeBury
```

Lay pipes at a depth under the ground: the top of each stays `cover`
below the terrain along its whole length (within 2 cm), so it is split
where the ground breaks, its valves going to the piece they are on. With
`min_slope` (percent, along the flow from each pipe's start) it goes
deeper where the ground would make it rise, each pipe going on from the
end of the one before in `pipes`. The pipes follow the terrain, its pads
and their own ends when they change, until their elevations are given by
hand; `release` leaves them where they are. Returns the ids of all the
pipes made of them.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `pipes: Vec<u64>`

  Pipe element ids, along the flow.

- `cover: Option<f64>`

  Depth of the pipe's top below the ground, meters.

- `terrain: Option<u64>`

  Terrain element id (default: the one over the first pipe).

- `min_slope: Option<f64>`

  Least fall along the flow, percent (default 0: it may rise).

- `release: bool`

  Stop following the ground.


<a id="mod-cc_engine-commands-cable_tray"></a>

## `cc_engine::commands::cable_tray`

<sub>`crates/cc_engine/src/commands/cable_tray.rs`</sub>

Cable trays: open rectangular runs carrying electrical circuits, joined
like conduits (see `cc_core::mep`, `cc_geom::mep_net`).

**Items:** [`metal`](#cc_engine-commands-cable_tray-metal) · [`new_tray_type`](#cc_engine-commands-cable_tray-new_tray_type) · [`parse_style`](#cc_engine-commands-cable_tray-parse_style) · [`CableTrayCreate`](#cc_engine-commands-cable_tray-cabletraycreate) · [`CableTrayTypeCreate`](#cc_engine-commands-cable_tray-cabletraytypecreate)

<a id="cc_engine-commands-cable_tray-metal"></a>

### fn `metal`

```rust
pub(crate) fn metal(p: &Project) -> String
```

The material of new cable trays and valves: the project's first metal, else its first material.

<a id="cc_engine-commands-cable_tray-new_tray_type"></a>

### fn `new_tray_type`

```rust
pub fn new_tray_type(id: ElementTypeId, width: f64, height: f64, style: TrayStyle, material: String) -> ElementType
```

A cable tray type of `width` × `height` and `style`, named by its
section (in millimeters, or in inches in imperial units).

<a id="cc_engine-commands-cable_tray-parse_style"></a>

### fn `parse_style`

```rust
pub(crate) fn parse_style(name: &str) -> Result<TrayStyle>
```

<a id="cc_engine-commands-cable_tray-cabletraycreate"></a>

### struct `CableTrayCreate`

```rust
pub struct CableTrayCreate
```

Create a cable tray from `start` to `end` (or a vertical run at `start`
to `end_offset`) carrying `circuits`. Its center line runs `offset` above
the level (default: where it starts on another cable tray, such as the
end of a run; else 0.30 m under the level above). Trays meet other trays
at their ends or along them (elbows, tees and crosses are derived), not
conduits or pipes. A project without a cable tray type gets one (200 ×
100 mm, 8" × 4" in imperial projects; ladder).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `start: Point`

  Start of the center line in plan.

- `end: Option<Point>`

  End in plan (default: the start, for a vertical run).

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `type_ref: Option<Ref>`

  Cable tray type id or name (default: the first cable tray type).

- `circuits: Vec<Ref>`

  Circuits it carries: ids, names or codes.

- `offset: Option<f64>`

  Elevation of the start above the level, meters.

- `end_offset: Option<f64>`

  Elevation of the end above the level, meters (default: as the start).


<a id="cc_engine-commands-cable_tray-cabletraytypecreate"></a>

### struct `CableTrayTypeCreate`

```rust
pub struct CableTrayTypeCreate
```

Create a cable tray type: an open channel `width` × `height` (meters;
default 0.2 × 0.1, 8" × 4" in imperial projects; at most 2 × 1), built as `style` says (`ladder`, the
default, `solid_bottom` or `perforated`), in `material` (default: the
project's first metal). The name defaults to its section.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: Option<String>`

  Type name (default: by its section, e.g. "Cable tray 200×100").

- `width: Option<f64>`

  Outside width, meters.

- `height: Option<f64>`

  Outside height, meters.

- `style: Option<String>`

  `ladder`, `solid_bottom` or `perforated`.

- `material: Option<String>`

  Material name.


<a id="mod-cc_engine-commands-cabling"></a>

## `cc_engine::commands::cabling`

<sub>`crates/cc_engine/src/commands/cabling.rs`</sub>

Structured cabling: racks, data outlets and the horizontal cables
between them. Each rack feeds a data system (`SystemKind::Data`, its
`panel` the rack), created with the rack; outlets belong to it like
devices to a circuit, and each jack takes a cable to the rack, whose
length is estimated along the ceiling (see `cc_core::mep::cable_length`).
Cable trays and conduits carry the data systems like circuits.

**Items:** [`RackPlace`](#cc_engine-commands-cabling-rackplace) · [`DataOutletPlace`](#cc_engine-commands-cabling-dataoutletplace) · [`CablingList`](#cc_engine-commands-cabling-cablinglist)

<a id="cc_engine-commands-cabling-rackplace"></a>

### struct `RackPlace`

```rust
pub struct RackPlace
```

Place a communications rack at `position` (on the wall, `offset` above
the level, default 1.40 m, 4'-6" in imperial projects) and create the data system its outlets are
cabled to. The rack's mark and the system's code are `mark` (default
the next free `R1`, `R2`…). A project without a rack type gets one.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `position: Point`

  Insertion point in plan (the back of the rack).

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `rotation: Option<f64>`

  Rotation in plan, degrees.

- `offset: Option<f64>`

  Elevation above the level, meters.

- `mark: Option<String>`

  Mark of the rack and code of its cabling.

- `type_ref: Option<Ref>`

  Rack type id or name.


<a id="cc_engine-commands-cabling-dataoutletplace"></a>

### struct `DataOutletPlace`

```rust
pub struct DataOutletPlace
```

Place a data (or voice) outlet at `position` (on the wall, `offset`
above the level, default 0.30 m, 1'-6" in imperial projects), cabled to `rack` (a rack element: its
data system) or to the data system `system`; by default to the
project's only rack, if it has one. `ports` picks a type with that many
jacks (one cable each), made when the project has none; a project
without a data outlet type gets one (two jacks).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `position: Point`

  Insertion point in plan (the back of the outlet).

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `rotation: Option<f64>`

  Rotation in plan, degrees.

- `offset: Option<f64>`

  Elevation above the level, meters.

- `rack: Option<u64>`

  Rack element id.

- `system: Option<Ref>`

  Data system id, name or code.

- `ports: Option<u32>`

  Jacks per outlet (1 to 48).

- `type_ref: Option<Ref>`

  Data outlet type id or name.


<a id="cc_engine-commands-cabling-cablinglist"></a>

### struct `CablingList`

```rust
pub struct CablingList
```

The structured cabling per rack: for each data system, its rack, its
outlets with their jacks and the estimated length of each cable (up to
the ceiling of the outlet's level, across along the two axes, down to
the rack, plus 3 m of slack), the totals, and the cables longer than the
90 m of a permanent link. `rack` limits it to one rack.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `rack: Option<u64>`

  Rack element id.


<a id="mod-cc_engine-commands-cad"></a>

## `cc_engine::commands::cad`

<sub>`crates/cc_engine/src/commands/cad.rs`</sub>

Imported CAD drawings (DWG, DXF and SVG underlays, and pictures):
importing a file into a 2D view and showing or hiding its layers. The placement (units, scale,
position, rotation, colors) is edited with `element_set`; moving,
rotating, pinning and deleting use the generic commands.

**Items:** [`light`](#cc_engine-commands-cad-light) · [`params`](#cc_engine-commands-cad-params) · [`patch`](#cc_engine-commands-cad-patch) · [`derived`](#cc_engine-commands-cad-derived) · [`cad_type`](#cc_engine-commands-cad-cad_type) · [`CadImportFile`](#cc_engine-commands-cad-cadimportfile) · [`ImageImport`](#cc_engine-commands-cad-imageimport) · [`IMAGE_EXTENSIONS`](#cc_engine-commands-cad-image_extensions) · [`cad_of`](#cc_engine-commands-cad-cad_of) · [`CadLayers`](#cc_engine-commands-cad-cadlayers) · [`CadLayersSet`](#cc_engine-commands-cad-cadlayersset)

<a id="cc_engine-commands-cad-light"></a>

### fn `light`

```rust
pub(crate) fn light(kind: &ElementKind) -> std::borrow::Cow<'_, ElementKind>
```

The element kind without its drawing (what `params` show and patch):
the drawing is data read from the file, not a parameter.

<a id="cc_engine-commands-cad-params"></a>

### fn `params`

```rust
pub fn params(kind: &ElementKind) -> Value
```

`params` of an element kind (its variant's fields), without an imported drawing.

<a id="cc_engine-commands-cad-patch"></a>

### fn `patch`

```rust
pub(crate) fn patch(c: &CadImport, patch: &Value) -> Result<ElementKind>
```

Apply a `params` patch to an imported drawing's element, keeping its drawing.

<a id="cc_engine-commands-cad-derived"></a>

### fn `derived`

```rust
pub(crate) fn derived(c: &CadImport, out: &mut serde_json::Map<String, Value>)
```

Derived values of an imported drawing for `element_get`.

<a id="cc_engine-commands-cad-cad_type"></a>

### fn `cad_type`

```rust
pub(crate) fn cad_type(e: &mut cc_core::EditCtx) -> ElementTypeId
```

The imported drawing type, creating one if the project has none.

<a id="cc_engine-commands-cad-cadimportfile"></a>

### struct `CadImportFile`

```rust
pub struct CadImportFile
```

Import a DWG or DXF file into a 2D view (plan, ceiling plan, elevation,
section, legend or drafting view) as a drawing to trace over, in one undo step. DXF
(ASCII or binary, any version) is read entirely by ConstructCraft; DWG
(R12 to 2018 and later) through the acadrust library. Blocks are
inserted, curves kept as arcs, texts kept; entities that are not drawn
(3D solids, images, infinite lines…) are counted in `skipped`. The
element starts pinned, with the layers that are off or frozen in the
file hidden, and in the view's level. It is drawn in the view only,
under the model, and is left out of 3D views and IFC export.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `path: PathBuf`

  Path of the .dwg or .dxf file.

- `view: Ref`

  View id or name.

- `position: Option<Point>`

  Where the drawing goes, view coordinates in meters: its origin
  (`align` "origin", the default; [0, 0] if not given) or the center of
  its extents (`align` "center"; the center of what the view shows if
  not given).

- `align: Option<String>`

  `origin` (the drawing's origin at `position`), `center`, or `auto`:
  the origin, unless that leaves the drawing more than 1 km from what
  the view shows (a drawing in survey coordinates), then the center.

- `units: Option<String>`

  Drawing units, overriding the file's: mm, cm, dm, m, km, in, ft, yd
  or mi. Unitless files are read as meters when small (up to 1500
  units across), else as millimeters.

- `rotation: Option<f64>`

  Rotation in degrees counter-clockwise.

- `scale: Option<f64>`

  Extra scale on top of the units (default 1).

- `color_mode: Option<String>`

  `grey` (default), `layers` (the file's colors) or `black`.

- `halftone: Option<bool>`

  Draw it faded (default false).

- `blocks: Option<bool>`

  Bring the file's blocks in as detail components (DWG and DXF): each
  block inserted by a move, turn, uniform scale or mirror becomes a
  detail component type named after it (its nested blocks as nested
  pieces), and each such insert a detail component placed in the view;
  everything else stays in the imported drawing (default false: blocks
  are flattened into it).


<a id="cc_engine-commands-cad-imageimport"></a>

### struct `ImageImport`

```rust
pub struct ImageImport
```

Import a picture (PNG, JPEG, GIF, BMP or WebP) or an SVG drawing into a
2D view (plan, ceiling plan, elevation, section, legend or drafting view), in one undo
step, as an imported drawing under the model: placed, scaled, rotated,
hidden and printed like an imported DWG or DXF, but not pinned unless
`pinned` says so, so `elements_move`, `elements_copy`, `elements_rotate`
and `elements_mirror` take it as it is. A picture is as
large as its resolution makes it on paper (96 dpi when the file declares
none), times `scale`, unless `width` sets its width in the view; the
file's bytes are kept in the project. An SVG keeps its paths (curves as
polylines), fills and embedded pictures in their own colors; its texts
are not read.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `path: PathBuf`

  Path of the picture or .svg file.

- `view: Ref`

  View id or name.

- `position: Option<Point>`

  Where it goes, view coordinates in meters: the center of the picture
  (`align` "center", the default; the center of what the view shows if
  not given) or its bottom-left corner for pictures and the page's for
  SVG (`align` "origin"; [0, 0] if not given).

- `align: Option<String>`

  `center` (default) or `origin`.

- `width: Option<f64>`

  Width in the view, meters (overrides `scale`).

- `scale: Option<f64>`

  Scale on top of its size on paper (default 1; 100 for a plan drawn at 1:100).

- `rotation: Option<f64>`

  Rotation in degrees counter-clockwise.

- `halftone: Option<bool>`

  Draw it faded (default false).

- `pinned: Option<bool>`

  Pin it, so that moving, rotating, mirroring and deleting leave it
  alone until `elements_pin` unpins it (default false).


<a id="cc_engine-commands-cad-image_extensions"></a>

### const `IMAGE_EXTENSIONS`

```rust
pub const IMAGE_EXTENSIONS: [&str; 7]
```

File extensions read by `image_import`.

<a id="cc_engine-commands-cad-cad_of"></a>

### fn `cad_of`

```rust
pub(super) fn cad_of(s: &Session, id: u64) -> Result<(ElementId, CadImport)>
```

<a id="cc_engine-commands-cad-cadlayers"></a>

### struct `CadLayers`

```rust
pub struct CadLayers
```

The layers of an imported drawing: name, color, whether the view shows
it, whether it was on in the file, and how many primitives it holds.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Imported drawing element id.


<a id="cc_engine-commands-cad-cadlayersset"></a>

### struct `CadLayersSet`

```rust
pub struct CadLayersSet
```

Show or hide layers of an imported drawing (by name; all of them when
`layers` is empty).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Imported drawing element id.

- `layers: Vec<String>`

  Layer names (case-insensitive); empty for every layer.

- `visible: bool`

  Show (true) or hide (false) them.


<a id="mod-cc_engine-commands-cad_explode"></a>

## `cc_engine::commands::cad_explode`

<sub>`crates/cc_engine/src/commands/cad_explode.rs`</sub>

Exploding an imported drawing (`cad_explode`): its visible primitives
become native, editable elements of its view in one undo step. Lines,
polylines (bulged segments as arcs), arcs and circles become detail
lines, one per segment, in a project line style per layer; fills become
filled regions of a solid type per color; texts become text notes of a
text type per size; pictures stay in an imported drawing with the same
placement. The element's color mode and halftone are not carried over:
the line styles take the layer colors.

**Items:** [`MAX_ELEMENTS`](#cc_engine-commands-cad_explode-max_elements) · [`MAX_NEW_TYPES`](#cc_engine-commands-cad_explode-max_new_types) · [`CadExplode`](#cc_engine-commands-cad_explode-cadexplode)

<a id="cc_engine-commands-cad_explode-max_elements"></a>

### const `MAX_ELEMENTS`

```rust
pub const MAX_ELEMENTS: usize
```

Most elements one explode makes: a larger drawing is refused (explode
a part of it after hiding layers, or keep it as an imported drawing).

<a id="cc_engine-commands-cad_explode-max_new_types"></a>

### const `MAX_NEW_TYPES`

```rust
pub const MAX_NEW_TYPES: usize
```

Most types (text sizes and fill colors) one explode adds.

<a id="cc_engine-commands-cad_explode-cadexplode"></a>

### struct `CadExplode`

```rust
pub struct CadExplode
```

Explode an imported DWG, DXF or SVG drawing into native elements of
its view, in one undo step: its lines, polylines, arcs and circles
become detail lines (one element per segment, bulged segments as arcs;
ellipses and splines are stored as polylines and come out as their
segments), its fills filled regions (no boundary, a solid filled region
type of the fill's color, reused when the project has one), and its
texts text notes (same place, height, rotation and alignment; a text
type of that size on paper at the view's scale, reused when one exists).
Each layer becomes a project line style of its name and color (light
colors darkened for paper), reused when a style of that name exists.
Layers hidden in the element (which starts with the layers off or
frozen in the file) are left out; the placement (units, scale,
position, rotation, mirror) is applied. Pictures stay in an imported
drawing in the same view with the same placement; without them the
element is removed. The color mode and halftone are not carried over.
Refused above 100,000 elements.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Imported drawing element id.


<a id="mod-cc_engine-commands-callout"></a>

## `cc_engine::commands::callout`

<sub>`crates/cc_engine/src/commands/callout.rs`</sub>

Callouts and detail views (see `cc_core::callout`).

**Items:** [`detail_scale`](#cc_engine-commands-callout-detail_scale) · [`crop_box`](#cc_engine-commands-callout-crop_box) · [`rect_json`](#cc_engine-commands-callout-rect_json) · [`view_callout_json`](#cc_engine-commands-callout-view_callout_json) · [`CalloutCreate`](#cc_engine-commands-callout-calloutcreate) · [`CalloutRemove`](#cc_engine-commands-callout-calloutremove) · [`CalloutsList`](#cc_engine-commands-callout-calloutslist)

<a id="cc_engine-commands-callout-detail_scale"></a>

### fn `detail_scale`

```rust
pub fn detail_scale(system: MeasurementSystem, parent: u32) -> u32
```

The default scale of a detail of a view at 1:`parent`: the largest
standard scale of the project's `system` at most a fifth of it (1:50
gives 1:10; `1/4" = 1'-0"` gives `1 1/2" = 1'-0"`).

<a id="cc_engine-commands-callout-crop_box"></a>

### fn `crop_box`

```rust
pub(crate) fn crop_box(corners: [Point; 2]) -> Result<CropBox>
```

The rectangle with corners `a` and `b`, checked.

<a id="cc_engine-commands-callout-rect_json"></a>

### fn `rect_json`

```rust
pub(crate) fn rect_json(r: CropBox) -> Value
```

A rectangle as commands show it: `[[min x, min y], [max x, max y]]`.

<a id="cc_engine-commands-callout-view_callout_json"></a>

### fn `view_callout_json`

```rust
pub(crate) fn view_callout_json(p: &Project, v: &View) -> (Value, Value)
```

A view's crop and callout as `view_get` shows them.

<a id="cc_engine-commands-callout-calloutcreate"></a>

### struct `CalloutCreate`

```rust
pub struct CalloutCreate
```

Draw a callout in a plan, ceiling plan, section or elevation: a
rectangle (two opposite corners in the view's drawing coordinates)
standing for a detail view of that region. By default a new detail
view is made: of the parent's kind (it stays live with the model,
following the parent's level, section line or direction), cropped to
the rectangle, at a larger scale, with its own detail lines, regions,
detail components, text and dimensions. With `drafting`, the callout
points to that existing drafting view instead (no crop). The parent
draws the rectangle with rounded corners and a tag with the detail
number and the sheet number once the view is placed on a sheet.
Moving the callout is changing the detail view's `crop` (`view_set`);
deleting the detail view removes it (`callout_remove` keeps the view).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `parent: Ref`

  The view the callout is drawn in (id or name): a floor or ceiling plan, a section or an elevation.

- `rect: [Point; 2]`

  Two opposite corners of the rectangle, in the parent's drawing
  coordinates (meters; in sections and elevations `y` is the height).

- `scale: Option<refs::ScaleArg>`

  Scale of the detail view: the denominator, or text such as `"1:10"`
  or an imperial label like `"1 1/2\" = 1'-0\""` (default: a standard
  scale of the project's units about five times larger than the
  parent's, 1:10 under 1:50).

- `name: Option<String>`

  Name of the detail view (default "Detail N").

- `drafting: Option<Ref>`

  An existing drafting view (id or name) the callout points to instead of a new detail view.


<a id="cc_engine-commands-callout-calloutremove"></a>

### struct `CalloutRemove`

```rust
pub struct CalloutRemove
```

Remove a view's callout from its parent; the view stays (a detail view
keeps its crop and becomes an ordinary view of its kind).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `view: Ref`

  The detail or drafting view the callout stands for (id or name).


<a id="cc_engine-commands-callout-calloutslist"></a>

### struct `CalloutsList`

```rust
pub struct CalloutsList
```

The callouts drawn in a view: the detail or drafting view each stands
for and its rectangle.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `view: Ref`

  The parent view (id or name).


<a id="mod-cc_engine-commands-clash"></a>

## `cc_engine::commands::clash`

<sub>`crates/cc_engine/src/commands/clash.rs`</sub>

Clash detection (see `cc_core::clash` and `cc_geom::clash`) and BCF
files (`crate::bcf`): tests of one set of categories against another,
their runs, the review of what they found, and issues exchanged with
coordination programs.

**Items:** [`test`](#cc_engine-commands-clash-test) · [`ClashTestsList`](#cc_engine-commands-clash-clashtestslist) · [`ClashTestGet`](#cc_engine-commands-clash-clashtestget) · [`ClashTestCreate`](#cc_engine-commands-clash-clashtestcreate) · [`ClashTestSet`](#cc_engine-commands-clash-clashtestset) · [`ClashTestDelete`](#cc_engine-commands-clash-clashtestdelete) · [`ClashTestRun`](#cc_engine-commands-clash-clashtestrun) · [`ClashUpdate`](#cc_engine-commands-clash-clashupdate) · [`BcfExport`](#cc_engine-commands-clash-bcfexport) · [`BcfRead`](#cc_engine-commands-clash-bcfread)

<a id="cc_engine-commands-clash-test"></a>

### fn `test`

```rust
pub(crate) fn test(p: &Project, r: &Ref) -> Result<ClashTestId>
```

A clash test by id or name.

<a id="cc_engine-commands-clash-clashtestslist"></a>

### struct `ClashTestsList`

```rust
pub struct ClashTestsList
```

The project's clash tests: their sets (category names; empty takes
every category), tolerance, last run and how many clashes have each status.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="cc_engine-commands-clash-clashtestget"></a>

### struct `ClashTestGet`

```rust
pub struct ClashTestGet
```

One clash test with its clashes, numbered from 1 in the order first
found: the two elements (A's first), the middle of the overlap, its depth
(the smallest side of the box round it, meters), the volume shared, the
status, note and the day it was first found.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `test: Ref`

  The test: id or name.

- `status: Vec<String>`

  Only clashes with these statuses (`new`, `active`, `reviewed`,
  `approved`, `resolved`); empty lists them all.


<a id="cc_engine-commands-clash-clashtestcreate"></a>

### struct `ClashTestCreate`

```rust
pub struct ClashTestCreate
```

Create a clash test of set `a` against set `b`, each a list of category
names (`wall`, `beam`, `pipe`…; empty takes every category with a body).
Rooms, areas, terrain and conceptual masses are never checked; neither
are an element and what it hosts or is joined to.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: String`

  Name (unique).

- `a: Vec<String>`

  Categories of set A.

- `b: Vec<String>`

  Categories of set B.

- `tolerance: Option<f64>`

  Overlaps no deeper than this are left out (meters; default 0.001).


<a id="cc_engine-commands-clash-clashtestset"></a>

### struct `ClashTestSet`

```rust
pub struct ClashTestSet
```

Change a clash test's name, sets or tolerance. Its clashes stay until
the next run, which reconciles them with the new settings.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `test: Ref`

  The test: id or name.

- `name: Option<String>`

  New name (unique).

- `a: Option<Vec<String>>`

  Categories of set A (empty: every category).

- `b: Option<Vec<String>>`

  Categories of set B (empty: every category).

- `tolerance: Option<f64>`

  Overlaps no deeper than this are left out (meters).


<a id="cc_engine-commands-clash-clashtestdelete"></a>

### struct `ClashTestDelete`

```rust
pub struct ClashTestDelete
```

Delete a clash test and its clashes.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `test: Ref`

  The test: id or name.


<a id="cc_engine-commands-clash-clashtestrun"></a>

### struct `ClashTestRun`

```rust
pub struct ClashTestRun
```

Run a clash test over the model's bodies (one undo step). A clash found
again keeps its status and note (a resolved one is active again), one
found for the first time is new, and one not found is resolved. Returns
how many were found, new and resolved, and whether the run stopped at
the most pairs it checks (`cut_short`).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `test: Ref`

  The test: id or name.


<a id="cc_engine-commands-clash-clashupdate"></a>

### struct `ClashUpdate`

```rust
pub struct ClashUpdate
```

Review clashes of a test: set their status (`new`, `active`, `reviewed`,
`approved`, `resolved`) or note.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `test: Ref`

  The test: id or name.

- `clashes: Vec<usize>`

  The clashes' numbers (from 1, as `clash_test_get` gives them).

- `status: Option<String>`

  New status.

- `note: Option<String>`

  New note.


<a id="cc_engine-commands-clash-bcfexport"></a>

### struct `BcfExport`

```rust
pub struct BcfExport
```

Write the clashes of clash tests as a BCF 2.1 file (`.bcf`) for
coordination programs: a topic per clash (type `Clash`, status `Open`,
`In Progress`, `Closed` or `Resolved`), titled with the two elements,
its note as a comment, and a viewpoint selecting both elements by IFC
GlobalId (the ids `ifc_export` writes) with a camera looking at the
clash. Returns the path and how many topics were written.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `path: PathBuf`

  Path of the .bcf file to write.

- `tests: Vec<Ref>`

  The tests (ids or names); empty takes them all.

- `include_closed: bool`

  Also the approved and resolved clashes.


<a id="cc_engine-commands-clash-bcfread"></a>

### struct `BcfRead`

```rust
pub struct BcfRead
```

Read the topics of a BCF file (2.0, 2.1 or 3.0) without changing the
model: title, status, type, description, author, date, comments, the
elements of the project its viewpoint selects (matched by IFC GlobalId:
the ids `ifc_export` writes, or those an IFC import kept) and how many
it names that the project does not have, and its camera.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `path: PathBuf`

  Path of the .bcf file.


<a id="mod-cc_engine-commands-component"></a>

## `cc_engine::commands::component`

<sub>`crates/cc_engine/src/commands/component.rs`</sub>

Editing a component's definition piece by piece: parameters, reference
planes and lines, and dimensions between planes that parameters drive
(see `cc_core::component_ref`). Every command names a component type;
the change goes to every type of that component in one undo step, each
type keeping its own parameter values (a value set here changes only the
type named).

**Items:** [`edit_def`](#cc_engine-commands-component-edit_def) · [`check_expr`](#cc_engine-commands-component-check_expr) · [`number`](#cc_engine-commands-component-number) · [`sketch_plane`](#cc_engine-commands-component-sketch_plane) · [`ComponentGet`](#cc_engine-commands-component-componentget) · [`ComponentParamAdd`](#cc_engine-commands-component-componentparamadd) · [`ComponentParamSet`](#cc_engine-commands-component-componentparamset) · [`ComponentParamDelete`](#cc_engine-commands-component-componentparamdelete) · [`ComponentRefPlaneAdd`](#cc_engine-commands-component-componentrefplaneadd) · [`ComponentRefPlaneSet`](#cc_engine-commands-component-componentrefplaneset) · [`ComponentRefPlaneDelete`](#cc_engine-commands-component-componentrefplanedelete) · [`ComponentRefLineAdd`](#cc_engine-commands-component-componentreflineadd) · [`ComponentRefLineDelete`](#cc_engine-commands-component-componentreflinedelete) · [`ComponentDimensionAdd`](#cc_engine-commands-component-componentdimensionadd) · [`ComponentDimensionSet`](#cc_engine-commands-component-componentdimensionset) · [`ComponentDimensionDelete`](#cc_engine-commands-component-componentdimensiondelete) · [`ComponentEqualAdd`](#cc_engine-commands-component-componentequaladd) · [`ComponentEqualDelete`](#cc_engine-commands-component-componentequaldelete)

<a id="cc_engine-commands-component-edit_def"></a>

### fn `edit_def`

```rust
pub(crate) fn edit_def<T>(s: &mut Session, r: &Ref, renames: &[(String, String)], change: impl FnOnce(&mut ComponentDef) -> Result<T>) -> Result<T>
```

Change the definition of the component of type `r` with `change`, check
it and write it to every type of the component in one undo step. The
type named takes the new parameter values; the others keep theirs
(following `renames`, `[old, new]`), and take new parameters' values.

<a id="cc_engine-commands-component-check_expr"></a>

### fn `check_expr`

```rust
pub(crate) fn check_expr(text: &str) -> Result<String>
```

An expression that must evaluate: a number, or names of the component.

<a id="cc_engine-commands-component-number"></a>

### fn `number`

```rust
pub(crate) fn number(v: f64) -> String
```

A number written so the expression parser reads it back exactly.

<a id="cc_engine-commands-component-sketch_plane"></a>

### fn `sketch_plane`

```rust
pub(crate) fn sketch_plane(name: &str) -> Result<SketchPlane>
```

<a id="cc_engine-commands-component-componentget"></a>

### struct `ComponentGet`

```rust
pub struct ComponentGet
```

The component of a type, as the modeling environment shows it: the
definition, the value of every parameter and reference plane, the value
of each dimension, where each connector is, the problems found, and the
component's types with their parameter values. A title block's pictures
show as `format`, `width`, `height` (pixels) and `bytes`, not their bytes.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.


<a id="cc_engine-commands-component-componentparamadd"></a>

### struct `ComponentParamAdd`

```rust
pub struct ComponentParamAdd
```

Add a parameter to a component (to every type, with the same value).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.

- `name: String`

  Name used in expressions (letters, digits and `_`, not starting with a digit).

- `value: Option<f64>`

  Value (meters for lengths, degrees for angles; default 0).

- `kind: Option<String>`

  `length` (default), `angle`, `number`, `boolean` (yes or no: value 1
  or 0, which expressions and piece conditions read) or `text` (a
  title block's per-sheet field, with `instance`).

- `instance: Option<bool>`

  Elements may override the value (sheets, for a title block's text parameter).

- `text: Option<String>`

  Value of a `text` parameter (default empty).

- `label: Option<String>`

  Shown instead of the name among a placed component's options.

- `group: Option<String>`

  The heading it is listed under among a placed component's options.

- `hidden: Option<bool>`

  Left out of a placed component's options (a value the component computes with).

- `min: Option<f64>`

  The least a numeric value may be.

- `max: Option<f64>`

  The most a numeric value may be (with `min`, the options show a slider).


<a id="cc_engine-commands-component-componentparamset"></a>

### struct `ComponentParamSet`

```rust
pub struct ComponentParamSet
```

Change a component parameter: its value (for the type named only), kind,
whether elements may override it, its name (every expression, dimension,
action and type follows a rename), or how a placed component's options
show it: its `label`, the `group` it is listed under, whether it is
`hidden` there, and the range (`min`, `max`) its value stays in.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name (the value changes for this type).

- `name: String`

  The parameter's current name.

- `value: Option<f64>`

  New value for the type named.

- `kind: Option<String>`

  `length`, `angle`, `number` or `boolean`.

- `instance: Option<bool>`

  Elements may override the value.

- `rename: Option<String>`

  New name.

- `label: Option<String>`

  Shown instead of the name among a placed component's options (empty: the name).

- `group: Option<String>`

  The heading it is listed under among a placed component's options (empty: none).

- `hidden: Option<bool>`

  Left out of a placed component's options.

- `min: Option<f64>`

  The least a numeric value may be.

- `max: Option<f64>`

  The most a numeric value may be.

- `clear_range: bool`

  Remove the range (`min` and `max`).


<a id="cc_engine-commands-component-componentparamdelete"></a>

### struct `ComponentParamDelete`

```rust
pub struct ComponentParamDelete
```

Remove a component parameter; refused while an expression reads it.
Dimensions it labels lose the label (their planes keep their place).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.

- `name: String`

  The parameter's name.


<a id="cc_engine-commands-component-componentrefplaneadd"></a>

### struct `ComponentRefPlaneAdd`

```rust
pub struct ComponentRefPlaneAdd
```

Add a reference plane to a component: square to `axis` (`x`: a left/right
plane, `y`: front/back, `z`: a height), at the position `at`, an
expression that may read parameters and other planes (`Left + Width`).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.

- `axis: String`

  `x`, `y` or `z`.

- `at: String`

  Position along the axis (meters): a number or an expression.

- `name: Option<String>`

  Name (default `Plane1`, `Plane2`…).


<a id="cc_engine-commands-component-componentrefplaneset"></a>

### struct `ComponentRefPlaneSet`

```rust
pub struct ComponentRefPlaneSet
```

Move or rename a reference plane: `at` is its new position (an
expression); a rename follows into every expression and dimension.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.

- `name: String`

  The plane's current name.

- `at: Option<String>`

  New position: a number or an expression.

- `rename: Option<String>`

  New name.


<a id="cc_engine-commands-component-componentrefplanedelete"></a>

### struct `ComponentRefPlaneDelete`

```rust
pub struct ComponentRefPlaneDelete
```

Remove a reference plane and the dimensions on it; refused while an
expression reads it.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.

- `name: String`

  The plane's name.


<a id="cc_engine-commands-component-componentreflineadd"></a>

### struct `ComponentRefLineAdd`

```rust
pub struct ComponentRefLineAdd
```

Add a reference line on one of the sketch planes (`plan`, `front` or
`side`, standing at `offset` along its normal axis): its ends are
`[u, v]` pairs of expressions in that plane.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.

- `plane: String`

  `plan`, `front` or `side`.

- `start: [String; 2]`

  First end `[u, v]`: numbers or expressions.

- `end: [String; 2]`

  Second end `[u, v]`.

- `offset: Option<String>`

  Position of the sketch plane along its normal axis (default 0).

- `name: Option<String>`

  Name (default `Line1`, `Line2`…).


<a id="cc_engine-commands-component-componentreflinedelete"></a>

### struct `ComponentRefLineDelete`

```rust
pub struct ComponentRefLineDelete
```

Remove a reference line.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.

- `name: String`

  The line's name.


<a id="cc_engine-commands-component-componentdimensionadd"></a>

### struct `ComponentDimensionAdd`

```rust
pub struct ComponentDimensionAdd
```

Dimension two parallel reference planes in a view (`plan`, `front` or
`side`, one that sees them edge-on). With `label`, a length parameter
drives it: the second plane moves to the first plus the parameter (the
parameter is created with the current distance when missing). A
`locked` one keeps its distance: the second plane follows the first.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.

- `view: String`

  `plan`, `front` or `side`.

- `from: String`

  The plane it measures from.

- `to: String`

  The plane it measures to (the one a label moves).

- `label: Option<String>`

  Parameter that drives the distance.

- `place: Option<f64>`

  Where the dimension line sits across the planes (meters, default 0).

- `locked: bool`

  Keep the distance: the second plane follows the first.


<a id="cc_engine-commands-component-componentdimensionset"></a>

### struct `ComponentDimensionSet`

```rust
pub struct ComponentDimensionSet
```

Change a dimension between reference planes: label it with a parameter
(`label`, created when missing), take its label off (`label: ""`, the
planes stay), lock or unlock it (`locked`: a locked dimension keeps its
distance, its moving plane following the other), move its line
(`place`) or give it a new `value` (the label's parameter for this type,
or the moving plane's position).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.

- `index: usize`

  The dimension's index (from `component_get`).

- `label: Option<String>`

  Parameter that drives it; empty to take the label off.

- `value: Option<f64>`

  New distance (meters).

- `place: Option<f64>`

  Where the dimension line sits across the planes.

- `locked: Option<bool>`

  Lock (`true`, at its distance) or unlock (`false`, the planes stay).


<a id="cc_engine-commands-component-componentdimensiondelete"></a>

### struct `ComponentDimensionDelete`

```rust
pub struct ComponentDimensionDelete
```

Remove a dimension between reference planes (the planes stay; a locked
one's moving plane no longer follows).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.

- `index: usize`

  The dimension's index.


<a id="cc_engine-commands-component-componentequaladd"></a>

### struct `ComponentEqualAdd`

```rust
pub struct ComponentEqualAdd
```

Keep the plane `middle` halfway between the parallel planes `a` and `b`
(an equality, EQ): its position becomes `(a + b) / 2`, so it follows
whatever moves them. When the middle cannot move (an origin plane, or one
a labeled or locked dimension sets), an outer plane moves instead: with a
dimension between `a` and `b`, the plane it measures from goes half of it
from the middle (a `Width` centered on `CenterX`), else one outer plane
mirrors the other. Shown in `view` (`plan`, `front` or `side`) as two
equal dimensions.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.

- `view: String`

  `plan`, `front` or `side`.

- `a: String`

  One outer plane.

- `middle: String`

  The plane kept halfway (not an origin plane).

- `b: String`

  The other outer plane.

- `place: Option<f64>`

  Where the dimensions' line sits across the planes (meters, default 0).


<a id="cc_engine-commands-component-componentequaldelete"></a>

### struct `ComponentEqualDelete`

```rust
pub struct ComponentEqualDelete
```

Remove an equality (EQ); its middle plane stays halfway as written.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.

- `index: usize`

  The equality's index (from `component_get`).


<a id="mod-cc_engine-commands-component_connector"></a>

## `cc_engine::commands::component_connector`

<sub>`crates/cc_engine/src/commands/component_connector.rs`</sub>

Connectors of a component: the points where pipes and conduits join it
(a toilet's water inlet and sewer outlet, an outlet's electrical
connection), each with the kind of system it takes, a position and a
diameter as expressions, and the direction runs leave it. A reference
plane's name in a coordinate locks the connector to that plane.

**Items:** [`MAX_CONNECTORS`](#cc_engine-commands-component_connector-max_connectors) · [`DIRECTIONS`](#cc_engine-commands-component_connector-directions) · [`direction_name`](#cc_engine-commands-component_connector-direction_name) · [`ComponentConnectorAdd`](#cc_engine-commands-component_connector-componentconnectoradd) · [`ComponentConnectorSet`](#cc_engine-commands-component_connector-componentconnectorset) · [`ComponentConnectorDelete`](#cc_engine-commands-component_connector-componentconnectordelete)

<a id="cc_engine-commands-component_connector-max_connectors"></a>

### const `MAX_CONNECTORS`

```rust
pub(crate) const MAX_CONNECTORS: usize
```

Most connectors of a component.

<a id="cc_engine-commands-component_connector-directions"></a>

### const `DIRECTIONS`

```rust
pub const DIRECTIONS: [(&str, ConnectorDirection); 6]
```

Names of the connector directions in commands.

<a id="cc_engine-commands-component_connector-direction_name"></a>

### fn `direction_name`

```rust
pub fn direction_name(d: ConnectorDirection) -> &'static str
```

The command name of a direction.

<a id="cc_engine-commands-component_connector-componentconnectoradd"></a>

### struct `ComponentConnectorAdd`

```rust
pub struct ComponentConnectorAdd
```

Add a connector to a component: where a pipe or conduit of `system`
joins it. `x`, `y` and `z` place it in the component's frame (numbers or
expressions; a reference plane's name locks it to that plane), and
`direction` is the way runs leave it.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.

- `name: Option<String>`

  Name (default `Connector1`, `Connector2`…).

- `system: Option<String>`

  Kind of system: `cold_water` (default), `hot_water`, `sanitary`,
  `vent`, `rainwater`, `power` or `lighting`.

- `x: Option<ExprArg>`

  Position across the component (default 0).

- `y: Option<ExprArg>`

  Position front to back (default 0).

- `z: Option<ExprArg>`

  Height (default 0).

- `direction: Option<String>`

  Which way runs leave it: `down` (default), `up`, `front`, `back`, `left` or `right`.

- `diameter: Option<ExprArg>`

  Outside diameter of the run it takes, meters (default: unset).


<a id="cc_engine-commands-component_connector-componentconnectorset"></a>

### struct `ComponentConnectorSet`

```rust
pub struct ComponentConnectorSet
```

Change a connector of a component: its name, kind of system, position
(`x`, `y`, `z`, numbers or expressions; a reference plane's name locks it
to that plane), direction or diameter (empty to clear it).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.

- `index: usize`

  The connector's index (from `component_get`).

- `name: Option<String>`

  New name.

- `system: Option<String>`

  Kind of system: `cold_water`, `hot_water`, `sanitary`, `vent`, `rainwater`, `power` or `lighting`.

- `x: Option<ExprArg>`

  Position across the component.

- `y: Option<ExprArg>`

  Position front to back.

- `z: Option<ExprArg>`

  Height.

- `direction: Option<String>`

  Which way runs leave it: `down`, `up`, `front`, `back`, `left` or `right`.

- `diameter: Option<ExprArg>`

  Outside diameter of the run it takes, meters (empty to clear it).


<a id="cc_engine-commands-component_connector-componentconnectordelete"></a>

### struct `ComponentConnectorDelete`

```rust
pub struct ComponentConnectorDelete
```

Remove a connector of a component.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.

- `index: usize`

  The connector's index.


<a id="mod-cc_engine-commands-component_host"></a>

## `cc_engine::commands::component_host`

<sub>`crates/cc_engine/src/commands/component_host.rs`</sub>

Components made for walls and ceilings, and what placed ones hold on to
(see `cc_core::component_host`).

**Items:** [`WALL_REACH`](#cc_engine-commands-component_host-wall_reach) · [`HostedPlace`](#cc_engine-commands-component_host-hostedplace) · [`hosted_place`](#cc_engine-commands-component_host-hosted_place) · [`ComponentHostingSet`](#cc_engine-commands-component_host-componenthostingset) · [`ComponentHostSet`](#cc_engine-commands-component_host-componenthostset)

<a id="cc_engine-commands-component_host-wall_reach"></a>

### const `WALL_REACH`

```rust
pub const WALL_REACH: f64
```

How far from a wall's face a component made for walls finds it, meters.

<a id="cc_engine-commands-component_host-hostedplace"></a>

### struct `HostedPlace`

```rust
pub struct HostedPlace
```

Where a component goes on its host.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `position: DVec2`
- `rotation_deg: f64`
- `base_offset: Option<f64>`

  Its base above the level, when the host sets it (a ceiling).

- `host: ComponentHost`

<a id="cc_engine-commands-component_host-hosted_place"></a>

### fn `hosted_place`

```rust
pub fn hosted_place(p: &Project, def: &ComponentDef, level: LevelId, at: DVec2, rotation: f64, host: Option<ElementId>) -> Result<HostedPlace>
```

Where a component `def` picked at `at` goes: with its back against the
face of the wall there, turned `rotation` degrees from facing the room;
or with its top against the ceiling over it. On `host` when given, else
on what the component is made for near `at`.

<a id="cc_engine-commands-component_host-componenthostingset"></a>

### struct `ComponentHostingSet`

```rust
pub struct ComponentHostingSet
```

Say what a component is made to be placed on: `free` (anywhere), `wall`
or `ceiling`. One made for walls is placed against the face of the wall
at the point picked, facing the room (its back is its +Y side); one made
for ceilings hangs from the ceiling over the point. Components already
placed stay as they are.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.

- `hosting: String`

  `free`, `wall` or `ceiling`.


<a id="cc_engine-commands-component_host-componenthostset"></a>

### struct `ComponentHostSet`

```rust
pub struct ComponentHostSet
```

Make placed components hold on to a wall or ceiling, where they stand:
they then follow it when it moves, turns, is flipped or changes
thickness or height, and are deleted with it. Without `host`, each takes
the wall within half a meter, or else the ceiling over it. `detach` lets
them go.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `elements: Vec<u64>`

  Component element ids.

- `host: Option<u64>`

  The wall or ceiling element id.

- `detach: bool`

  Let go of what they are on.


<a id="mod-cc_engine-commands-component_piece"></a>

## `cc_engine::commands::component_piece`

<sub>`crates/cc_engine/src/commands/component_piece.rs`</sub>

Pieces of a component drawn as sketches: an outline on the plan, front
or side plane extruded along the plane's normal, revolved about an axis
in it, swept along a path or blended into a second outline; solid or
void. Coordinates are expressions, so a reference
plane's name locks a point (or the start and end) to that plane.

**Items:** [`ExprArg`](#cc_engine-commands-component_piece-exprarg) · [`SketchPointArg`](#cc_engine-commands-component_piece-sketchpointarg) · [`BezierArg`](#cc_engine-commands-component_piece-bezierarg) · [`EllipseArg`](#cc_engine-commands-component_piece-ellipsearg) · [`profile_points`](#cc_engine-commands-component_piece-profile_points) · [`ComponentPieceAdd`](#cc_engine-commands-component_piece-componentpieceadd) · [`ComponentPieceSet`](#cc_engine-commands-component_piece-componentpieceset) · [`ComponentPieceArray`](#cc_engine-commands-component_piece-componentpiecearray) · [`ComponentPieceNest`](#cc_engine-commands-component_piece-componentpiecenest) · [`depth_end`](#cc_engine-commands-component_piece-depth_end) · [`ComponentPieceDelete`](#cc_engine-commands-component_piece-componentpiecedelete)

<a id="cc_engine-commands-component_piece-exprarg"></a>

### enum `ExprArg`

```rust
pub enum ExprArg
```

A number or an expression of the component.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Deserialize`, `Serialize`, `JsonSchema`

**Variants**

- `Number(f64)`
- `Text(String)`

**Methods**

- `pub(crate) fn text(&self) -> Result<String>`

<a id="cc_engine-commands-component_piece-sketchpointarg"></a>

### struct `SketchPointArg`

```rust
pub struct SketchPointArg
```

A point of a sketch: `u`, `v` in its plane (numbers or expressions; a
plane's name locks the coordinate to it), and `radius` to make the
segment to the next point an arc (positive bulging outwards),
`ellipse` a part of an ellipse, or `bezier` a cubic Bézier curve (a
spline's segment) by its two handles.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Deserialize`, `Serialize`, `JsonSchema`

**Fields**

- `u: ExprArg`
- `v: ExprArg`
- `radius: Option<ExprArg>`
- `ellipse: Option<EllipseArg>`
- `bezier: Option<BezierArg>`

**Methods**

- `pub fn new(u: impl Into<String>, v: impl Into<String>, radius: &str) -> Self`

  A straight or arc point (`radius` empty: straight).

- `pub fn of(p: &ProfilePoint) -> Self`

  The argument that writes `p` back.


<a id="cc_engine-commands-component_piece-bezierarg"></a>

### struct `BezierArg`

```rust
pub struct BezierArg
```

The two handles of a cubic Bézier segment to the next point.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Deserialize`, `Serialize`, `JsonSchema`

**Fields**

- `u1: ExprArg`

  The handle leaving the point, along the plane's U.

- `v1: ExprArg`

  The handle leaving the point, along the plane's V.

- `u2: ExprArg`

  The handle arriving at the next point, along U.

- `v2: ExprArg`

  The handle arriving at the next point, along V.


<a id="cc_engine-commands-component_piece-ellipsearg"></a>

### struct `EllipseArg`

```rust
pub struct EllipseArg
```

The ellipse the segment to the next point runs along.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Deserialize`, `Serialize`, `JsonSchema`

**Fields**

- `u: ExprArg`

  Center, along the plane's U.

- `v: ExprArg`

  Center, along the plane's V.

- `rx: ExprArg`

  Semi-axis along the ellipse's own first axis.

- `ry: ExprArg`

  Semi-axis along its second axis.

- `rotation: Option<ExprArg>`

  Angle of the first axis from U, degrees (default 0).

- `clockwise: bool`

  Runs clockwise from the point to the next (default counter-clockwise).


<a id="cc_engine-commands-component_piece-profile_points"></a>

### fn `profile_points`

```rust
pub(crate) fn profile_points(points: &[SketchPointArg]) -> Result<Vec<ProfilePoint>>
```

<a id="cc_engine-commands-component_piece-componentpieceadd"></a>

### struct `ComponentPieceAdd`

```rust
pub struct ComponentPieceAdd
```

Add a piece drawn as a sketch on the `plan`, `front` or `side` plane: an
`extrusion` of the closed outline from `start` to `end` along the plane's
normal (Z for the plan, Y for the front, X for the side); a
`revolution` about the line u = `axis` of the plane, `angle` degrees
(default 360); a `sweep` of the closed outline (`points`: u to the left
of the path, v along the normal) along the open `path` drawn on the
plane at `start`, mitered at its corners; or a `blend` from the outline
at `start` to the `top` outline at `end`. Coordinates are numbers or expressions; a reference
plane's name locks a coordinate (or `start`, `end`, `axis`) to that
plane, so the piece follows it. With `void`, the piece is cut out of the
solid pieces it overlaps. With `visible`, the piece is part of the
component only while that condition is not zero.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.

- `kind: Option<String>`

  `extrusion` (default), `revolution`, `sweep` or `blend`.

- `plane: String`

  `plan`, `front` or `side`.

- `points: Vec<SketchPointArg>`

  The closed outline, in order (a sweep's section, a blend's bottom).

- `path: Option<Vec<SketchPointArg>>`

  Sweeps: the open path the section follows.

- `top: Option<Vec<SketchPointArg>>`

  Blends: the closed outline at `end`.

- `start: Option<ExprArg>`

  Where the sketch plane stands along its normal (default 0).

- `end: Option<ExprArg>`

  Extrusions and blends: where they end along the normal (default 0.1 past `start`).

- `axis: Option<ExprArg>`

  Revolutions: the axis, u = `axis` in the sketch plane.

- `angle: Option<ExprArg>`

  Revolutions: degrees turned (default 360).

- `void: bool`

  Cut out of the solid pieces it overlaps.

- `name: Option<String>`

  Name (default `Piece1`, `Piece2`…).

- `material: Option<String>`

  Project material name.

- `visible: Option<String>`

  A condition over the parameters (an expression, such as `Open` or
  `Width > 1.2`): the piece is part of the component only while it is
  not zero (default: always).


<a id="cc_engine-commands-component_piece-componentpieceset"></a>

### struct `ComponentPieceSet`

```rust
pub struct ComponentPieceSet
```

Change a piece of a component: its name, material, whether it is a void
or drawn in plans, and for sketched pieces their outline, `start`, `end`
(extrusions), `axis` and `angle` (revolutions).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.

- `index: usize`

  The piece's index (from `component_get`).

- `name: Option<String>`

  New name.

- `material: Option<String>`

  Project material name (empty for the default color).

- `void: Option<bool>`

  Cut out of the solid pieces it overlaps.

- `in_plan: Option<bool>`

  Drawn in plans.

- `detail: Option<Vec<String>>`

  The detail levels of the views that show the piece: any of
  `coarse`, `medium` and `fine` (all three by default).

- `points: Option<Vec<SketchPointArg>>`

  New outline (a sweep's section, a blend's bottom).

- `path: Option<Vec<SketchPointArg>>`

  Sweeps: new path.

- `top: Option<Vec<SketchPointArg>>`

  Blends: new top outline.

- `start: Option<ExprArg>`

  Where the sketch plane stands along its normal.

- `end: Option<ExprArg>`

  Extrusions: where they end along the normal.

- `axis: Option<ExprArg>`

  Revolutions: the axis, u = `axis` in the sketch plane.

- `angle: Option<ExprArg>`

  Revolutions: degrees turned.

- `visible: Option<String>`

  A condition over the parameters (an expression): the piece is part
  of the component only while it is not zero; empty for always.


<a id="cc_engine-commands-component_piece-componentpiecearray"></a>

### struct `ComponentPieceArray`

```rust
pub struct ComponentPieceArray
```

Repeat a piece of a component: along a line by the move `x`, `y`, `z`, or,
with an `angle`, about the vertical axis through (`x`, `y`). `count` is
how many there are, the piece itself included, and the move (or angle)
goes from each to the next, or, with `extent`, from the first to the
last. Each value is a number or an expression over the parameters and
reference planes, so the array follows the component's size: `count`
`Width / 0.15 + 1`, or `x` `Right - Left` with `extent` to keep its ends
on two planes. The count is rounded down and kept from 1 to 500.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.

- `index: usize`

  The piece's index (from `component_get`).

- `count: Option<ExprArg>`

  How many, the piece itself included; left out, the piece is no
  longer an array.

- `x: Option<ExprArg>`

  The move along the component's X, meters, or the axis's X (default 0).

- `y: Option<ExprArg>`

  The move along the component's Y, meters, or the axis's Y (default 0).

- `z: Option<ExprArg>`

  The move up, meters (default 0; not with an `angle`).

- `angle: Option<ExprArg>`

  Degrees counter-clockwise about the axis: makes the array radial.

- `extent: bool`

  The move or angle goes from the first to the last, not from each to
  the next.


**Methods**

- `pub fn of(type_ref: Ref, index: usize, array: Option<&PieceArray>) -> Self`

  The command that makes piece `index` the array `array` (none: a single piece).


<a id="cc_engine-commands-component_piece-componentpiecenest"></a>

### struct `ComponentPieceNest`

```rust
pub struct ComponentPieceNest
```

Put a component inside another as a piece (a handle on a door, chairs
around a table), or change one put in before (`index`). The piece keeps a
copy of the other component with the values of the type given; name that
type again in `component` to take a new copy after it changed. Its place,
rotation and the values of its parameters are numbers or expressions over
the parameters and reference planes of the component holding it. Repeat
it with `component_piece_array`; `component_piece_set` names it, gives it
a condition or a material for its pieces without one, and
`component_piece_delete` removes it.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component that holds the piece: id or name.

- `component: Option<Ref>`

  The type of the component put in: id or name (needed for a new piece).

- `index: Option<usize>`

  The piece to change (default: a new one).

- `name: Option<String>`

  Name (default: the component's).

- `x: Option<ExprArg>`

  Where its origin stands along X, meters (default 0).

- `y: Option<ExprArg>`

  Where its origin stands along Y, meters (default 0).

- `z: Option<ExprArg>`

  Where its origin stands up, meters (default 0).

- `rotation: Option<ExprArg>`

  Degrees turned counter-clockwise about its origin (default 0).

- `params: std::collections::BTreeMap<String, Option<ExprArg>>`

  Values for its number, length, angle and yes/no parameters, by name:
  numbers or expressions; null puts back the copy's own value.


<a id="cc_engine-commands-component_piece-depth_end"></a>

### fn `depth_end`

```rust
pub fn depth_end(start: &str, depth: &str) -> String
```

Where an extrusion ends, as an expression: `start + depth`, read back
plainly when the depth was written as `end - start`.

<a id="cc_engine-commands-component_piece-componentpiecedelete"></a>

### struct `ComponentPieceDelete`

```rust
pub struct ComponentPieceDelete
```

Remove a piece of a component (it may be left with none while it is shaped).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.

- `index: usize`

  The piece's index.


<a id="mod-cc_engine-commands-component_script"></a>

## `cc_engine::commands::component_script`

<sub>`crates/cc_engine/src/commands/component_script.rs`</sub>

Scripted components: writing a script piece (its declarations become the
component's parameters and hotspots), reading and setting parameter
values of a type or of placed elements, and moving hotspots. See
`cc_script::object` for the scripts themselves.

**Items:** [`ComponentScriptSet`](#cc_engine-commands-component_script-componentscriptset) · [`script_errors`](#cc_engine-commands-component_script-script_errors) · [`ComponentParamsGet`](#cc_engine-commands-component_script-componentparamsget) · [`ComponentActionAdd`](#cc_engine-commands-component_script-componentactionadd) · [`ComponentActionSet`](#cc_engine-commands-component_script-componentactionset) · [`ComponentActionDelete`](#cc_engine-commands-component_script-componentactiondelete) · [`ComponentInteract`](#cc_engine-commands-component_script-componentinteract) · [`ComponentParamsSet`](#cc_engine-commands-component_script-componentparamsset) · [`ComponentHotspotMove`](#cc_engine-commands-component_script-componenthotspotmove)

<a id="cc_engine-commands-component_script-componentscriptset"></a>

### struct `ComponentScriptSet`

```rust
pub struct ComponentScriptSet
```

Write the Lua source of a script piece of a component: the piece named,
or a new script piece. What the script declares becomes the component's
parameters and hotspots (values of those still declared are kept); a
script that does not load is refused, one that fails while building its
pieces is kept and its error returned.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.

- `source: String`

  The Lua source: `param.length { "width", default = 1 }` declarations and a
  `geometry(p)` function returning pieces (`box`, `cylinder`, `extrusion`,
  `profile`, `revolution`, `sweep`, `blend`, `mesh`).

- `piece: Option<String>`

  The script piece to change; a new piece when left out.

- `name: Option<String>`

  Name of a new piece (default `Script1`, `Script2`…).

- `material: Option<String>`

  Material of the pieces that set none (project material name).


<a id="cc_engine-commands-component_script-script_errors"></a>

### fn `script_errors`

```rust
pub(crate) fn script_errors(p: &Project, ty: ElementTypeId, def: &ComponentDef, element: Option<ElementId>) -> Vec<String>
```

The errors of a type's script pieces, run with the type's values or an
element's.

<a id="cc_engine-commands-component_script-componentparamsget"></a>

### struct `ComponentParamsGet`

```rust
pub struct ComponentParamsGet
```

The parameters and hotspots of a component type, with the type's values;
or of placed components (all of one component), with the value they
share or `mixed` where they differ.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Option<Ref>`

  A type of the component: id or name (leave out with `elements`).

- `elements: Vec<u64>`

  Placed components of one component (leave out with `type`).


<a id="cc_engine-commands-component_script-componentactionadd"></a>

### struct `ComponentActionAdd`

```rust
pub struct ComponentActionAdd
```

Give a component an action: what a click on a placed component with the
Interact tool (or `component_interact`) does. It gives the instance
parameter `param` its next value: a boolean flips, a choice takes its
next choice, and a length, angle or number the next of `values` (back
to the first after the last), so a door swings open and shut
(`"values": [0, 90]` on its angle) or a drawer slides out without the
element's properties being edited. The first action is the default one.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.

- `name: String`

  Name, unique in the component.

- `param: String`

  The instance parameter it changes.

- `label: Option<String>`

  Shown instead of the name.

- `values: Vec<f64>`

  The values a length, angle or number steps through (two or more; meters, degrees).


<a id="cc_engine-commands-component_script-componentactionset"></a>

### struct `ComponentActionSet`

```rust
pub struct ComponentActionSet
```

Change an action of a component: its name, label, the parameter it
changes or the values it steps through (see `component_action_add`).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.

- `name: String`

  The action's current name.

- `rename: Option<String>`

  New name.

- `label: Option<String>`

  New label (empty: the name is shown).

- `param: Option<String>`

  The instance parameter it changes.

- `values: Option<Vec<f64>>`

  The values a length, angle or number steps through.


<a id="cc_engine-commands-component_script-componentactiondelete"></a>

### struct `ComponentActionDelete`

```rust
pub struct ComponentActionDelete
```

Remove an action of a component.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the component: id or name.

- `name: String`

  The action's name.


<a id="cc_engine-commands-component_script-componentinteract"></a>

### struct `ComponentInteract`

```rust
pub struct ComponentInteract
```

Run an action of a placed component, as a click with the Interact tool
does: its parameter takes its next value on this element alone (see
`component_action_add`). Without `action`, the component's first one.
One undo step.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `element: u64`

  The placed component.

- `action: Option<String>`

  The action's name (default: the component's first action).


<a id="cc_engine-commands-component_script-componentparamsset"></a>

### struct `ComponentParamsSet`

```rust
pub struct ComponentParamsSet
```

Set a parameter of a component type (every element of the type follows)
or the instance value of placed components (all of one component; the
parameter must be an instance one). Values: numbers (meters, degrees),
true/false, texts, choice keys or material names. One undo step; when
any target refuses the value nothing changes.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Option<Ref>`

  A type of the component: id or name (leave out with `elements`).

- `elements: Vec<u64>`

  Placed components of one component (leave out with `type`).

- `name: String`

  The parameter's name.

- `value: Value`

  The new value.


<a id="cc_engine-commands-component_script-componenthotspotmove"></a>

### struct `ComponentHotspotMove`

```rust
pub struct ComponentHotspotMove
```

Move a hotspot of a placed component (what its script reads as
`p.<name>`). The point is in the component's frame (meters from the
insertion point, x to its right, y to its back, z up) unless `world`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `element: u64`

  The placed component.

- `name: String`

  The hotspot's name.

- `point: [f64; 3]`

  The new position `[x, y, z]`.

- `world: bool`

  The point is in project coordinates (z absolute) instead of the component's frame.


<a id="mod-cc_engine-commands-connection"></a>

## `cc_engine::commands::connection`

<sub>`crates/cc_engine/src/commands/connection.rs`</sub>

Steel and timber connections (see `cc_core::connection`): placing them
on member ends, the checks `element_set` runs on them and the values
`element_get` derives.

**Items:** [`new_connection_type`](#cc_engine-commands-connection-new_connection_type) · [`params_arg`](#cc_engine-commands-connection-params_arg) · [`ConnectionsCreate`](#cc_engine-commands-connection-connectionscreate) · [`check`](#cc_engine-commands-connection-check) · [`derived`](#cc_engine-commands-connection-derived)

<a id="cc_engine-commands-connection-new_connection_type"></a>

### fn `new_connection_type`

```rust
pub fn new_connection_type(id: ElementTypeId) -> ElementType
```

The type a project gets with its first connection.

<a id="cc_engine-commands-connection-params_arg"></a>

### fn `params_arg`

```rust
pub(crate) fn params_arg(kind: ConnectionKind, patch: &Value) -> Result<ConnectionParams>
```

`kind`'s defaults with `patch` merged in, every name known and every value in range.

<a id="cc_engine-commands-connection-connectionscreate"></a>

### struct `ConnectionsCreate`

```rust
pub struct ConnectionsCreate
```

Place steel or timber connections of one `kind` at every member end that
suits it: `base_plate` under columns; `end_plate` and `timber_bolts` at
beam ends that stop at a column; `fin_plate` at beam ends at a column or
another beam; `hanger` at beam ends at another beam. Ends that already
have a connection are skipped. Plates and bolts follow their member.
One undo step; returns the new ids (`created`) and how many ends were
`skipped`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `kind: String`

  `base_plate`, `end_plate`, `fin_plate`, `timber_bolts` or `hanger`.

- `members: Vec<u64>`

  Column ids (base plates) or beam ids (the other kinds); default: every one of `level`.

- `level: Option<Ref>`

  Level id or name when no `members` are given (default: the active level, else every level); ignored with `members`.

- `params: Option<Value>`

  Sizes to change from the kind's defaults, meters: `thickness`, `width` and `length` (0: from the
  member's section plus `edge`), `bolt_diameter`, `rows` and `columns` (1 to 10), `spacing`, `edge`,
  `anchor_length`. Lengths are 0.001 to 2.


<a id="cc_engine-commands-connection-check"></a>

### fn `check`

```rust
pub(crate) fn check(old: &Connection, new: &Connection) -> Result<()>
```

`element_set` on a connection: it keeps its member, end and kind, and
its sizes stay in range.

<a id="cc_engine-commands-connection-derived"></a>

### fn `derived`

```rust
pub(crate) fn derived(g: &cc_geom::connection::ConnectionGeom, out: &mut serde_json::Map<String, Value>)
```

`element_get`'s derived values of a connection.

<a id="mod-cc_engine-commands-create"></a>

## `cc_engine::commands::create`

<sub>`crates/cc_engine/src/commands/create.rs`</sub>

Creating elements, with the same defaults as the drawing tools.

**Items:** [`top`](#cc_engine-commands-create-top) · [`create`](#cc_engine-commands-create-create) · [`WallCreate`](#cc_engine-commands-create-wallcreate) · [`arc_bulge`](#cc_engine-commands-create-arc_bulge) · [`check_bulge`](#cc_engine-commands-create-check_bulge) · [`check_arc`](#cc_engine-commands-create-check_arc) · [`check_beam_arc`](#cc_engine-commands-create-check_beam_arc) · [`HostedArgs`](#cc_engine-commands-create-hostedargs) · [`hosted_at`](#cc_engine-commands-create-hosted_at) · [`DoorCreate`](#cc_engine-commands-create-doorcreate) · [`WindowCreate`](#cc_engine-commands-create-windowcreate) · [`SketchArgs`](#cc_engine-commands-create-sketchargs) · [`sketched`](#cc_engine-commands-create-sketched) · [`sketch`](#cc_engine-commands-create-sketch) · [`FloorCreate`](#cc_engine-commands-create-floorcreate) · [`CeilingCreate`](#cc_engine-commands-create-ceilingcreate) · [`RoofCreate`](#cc_engine-commands-create-roofcreate) · [`check_roof_holes`](#cc_engine-commands-create-check_roof_holes) · [`check_openings`](#cc_engine-commands-create-check_openings) · [`check_roof_edges`](#cc_engine-commands-create-check_roof_edges) · [`RoofEdgeSet`](#cc_engine-commands-create-roofedgeset) · [`FloorOpeningAdd`](#cc_engine-commands-create-flooropeningadd) · [`FloorOpeningRemove`](#cc_engine-commands-create-flooropeningremove) · [`RoofOpeningRemove`](#cc_engine-commands-create-roofopeningremove) · [`RoomCreate`](#cc_engine-commands-create-roomcreate) · [`RoomSeparatorCreate`](#cc_engine-commands-create-roomseparatorcreate) · [`grids`](#cc_engine-commands-create-grids) · [`GridCreate`](#cc_engine-commands-create-gridcreate) · [`GridFromWalls`](#cc_engine-commands-create-gridfromwalls) · [`ColumnCreate`](#cc_engine-commands-create-columncreate) · [`BeamCreate`](#cc_engine-commands-create-beamcreate) · [`justification`](#cc_engine-commands-create-justification) · [`RailingCreate`](#cc_engine-commands-create-railingcreate) · [`ComponentPlace`](#cc_engine-commands-create-componentplace)

<a id="cc_engine-commands-create-top"></a>

### fn `top`

```rust
pub(crate) fn top(p: &Project, top_level: Option<&Ref>, top_offset: Option<f64>) -> Result<Option<WallTop>>
```

A top constraint: attached to a level (with an offset) or a fixed height.

<a id="cc_engine-commands-create-create"></a>

### fn `create`

```rust
pub(crate) fn create(s: &mut Session, tx: String, level: LevelId, category: Category, ty: Option<&Ref>, kind: ElementKind) -> Result<Value>
```

<a id="cc_engine-commands-create-wallcreate"></a>

### struct `WallCreate`

```rust
pub struct WallCreate
```

Create a wall from `start` to `end` on a level: straight, or an arc
through `mid` (or with a `bulge` or a `radius`); or a spline wall, a smooth
free-form curve from `start` `through` points to `end`, or by its
`control` points. Its top is `height` above its base, or attached to
`top_level` (plus `top_offset`). A spline wall takes no doors, windows,
niches, profile, attached top, reinforcement or framing yet, and no
curtain wall type.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `start: Point`

  Start point of the wall line.

- `end: Point`

  End point of the wall line.

- `through: Option<Vec<Point>>`

  Spline walls: the points `[x, y]` the wall line passes through between `start` and `end`, in
  order (at most 63; none makes a straight spline): a smooth curve through them all, whose
  bends must leave the face inside them a radius of 5 cm at least.

- `control: Option<Vec<Point>>`

  Spline walls: the control points of the cubic Bézier segments of the wall line (`p0, c1, c2,
  p1, c1, c2, p2…`, 3n + 1 of them for n segments, at most 64; as `element_get` shows them in
  `params.spline.control`), from `start` (`p0`) to `end` (the last), its direction carrying on
  where segments join. Instead of `through`.

- `mid: Option<Point>`

  A point on the arc between the ends: makes an arc wall through the three points.

- `bulge: Option<f64>`

  Arc walls: tan(sweep / 4), positive when the arc turns counter-clockwise from `start`
  to `end` (1 is a half circle; at most 10 either way). Ignored when `mid` is given.

- `radius: Option<f64>`

  Arc walls: the radius in meters, positive when the arc turns counter-clockwise from
  `start` to `end`, negative clockwise; at least half the distance between the ends.
  Ignored when `mid` or `bulge` is given.

- `major_arc: Option<bool>`

  With `radius`: take the longer of the two arcs (default: the shorter).

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `type_ref: Option<Ref>`

  Wall type id or name (default: the default wall type).

- `height: Option<f64>`

  Unconnected height in meters (default 3; 10'-0" in imperial projects).

- `top_level: Option<Ref>`

  Level the top is attached to, instead of a height.

- `top_offset: Option<f64>`

  Offset of the top from `top_level`, meters.

- `base_offset: Option<f64>`

  Base offset from the level, meters.

- `location_line: Option<String>`

  Which line of the wall `start`-`end` is: `Centerline` (default), `CoreCenter`,
  `FinishExterior`, `FinishInterior`, `CoreExterior` or `CoreInterior`.

- `structural: Option<bool>`

  A structural wall, one that takes reinforcement (default: as the wall type says; the
  template's concrete wall types are structural, its masonry and partitions are not).
  Changing the wall's type later leaves it as it is.

- `profile: Option<Vec<super::sketch::CurveArg>>`

  An elevation profile (see `wall_profile_set`): the outline of the wall's face as curves in its
  elevation frame, `[u, z]` meters along `start`→`end` and above its base. Straight walls only.

- `cross_section: Option<String>`

  How the body stands: `Vertical` (default) or `Slanted`, leaning by `slant_angle` about its
  base (straight walls that are not curtain walls, with no profile).

- `slant_angle: Option<f64>`

  Slanted walls: the lean from the vertical in degrees, at most 75 either way: positive
  toward the exterior (left) face, negative toward the interior face. Given alone, it makes
  the wall slanted. The layers keep their thicknesses measured horizontally.


<a id="cc_engine-commands-create-arc_bulge"></a>

### fn `arc_bulge`

```rust
pub(crate) fn arc_bulge(start: glam::DVec2, end: glam::DVec2, mid: Option<Point>, bulge: Option<f64>, radius: Option<f64>, major: Option<bool>) -> Result<f64>
```

The bulge of the line or arc from `start` to `end`: through `mid`, else
`bulge`, else of `radius` (signed: positive counter-clockwise; the longer
arc when `major`), else 0 (straight).

<a id="cc_engine-commands-create-check_bulge"></a>

### fn `check_bulge`

```rust
pub(crate) fn check_bulge(bulge: f64) -> Result<f64>
```

A bulge within the range arcs accept.

<a id="cc_engine-commands-create-check_arc"></a>

### fn `check_arc`

```rust
pub(crate) fn check_arc(p: &Project, type_id: cc_core::ElementTypeId, wall: &Wall) -> Result<()>
```

An arc wall must leave room inside its curve for its thickness.

<a id="cc_engine-commands-create-check_beam_arc"></a>

### fn `check_beam_arc`

```rust
pub(crate) fn check_beam_arc(p: &Project, type_id: cc_core::ElementTypeId, beam: &Beam) -> Result<()>
```

An arc beam is level and must leave room inside its curve for its width.

<a id="cc_engine-commands-create-hostedargs"></a>

### struct `HostedArgs`

```rust
pub struct HostedArgs
```

Parameters shared by doors and windows.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`

**Fields**

- `wall: Option<u64>`

  Id of the host wall; omit it to use the wall nearest `point`.

- `offset: Option<f64>`

  Distance along the wall from its start to the opening's center, meters.

- `point: Option<Point>`

  A point near the wall: the opening is centered at its projection, on its side.

- `sill: Option<f64>`

  Sill height (default: the type's default sill for windows, 0 for doors).

- `type_ref: Option<Ref>`

  Door or window type id or name (default: the default type).

- `flip_facing: Option<bool>`

  Face the other side of the wall.

- `flip_hand: Option<bool>`

  Hinge on the other jamb.


<a id="cc_engine-commands-create-hosted_at"></a>

### fn `hosted_at`

```rust
pub(crate) fn hosted_at(p: &Project, a: &HostedArgs, ty: &cc_core::ElementType) -> Result<(Hosted, LevelId)>
```

Where an element of type `ty` (a door, a window, a niche) goes in the
wall the arguments name, and that wall's level.

<a id="cc_engine-commands-create-doorcreate"></a>

### struct `DoorCreate`

```rust
pub struct DoorCreate
```

Place a door in a wall (centered on the wall unless `offset` or `point` is given).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `args: HostedArgs`

<a id="cc_engine-commands-create-windowcreate"></a>

### struct `WindowCreate`

```rust
pub struct WindowCreate
```

Place a window in a wall (centered on the wall unless `offset` or `point` is given).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `args: HostedArgs`

<a id="cc_engine-commands-create-sketchargs"></a>

### struct `SketchArgs`

```rust
pub struct SketchArgs
```

Parameters shared by floors, ceilings and roofs.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`

**Fields**

- `boundary: Option<Vec<Point>>`

  Closed outline (at least 3 points); omit with `from_walls` or `curves`.

- `curves: Option<Vec<super::sketch::CurveArg>>`

  The outline drawn with curves (lines, arcs, circles, ellipses, rectangles,
  polygons) instead of `boundary`; loops inside the outline are openings
  (floors and roofs). The element keeps the curves (see `sketch_get`).

- `from_walls: bool`

  Follow the outer boundary of the walls of the level, leaving interior walls out
  (exterior faces; interior faces for ceilings).

- `wall_face: Option<String>`

  With `from_walls`: the face of each wall the outline follows, `FinishExterior`, `FinishInterior`,
  `CoreExterior`, `CoreInterior`, `CoreCenter` or `Centerline`, where exterior is the side outside the
  loop of walls and the core is a wall's structure layers. Each side goes to that face of its own wall.
  Without it the outline is the walls' boundary moved out (in, for ceilings) by half the thickest wall.

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `type_ref: Option<Ref>`

  Type id or name (default: the category's default type).

- `offset: Option<f64>`

  Floors: top above the level (default 0). Ceilings: bottom above the level (default 2.6; 8'-0" in
  imperial projects).
  Roofs: base above the level (default: top of the tallest wall).


<a id="cc_engine-commands-create-sketched"></a>

### fn `sketched`

```rust
pub(crate) fn sketched(s: &Session, a: &SketchArgs, category: Category) -> Result<(LevelId, cc_core::sketch::Profile, Option<cc_core::sketch::Sketch>)>
```

The level, outline and openings of a sketched element, and the curves it
was drawn with (`curves`).

<a id="cc_engine-commands-create-sketch"></a>

### fn `sketch`

```rust
pub(crate) fn sketch(s: &Session, a: &SketchArgs, category: Category) -> Result<(LevelId, Vec<DVec2>)>
```

The level and outline of an element with no openings.

<a id="cc_engine-commands-create-floorcreate"></a>

### struct `FloorCreate`

```rust
pub struct FloorCreate
```

Create a floor slab from an outline (or the loop of walls).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `sketch: SketchArgs`
- `openings: Vec<Vec<Point>>`

  Openings through the slab (shafts, stairwells): closed outlines inside
  the boundary, apart from each other.

- `structural: Option<bool>`

  A structural slab, one that takes reinforcement (default false).


<a id="cc_engine-commands-create-ceilingcreate"></a>

### struct `CeilingCreate`

```rust
pub struct CeilingCreate
```

Create a ceiling from an outline (or the inside of the loop of walls).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `sketch: SketchArgs`

<a id="cc_engine-commands-create-roofcreate"></a>

### struct `RoofCreate`

```rust
pub struct RoofCreate
```

Create a roof over an outline (or the loop of walls): flat by default; change its
shape (shed, gable, hip) with `element_set`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `sketch: SketchArgs`
- `overhang: Option<f64>`

  Overhang beyond the outline, meters (default 0.5).

- `holes: Vec<Vec<Point>>`

  Openings through the roof (courtyards): closed outlines inside the boundary,
  apart from each other. Pitched roofs slope down to their eaves too.


<a id="cc_engine-commands-create-check_roof_holes"></a>

### fn `check_roof_holes`

```rust
pub(crate) fn check_roof_holes(roof: &Roof) -> Result<()>
```

A roof's openings must be outlines with an area, inside its footprint
(clear of its edges) and apart from each other.

<a id="cc_engine-commands-create-check_openings"></a>

### fn `check_openings`

```rust
pub(crate) fn check_openings(boundary: &[DVec2], openings: &[Vec<DVec2>]) -> Result<()>
```

Openings of a floor or roof must be outlines with an area, inside the
`boundary` (clear of its edges) and apart from each other.

<a id="cc_engine-commands-create-check_roof_edges"></a>

### fn `check_roof_edges`

```rust
pub(crate) fn check_roof_edges(roof: &Roof) -> Result<()>
```

A roof's own edge slopes and overhangs are numbers, none negative.

<a id="cc_engine-commands-create-roofedgeset"></a>

### struct `RoofEdgeSet`

```rust
pub struct RoofEdgeSet
```

Set the slope or the overhang of one edge of a roof's outline (edge `i`
runs from outline point `i` to the next). Slope (gable and hip roofs):
`0` makes the edge a gable end, a positive slope an eave rising at that
slope, `null` returns it to the shape's own. Overhang: how far the roof
reaches past the edge, `null` for the roof's own; the roof planes stay
where the roof's overhang puts them, so the eave moves along its plane
(lower when it reaches further out). What is left out stays as it is.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Roof id.

- `edge: usize`

  Edge index, from 0.

- `slope: Option<Option<f64>>`

  Slope as rise over run (0.5 = 50 %), `0` for a gable end, or `null` for the roof's slope.

- `overhang: Option<Option<f64>>`

  Overhang past the edge, meters (0 where the roof meets a wall or
  another roof), or `null` for the roof's overhang.


<a id="cc_engine-commands-create-flooropeningadd"></a>

### struct `FloorOpeningAdd`

```rust
pub struct FloorOpeningAdd
```

Add an opening (a shaft, a stairwell) to a floor: a closed outline inside
its boundary, apart from its other openings.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Floor id.

- `outline: Vec<Point>`

  Outline of the opening, at least 3 points.


<a id="cc_engine-commands-create-flooropeningremove"></a>

### struct `FloorOpeningRemove`

```rust
pub struct FloorOpeningRemove
```

Remove one opening of a floor (by its index in the floor's `openings`).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Floor id.

- `index: usize`

  Opening index, from 0.


<a id="cc_engine-commands-create-roofopeningremove"></a>

### struct `RoofOpeningRemove`

```rust
pub struct RoofOpeningRemove
```

Remove one opening of a roof (by its index in the roof's `holes`).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Roof id.

- `index: usize`

  Opening index, from 0.


<a id="cc_engine-commands-create-roomcreate"></a>

### struct `RoomCreate`

```rust
pub struct RoomCreate
```

Create a room at a point enclosed by room-bounding walls (its boundary follows the walls).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `point: Point`

  A point inside the room.

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `name: Option<String>`

  Default: the room default name.

- `number: Option<String>`

  Default: the next free number.

- `height: Option<f64>`

  Upper limit above the level (default: the level's height).

- `zone: Option<Ref>`

  The zone it belongs to: id, name or number (default: none).


<a id="cc_engine-commands-create-roomseparatorcreate"></a>

### struct `RoomSeparatorCreate`

```rust
pub struct RoomSeparatorCreate
```

Draw a room separation line from `start` to `end` on a level: a line
with no body that bounds rooms exactly like a room-bounding wall, so
spaces open to each other (a hall open to a corridor, a kitchen open to
the living room) are rooms of their own, each with its name, number and
area. Rooms on either side stop at it and follow it when it is moved,
trimmed or deleted. Plans of its level draw it as a thin line of the
category `roomseparator`, which view graphics hide; 3D views, sections
and exports of solids do not show it. A project without a room
separation line type gets one.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `start: Point`

  Start point.

- `end: Point`

  End point.

- `level: Option<Ref>`

  Level id or name (default: the lowest level).


<a id="cc_engine-commands-create-grids"></a>

### fn `grids`

```rust
pub fn grids(p: &Project) -> impl Iterator<Item = (ElementId, &Grid)>
```

The grids of `p` with their ids.

<a id="cc_engine-commands-create-gridcreate"></a>

### struct `GridCreate`

```rust
pub struct GridCreate
```

Create a grid line. Without `name` it takes the next name of its series:
the one after the most recently placed grid parallel to it (`1` → `2`,
`A` → `B`, `Z` → `AA`, `A1` → `A2`, `1.1` → `1.2`); a grid across the
existing ones starts a new series (letters across numbered grids,
numbers otherwise). Names given this way are unique among the grids.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `start: Point`

  Start point (where the bubble is).

- `end: Point`

  End point.

- `name: Option<String>`

  Grid name (default: the next name of its series).

- `level: Option<Ref>`

  Level id or name (default: the lowest level).


<a id="cc_engine-commands-create-gridfromwalls"></a>

### struct `GridFromWalls`

```rust
pub struct GridFromWalls
```

Grids on the location lines of walls: each straight wall gets a grid
along its location line, past each end by `extension`, named by the
next name of its series (see `grid_create`). Walls on the same line share
one grid that spans them all; a line that already has a grid gets none.
Arc and spline walls get no grid (listed in `skipped`); it fails when no
wall given is straight. Returns the new grid `ids` and the `skipped` walls
with the reason (`curved` or `has_grid`).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `walls: Vec<u64>`

  Wall ids.

- `extension: Option<f64>`

  How far each grid runs past the ends of its walls, meters (default 1).

- `level: Option<Ref>`

  Level id or name (default: the lowest level).


<a id="cc_engine-commands-create-columncreate"></a>

### struct `ColumnCreate`

```rust
pub struct ColumnCreate
```

Place a column; its top goes to the level above (or `height` when there is none).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `position: Point`

  Center of the column in plan.

- `rotation: Option<f64>`

  Rotation in plan, degrees.

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `type_ref: Option<Ref>`

  Type id or name (default: the category's default type).

- `height: Option<f64>`

  Unconnected height (default: the level's height).

- `top_level: Option<Ref>`

  Level the top is attached to (default: the level above).

- `top_offset: Option<f64>`

  Offset of the top from `top_level`, meters.

- `structural: Option<bool>`

  Load-bearing (default true); an architectural column is cut by the walls it is joined with.

- `base_support: Option<String>`

  The support at its base in the analytical model: `fixed` (default) or `pinned`.


<a id="cc_engine-commands-create-beamcreate"></a>

### struct `BeamCreate`

```rust
pub struct BeamCreate
```

Create a beam from `start` to `end`, straight or, for an arc beam, through `mid` (or with a
`bulge` or a `radius`); its location line is `top_offset` above the level (default: the
level's height), at the top of the section unless `vertical` says otherwise. An arc beam is
level and joins columns and other beams at its ends like a straight one.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `start: Point`

  Start of the beam axis.

- `end: Point`

  End of the beam axis.

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `type_ref: Option<Ref>`

  Type id or name (default: the category's default type).

- `top_offset: Option<f64>`

  Elevation of the location line above the level, meters (default: the level height).

- `end_offset: Option<f64>`

  Elevation of the location line at the end, when it differs from the start (a sloped beam).

- `lateral: Option<String>`

  Line across the section the axis follows: `center` (default), `left` or `right` face.

- `vertical: Option<String>`

  Height of the section at the location elevation: `top` (default), `center` or `bottom`.

- `mid: Option<Point>`

  Arc beams: a point the location line passes through between `start` and `end`.

- `bulge: Option<f64>`

  Arc beams: `tan(sweep / 4)`, positive when the arc turns counter-clockwise from `start`
  to `end` (1 is a half circle; at most 10 either way). Ignored when `mid` is given.

- `radius: Option<f64>`

  Arc beams: the radius in meters, positive when the arc turns counter-clockwise from
  `start` to `end`, negative when clockwise. Ignored when `mid` or `bulge` is given.

- `major_arc: Option<bool>`

  With `radius`: take the longer of the two arcs (default: the shorter).


<a id="cc_engine-commands-create-justification"></a>

### fn `justification`

```rust
pub(crate) fn justification<T: Copy>(value: Option<&str>, all: &[(&str, T)], what: &str) -> Result<Option<T>>
```

A beam justification by name.

<a id="cc_engine-commands-create-railingcreate"></a>

### struct `RailingCreate`

```rust
pub struct RailingCreate
```

Create a railing along a path (at least 2 points).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `path: Vec<Point>`

  Points of the railing path (at least 2).

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `type_ref: Option<Ref>`

  Type id or name (default: the category's default type).

- `base_offset: Option<f64>`

  Base above the level, meters.


<a id="cc_engine-commands-create-componentplace"></a>

### struct `ComponentPlace`

```rust
pub struct ComponentPlace
```

Place a component (furniture, plumbing fixture, electrical device…) of a
component type. Electrical devices default to their usual mounting height
(outlets 0.30 m, switches 1.10 m, boards 1.30 m, wall lights 2.10 m,
ceiling lights at the level height, data outlets 0.30 m, racks 1.40 m,
air terminals on the roof under them, earth electrodes 0.50 m below the
level; in imperial projects outlets 1'-6", switches 4'-0", boards and
racks 4'-6", wall lights 7'-0") and may be put on a circuit or system of their kind; lightning
protection devices join the first lightning protection system by default.
On a wall, it is set with its back against the face at the point, and
`rotation` turns it from facing the room; under a ceiling, with its top
against it. It then follows that wall or ceiling.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `position: Point`

  Insertion point in plan.

- `type_ref: Ref`

  Component type id or name.

- `rotation: Option<f64>`

  Rotation in plan, degrees.

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `base_offset: Option<f64>`

  Base above the level, meters (default 0; for devices, their mounting height).

- `system: Option<Ref>`

  Circuit or system id, name or code to connect it to.

- `host: Option<u64>`

  The wall or ceiling (element id) it holds on to. A component made for
  walls or ceilings (`component_hosting_set`) finds the one at the point.


<a id="mod-cc_engine-commands-curtain"></a>

## `cc_engine::commands::curtain`

<sub>`crates/cc_engine/src/commands/curtain.rs`</sub>

Curtain walls: walls of a type with a curtain grid (see
`cc_core::curtain`). They are created with `wall_create` like other walls;
these commands make curtain wall types and adjust one wall's grid and panels.

**Items:** [`CurtainTypeCreate`](#cc_engine-commands-curtain-curtaintypecreate) · [`CurtainGet`](#cc_engine-commands-curtain-curtainget) · [`Axis`](#cc_engine-commands-curtain-axis) · [`CurtainGridSet`](#cc_engine-commands-curtain-curtaingridset) · [`PanelArg`](#cc_engine-commands-curtain-panelarg) · [`PanelKind`](#cc_engine-commands-curtain-panelkind) · [`CurtainPanelSet`](#cc_engine-commands-curtain-curtainpanelset)

<a id="cc_engine-commands-curtain-curtaintypecreate"></a>

### struct `CurtainTypeCreate`

```rust
pub struct CurtainTypeCreate
```

Create a curtain wall type: walls of it are a grid of panels and
mullions. `curtain` changes the defaults (vertical and horizontal lines
every 1.5 m, glass panels, 5 x 15 cm mullions inside and around; in
imperial projects lines every 5'-0" and 2" x 6" mullions) and is
shaped like `params.curtain` in `type_get`: `vertical` and `horizontal`
{layout: `None`, `FixedDistance`, `FixedNumber` or `MaxSpacing`,
spacing, count, justification: `Start`, `Center` or `End`}, `panel`
{kind: `Glass` or `Solid`, thickness, material} or {kind: `Empty`} or
{kind: `Component`, component: type id}, and `vertical_mullion`,
`horizontal_mullion`, `border_mullion` {width, depth, material} or null
for none. Place walls of it with `wall_create`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: String`

  Type name (unique among wall types).

- `curtain: Option<Value>`

  Changes to the default grid, panel and mullions.


<a id="cc_engine-commands-curtain-curtainget"></a>

### struct `CurtainGet`

```rust
pub struct CurtainGet
```

Show a curtain wall's grid: its interior lines (`vertical`: distances
along the wall from its start; `horizontal`: heights above its base),
the panels by column and row (from the start and from the base; merged
cells give their lowest) with their extent, kind and whether they are
swapped, and its panel count, glazed area and mullion length.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `element: u64`

  The curtain wall's id.


<a id="cc_engine-commands-curtain-axis"></a>

### enum `Axis`

```rust
pub enum Axis
```

A direction of a curtain grid.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Deserialize`, `Serialize`, `JsonSchema`

**Variants**

- `Vertical`

  Vertical lines, spaced along the wall.

- `Horizontal`

  Horizontal lines, spaced up from the base.


<a id="cc_engine-commands-curtain-curtaingridset"></a>

### struct `CurtainGridSet`

```rust
pub struct CurtainGridSet
```

Adjust one curtain wall's grid on one axis. Lines are numbered from 0 in
the order `curtain_get` lists them (`vertical` or `horizontal`); positions
are distances along the wall from its start for vertical lines and heights
above the base for horizontal ones. In order: `reset` goes back to the
type's lines; `lines` gives all of them; `move` moves lines `[index, to]`;
`remove` takes lines out; `add` puts lines in. Any of these gives the wall
its own lines (later type changes no longer move them). Segments are a
line's pieces between the lines across it (`[line, segment]`, segment
numbered from the base or from the start, as the grid was before this
command): `remove_segments` merges the cells on both sides into one panel
with no mullion between, `restore_segments` puts them back.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `element: u64`

  The curtain wall's id.

- `axis: Axis`

  Which lines: `Vertical` or `Horizontal`.

- `reset: bool`

  Go back to the type's lines (and drop removed segments of this axis).

- `lines: Option<Vec<f64>>`

  All the interior lines, replacing the current ones.

- `move_lines: Vec<(usize, f64)>`

  Lines to move, as `[index, new position]`.

- `remove: Vec<usize>`

  Indices of lines to remove.

- `add: Vec<f64>`

  Positions of new lines.

- `remove_segments: Vec<[usize; 2]>`

  Segments to remove, as `[line, segment]`.

- `restore_segments: Vec<[usize; 2]>`

  Removed segments to put back, as `[line, segment]`.


<a id="cc_engine-commands-curtain-panelarg"></a>

### struct `PanelArg`

```rust
pub struct PanelArg
```

What a curtain panel becomes.

**Traits:** `Debug`, `Clone`, `Deserialize`, `Serialize`, `JsonSchema`

**Fields**

- `kind: PanelKind`

  `Glass`, `Solid`, `Empty` or `Component`.

- `thickness: Option<f64>`

  Panel thickness, meters (glass and solid; default 24 mm).

- `material: Option<Ref>`

  Material name or index (glass and solid; default the type panel's material).

- `component: Option<Ref>`

  The component type id or name (component panels): a door or window
  fills the panel's opening; `Width` and `Height` parameters take its size.


<a id="cc_engine-commands-curtain-panelkind"></a>

### enum `PanelKind`

```rust
pub enum PanelKind
```

The kinds of curtain panels.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Deserialize`, `Serialize`, `JsonSchema`

**Variants**

- `Glass`
- `Solid`
- `Empty`
- `Component`

<a id="cc_engine-commands-curtain-curtainpanelset"></a>

### struct `CurtainPanelSet`

```rust
pub struct CurtainPanelSet
```

Swap panels of one curtain wall: the panels of cells `[column, row]`
(numbered from the start and from the base, as `curtain_get` lists them;
a cell of merged cells swaps all of them) become `panel`, or the type's
again when `panel` is null.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `element: u64`

  The curtain wall's id.

- `cells: Vec<[usize; 2]>`

  The cells, as `[column, row]`.

- `panel: Option<PanelArg>`

  The new panel (null: the type's).


<a id="mod-cc_engine-commands-design_options"></a>

## `cc_engine::commands::design_options`

<sub>`crates/cc_engine/src/commands/design_options.rs`</sub>

Design options: option sets, their options and primary option, the
option elements belong to, the option each view shows and the option
being edited (see `cc_core::design_option`).

**Items:** [`option_ref_json`](#cc_engine-commands-design_options-option_ref_json) · [`view_options_json`](#cc_engine-commands-design_options-view_options_json) · [`OptionsList`](#cc_engine-commands-design_options-optionslist) · [`OptionSetCreate`](#cc_engine-commands-design_options-optionsetcreate) · [`OptionSetRename`](#cc_engine-commands-design_options-optionsetrename) · [`OptionSetDelete`](#cc_engine-commands-design_options-optionsetdelete) · [`OptionCreate`](#cc_engine-commands-design_options-optioncreate) · [`OptionSetProps`](#cc_engine-commands-design_options-optionsetprops) · [`OptionDelete`](#cc_engine-commands-design_options-optiondelete) · [`OptionAcceptPrimary`](#cc_engine-commands-design_options-optionacceptprimary) · [`ElementsOptionSet`](#cc_engine-commands-design_options-elementsoptionset) · [`ViewOptionsSet`](#cc_engine-commands-design_options-viewoptionsset) · [`OptionChoice`](#cc_engine-commands-design_options-optionchoice) · [`choices`](#cc_engine-commands-design_options-choices) · [`OptionActiveSet`](#cc_engine-commands-design_options-optionactiveset)

<a id="cc_engine-commands-design_options-option_ref_json"></a>

### fn `option_ref_json`

```rust
pub(crate) fn option_ref_json(p: &Project, id: Option<OptionId>) -> Value
```

An option as other queries show it: `{id, name, set}`, or `null`.

<a id="cc_engine-commands-design_options-view_options_json"></a>

### fn `view_options_json`

```rust
pub(crate) fn view_options_json(p: &Project, v: &cc_core::View) -> Value
```

The option of each set a view shows, as `view_get` shows it: the
view's own choice (`null`: automatic) and the option shown.

<a id="cc_engine-commands-design_options-optionslist"></a>

### struct `OptionsList`

```rust
pub struct OptionsList
```

The project's design option sets with their options (the primary one
marked, how many elements each holds) and the option being edited.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="cc_engine-commands-design_options-optionsetcreate"></a>

### struct `OptionSetCreate`

```rust
pub struct OptionSetCreate
```

Add a design option set: a named group of alternatives, of which views
show one at a time. It starts with the options named in `options` (the
first is primary), or one option.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: String`

  Name (unique, without ':').

- `options: Vec<String>`

  Names of its options (default: one, "Option 1").


<a id="cc_engine-commands-design_options-optionsetrename"></a>

### struct `OptionSetRename`

```rust
pub struct OptionSetRename
```

Rename a design option set.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `set: Ref`

  Set id or name.

- `name: String`

  New name (unique, without ':').


<a id="cc_engine-commands-design_options-optionsetdelete"></a>

### struct `OptionSetDelete`

```rust
pub struct OptionSetDelete
```

Delete a design option set with all its options and the elements in
them (the main model stays).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `set: Ref`

  Set id or name.


<a id="cc_engine-commands-design_options-optioncreate"></a>

### struct `OptionCreate`

```rust
pub struct OptionCreate
```

Add an option to a design option set (at the end).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `set: Ref`

  Set id or name.

- `name: Option<String>`

  Name, unique in the set (default: "Option n").

- `primary: bool`

  Make it the set's primary option.


<a id="cc_engine-commands-design_options-optionsetprops"></a>

### struct `OptionSetProps`

```rust
pub struct OptionSetProps
```

Rename a design option, make it its set's primary option, or move it
to another place in the set's list (`index`, 0 = first).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `option: Ref`

  Option id, name, or "Set: Option".

- `name: Option<String>`

  New name (unique in the set, without ':').

- `primary: Option<bool>`

  `true` makes it the primary option (views showing the set
  automatically, and exports, then use it).

- `index: Option<usize>`

  New position in the set's list.


<a id="cc_engine-commands-design_options-optiondelete"></a>

### struct `OptionDelete`

```rust
pub struct OptionDelete
```

Delete a design option and the elements in it (with what they host).
The primary option cannot be deleted: make another option primary
first, or delete the whole set.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `option: Ref`

  Option id, name, or "Set: Option".


<a id="cc_engine-commands-design_options-optionacceptprimary"></a>

### struct `OptionAcceptPrimary`

```rust
pub struct OptionAcceptPrimary
```

Accept a set's primary option: its elements join the main model, and
the set is deleted with its other options and their elements.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `set: Ref`

  Set id or name.


<a id="cc_engine-commands-design_options-elementsoptionset"></a>

### struct `ElementsOptionSet`

```rust
pub struct ElementsOptionSet
```

Move elements into a design option, or back to the main model with
`null`. Doors, windows and other hosted elements follow their host's
option (moving a wall moves them); annotations belong to no option.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `ids: Vec<u64>`

  Element ids.

- `option: Option<Ref>`

  Option id, name or "Set: Option"; `null` for the main model.


<a id="cc_engine-commands-design_options-viewoptionsset"></a>

### struct `ViewOptionsSet`

```rust
pub struct ViewOptionsSet
```

Choose the option a view (plan, elevation, section, 3D view or
schedule) shows of a design option set; `null` shows it automatically:
the option being edited when it is in that set, else the primary one.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `view: Ref`

  View id or name.

- `set: Ref`

  Set id or name.

- `option: Option<Ref>`

  Option id or name (in that set), or `null` for automatic.


<a id="cc_engine-commands-design_options-optionchoice"></a>

### struct `OptionChoice`

```rust
pub struct OptionChoice
```

A choice of option for one set (templates).

**Traits:** `Debug`, `Clone`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`

**Fields**

- `set: Ref`

  Set id or name.

- `option: Option<Ref>`

  Option id or name (in that set), or `null` for automatic.


<a id="cc_engine-commands-design_options-choices"></a>

### fn `choices`

```rust
pub(crate) fn choices(p: &Project, list: &[OptionChoice]) -> Result<BTreeMap<OptionSetId, OptionId>>
```

The choices as a template keeps them (automatic ones left out).

<a id="cc_engine-commands-design_options-optionactiveset"></a>

### struct `OptionActiveSet`

```rust
pub struct OptionActiveSet
```

Set the design option this session edits (`null`: the main model):
new model elements go into it, and views without a choice of their own
show it for its set. Display state: not saved, not undone.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `option: Option<Ref>`

  Option id, name or "Set: Option"; `null` for the main model.


<a id="mod-cc_engine-commands-detail"></a>

## `cc_engine::commands::detail`

<sub>`crates/cc_engine/src/commands/detail.rs`</sub>

Detail lines: 2D lines, arcs, circles and ellipses drawn in one view
(see `cc_core::detail`). They are moved, copied, rotated, mirrored,
trimmed, split, offset and deleted with the generic commands, and
`element_get`/`element_set` show and change their curve and style.

**Items:** [`MAX_CURVES`](#cc_engine-commands-detail-max_curves) · [`style_arg`](#cc_engine-commands-detail-style_arg) · [`DetailLineCreate`](#cc_engine-commands-detail-detaillinecreate) · [`DetailLineFillet`](#cc_engine-commands-detail-detaillinefillet) · [`normalize_patch`](#cc_engine-commands-detail-normalize_patch) · [`check`](#cc_engine-commands-detail-check)

<a id="cc_engine-commands-detail-max_curves"></a>

### const `MAX_CURVES`

```rust
pub const MAX_CURVES: usize
```

Most curves one `detail_line_create` makes.

<a id="cc_engine-commands-detail-style_arg"></a>

### fn `style_arg`

```rust
pub fn style_arg(p: &cc_core::Project, code: &str) -> Result<LineStyleRef>
```

A line style named by its code: a built-in style's code, or the name
of one of the project's line styles.

<a id="cc_engine-commands-detail-detaillinecreate"></a>

### struct `DetailLineCreate`

```rust
pub struct DetailLineCreate
```

Draw detail lines in a 2D view (plan, ceiling plan, elevation, section,
legend or drafting view): lines, arcs, circles and ellipses in the
view's drawing coordinates (meters, as for dimensions and text notes),
shown only in that view, on top of the model. Each curve becomes one
element (a polyline is its segments; rectangles and polygons their
sides), all in one undo step. A `radius` rounds the corners between
joined straight lines and an `offset` moves each chain sideways, as for
`walls_create` (ellipses then become splines). Detail lines are left out
of 3D views and IFC export; DXF export puts them on a layer named after
their style.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `view: Ref`

  View id or name.

- `curves: Vec<CurveArg>`

  The curves to draw, as for sketches (`line`, `arc`, `circle`,
  `ellipse`, `rectangle`, `polygon`).

- `style: Option<String>`

  Line style: thin (default), medium, wide, hidden, dashed, center or
  dotted, or the name of one of the project's line styles
  (`line_styles_list`).

- `offset: Option<f64>`

  How far the lines lie from the curves given, meters: to the left of
  an open chain, outside a closed one, negative the other way
  (default 0).

- `radius: Option<f64>`

  Radius in meters of the arcs that round the corners between joined
  straight lines (default 0: sharp corners).


<a id="cc_engine-commands-detail-detaillinefillet"></a>

### struct `DetailLineFillet`

```rust
pub struct DetailLineFillet
```

Round the corner between two straight detail lines of one view with an
arc of `radius`: both are trimmed or extended to meet (keeping the part
each pick point is on, as `trim_corner` does), then cut back to where an
arc of `radius` tangent to both leaves them, and the arc, a detail line
in the style of the first, fills the gap. One undo step; returns the arc.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `a: u64`

  First detail line id.

- `pick_a: Point`

  A point on the part of `a` to keep.

- `b: u64`

  Second detail line id.

- `pick_b: Point`

  A point on the part of `b` to keep.

- `radius: f64`

  Radius of the arc, meters.


<a id="cc_engine-commands-detail-normalize_patch"></a>

### fn `normalize_patch`

```rust
pub(crate) fn normalize_patch(p: &cc_core::Project, patch: &Value) -> Result<Value>
```

A `params` patch for a detail line with its style given by code
(`"style": "wide"`) turned into the model's form.

<a id="cc_engine-commands-detail-check"></a>

### fn `check`

```rust
pub(crate) fn check(old: &DetailLine, new: &DetailLine) -> Result<()>
```

Check a patched detail line: the view stays, the curve is valid.

<a id="mod-cc_engine-commands-detail_component"></a>

## `cc_engine::commands::detail_component`

<sub>`crates/cc_engine/src/commands/detail_component.rs`</sub>

Detail components: reusable 2D components placed in one view (see
`cc_core::detail_component`). `detail_component_create` makes a type
from 2D pieces or from detail lines, regions, text notes and detail
components of a view; `detail_component_place` places one. Pieces are
added, changed and deleted with the `component_sheet_piece_*` commands,
parameters with `component_param_*`, and placed elements move, rotate,
mirror, copy and delete with the generic commands; `element_set`
changes `position`, `rotation_deg`, `scale`, `mirrored` and `overrides`.
`cad_import` with `blocks` brings a DWG or DXF file's blocks in as
detail components (see `cad_blocks`).

**Items:** [`DetailComponentCreate`](#cc_engine-commands-detail_component-detailcomponentcreate) · [`DetailComponentPlace`](#cc_engine-commands-detail_component-detailcomponentplace) · [`check`](#cc_engine-commands-detail_component-check) · [`derived`](#cc_engine-commands-detail_component-derived) · [`CadBlocks`](#cc_engine-commands-detail_component-cadblocks) · [`cad_blocks`](#cc_engine-commands-detail_component-cad_blocks) · [`insert_place`](#cc_engine-commands-detail_component-insert_place)

<a id="cc_engine-commands-detail_component-detailcomponentcreate"></a>

### struct `DetailComponentCreate`

```rust
pub struct DetailComponentCreate
```

Make a detail component (a reusable 2D component for construction
details) as a new type named `name`, in one undo step: from `pieces`
(meters in its frame), or from `elements` of `view` (detail lines,
filled and masking regions, text notes and other detail components),
whose point `origin` (default: the lower left corner of their extents)
becomes the component's origin. With `replace` (the default when
elements are given) those elements are deleted and the new component is
placed where they were. Detail lines keep their pen, regions their fill
(solid or pattern; openings as outlines), text notes their text at its
printed height, and detail components become nested pieces.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `name: String`

  Name of the component and of its type.

- `pieces: Vec<SheetPieceArg>`

  Pieces, as `component_sheet_piece_add` takes them (meters).

- `view: Option<Ref>`

  View id or name of `elements`.

- `elements: Vec<u64>`

  Ids of the view's elements to make the component from.

- `origin: Option<Point>`

  The point of the view that becomes the component's origin.

- `replace: Option<bool>`

  Replace `elements` by the new component (default true).

- `description: Option<String>`

  Description of the type.


<a id="cc_engine-commands-detail_component-detailcomponentplace"></a>

### struct `DetailComponentPlace`

```rust
pub struct DetailComponentPlace
```

Place a detail component in a 2D view (plan, ceiling plan, elevation,
section, legend or drafting view): its origin at `position` (view
coordinates, meters), turned `rotation` degrees, sized by `scale` and
flipped across its own X axis first when `mirrored`. It is drawn only in
that view, over the model and its regions, and goes with the view.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A detail component type: id or name.

- `view: Ref`

  View id or name.

- `position: Point`

  Where its origin goes, [x, y] in meters.

- `rotation: Option<f64>`

  Degrees counter-clockwise (default 0).

- `scale: Option<f64>`

  Size factor (default 1).

- `mirrored: Option<bool>`

  Flipped across its own X axis before turning (default false).


<a id="cc_engine-commands-detail_component-check"></a>

### fn `check`

```rust
pub(crate) fn check(old: &DetailComponent, new: &DetailComponent) -> Result<()>
```

Check a patched detail component: the view stays, the placement is valid.

<a id="cc_engine-commands-detail_component-derived"></a>

### fn `derived`

```rust
pub(crate) fn derived(p: &Project, e: &cc_core::Element, out: &mut serde_json::Map<String, Value>)
```

Derived values of a placed detail component for `element_get`.

<a id="cc_engine-commands-detail_component-cadblocks"></a>

### struct `CadBlocks`

```rust
pub(crate) struct CadBlocks
```

What `cad_blocks` made.

**Traits:** `Debug`, `Default`

**Fields**

- `types: Vec<(String, ComponentDef)>`

  One type per block: its component name (and type name) and definition.

- `dropped: usize`

  Pieces left out past the limits.


<a id="cc_engine-commands-detail_component-cad_blocks"></a>

### fn `cad_blocks`

```rust
pub(crate) fn cad_blocks(read: &cc_cad::CadRead, layers: &[cc_core::CadLayer], f: f64, names: &std::collections::BTreeMap<String, String>) -> CadBlocks
```

The kept blocks of a DWG or DXF read as detail component definitions:
each block's primitives (on visible layers) scaled to meters by `f`, in
its color (its own or its layer's), and its inserts of other kept
blocks as nested pieces; `names` gives each block's component name.

<a id="cc_engine-commands-detail_component-insert_place"></a>

### fn `insert_place`

```rust
pub(crate) fn insert_place(i: &cc_cad::CadInsert, f: f64, import: &PlanTransform) -> Place
```

Where an insert of a kept block lands in the view, for an import whose
drawing units are `f` meters and whose placement is `import`.

<a id="mod-cc_engine-commands-devices"></a>

## `cc_engine::commands::devices`

<sub>`crates/cc_engine/src/commands/devices.rs`</sub>

Device types the engine provides on demand: a project that has no type
for a kind of device (a data outlet, a rack, an air terminal, an earth
electrode…) gets the built-in one with the first device placed, in the
same undo step (see `cc_core::component::device_library`).

**Items:** [`parse_device`](#cc_engine-commands-devices-parse_device) · [`type_mep`](#cc_engine-commands-devices-type_mep) · [`device_type`](#cc_engine-commands-devices-device_type) · [`ensure_material`](#cc_engine-commands-devices-ensure_material) · [`add_device_type`](#cc_engine-commands-devices-add_device_type) · [`NewDevice`](#cc_engine-commands-devices-newdevice) · [`add_device`](#cc_engine-commands-devices-add_device) · [`DeviceTypeCreate`](#cc_engine-commands-devices-devicetypecreate)

<a id="cc_engine-commands-devices-parse_device"></a>

### fn `parse_device`

```rust
pub(crate) fn parse_device(name: &str) -> Result<DeviceKind>
```

<a id="cc_engine-commands-devices-type_mep"></a>

### fn `type_mep`

```rust
pub(crate) fn type_mep(p: &Project, id: ElementTypeId) -> Option<MepData>
```

The MEP data of a component type.

<a id="cc_engine-commands-devices-device_type"></a>

### fn `device_type`

```rust
pub(crate) fn device_type(p: &Project, device: DeviceKind, ports: Option<u32>) -> Option<ElementTypeId>
```

The first component type that is a `device` (and, for data outlets, has
`ports` jacks when given).

<a id="cc_engine-commands-devices-ensure_material"></a>

### fn `ensure_material`

```rust
pub(crate) fn ensure_material(e: &mut EditCtx, key: &str, class: MaterialClass, color: [u8; 3]) -> String
```

The material named after template key `key`, added to the project (with
the usual properties of `class` and `color`) when it has none.

<a id="cc_engine-commands-devices-add_device_type"></a>

### fn `add_device_type`

```rust
pub(crate) fn add_device_type(e: &mut EditCtx, device: DeviceKind, ports: Option<u32>) -> Result<ElementTypeId>
```

The built-in type of `device` (data outlets with `ports` jacks, default
two) added to the project: its materials too, when missing.

<a id="cc_engine-commands-devices-newdevice"></a>

### struct `NewDevice`

```rust
pub(crate) struct NewDevice
```

A device to add to the project.

**Fields**

- `device: DeviceKind`
- `level: LevelId`
- `position: DVec2`
- `rotation: f64`
- `base_offset: f64`
- `system: Option<SystemId>`
- `type_id: Option<ElementTypeId>`

  Its type (default: the first of its kind, else the built-in one).

- `ports: Option<u32>`

  Data outlets: jacks of the type to use when no type is given.

- `size: Option<f64>`

  Value of the type's first instance parameter (an air terminal's
  height, an earth electrode's length).

- `mark: String`

<a id="cc_engine-commands-devices-add_device"></a>

### fn `add_device`

```rust
pub(crate) fn add_device(e: &mut EditCtx, d: NewDevice) -> Result<ElementId>
```

Add a device (and its type, when the project has none).

<a id="cc_engine-commands-devices-devicetypecreate"></a>

### struct `DeviceTypeCreate`

```rust
pub struct DeviceTypeCreate
```

Give the project the built-in component type of a kind of device, if it
has none: `device` is `outlet`, `dedicated_outlet`, `switch`,
`ceiling_light`, `wall_light`, `panel`, `data_outlet` (with `ports`
jacks, default 2), `rack`, `air_terminal` or `earth_electrode`. Returns
the type (the existing one when there is one).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `device: String`

  Kind of device.

- `ports: Option<u32>`

  Data outlets: jacks per outlet (1 to 48).


<a id="mod-cc_engine-commands-doors"></a>

## `cc_engine::commands::doors`

<sub>`crates/cc_engine/src/commands/doors.rs`</sub>

Door types: swing doors of one or two leaves and French doors (glazed,
from the floor), built from the definitions of `cc_core::openings`.

**Items:** [`DoorTypeCreate`](#cc_engine-commands-doors-doortypecreate)

<a id="cc_engine-commands-doors-doortypecreate"></a>

### struct `DoorTypeCreate`

```rust
pub struct DoorTypeCreate
```

Create a door type. `style` is `swing` (a solid leaf, the default) or
`french` (a French door: glazed leaves of stiles and rails around a pane,
over a solid bottom rail `bottom_rail` tall, a parameter of the type);
`leaves` is 1 (hinged on the left; flip an element's hand for the right)
or 2 (a double door, leaves hinged on either jamb meeting in the middle,
drawn with two swings in plans and written to IFC as
`DOUBLE_DOOR_SINGLE_SWING`). Doors stand on the floor (sill 0). Place them
with `door_create`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: Option<String>`

  Type name, unique among door types (default: the component's name and size, in centimeters; in feet
  and inches in imperial projects).

- `style: Option<String>`

  `swing` (default) or `french`.

- `leaves: Option<u8>`

  Number of leaves: 1 (default) or 2.

- `width: Option<f64>`

  Width of the opening, meters (default 0.8 for one leaf, 1.4 for two; 2'-8" and 5'-0" in imperial
  projects).

- `height: Option<f64>`

  Height of the opening, meters (default 2.1, French doors 2.2; 6'-8" in imperial projects).

- `bottom_rail: Option<f64>`

  French doors: height of the solid bottom rail of each leaf, meters (default 0.4; 1'-4" in imperial
  projects).

- `material: Option<String>`

  Material of the leaves (default: the template's wood, if the project has it).

- `glass: Option<String>`

  French doors: material of the panes (default: the template's glass, if the project has it).


<a id="mod-cc_engine-commands-edit"></a>

## `cc_engine::commands::edit`

<sub>`crates/cc_engine/src/commands/edit.rs`</sub>

Changing element parameters (the Properties panel).

**Items:** [`ElementSet`](#cc_engine-commands-edit-elementset) · [`patch_kind`](#cc_engine-commands-edit-patch_kind) · [`ElementsSet`](#cc_engine-commands-edit-elementsset) · [`ElementsSetType`](#cc_engine-commands-edit-elementssettype)

<a id="cc_engine-commands-edit-elementset"></a>

### struct `ElementSet`

```rust
pub struct ElementSet
```

Change an element: its level (doors and windows of a wall follow it),
type (of the same category), mark, comments, and any of its `params`
as `element_get` shows them (merged: only the fields given change, e.g.
`{"height": 2.8}` for a wall or `{"shape": {"Gable": {"slope": 0.5,
"ridge_deg": 0}}}` for a roof). The edit is refused if it would leave the
model invalid, or if `params` names a field the element does not have.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Element id.

- `level: Option<Ref>`

  New level id or name.

- `type_ref: Option<Ref>`

  New type id or name (same category).

- `mark: Option<String>`

  New mark.

- `comments: Option<String>`

  New comments.

- `params: Option<Value>`

  Fields of the element's parameters to change.

- `parameters: Option<serde_json::Map<String, Value>>`

  Values of project parameters to change, by parameter name or id
  (`null` removes a value; see `parameters_list`): text, a whole number,
  a number (meters, m², m³ or degrees for measures) or true/false.


<a id="cc_engine-commands-edit-patch_kind"></a>

### fn `patch_kind`

```rust
pub(crate) fn patch_kind(kind: &cc_core::ElementKind, patch: &Value) -> Result<cc_core::ElementKind>
```

`kind` with `patch` merged into its parameters as `element_set` merges
them (an imported drawing keeps its drawing), before any checks.

<a id="cc_engine-commands-edit-elementsset"></a>

### struct `ElementsSet`

```rust
pub struct ElementsSet
```

Change several elements at once, in one undo step: a new level (doors
and windows of a wall follow it), the same `params` merged into each
(as `element_set` takes them, e.g. `{"base_offset": -1.5}` for columns),
and the same mark or comments. Every element must take the change, or
none changes.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `ids: Vec<u64>`

  Element ids.

- `level: Option<Ref>`

  New level id or name.

- `params: Option<Value>`

  Fields of the elements' parameters to change.

- `mark: Option<String>`

  New mark of every element.

- `comments: Option<String>`

  New comments of every element.

- `parameters: Option<serde_json::Map<String, Value>>`

  Values of project parameters to change, by parameter name or id
  (`null` removes a value; see `parameters_list`): text, a whole number,
  a number (meters, m², m³ or degrees for measures) or true/false.


<a id="cc_engine-commands-edit-elementssettype"></a>

### struct `ElementsSetType`

```rust
pub struct ElementsSetType
```

Give elements a type (all must be of the type's category), like Match Type.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `ids: Vec<u64>`

  Element ids.

- `type_ref: Ref`

  Type id or name.


<a id="mod-cc_engine-commands-fill_patterns"></a>

## `cc_engine::commands::fill_patterns`

<sub>`crates/cc_engine/src/commands/fill_patterns.rs`</sub>

Fill patterns (hatches): the built-in patterns and the project's own (see
`cc_core::fill_pattern`), which materials (cut and surface patterns),
filled region types and view overrides use. The project's patterns are
project settings: each command changes them in one undo step. They come
from `.pat` files (`fill_pattern_import`, see `cc_core::pat`) or are
drawn up line family by line family (`fill_pattern_create`).
Where a command takes a pattern by code it accepts a built-in code
(`diagonal`, `brick`…) or a project pattern's name; in model values
(`material_set`, view overrides, `type_set`) a project pattern is written
`{"Custom": <id>}`, as `fill_patterns_list` shows in `value`.

**Items:** [`builtin_code`](#cc_engine-commands-fill_patterns-builtin_code) · [`pattern_code`](#cc_engine-commands-fill_patterns-pattern_code) · [`pattern_arg`](#cc_engine-commands-fill_patterns-pattern_arg) · [`LineArg`](#cc_engine-commands-fill_patterns-linearg) · [`FillPatternsList`](#cc_engine-commands-fill_patterns-fillpatternslist) · [`FillPatternGet`](#cc_engine-commands-fill_patterns-fillpatternget) · [`FillPatternCreate`](#cc_engine-commands-fill_patterns-fillpatterncreate) · [`FillPatternSet`](#cc_engine-commands-fill_patterns-fillpatternset) · [`FillPatternDuplicate`](#cc_engine-commands-fill_patterns-fillpatternduplicate) · [`FillPatternDelete`](#cc_engine-commands-fill_patterns-fillpatterndelete) · [`OnClash`](#cc_engine-commands-fill_patterns-onclash) · [`FillPatternImport`](#cc_engine-commands-fill_patterns-fillpatternimport) · [`FillPatternExport`](#cc_engine-commands-fill_patterns-fillpatternexport)

<a id="cc_engine-commands-fill_patterns-builtin_code"></a>

### fn `builtin_code`

```rust
pub fn builtin_code(p: Pattern) -> String
```

A built-in pattern's code: `none`, `solid`, `diagonal`, `diagonal_back`,
`crosshatch`, `horizontal`, `vertical`, `grid`, `brick`, `concrete`,
`sand`, `insulation` or `earth` (`custom` for a project pattern).

<a id="cc_engine-commands-fill_patterns-pattern_code"></a>

### fn `pattern_code`

```rust
pub fn pattern_code(p: &Project, pattern: Pattern) -> String
```

A pattern's code: a built-in code, or a project pattern's name.

<a id="cc_engine-commands-fill_patterns-pattern_arg"></a>

### fn `pattern_arg`

```rust
pub fn pattern_arg(p: &Project, code: &str) -> Result<Pattern>
```

A pattern by code: a built-in code or a project pattern's name.

<a id="cc_engine-commands-fill_patterns-linearg"></a>

### struct `LineArg`

```rust
pub struct LineArg
```

One line family of a pattern, lengths in millimeters (on paper for a
drafting pattern, in the world for a model pattern).

**Traits:** `Debug`, `Clone`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`

**Fields**

- `angle: f64`

  Direction of the lines, degrees counterclockwise from +x.

- `origin: Option<[f64; 2]>`

  A point the first line passes through, `[x, y]` mm (default [0, 0]).

- `offset: [f64; 2]`

  From one line to the next, `[along, across]` mm: the shift of the
  dashes along the line and the spacing between lines.

- `dashes: Option<Vec<f64>>`

  Dash lengths in turn, mm: positive drawn, negative a gap, 0 a dot
  (none: continuous lines).


<a id="cc_engine-commands-fill_patterns-fillpatternslist"></a>

### struct `FillPatternsList`

```rust
pub struct FillPatternsList
```

The fill patterns materials, filled regions and view overrides can use:
the built-in ones (by code) and the project's (by name, with their kind,
scale and line families), each with how many materials, types, views,
templates and phase graphics use it, and its `value` in model values.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="cc_engine-commands-fill_patterns-fillpatternget"></a>

### struct `FillPatternGet`

```rust
pub struct FillPatternGet
```

One project fill pattern: its definition and everything that uses it
(materials, types, views, templates, phase graphics).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `pattern: Ref`

  Fill pattern id or name.


<a id="cc_engine-commands-fill_patterns-fillpatterncreate"></a>

### struct `FillPatternCreate`

```rust
pub struct FillPatternCreate
```

Create a project fill pattern from line families: a unique name (not a
built-in code), drafting (sized on paper, the default) or model (sized
in the world, scaling with the view), a scale and the families.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: String`

  Name (unique, not a built-in pattern's code).

- `description: Option<String>`

  Description.

- `kind: Option<String>`

  `drafting` (default: millimeters on paper) or `model` (millimeters in the world).

- `scale: Option<f64>`

  Multiplies every length (0.01 to 100; default 1).

- `lines: Vec<LineArg>`

  The line families (1 to 128).


<a id="cc_engine-commands-fill_patterns-fillpatternset"></a>

### struct `FillPatternSet`

```rust
pub struct FillPatternSet
```

Change a project fill pattern: name, description, kind, scale or line
families. What is drawn with it follows.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `pattern: Ref`

  Fill pattern id or name.

- `name: Option<String>`

  New name.

- `description: Option<String>`

  New description.

- `kind: Option<String>`

  `drafting` or `model`.

- `scale: Option<f64>`

  Multiplies every length (0.01 to 100).

- `lines: Option<Vec<LineArg>>`

  New line families, in place of all of them.


<a id="cc_engine-commands-fill_patterns-fillpatternduplicate"></a>

### struct `FillPatternDuplicate`

```rust
pub struct FillPatternDuplicate
```

Copy a project fill pattern under a new name (default: the name with a
number).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `pattern: Ref`

  Fill pattern id or name.

- `name: Option<String>`

  Name of the copy.


<a id="cc_engine-commands-fill_patterns-fillpatterndelete"></a>

### struct `FillPatternDelete`

```rust
pub struct FillPatternDelete
```

Delete a project fill pattern. Refused while something uses it, unless
`replace_with` names the pattern (a built-in code or another project
pattern) that takes its place there, in the same undo step.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `pattern: Ref`

  Fill pattern id or name.

- `replace_with: Option<String>`

  The pattern that takes its place where it is used.


<a id="cc_engine-commands-fill_patterns-onclash"></a>

### enum `OnClash`

```rust
pub enum OnClash
```

What to do with an imported pattern whose name the project already has.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`, `Deserialize`, `Serialize`, `JsonSchema`

**Variants**

- `Rename`

  Import it under the name with a number.

- `Replace`

  Put its lines in place of the project pattern's (what uses it follows).

- `Skip`

  Leave it out.


<a id="cc_engine-commands-fill_patterns-fillpatternimport"></a>

### struct `FillPatternImport`

```rust
pub struct FillPatternImport
```

Import fill patterns from a `.pat` file (the plain-text hatch pattern
format CAD programs share: `*NAME, description` headers, then lines of
`angle, x-origin, y-origin, delta-x, delta-y [, dashes…]`). All the
file's patterns or those named; each pattern is drafting or model as its
`;%TYPE=MODEL` marker says unless `kind` is given, lengths in the
file's `;%UNITS=` (else millimeters) unless `units` is given. Patterns
with a problem are left out and listed in `errors` with their line.
With `preview`, nothing changes: the result lists what the file holds.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `path: Option<PathBuf>`

  Path of the .pat file (or give `text`).

- `text: Option<String>`

  The file's text (in place of `path`).

- `names: Option<Vec<String>>`

  Names of the patterns to import (default: all).

- `on_clash: OnClash`

  A name the project already has: `rename` (default), `replace` or `skip`.

- `kind: Option<String>`

  `drafting` or `model` for every pattern, in place of the file's markers.

- `units: Option<String>`

  Units of the file's lengths: `auto` (default: its `;%UNITS=` marker,
  else millimeters), `mm` or `inch`.

- `scale: Option<f64>`

  The scale given to every imported pattern (0.01 to 100; default 1).

- `preview: bool`

  Only read the file and list its patterns.


<a id="cc_engine-commands-fill_patterns-fillpatternexport"></a>

### struct `FillPatternExport`

```rust
pub struct FillPatternExport
```

Write project fill patterns as `.pat` text (millimeters, each pattern's
scale applied, a `;%TYPE=` marker per pattern): to `path` when given;
the text is returned either way.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `patterns: Option<Vec<Ref>>`

  Fill pattern ids or names (default: all the project's).

- `path: Option<PathBuf>`

  Path of the .pat file to write.


<a id="mod-cc_engine-commands-finishes"></a>

## `cc_engine::commands::finishes`

<sub>`crates/cc_engine/src/commands/finishes.rs`</sub>

Room finishes catalogue, schemes and room surface assignments (see
`cc_core::finish`). Catalogue and schemes are project settings; room
assignments live on the room element. Every edit is one undo step.

**Items:** [`UnitArg`](#cc_engine-commands-finishes-unitarg) · [`export_uids`](#cc_engine-commands-finishes-export_uids) · [`paste_uids`](#cc_engine-commands-finishes-paste_uids) · [`FinishList`](#cc_engine-commands-finishes-finishlist) · [`FinishGet`](#cc_engine-commands-finishes-finishget) · [`FinishCreate`](#cc_engine-commands-finishes-finishcreate) · [`FinishDuplicate`](#cc_engine-commands-finishes-finishduplicate) · [`FinishSet`](#cc_engine-commands-finishes-finishset) · [`FinishDelete`](#cc_engine-commands-finishes-finishdelete) · [`FinishSchemeList`](#cc_engine-commands-finishes-finishschemelist) · [`FinishSchemeCreate`](#cc_engine-commands-finishes-finishschemecreate) · [`FinishSchemeDuplicate`](#cc_engine-commands-finishes-finishschemeduplicate) · [`FinishSchemeSet`](#cc_engine-commands-finishes-finishschemeset) · [`FinishSchemeDelete`](#cc_engine-commands-finishes-finishschemedelete) · [`RoomFinishSet`](#cc_engine-commands-finishes-roomfinishset) · [`RoomFinishClear`](#cc_engine-commands-finishes-roomfinishclear) · [`FinishMeasurementGet`](#cc_engine-commands-finishes-finishmeasurementget) · [`AreaBasisArg`](#cc_engine-commands-finishes-areabasisarg) · [`FinishMeasurementSet`](#cc_engine-commands-finishes-finishmeasurementset) · [`FinishIndex`](#cc_engine-commands-finishes-finishindex) · [`derived_room_finishes`](#cc_engine-commands-finishes-derived_room_finishes)

<a id="cc_engine-commands-finishes-unitarg"></a>

### enum `UnitArg`

```rust
pub enum UnitArg
```

Unit argument of `finish_create` and `finish_set`.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Deserialize`, `Serialize`, `JsonSchema`

**Variants**

- `SquareMetre`
- `Metre`
- `Each`

<a id="cc_engine-commands-finishes-export_uids"></a>

### fn `export_uids`

```rust
pub(crate) fn export_uids(p: &cc_core::Project, set: &[cc_core::Element], json: &mut Value)
```

Finish and scheme ids count up in each project, so an id alone may be
another finish elsewhere: add to every room of an exported set the uids
of what its ids refer to, as `uids: {finishes: {id: uid}, schemes: {id:
uid}}` in its `finishes`. `paste_uids` reads them; a model never holds
them.

<a id="cc_engine-commands-finishes-paste_uids"></a>

### fn `paste_uids`

```rust
pub(crate) fn paste_uids(p: &cc_core::Project, json: &Value, set: &mut [cc_core::Element]) -> Result<()>
```

Point the rooms of a set from `elements_export` at the finishes and
schemes of this project with the uids they had where they were copied,
and drop those this project does not have. Ids without a uid (a set
written by hand) are kept, and checked when pasted.

<a id="cc_engine-commands-finishes-finishlist"></a>

### struct `FinishList`

```rust
pub struct FinishList
```

The project's finish definitions: id, name, description, surface, unit,
counts of attributes/build-ups/rooms/schemes.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="cc_engine-commands-finishes-finishget"></a>

### struct `FinishGet`

```rust
pub struct FinishGet
```

One finish definition in full (name, description, surface, unit, optional
project material name, attributes, build_up with its layers and their
project material names), plus the `used_by` rooms and schemes that refer
to it.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `finish: u64`

  Finish id.


<a id="cc_engine-commands-finishes-finishcreate"></a>

### struct `FinishCreate`

```rust
pub struct FinishCreate
```

Create a finish definition. Required: valid `surface` slug and `unit`.
Optional: `name` (unique; default: the localized "New finish" name with a
suffix when taken), `material` (a project material name or index for the
finish product), `description`, typed `attributes` (`[{name, value: {type,
value, unit?}, definition?, source?, allowed?, min?, max?}]`), and
`build_up` (`{layers: [{name, role?, thickness?, material?, note?}]}`,
substrate first, where each layer's `material` names a project material).
Returns the new `id`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `name: Option<String>`

  Unique finish name (default: the localized "New finish" name, made unique).

- `surface: String`

  Surface kind slug: `floor`, `wall`, `ceiling`, `base` or a custom slug.

- `unit: UnitArg`

  Unit the finish is measured in: `metre` for `base`, `square_metre` or
  `each` for `floor`, `wall` and `ceiling`, any for a custom surface.

- `material: Option<Ref>`

  Optional project material name or index for the finish product.

- `description: Option<String>`

  Optional description.

- `attributes: Option<Value>`

  Optional typed attributes.

- `build_up: Option<Value>`

  Optional build-up layers.


<a id="cc_engine-commands-finishes-finishduplicate"></a>

### struct `FinishDuplicate`

```rust
pub struct FinishDuplicate
```

Copy a finish definition under a new unique name (default: the source name
with ` 2`, ` 3`… when taken). The copy has its own id, uid and build-up
identity; attributes, layers, material and unit are copied as they are.
Returns the new `id`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `finish: u64`

  Finish id to copy.

- `name: Option<String>`

  New unique name (default: the source name with a unique suffix).


<a id="cc_engine-commands-finishes-finishset"></a>

### struct `FinishSet`

```rust
pub struct FinishSet
```

Change one finish definition; omitted fields stay as they are, an empty
string clears `description`, an empty list clears a list, and `null`
clears `material` or `build_up`. Changing `surface` is refused while
rooms or schemes use the finish. Returns the finish id.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `finish: u64`

  Finish id.

- `name: Option<String>`

  New unique name.

- `description: Option<String>`

  New description (`""` clears).

- `surface: Option<String>`

  New surface kind slug (refused while in use).

- `unit: Option<UnitArg>`

  New unit.

- `material: Option<Option<Ref>>`

  New project material name or index for the finish product (`null` clears).

- `attributes: Option<Value>`

  New attributes list (`[]` clears).

- `build_up: Option<Option<Value>>`

  New build-up (`null` clears).


<a id="cc_engine-commands-finishes-finishdelete"></a>

### struct `FinishDelete`

```rust
pub struct FinishDelete
```

Delete a finish definition. Refused (`in_use`, naming them) while rooms
or schemes use it unless `replace_with` names a finish of the same surface kind:
every room override/assignment and scheme entry then moves to the
replacement in the same undo step. Returns the deleted id and, when
replaced, the replacement id.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `finish: u64`

  Finish id.

- `replace_with: Option<u64>`

  Finish id to replace it with in rooms and schemes.


<a id="cc_engine-commands-finishes-finishschemelist"></a>

### struct `FinishSchemeList`

```rust
pub struct FinishSchemeList
```

The project's finish schemes, sorted by name: id, name, each surface's
finish (id, name) and the number of rooms following it.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="cc_engine-commands-finishes-finishschemecreate"></a>

### struct `FinishSchemeCreate`

```rust
pub struct FinishSchemeCreate
```

Create a finish scheme from `surfaces`, an object mapping surface kind
slugs to finish ids (e.g. `{"floor": 3, "wall": 4}`); every finish must
exist and match the surface kind. `name` is optional (default: the
localized "New scheme" name, made unique). Returns the new scheme `id`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `name: Option<String>`

  Unique scheme name (default: the localized "New scheme" name, made unique).

- `surfaces: Value`

  Surface kind slug to finish id.


<a id="cc_engine-commands-finishes-finishschemeduplicate"></a>

### struct `FinishSchemeDuplicate`

```rust
pub struct FinishSchemeDuplicate
```

Copy a finish scheme under a new unique name (default: the source name with
` 2`, ` 3`… when taken), with its own id and uid. Returns the new scheme
`id`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `scheme: u64`

  Scheme id to copy.

- `name: Option<String>`

  New unique name (default: the source name with a unique suffix).


<a id="cc_engine-commands-finishes-finishschemeset"></a>

### struct `FinishSchemeSet`

```rust
pub struct FinishSchemeSet
```

Change one finish scheme: omitted fields stay, `surfaces` replaces the
whole mapping and must be valid (at least one surface, and every finish
exists and matches its surface). Returns the scheme id.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `scheme: u64`

  Scheme id.

- `name: Option<String>`

  New unique scheme name.

- `surfaces: Option<Value>`

  New surface kind slug to finish id mapping.


<a id="cc_engine-commands-finishes-finishschemedelete"></a>

### struct `FinishSchemeDelete`

```rust
pub struct FinishSchemeDelete
```

Delete a finish scheme. Rooms that follow it keep their finishes as
individual assignments (existing overrides win): the scheme's surfaces
are materialised into each room before the scheme goes. Returns the
deleted id and the rooms changed.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `scheme: u64`

  Scheme id.


<a id="cc_engine-commands-finishes-roomfinishset"></a>

### struct `RoomFinishSet`

```rust
pub struct RoomFinishSet
```

Assign finishes to rooms in one undo step. Give either `finish` with
`surface` (sets that surface; when the room follows a scheme this
creates an override for that surface only) or `scheme` (the room
follows the scheme; fills its surfaces and clears all overrides).
Every id must be an existing room element.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `rooms: Vec<u64>`

  Room element ids.

- `surface: Option<String>`

  Surface kind slug (required with `finish`, omitted with `scheme`).

- `finish: Option<u64>`

  Finish id to assign.

- `scheme: Option<u64>`

  Scheme id to apply.


<a id="cc_engine-commands-finishes-roomfinishclear"></a>

### struct `RoomFinishClear`

```rust
pub struct RoomFinishClear
```

Clear finish assignments from rooms in one undo step. With `surface`,
removes that surface's override or assignment: a room following a
scheme then shows the scheme's value again (or Not set when the
scheme has none). Without `surface`, clears the room's scheme and all
surface assignments.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `rooms: Vec<u64>`

  Room element ids.

- `surface: Option<String>`

  Surface kind slug to clear (omitted: clear the whole finishes layer).


<a id="cc_engine-commands-finishes-finishmeasurementget"></a>

### struct `FinishMeasurementGet`

```rust
pub struct FinishMeasurementGet
```

The project's room-finish measurement convention: floor/ceiling area
basis (`net` or `gross`), opening deduction threshold, and whether wall
openings and floor-level doors are deducted.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="cc_engine-commands-finishes-areabasisarg"></a>

### enum `AreaBasisArg`

```rust
pub enum AreaBasisArg
```

Area basis argument of `finish_measurement_set`.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Deserialize`, `Serialize`, `JsonSchema`

**Variants**

- `Net`
- `Gross`

<a id="cc_engine-commands-finishes-finishmeasurementset"></a>

### struct `FinishMeasurementSet`

```rust
pub struct FinishMeasurementSet
```

Change the project's room-finish measurement convention; omitted fields
stay as they are. One undo step; quantities in schedules and the finishes
index recompute on refresh.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `area_basis: Option<AreaBasisArg>`

  Floor/ceiling plan area basis (`net` or `gross`).

- `opening_threshold: Option<f64>`

  Wall openings with an area at or below this many square metres are
  not deducted from wall areas; floor-level doors still interrupt the base.

- `deduct_openings_from_walls: Option<bool>`

  Deduct openings over the threshold from wall areas.

- `deduct_doors_from_base: Option<bool>`

  Deduct floor-level doors from base/skirting runs.


<a id="cc_engine-commands-finishes-finishindex"></a>

### struct `FinishIndex`

```rust
pub struct FinishIndex
```

The Finishes Index: every definition with unit, total measured quantity
across the rooms that use it (derived from room assignments and geometry
under the project measurement convention) and the rooms/surfaces using
it. A use with no quantity (an unclosed room, or a unit its surface is
not measured in) has `unmeasured: true` and adds nothing to the total.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="cc_engine-commands-finishes-derived_room_finishes"></a>

### fn `derived_room_finishes`

```rust
pub(crate) fn derived_room_finishes(p: &cc_core::Project, room: &cc_core::Room) -> Value
```

JSON for a room's finishes as `element_get` derives them.

<a id="mod-cc_engine-commands-foundation"></a>

## `cc_engine::commands::foundation`

<sub>`crates/cc_engine/src/commands/foundation.rs`</sub>

Foundations: pads under columns, strips (ground beams) under walls and
slabs, placed one by one or under existing columns and walls.

**Items:** [`FootingCreate`](#cc_engine-commands-foundation-footingcreate) · [`check_strip_arc`](#cc_engine-commands-foundation-check_strip_arc) · [`StripFootingCreate`](#cc_engine-commands-foundation-stripfootingcreate) · [`FoundationSlabCreate`](#cc_engine-commands-foundation-foundationslabcreate) · [`FootingsUnderColumns`](#cc_engine-commands-foundation-footingsundercolumns) · [`StripFootingsUnderWalls`](#cc_engine-commands-foundation-stripfootingsunderwalls)

<a id="cc_engine-commands-foundation-footingcreate"></a>

### struct `FootingCreate`

```rust
pub struct FootingCreate
```

Place a pad footing centered at `position`; its top is `top_offset` above the level (default 0).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `position: Point`

  Center of the pad in plan.

- `rotation: Option<f64>`

  Rotation in plan, degrees.

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `type_ref: Option<Ref>`

  Pad footing type id or name (default: the first pad type).

- `top_offset: Option<f64>`

  Top above the level, meters (default 0).


<a id="cc_engine-commands-foundation-check_strip_arc"></a>

### fn `check_strip_arc`

```rust
pub(crate) fn check_strip_arc(p: &Project, type_id: ElementTypeId, shape: &FoundationShape) -> Result<()>
```

An arc strip must leave room inside its curve for its width.

<a id="cc_engine-commands-foundation-stripfootingcreate"></a>

### struct `StripFootingCreate`

```rust
pub struct StripFootingCreate
```

Place a strip footing (a ground beam) centered on the line `start`-`end`,
or on an arc through `mid` (or with a `bulge` or a `radius`); its top is
`top_offset` above the level (default 0). Strips meet at corners and tees
like beams, arcs at the true crossings of their faces.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `start: Point`

  Start of the strip's center line.

- `end: Point`

  End of the strip's center line.

- `mid: Option<Point>`

  A point on the arc between the ends: makes an arc strip through the three points.

- `bulge: Option<f64>`

  Arc strips: tan(sweep / 4), positive when the arc turns counter-clockwise from `start`
  to `end` (1 is a half circle; at most 10 either way). Ignored when `mid` is given.

- `radius: Option<f64>`

  Arc strips: the radius in meters, positive when the arc turns counter-clockwise from
  `start` to `end`, negative clockwise; at least half the distance between the ends.
  Ignored when `mid` or `bulge` is given.

- `major_arc: Option<bool>`

  With `radius`: take the longer of the two arcs (default: the shorter).

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `type_ref: Option<Ref>`

  Strip footing type id or name (default: the first strip type).

- `top_offset: Option<f64>`

  Top above the level, meters (default 0).


<a id="cc_engine-commands-foundation-foundationslabcreate"></a>

### struct `FoundationSlabCreate`

```rust
pub struct FoundationSlabCreate
```

Create a foundation slab (a raft) from an outline, from `curves` (lines,
arcs, circles: a circular raft keeps its true curve, area and volume) or
under the loop of walls of the level; `offset` is its top above the level
(default 0).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `sketch: SketchArgs`

<a id="cc_engine-commands-foundation-footingsundercolumns"></a>

### struct `FootingsUnderColumns`

```rust
pub struct FootingsUnderColumns
```

Place a pad footing under each column (default: every column of the
level), centered and turned with it, its top at the column's base.
Columns that already stand on a pad are skipped.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `columns: Vec<u64>`

  Column ids (default: every column of `level`).

- `level: Option<Ref>`

  Level id or name, when no columns are given (default: the lowest level).

- `type_ref: Option<Ref>`

  Pad footing type id or name (default: the first pad type).


<a id="cc_engine-commands-foundation-stripfootingsunderwalls"></a>

### struct `StripFootingsUnderWalls`

```rust
pub struct StripFootingsUnderWalls
```

Place a strip footing under each wall (default: every wall of the level),
along its body's centerline (an arc under an arc wall), its top at the
wall's base. Walls that already have a strip, and arc walls too tight for
the strip's width, are skipped; strips meet at corners like beams.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `walls: Vec<u64>`

  Wall ids (default: every wall of `level`).

- `level: Option<Ref>`

  Level id or name, when no walls are given (default: the lowest level).

- `type_ref: Option<Ref>`

  Strip footing type id or name (default: the first strip type).


<a id="mod-cc_engine-commands-framing"></a>

## `cc_engine::commands::framing`

<sub>`crates/cc_engine/src/commands/framing.rs`</sub>

Bracing and trusses: sloped members between points in space, braces
between columns and trusses laid out from a span, a height and a pattern.

**Items:** [`Point3`](#cc_engine-commands-framing-point3) · [`BraceCreate`](#cc_engine-commands-framing-bracecreate) · [`BracesBetweenColumns`](#cc_engine-commands-framing-bracesbetweencolumns) · [`TrussRows`](#cc_engine-commands-framing-trussrows) · [`truss_rows`](#cc_engine-commands-framing-truss_rows) · [`new_truss_type`](#cc_engine-commands-framing-new_truss_type) · [`TrussCreate`](#cc_engine-commands-framing-trusscreate) · [`derived`](#cc_engine-commands-framing-derived)

<a id="cc_engine-commands-framing-point3"></a>

### type alias `Point3`

```rust
pub type Point3 = [f64; 3]
```

A point in space: `[x, y, z]`, `z` above the level.

<a id="cc_engine-commands-framing-bracecreate"></a>

### struct `BraceCreate`

```rust
pub struct BraceCreate
```

Create a brace: a member between two points in space (`[x, y, z]`, `z`
above the level), its axis through both. Its ends must not be one above the other.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `start: Point3`

  Start point `[x, y, z]`.

- `end: Point3`

  End point `[x, y, z]`.

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `type_ref: Option<Ref>`

  Beam type id or name (default: the category's default type).


<a id="cc_engine-commands-framing-bracesbetweencolumns"></a>

### struct `BracesBetweenColumns`

```rust
pub struct BracesBetweenColumns
```

Brace the bay between two columns: `x` (default) crosses two members
from the base of each column to the top of the other, `diagonal` places
one from the base of the first to the top of the second.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `columns: Vec<u64>`

  The two column ids.

- `pattern: Option<String>`

  `x` or `diagonal`.

- `type_ref: Option<Ref>`

  Beam type id or name (default: the category's default type).


<a id="cc_engine-commands-framing-trussrows"></a>

### struct `TrussRows`

```rust
pub struct TrussRows
```

The catalog rows a truss of a material gets by default: (series,
designation) of the chords and of the web (the posts are a column type of
the web's row).

**Traits:** `Debug`, `Clone`, `Copy`

**Fields**

- `chord: (&'static str, &'static str)`
- `web: (&'static str, &'static str)`
- `flat: bool`

  Whether the rows are channels laid on their sides: the bottom chord
  open upward, the top chord and the diagonals open downward, so the
  web stands inside the chords.


<a id="cc_engine-commands-framing-truss_rows"></a>

### fn `truss_rows`

```rust
pub fn truss_rows(m: StructuralMaterial) -> Option<TrussRows>
```

Steel and timber rows; `None` for concrete (trusses are not offered).

<a id="cc_engine-commands-framing-new_truss_type"></a>

### fn `new_truss_type`

```rust
pub fn new_truss_type(id: ElementTypeId) -> ElementType
```

The type a project gets with its first truss.

<a id="cc_engine-commands-framing-trusscreate"></a>

### struct `TrussCreate`

```rust
pub struct TrussCreate
```

Lay out a parametric plane truss from `start` to `end`: a `flat`
(default), `mono` or `gable` outline `height` deep (the rise at the apex
or high end for mono and gable), `panels` bottom-chord panels and the web
of `pattern` (`pratt`, the default, `howe`, `warren`, or for gables
`kingpost`, `queenpost` and `fink`; a gable-only pattern on another shape
is laid out as Pratt). Chords and diagonals are beams, verticals are
columns, all ordinary elements the truss keeps in step with its
parameters (`element_set` regenerates them, keeping their ids); a member
edited or deleted by hand is detached and left alone. Each chord is one
continuous beam per straight run (two top chords on a gable). Verticals
stand between the chords: on the faces of solid chords, or inside a
channel that opens toward the web, and they are turned so the side
nearest the chords' width lies across the truss. Where the truss ends on
a vertical (both ends of a flat truss, the high end of a mono one) the
chords run on over it and the vertical at the far end is turned around,
so the ends are closed. `copies` trusses are made `spacing` apart to the
left of start → end. Default types come from the profile catalog for the
`material` (steel: `Ue 150x60x20x2,00` chords laid on their sides, the
bottom one open upward and the top one downward, `Ue 100x50x17x2,00`
diagonals laid the same way and posts inside the chords; timber:
`Peça 6x16` chords, `Peça 6x12` web and posts), made when missing;
concrete is refused.
Out-of-range values are refused. One undo step; returns the truss's `id`
and its `members`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `start: Point`

  Start of the span line in plan (a support).

- `end: Point`

  End of the span line in plan (the other support), 0.5 to 200 m from the start.

- `height: f64`

  Chord axis to chord axis (flat), or the rise at the apex or high end (mono, gable), meters, 0.1 to 20.

- `panels: Option<u32>`

  Bottom-chord panels, 2 to 64, even on a gable (default: about one per 1.5 m).

- `pattern: Option<String>`

  `pratt` (default), `howe`, `warren`, `kingpost`, `queenpost` or `fink`.

- `bottom_offset: Option<f64>`

  Elevation of the bottom chord's axis above the level (default: the level height minus `height`).

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `chord_type: Option<Ref>`

  Beam type of both chords (default: the material's catalog chord).

- `web_type: Option<Ref>`

  Beam type of the diagonals (default: the material's catalog web row).

- `post_type: Option<Ref>`

  Column type of the verticals (default: a column type of the material's catalog web row).

- `shape: Option<String>`

  `flat` (default), `mono` (rising toward `end`) or `gable` (rising toward mid-span).

- `top_chord_type: Option<Ref>`

  Beam type of the top chord (default: `chord_type`, else the catalog chord).

- `bottom_chord_type: Option<Ref>`

  Beam type of the bottom chord (default: `chord_type`, else the catalog chord).

- `copies: Option<u32>`

  How many trusses, 1 to 200 (default 1).

- `spacing: Option<f64>`

  Distance between copies, to the left of start → end, meters, 0.3 to 20 (default 1.5).

- `material: Option<String>`

  `steel` (default) or `timber`: the catalog rows of the types not given (a given `chord_type` does not change it, so give `material` with a timber chord).


<a id="cc_engine-commands-framing-derived"></a>

### fn `derived`

```rust
pub(crate) fn derived(t: &Truss, out: &mut serde_json::Map<String, Value>)
```

`element_get`'s derived values of a truss: its member ids by role kind,
how many roles are detached, its span length and the pattern it is laid
out with (a gable-only pattern falls back to Pratt).

<a id="mod-cc_engine-commands-global_params"></a>

## `cc_engine::commands::global_params`

<sub>`crates/cc_engine/src/commands/global_params.rs`</sub>

Global parameters: named values of the project that drive element
fields, level elevations and locked dimensions (`cc_core::global_param`).
Every change of a value, or of a binding, sets what it drives in the
same undo step; an edit that would move a driven value away from its
parameter is refused (see `check`).

**Items:** [`check`](#cc_engine-commands-global_params-check) · [`GlobalParamCreate`](#cc_engine-commands-global_params-globalparamcreate) · [`GlobalParamSet`](#cc_engine-commands-global_params-globalparamset) · [`GlobalParamDelete`](#cc_engine-commands-global_params-globalparamdelete) · [`GlobalParamList`](#cc_engine-commands-global_params-globalparamlist) · [`GlobalParamBind`](#cc_engine-commands-global_params-globalparambind) · [`GlobalParamUnbind`](#cc_engine-commands-global_params-globalparamunbind)

<a id="cc_engine-commands-global_params-check"></a>

### fn `check`

```rust
pub(crate) fn check(driving: bool, p: &Project) -> Result<()>
```

Refuse an edit that leaves a driven value off its parameter's: the
parameter is changed instead. Not while the parameters themselves set
what they drive.

<a id="cc_engine-commands-global_params-globalparamcreate"></a>

### struct `GlobalParamCreate`

```rust
pub struct GlobalParamCreate
```

Create a global parameter: a named value of the project (`length`,
`area`, `volume`, `angle`, `number`, `integer` or `yes_no`), set by
hand or worked out by a formula of other global parameters.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `name: String`

  Its name, as formulas use it: letters, digits and `_`, not starting with a digit.

- `kind: Option<String>`

  `length` (the default), `area`, `volume`, `angle`, `number`, `integer` or `yes_no`.

- `value: Option<f64>`

  The value: meters, square or cubic meters, degrees, or a plain number (default 0).

- `formula: Option<String>`

  A formula of other global parameters that gives the value (`ceiling + slab`).

- `group: Option<String>`

  The group it is listed in.

- `description: Option<String>`

  What it is for.


<a id="cc_engine-commands-global_params-globalparamset"></a>

### struct `GlobalParamSet`

```rust
pub struct GlobalParamSet
```

Change a global parameter: its name (formulas that use it follow), kind,
value, formula (`""` to set it by hand), group or description. What it
drives, and what the parameters worked out from it drive, follow in the
same undo step.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `param: Ref`

  The parameter, id or name.

- `name: Option<String>`

  New name.

- `kind: Option<String>`

  New kind.

- `value: Option<f64>`

  New value (a parameter with a formula takes the formula's).

- `formula: Option<String>`

  New formula (`""`: none).

- `group: Option<String>`

  New group.

- `description: Option<String>`

  New description.


<a id="cc_engine-commands-global_params-globalparamdelete"></a>

### struct `GlobalParamDelete`

```rust
pub struct GlobalParamDelete
```

Delete a global parameter: what it drove keeps its value. Refused while
another parameter's formula uses it.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `param: Ref`

  The parameter, id or name.


<a id="cc_engine-commands-global_params-globalparamlist"></a>

### struct `GlobalParamList`

```rust
pub struct GlobalParamList
```

The project's global parameters: values (formulas worked out), what
they drive and which formulas use them.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="cc_engine-commands-global_params-globalparambind"></a>

### struct `GlobalParamBind`

```rust
pub struct GlobalParamBind
```

Make a global parameter drive: a numeric field of elements (`field` of
`ids`, as `element_set` names it in `params`: `height`, `top_offset`…;
in the field's own unit), the elevation of `levels` and the value of
`dimensions` (locked, so their elements hold it). Each takes the
parameter's value now; a binding to another parameter moves here.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `param: Ref`

  The parameter, id or name.

- `ids: Vec<u64>`

  Elements whose `field` it drives.

- `field: Option<String>`

  The field of `ids` it drives.

- `levels: Vec<Ref>`

  Levels (id or name) whose elevation it drives (length parameters).

- `dimensions: Vec<u64>`

  Dimensions whose value it drives (length parameters; linear or
  aligned dimensions of plans with both ends on elements).


<a id="cc_engine-commands-global_params-globalparamunbind"></a>

### struct `GlobalParamUnbind`

```rust
pub struct GlobalParamUnbind
```

Stop global parameters from driving: every field of `ids` (or only
`field`), `levels` and `dimensions` (which stay locked). Values stay.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `ids: Vec<u64>`

  Elements whose driven fields are freed.

- `field: Option<String>`

  Only this field of `ids`.

- `levels: Vec<Ref>`

  Levels (id or name) whose elevation is freed.

- `dimensions: Vec<u64>`

  Dimensions whose value is freed.


<a id="mod-cc_engine-commands-graph"></a>

## `cc_engine::commands::graph`

<sub>`crates/cc_engine/src/commands/graph.rs`</sub>

Visual programming graphs (see `crate::graph`): run a `.ccgraph`, check
it, list the nodes a graph can use, and see or release the elements a
graph made.

**Items:** [`GraphRun`](#cc_engine-commands-graph-graphrun) · [`GraphCheck`](#cc_engine-commands-graph-graphcheck) · [`problems`](#cc_engine-commands-graph-problems) · [`NodeInfo`](#cc_engine-commands-graph-nodeinfo) · [`node_catalog`](#cc_engine-commands-graph-node_catalog) · [`GraphNodes`](#cc_engine-commands-graph-graphnodes) · [`GraphElements`](#cc_engine-commands-graph-graphelements) · [`GraphRelease`](#cc_engine-commands-graph-graphrelease)

<a id="cc_engine-commands-graph-graphrun"></a>

### struct `GraphRun`

```rust
pub struct GraphRun
```

Run a visual programming graph (a `.ccgraph` file, or the graph as
JSON) as one undo step. Elements its nodes create are bound to the node
and the item that made them: running the graph again changes them in
place (keeping their ids), makes the new ones and deletes the ones it no
longer makes. Returns each node's outputs or error, the values of its
`output` nodes and how many elements were created, changed and deleted.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `path: Option<String>`

  Path of the `.ccgraph` file.

- `graph: Option<Value>`

  The graph itself (the contents of a `.ccgraph` file), instead of `path`.

- `inputs: BTreeMap<String, Value>`

  Values of the graph's input nodes, by their names.

- `brief: bool`

  Leave each node's outputs out of the result (only errors, outputs and counts).

- `allow_files: bool`

  Let the graph's commands read and write files (open, save, import,
  export). Off by default; a graph file cannot turn it on, and it stays
  off when another command (a plugin's) runs the graph.


<a id="cc_engine-commands-graph-graphcheck"></a>

### struct `GraphCheck`

```rust
pub struct GraphCheck
```

Check a graph without running it: nodes that cannot run here (unknown
commands or nodes, file commands the graph does not allow), wires to
ports that do not exist or whose types do not fit, required inputs with
no value, and what reading the file fixed.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `path: Option<String>`

  Path of the `.ccgraph` file.

- `graph: Option<Value>`

  The graph itself, instead of `path`.

- `allow_files: bool`

  Check it as `graph_run` with `allow_files` would run it (file
  commands are then no problem).


<a id="cc_engine-commands-graph-problems"></a>

### fn `problems`

```rust
pub fn problems(s: &Session, graph: &Graph) -> Vec<Value>
```

The problems `graph_check` reports, as `{node, message}`.

<a id="cc_engine-commands-graph-nodeinfo"></a>

### struct `NodeInfo`

```rust
pub struct NodeInfo
```

A node of the catalog as `graph_nodes` lists it.

**Traits:** `Debug`, `Clone`, `Serialize`

**Fields**

- `kind: Value`

  The node's `kind` in a graph file (`{"command": name}`, `{"builtin": name}` or `{"lua": code}`).

- `name: String`
- `group: String`
- `description: String`
- `inputs: Vec<Port>`
- `outputs: Vec<Port>`
- `edits: bool`

  Whether it may change the model.


<a id="cc_engine-commands-graph-node_catalog"></a>

### fn `node_catalog`

```rust
pub fn node_catalog(s: &Session) -> Vec<NodeInfo>
```

Every node a graph can use on this session: built-in nodes, a Lua node,
then a node per command.

<a id="cc_engine-commands-graph-graphnodes"></a>

### struct `GraphNodes`

```rust
pub struct GraphNodes
```

The nodes a graph can use: built-in nodes (inputs, math, logic, lists,
geometry, element parameters, outputs), the Lua node and a node per
engine command, each with its inputs and outputs (name, type, whether
required, default). Filter by words of the name or description, or by
group.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `search: Option<String>`

  Words that must all appear in the node's name, group or description.

- `group: Option<String>`

  Only this group (`Math`, `Lists`, `Creating elements`…).


<a id="cc_engine-commands-graph-graphelements"></a>

### struct `GraphElements`

```rust
pub struct GraphElements
```

The elements a graph made, with the node and item (lacing path) that
made each.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `graph: String`

  The graph's uid (its file's `uid`, also in `graph_run`'s result).


<a id="cc_engine-commands-graph-graphrelease"></a>

### struct `GraphRelease`

```rust
pub struct GraphRelease
```

Release elements from the graph that made them: they become ordinary
elements, and the next run of the graph makes new ones in their place.
Without `elements`, every element of the graph is released.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `graph: String`

  The graph's uid.

- `elements: Option<Vec<u64>>`

  Ids of the elements to release (default: all of the graph's).


<a id="mod-cc_engine-commands-graphics"></a>

## `cc_engine::commands::graphics`

<sub>`crates/cc_engine/src/commands/graphics.rs`</sub>

View graphics: category visibility and overrides, element overrides and
hiding in a view, view filters, view templates and temporary hiding and
isolation.

**Items:** [`patched`](#cc_engine-commands-graphics-patched) · [`overrides_json`](#cc_engine-commands-graphics-overrides_json) · [`ViewGraphicsGet`](#cc_engine-commands-graphics-viewgraphicsget) · [`ViewGraphicsSet`](#cc_engine-commands-graphics-viewgraphicsset) · [`ElementOverrideSet`](#cc_engine-commands-graphics-elementoverrideset) · [`ElementHideInView`](#cc_engine-commands-graphics-elementhideinview) · [`RuleArg`](#cc_engine-commands-graphics-rulearg) · [`param`](#cc_engine-commands-graphics-param) · [`param_name`](#cc_engine-commands-graphics-param_name) · [`filter_json`](#cc_engine-commands-graphics-filter_json) · [`FiltersList`](#cc_engine-commands-graphics-filterslist) · [`FilterCreate`](#cc_engine-commands-graphics-filtercreate) · [`FilterSet`](#cc_engine-commands-graphics-filterset) · [`FilterDelete`](#cc_engine-commands-graphics-filterdelete) · [`FilterElements`](#cc_engine-commands-graphics-filterelements) · [`ViewFilterAdd`](#cc_engine-commands-graphics-viewfilteradd) · [`ViewFilterSet`](#cc_engine-commands-graphics-viewfilterset) · [`ViewFilterRemove`](#cc_engine-commands-graphics-viewfilterremove) · [`ViewFilterMove`](#cc_engine-commands-graphics-viewfiltermove) · [`template_json`](#cc_engine-commands-graphics-template_json) · [`TemplatesList`](#cc_engine-commands-graphics-templateslist) · [`TemplateCreate`](#cc_engine-commands-graphics-templatecreate) · [`TemplateSet`](#cc_engine-commands-graphics-templateset) · [`TemplateDelete`](#cc_engine-commands-graphics-templatedelete) · [`ViewTemplateApply`](#cc_engine-commands-graphics-viewtemplateapply) · [`ViewTemplateAssign`](#cc_engine-commands-graphics-viewtemplateassign) · [`ViewTemporary`](#cc_engine-commands-graphics-viewtemporary) · [`ViewTemporaryApply`](#cc_engine-commands-graphics-viewtemporaryapply)

<a id="cc_engine-commands-graphics-patched"></a>

### fn `patched`

```rust
pub(crate) fn patched(current: &GraphicOverride, patch: Option<&Value>, reset: bool) -> Result<GraphicOverride>
```

Apply a merge patch (`null` resets an attribute) to overrides.

<a id="cc_engine-commands-graphics-overrides_json"></a>

### fn `overrides_json`

```rust
pub(crate) fn overrides_json(o: &GraphicOverride) -> Value
```

<a id="cc_engine-commands-graphics-viewgraphicsget"></a>

### struct `ViewGraphicsGet`

```rust
pub struct ViewGraphicsGet
```

The visibility/graphics of a view (or of a view template): every
category's visibility and overrides, the applied filters in order, the
element overrides and hidden elements, the views whose marks it hides
(`hidden_marks`, see `element_hide_in_view`), the view's template and what it
controls, and what is temporarily hidden or isolated. Overrides are
objects like `{"cut_lines": {"color": [255, 0, 0], "weight": 0.5,
"pattern": "Dash"}, "projection_lines": {..}, "cut_fill": {"color": [..],
"pattern": "Solid"}, "surface_fill": {..}, "halftone": true,
"transparency": 0.5}` (absent attributes are not overridden). Walls also
give `layers`, the cut lines of their layers by function (see
`view_graphics_set`).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `view: Option<Ref>`

  View id or name.

- `template: Option<Ref>`

  Or a view template id or name.


<a id="cc_engine-commands-graphics-viewgraphicsset"></a>

### struct `ViewGraphicsSet`

```rust
pub struct ViewGraphicsSet
```

Show or hide a category in a view (or view template) and change its
graphic overrides: `overrides` is merged into the current ones (`null`
resets one attribute; see `view_graphics_get`), `reset` clears them
first; `layers` does the same for the cut lines of a wall's layers by
their function, its subcategories. The marks a view draws of other
views have categories too: `sectionmark` (sections in plans),
`elevationmark` (elevation markers in plans) and `calloutmark` (callouts
in their parent views); of their overrides `halftone` and the
`projection_lines` color go to the whole mark, the line weight and
pattern to a section's line. Refused when the view's template controls
its categories.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `view: Option<Ref>`

  View id or name.

- `template: Option<Ref>`

  Or a view template id or name.

- `category: String`

  Category (`wall`, `door`, `room`, `dimension`…, `sectionmark`,
  `elevationmark`, `calloutmark`).

- `visible: Option<bool>`

  Show (`true`) or hide (`false`) the category.

- `overrides: Option<Value>`

  Overrides to merge.

- `layers: Option<Value>`

  The cut lines of the category's layers by function (its subcategories;
  walls only), merged like `overrides`: `{"structure": {"weight": 0.7},
  "finish": {"color": [128, 128, 128], "weight": 0.18}}`, with
  `substrate`, `insulation` and `membrane` too; a layer line takes them
  over the category's lines, under the element's own, filters and phase.

- `reset: bool`

  Clear the category's overrides (and its layers' lines) before merging.


<a id="cc_engine-commands-graphics-elementoverrideset"></a>

### struct `ElementOverrideSet`

```rust
pub struct ElementOverrideSet
```

Override the graphics of elements in one view (they keep their
category's and filters' graphics for what is not overridden):
`overrides` is merged into each element's (`null` resets an attribute),
`reset` clears them first, so `reset` alone removes the overrides.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `view: Ref`

  View id or name.

- `ids: Vec<u64>`

  Element ids.

- `overrides: Option<Value>`

  Overrides to merge (see `view_graphics_get`).

- `reset: bool`

  Clear the elements' overrides before merging.


<a id="cc_engine-commands-graphics-elementhideinview"></a>

### struct `ElementHideInView`

```rust
pub struct ElementHideInView
```

Hide elements in one view (`hidden: false` shows them again). Hidden
elements stay in the model and in other views. The id of a section, an
elevation or a view with a callout hides the mark the view draws of it
(a section's mark or an elevation's marker in a plan, a callout in its
parent) in this view only; the result lists them in `hidden_marks`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `view: Ref`

  View id or name.

- `ids: Vec<u64>`

  Element ids, or ids of sections, elevations and callout views whose marks to hide.

- `hidden: bool`

  Hide (default) or unhide.


<a id="cc_engine-commands-graphics-rulearg"></a>

### struct `RuleArg`

```rust
pub struct RuleArg
```

A rule as commands take it.

**Traits:** `Debug`, `Clone`, `Deserialize`, `Serialize`, `JsonSchema`

**Fields**

- `param: String`

  Parameter: `elevation` (of the element's level) or a schedule field —
  `type`, `mark`, `comments`, `level`, `material`, `system`,
  `structural` (yes/no), `function`, `width`, `height`, `thickness`,
  `length`, `area`, `volume`, `diameter`, `sill`, `type_mark`,
  `description`, `manufacturer`, `model`, `fire_rating`, `name`,
  `number`, `component_name`…

- `op: String`

  `equals`, `not_equals`, `contains`, `not_contains`, `begins_with`,
  `not_begins_with`, `greater`, `greater_or_equal`, `less`,
  `less_or_equal`, `has_value` or `has_no_value`.

- `value: Option<Value>`

  Text, or a number in SI units (meters) for quantities.


<a id="cc_engine-commands-graphics-param"></a>

### fn `param`

```rust
pub(crate) fn param(name: &str) -> Result<FilterParam>
```

<a id="cc_engine-commands-graphics-param_name"></a>

### fn `param_name`

```rust
pub fn param_name(p: FilterParam) -> String
```

<a id="cc_engine-commands-graphics-filter_json"></a>

### fn `filter_json`

```rust
pub(crate) fn filter_json(p: &Project, f: &ViewFilter) -> Value
```

<a id="cc_engine-commands-graphics-filterslist"></a>

### struct `FiltersList`

```rust
pub struct FiltersList
```

The project's view filters with their categories and rules.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="cc_engine-commands-graphics-filtercreate"></a>

### struct `FilterCreate`

```rust
pub struct FilterCreate
```

Create a view filter: the elements of `categories` (all when empty) that
pass its rules — all of them, or any with `any`; a filter without rules
matches every element of its categories. Apply it to views with
`view_filter_add`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: String`

  Name (unique).

- `categories: Vec<String>`

  Categories (`wall`, `door`…); empty for all.

- `rules: Vec<RuleArg>`

  Rules on parameters.

- `any: bool`

  Match when any rule passes (default: all must pass).


<a id="cc_engine-commands-graphics-filterset"></a>

### struct `FilterSet`

```rust
pub struct FilterSet
```

Change a view filter: name, categories, rules (replaced as a whole) or
how rules combine. Views that apply it follow.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `filter: Ref`

  Filter id or name.

- `name: Option<String>`

  New name.

- `categories: Option<Vec<String>>`

  New categories (empty for all).

- `rules: Option<Vec<RuleArg>>`

  New rules (replace the old ones).

- `any: Option<bool>`

  Match when any rule passes (`false`: all must pass).


<a id="cc_engine-commands-graphics-filterdelete"></a>

### struct `FilterDelete`

```rust
pub struct FilterDelete
```

Delete a view filter (views and templates stop applying it).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `filter: Ref`

  Filter id or name.


<a id="cc_engine-commands-graphics-filterelements"></a>

### struct `FilterElements`

```rust
pub struct FilterElements
```

The elements a view filter matches (only those drawn in `view` when given).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `filter: Ref`

  Filter id or name.

- `view: Option<Ref>`

  Only elements drawn in this view.


<a id="cc_engine-commands-graphics-viewfilteradd"></a>

### struct `ViewFilterAdd`

```rust
pub struct ViewFilterAdd
```

Apply a filter to a view (or view template), at `index` in the list
(default last: the first matching filter wins for each attribute),
hiding what it matches (`visible: false`) or overriding its graphics.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `view: Option<Ref>`

  View id or name.

- `template: Option<Ref>`

  Or a view template id or name.

- `filter: Ref`

  Filter id or name.

- `visible: Option<bool>`

  Show (default) or hide the matching elements.

- `overrides: Option<Value>`

  Overrides of the matching elements (see `view_graphics_get`).

- `index: Option<usize>`

  Position in the view's filter list (0 = first).


<a id="cc_engine-commands-graphics-viewfilterset"></a>

### struct `ViewFilterSet`

```rust
pub struct ViewFilterSet
```

Change how a view (or view template) applies a filter: visibility of the
matching elements, whether it is enabled, and its overrides (merged;
`reset` clears them first).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `view: Option<Ref>`

  View id or name.

- `template: Option<Ref>`

  Or a view template id or name.

- `filter: Ref`

  Filter id or name.

- `visible: Option<bool>`

  Show (`true`) or hide (`false`) the matching elements.

- `enabled: Option<bool>`

  Apply the filter (`false` keeps it listed without effect).

- `overrides: Option<Value>`

  Overrides to merge (see `view_graphics_get`).

- `reset: bool`

  Clear the overrides before merging.


<a id="cc_engine-commands-graphics-viewfilterremove"></a>

### struct `ViewFilterRemove`

```rust
pub struct ViewFilterRemove
```

Stop applying a filter in a view (or view template).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `view: Option<Ref>`

  View id or name.

- `template: Option<Ref>`

  Or a view template id or name.

- `filter: Ref`

  Filter id or name.


<a id="cc_engine-commands-graphics-viewfiltermove"></a>

### struct `ViewFilterMove`

```rust
pub struct ViewFilterMove
```

Move a filter to `index` in a view's (or view template's) filter list
(0 = first, the highest priority).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `view: Option<Ref>`

  View id or name.

- `template: Option<Ref>`

  Or a view template id or name.

- `filter: Ref`

  Filter id or name.

- `index: usize`

  New position (0 = first).


<a id="cc_engine-commands-graphics-template_json"></a>

### fn `template_json`

```rust
pub(crate) fn template_json(p: &Project, t: &ViewTemplate) -> Value
```

<a id="cc_engine-commands-graphics-templateslist"></a>

### struct `TemplatesList`

```rust
pub struct TemplatesList
```

The project's view templates: the properties each holds, which of them
it controls (`include`) and the views that follow it.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="cc_engine-commands-graphics-templatecreate"></a>

### struct `TemplateCreate`

```rust
pub struct TemplateCreate
```

Create a view template, from the properties of `view` when given
(scale, category graphics, filters, plan cut height, building services
display, structural display), else with defaults. Every property is
controlled (`include`) until changed with `template_set`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: String`

  Name (unique).

- `view: Option<Ref>`

  View to take the properties from.


<a id="cc_engine-commands-graphics-templateset"></a>

### struct `TemplateSet`

```rust
pub struct TemplateSet
```

Change a view template: name, properties and which of them it controls
(`include`, merged: `{"scale": false}` lets views keep their own scale).
Views that follow the template change with it, in the same undo step.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `template: Ref`

  Template id or name.

- `name: Option<String>`

  New name.

- `scale: Option<refs::ScaleArg>`

  Scale: the denominator (e.g. 50 for 1:50), or text such as `"1:50"`
  or an imperial label like `"1/4\" = 1'-0\""` (48).

- `cut_height: Option<f64>`

  Plans: cut plane height, meters.

- `discipline: Option<String>`

  Floor plans: `none`, `plumbing`, `electrical`, `communications` or `lightning` (services over a
  faint architecture).

- `structural: Option<bool>`

  Floor plans: structural (formwork) display.

- `structure_tags: Option<bool>`

  Floor plans: tag beams and columns.

- `phase_filter: Option<Option<Ref>>`

  Phase filter (id or name), or `null` for none.

- `detail: Option<String>`

  Detail level: `coarse`, `medium` or `fine`.

- `visual_style: Option<String>`

  Visual style: `wireframe`, `hidden_line`, `shaded`,
  `consistent_colors`, `textures`, or `default` (each view's usual style).

- `underlay: Option<Value>`

  Plans: other levels' plans drawn under them, merged like `view_set`'s
  `underlay` (e.g. `{"below": {"level": "Next", "looking": "Down"}}`).

- `design_options: Option<Vec<super::design_options::OptionChoice>>`

  The option shown of each design option set (replacing the
  template's choices; sets left out show automatically).

- `include: Option<Value>`

  Which properties the template controls: `scale`, `categories`,
  `filters`, `cut_height`, `discipline`, `structural`, `phase_filter`,
  `detail`, `visual_style`, `underlay`, `design_options` (true/false).
  `design_options` is off unless set.


<a id="cc_engine-commands-graphics-templatedelete"></a>

### struct `TemplateDelete`

```rust
pub struct TemplateDelete
```

Delete a view template; views that follow it keep their current
properties and become free.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `template: Ref`

  Template id or name.


<a id="cc_engine-commands-graphics-viewtemplateapply"></a>

### struct `ViewTemplateApply`

```rust
pub struct ViewTemplateApply
```

Copy a template's properties into views once (they stay free to
change). Views that follow another template are refused.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `views: Vec<Ref>`

  View ids or names.

- `template: Ref`

  Template id or name.


<a id="cc_engine-commands-graphics-viewtemplateassign"></a>

### struct `ViewTemplateAssign`

```rust
pub struct ViewTemplateAssign
```

Make views follow a template (`template: null` frees them): the
properties it controls are copied now and whenever the template changes,
and cannot be changed in the view.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `views: Vec<Ref>`

  View ids or names.

- `template: Option<Ref>`

  Template id or name, or null to unassign.


<a id="cc_engine-commands-graphics-viewtemporary"></a>

### struct `ViewTemporary`

```rust
pub struct ViewTemporary
```

Temporarily hide or isolate elements or categories in a view, or reset.
This is display state, not a model change: it is not saved, not undone
and not printed (sheets and exports show the view as it is); the
application marks the view while it is active. `action`: `hide` and
`isolate` (the elements `ids`), `hide_category` and `isolate_category`
(`categories`, and the categories of `ids`), or `reset`. Hiding adds to
what is already hidden; isolating replaces it. `reveal_hidden` and
`reveal_hidden_off` turn Reveal Hidden on and off: while it is on, the
elements and marks hidden in the view (`element_hide_in_view`) are drawn
too, in magenta, and everything else faint, so they can be picked and
shown again; what is temporarily hidden or isolated shows meanwhile.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `view: Ref`

  View id or name.

- `action: String`

  `hide`, `isolate`, `hide_category`, `isolate_category`, `reset`,
  `reveal_hidden` or `reveal_hidden_off`.

- `ids: Vec<u64>`

  Element ids.

- `categories: Vec<String>`

  Category names.


<a id="cc_engine-commands-graphics-viewtemporaryapply"></a>

### struct `ViewTemporaryApply`

```rust
pub struct ViewTemporaryApply
```

Make a view's temporary hiding permanent: hidden elements become hidden
in the view and hidden categories are turned off; when isolating, every
other element drawn in the view is hidden in it. The temporary state is
then reset. One undo step.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `view: Ref`

  View id or name.


<a id="mod-cc_engine-commands-grid_frame"></a>

## `cc_engine::commands::grid_frame`

<sub>`crates/cc_engine/src/commands/grid_frame.rs`</sub>

A multi-storey grid frame: on every storey of a range of levels, columns
at the grid intersections (tops attached to the level above) and beams
along the grids on the upper level, plus optional secondary beams, in one
undo step.

**Items:** [`MAX_MEMBERS`](#cc_engine-commands-grid_frame-max_members) · [`SecondaryArg`](#cc_engine-commands-grid_frame-secondaryarg) · [`GridFrameCreate`](#cc_engine-commands-grid_frame-gridframecreate)

<a id="cc_engine-commands-grid_frame-max_members"></a>

### const `MAX_MEMBERS`

```rust
pub const MAX_MEMBERS: usize
```

Most members one run creates.

<a id="cc_engine-commands-grid_frame-secondaryarg"></a>

### struct `SecondaryArg`

```rust
pub struct SecondaryArg
```

Secondary beams in each bay, parallel to a grid.

**Traits:** `Debug`, `Clone`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`

**Fields**

- `parallel_to: u64`

  The grid the secondary beams run parallel to (one of `grids`).

- `spacing: f64`

  The largest distance between beams, meters (at least 0.3).


<a id="cc_engine-commands-grid_frame-gridframecreate"></a>

### struct `GridFrameCreate`

```rust
pub struct GridFrameCreate
```

Frame a range of levels on the grids: on every storey (each pair of
consecutive levels from `base_level` to `top_level`), a column at each
grid intersection of the lower level with its top attached to the upper
one, and beams on the upper level along each grid between neighboring
columns. Columns and beams already modeled are skipped. With `secondary`,
each bay between two grids parallel to `parallel_to` and two crossing
grids gets beams parallel to it, at most `spacing` apart. One undo step;
returns the new `columns`, `beams` and `secondary` beams and how many
were `skipped` (and bays `skipped_bays`).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `grids: Vec<u64>`

  Grid ids (default: every grid).

- `base_level: Option<Ref>`

  The lowest level (default: the lowest level of the project).

- `top_level: Option<Ref>`

  The highest level (default: the level above the base).

- `column_type: Option<Ref>`

  Column type id or name (default: the first of `material`, made when missing).

- `beam_type: Option<Ref>`

  Beam type id or name (default: the first of `material`, made when missing).

- `material: Option<String>`

  `concrete`, `steel` (default) or `timber`: the default types' material.

- `secondary: Option<SecondaryArg>`

  Secondary beams in each bay.


<a id="mod-cc_engine-commands-hydraulics"></a>

## `cc_engine::commands::hydraulics`

<sub>`crates/cc_engine/src/commands/hydraulics.rs`</sub>

Flow, head loss and pressure in a branched pipe network (see
`cc_geom::hydraulics`).

**Items:** [`NetworkPlace`](#cc_engine-commands-hydraulics-networkplace) · [`Outlet`](#cc_engine-commands-hydraulics-outlet) · [`DripLine`](#cc_engine-commands-hydraulics-dripline) · [`PipeHydraulics`](#cc_engine-commands-hydraulics-pipehydraulics)

<a id="cc_engine-commands-hydraulics-networkplace"></a>

### struct `NetworkPlace`

```rust
pub struct NetworkPlace
```

A place on the network: a fixture or device on it, or a point.

**Traits:** `Debug`, `Clone`, `Deserialize`, `Serialize`, `JsonSchema`

**Fields**

- `element: Option<u64>`

  A component connected to the network, or a pipe (its end nearest `point`, else its start).

- `point: Option<Point>`

  A plan point at a pipe's end or joint.


<a id="cc_engine-commands-hydraulics-outlet"></a>

### struct `Outlet`

```rust
pub struct Outlet
```

An outlet and what it takes.

**Traits:** `Debug`, `Clone`, `Deserialize`, `Serialize`, `JsonSchema`

**Fields**

- `element: Option<u64>`

  A component connected to the network, or a pipe (its end nearest `point`, else its start).

- `point: Option<Point>`

  A plan point at a pipe's end or joint.

- `flow: f64`

  Flow, m³/h.


<a id="cc_engine-commands-hydraulics-dripline"></a>

### struct `DripLine`

```rust
pub struct DripLine
```

Outlets at even spacing along pipes.

**Traits:** `Debug`, `Clone`, `Deserialize`, `Serialize`, `JsonSchema`

**Fields**

- `pipes: Vec<u64>`

  Pipe element ids.

- `spacing: f64`

  Distance between emitters, meters.

- `flow: f64`

  Flow of each emitter, l/h.


<a id="cc_engine-commands-hydraulics-pipehydraulics"></a>

### struct `PipeHydraulics`

```rust
pub struct PipeHydraulics
```

Work out a branched pressure network (irrigation, process water, a
building's supply) from what its outlets take: the flow, speed and head
loss of each pipe, the pressure at each outlet, and the worst path from
the source. Flows come from `outlets`, from `drip_lines` (emitters all
along pipes) and from the number parameter `flow_param` (m³/h) of the
components connected to the network. Give the `source_pressure`, or the
`outlet_pressure` every outlet needs to get the source pressure
`required`. Friction takes the inside diameter of the pipe series (or
the type's) and the material's roughness; fittings and valves are
counted by loss coefficients. Networks with loops are refused.
Pressures in kPa, flows in m³/h, lengths and heads in m, diameters in mm.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `source: NetworkPlace`

  Where the water comes in.

- `source_pressure: Option<f64>`

  Pressure at the source, kPa.

- `outlet_pressure: Option<f64>`

  Least pressure wanted at every outlet, kPa (default 0).

- `outlets: Vec<Outlet>`

  The outlets and their flows.

- `drip_lines: Vec<DripLine>`

  Pipes with emitters all along.

- `flow_param: Option<String>`

  Name of a number parameter of components: their flow, m³/h.

- `method: Option<String>`

  `hazen_williams` (default) or `darcy_weisbach`.

- `c: Option<f64>`

  Hazen-Williams C for every pipe (default: by material; plastic 150,
  copper 140, steel 120, cast iron 100).

- `roughness: Option<f64>`

  Darcy-Weisbach roughness for every pipe, mm (default: by material;
  plastic and copper 0.0015, steel 0.045, cast iron 0.26).

- `fittings: Option<bool>`

  Count the losses at fittings and valves (default yes).

- `max_speed: Option<f64>`

  Highest speed wanted, m/s (default 3): faster pipes are not `ok`.


<a id="mod-cc_engine-commands-interior"></a>

## `cc_engine::commands::interior`

<sub>`crates/cc_engine/src/commands/interior.rs`</sub>

Interior elevations: a marker in a space closed by walls and a view of
each of its faces, the four sides around it or the walls of the space
(see `cc_core::interior` and `cc_views::interior`).

**Items:** [`DEFAULT_SCALE`](#cc_engine-commands-interior-default_scale) · [`InteriorElevationsCreate`](#cc_engine-commands-interior-interiorelevationscreate) · [`InteriorElevationFacesSet`](#cc_engine-commands-interior-interiorelevationfacesset) · [`InteriorElevationModeSet`](#cc_engine-commands-interior-interiorelevationmodeset) · [`marker_views`](#cc_engine-commands-interior-marker_views)

<a id="cc_engine-commands-interior-default_scale"></a>

### const `DEFAULT_SCALE`

```rust
pub const DEFAULT_SCALE: u32
```

Default scale of an interior elevation (1:50).

<a id="cc_engine-commands-interior-interiorelevationscreate"></a>

### struct `InteriorElevationsCreate`

```rust
pub struct InteriorElevationsCreate
```

Place an interior elevation marker in a space closed by walls (a room's,
or any other) and make a view of each of its faces. In the `directions`
mode (the default) the faces are up to four sides at right angles:
each view looks from the marker at the wall on that side, through the
whole space. In the `walls` mode there is a view per wall of the space
with at least `min_length` along it: each looks square on at the face
of its wall that bounds the space, from `distance` in front of it (from
the marker, when it stands nearer), showing that wall's stretch of the
space. Every view is cropped across to what it shows and from the level
to the ceiling or what covers the space above (else the room's height,
else the level above), and follows the walls, the marker and the room
as they change, taking in the walls, floor and ceiling cut around the
space (the view's `surroundings`). Views are named after the room and
numbered clockwise from north ("Kitchen 1", "Kitchen 2"…, or "Kitchen A",
"Kitchen B"… with `labels: letters`), at 1:50.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `room: Option<u64>`

  Room id: the marker stands at its point, on its level, and the views
  take its name. Or give `position`.

- `position: Option<Point>`

  Where the marker stands in plan, `[x, y]` (with no `room`).

- `level: Option<Ref>`

  Level id or name, with `position` (default: the lowest level).

- `mode: Option<String>`

  `directions` (default: up to four sides) or `walls` (a view per wall).

- `sides: Option<Vec<String>>`

  Directions: the sides to show, `north`, `east`, `south`, `west` (default all four).

- `walls: Option<Vec<u64>>`

  Walls: the ids of the walls to show (default every wall of the space
  long enough).

- `rotation: Option<f64>`

  Directions: turn of the sides counter-clockwise, degrees (default 0:
  facing north, east, south and west of the plan), to face slanted walls.

- `distance: Option<f64>`

  Walls: how far in front of its wall each view is cut, meters (default 1).

- `min_length: Option<f64>`

  Walls: the least length of a wall along the space for it to get a
  view, meters (default 0.3), leaving out column faces and short returns.

- `labels: Option<String>`

  How the marker labels its views at the arrows and in the names of
  new views: `numbers` (default) or `letters` (A, B, C… in the order
  of the numbers). Later through `element_set` (`{"labels": "Letters"}`).

- `arrows: Option<String>`

  How the marker's arrows are drawn: `filled` (default) or `outlined`.
  Later through `element_set` (`{"arrows": "Outlined"}`).


<a id="cc_engine-commands-interior-interiorelevationfacesset"></a>

### struct `InteriorElevationFacesSet`

```rust
pub struct InteriorElevationFacesSet
```

Set the faces an interior elevation marker shows: `sides` for a marker
in the directions mode, `walls` (ids) for one in the walls mode. Views
are made for the faces added (numbered with the lowest numbers free) and
deleted, with their viewports on sheets, for the faces left out. A wall
the marker already shows may stay in the list after it stopped bounding
the space. One undo step.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `marker: u64`

  Marker id.

- `sides: Option<Vec<String>>`

  Directions mode: the sides to show, `north`, `east`, `south`, `west` (at least one).

- `walls: Option<Vec<u64>>`

  Walls mode: the ids of the walls to show (at least one), among the
  walls of the marker's space long enough (see `element_get`'s
  `derived.walls`) and those it shows already.


<a id="cc_engine-commands-interior-interiorelevationmodeset"></a>

### struct `InteriorElevationModeSet`

```rust
pub struct InteriorElevationModeSet
```

Set what an interior elevation marker shows: `directions` (up to four
sides at right angles) or `walls` (a view per wall of its space, with
`distance` and `min_length`). Changing the mode deletes the marker's
views and makes those of every face of the new mode. In the walls mode,
a new `distance` moves where its views are cut and a new `min_length`
deletes the views of walls of the space now too short (walls it lets in
are added with `interior_elevation_faces_set`); it is refused when no
view would be left. One undo step.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `marker: u64`

  Marker id.

- `mode: String`

  `directions` or `walls`.

- `distance: Option<f64>`

  Walls: how far in front of its wall each view is cut, meters
  (default: as it is, else 1).

- `min_length: Option<f64>`

  Walls: the least length of a wall along the space for it to get a
  view, meters (default: as it is, else 0.3).


<a id="cc_engine-commands-interior-marker_views"></a>

### fn `marker_views`

```rust
pub(crate) fn marker_views(p: &Project, marker: ElementId) -> Value
```

The views of a marker for `element_get`, by number.

<a id="mod-cc_engine-commands-io"></a>

## `cc_engine::commands::io`

<sub>`crates/cc_engine/src/commands/io.rs`</sub>

Files: IFC import/export, SketchUp and OBJ import, sheet PDF/SVG, view PNG/SVG/PDF, schedule CSV, component files.

**Items:** [`IfcImport`](#cc_engine-commands-io-ifcimport) · [`RvtImport`](#cc_engine-commands-io-rvtimport) · [`IfcExport`](#cc_engine-commands-io-ifcexport) · [`GltfExport`](#cc_engine-commands-io-gltfexport) · [`SheetExport`](#cc_engine-commands-io-sheetexport) · [`ViewExport`](#cc_engine-commands-io-viewexport) · [`ScheduleExportCsv`](#cc_engine-commands-io-scheduleexportcsv) · [`ComponentLoad`](#cc_engine-commands-io-componentload) · [`SkpImport`](#cc_engine-commands-io-skpimport) · [`ObjUnits`](#cc_engine-commands-io-objunits) · [`ObjImport`](#cc_engine-commands-io-objimport) · [`GltfImport`](#cc_engine-commands-io-gltfimport) · [`SkpComponentLoad`](#cc_engine-commands-io-skpcomponentload) · [`GltfComponentLoad`](#cc_engine-commands-io-gltfcomponentload) · [`StepComponentLoad`](#cc_engine-commands-io-stepcomponentload) · [`ComponentLibraryList`](#cc_engine-commands-io-componentlibrarylist) · [`ComponentSave`](#cc_engine-commands-io-componentsave)

<a id="cc_engine-commands-io-ifcimport"></a>

### struct `IfcImport`

```rust
pub struct IfcImport
```

Import an IFC file (IFC2X3 or IFC4), replacing the session's project. The
result has no file yet; save it with `project_save` and a path.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `path: PathBuf`

  Path of the .ifc file.


<a id="cc_engine-commands-io-rvtimport"></a>

### struct `RvtImport`

```rust
pub struct RvtImport
```

Import a Revit project file (.rvt), replacing the session's project. The
file is converted to IFC4 by the `rvt` crate (rvt-rs, which reads Revit
files without Revit) and imported as `ifc_import` imports an IFC file.
The conversion runs in a separate process, stopped after `timeout`: a
file that crashes or hangs the converter is an error and the open
project is kept; so is a conversion stopped by the session's stop flag
(`Session::set_stop_flag`, a `cancelled` error). Files saved by Revit 2023 to 2025 come across best; an
element whose shape the converter cannot decode comes in as its bounding
box, and parametric families, views and sheets do not come across.
Returns what `ifc_import` returns, plus `revit_version` and `converted`:
the building elements the converter wrote, those with a body, those that
are their bounding box and its notes (in English). The result has no file
yet; save it with `project_save` and a path. Only in builds with the
`rvt` feature.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `path: PathBuf`

  Path of the .rvt file.

- `timeout: Option<f64>`

  Seconds the conversion may take before it is stopped (default 600).


<a id="cc_engine-commands-io-ifcexport"></a>

### struct `IfcExport`

```rust
pub struct IfcExport
```

Export the project as IFC4.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `path: PathBuf`

  Path of the .ifc file to write.


<a id="cc_engine-commands-io-gltfexport"></a>

### struct `GltfExport`

```rust
pub struct GltfExport
```

Export what a 3D view shows as a binary glTF 2.0 file (.glb), for
visualization programs such as real-time renderers: one node per level,
under it one node per element named `<type> [<id>]` (its id, unique id,
category, type, mark and level in `extras`), one mesh primitive per
material, materials named after the project's with their color, finish,
transparency and texture, and texture coordinates on every face (in
meters where the material has no texture). Exporting again gives the same
names, so a program that reimports the file can keep the materials it
replaced. The view's phase, design options, detail level and hidden
elements apply; conceptual masses are left out. In meters, Y up. With
`draco`, meshes are compressed with Draco (KHR_draco_mesh_compression).
Returns the path, the elements, materials and textures written, the
triangles and the file size in bytes.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `path: PathBuf`

  Path of the .glb file to write.

- `view: Option<Ref>`

  3D view id or name (default: the first 3D view).

- `draco: bool`

  Compress the meshes with Draco (KHR_draco_mesh_compression): a much
  smaller file, positions kept to 1/65536 of each element's size
  (about 1.5 mm over 100 m); the program reading it must support the
  extension.


<a id="cc_engine-commands-io-sheetexport"></a>

### struct `SheetExport`

```rust
pub struct SheetExport
```

Export a sheet as vector PDF or SVG, or as DXF in paper millimeters (by
`format`, else by the file extension).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `sheet: Ref`

  Sheet id or name.

- `path: PathBuf`

  Path of the file to write (.pdf, .svg or .dxf).

- `format: Option<String>`

  `pdf`, `svg` or `dxf`.


<a id="cc_engine-commands-io-viewexport"></a>

### struct `ViewExport`

```rust
pub struct ViewExport
```

Export any view with a drawing (plan, elevation, section, 3D view as a
hidden-line drawing in its projection, perspective or orthographic, legend, drafting view, diagram or sheet) as a
PNG image, as vector SVG or PDF, or as DXF for other CAD programs (by
`format`, else by the file extension). The view is drawn at its scale as
printed, without temporary hiding, on a page that fits it; sheets keep
their paper size. A DXF holds the view at full size in millimeters (a
sheet in paper millimeters), each element on the layer of its category
(detail lines, and regions with a boundary, on the layer named after
their line style; region fills as `SOLID` triangles, their patterns as
lines), colors as the nearest color index and line patterns as line types.
Elevations, sections and 3D views are written as their visible linework
by default (see `hidden_lines`); the result then says `hidden_lines`.
Texts in a chosen font are embedded in a PDF, outlines in SVG and PNG and
name the font in DXF; `fonts_not_embedded` lists the fonts whose license
does not let a PDF embed them (written in Inter instead).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `view: Ref`

  View id or name.

- `path: PathBuf`

  Path of the file to write (.png, .svg, .pdf or .dxf).

- `format: Option<String>`

  `png`, `svg`, `pdf` or `dxf`.

- `dpi: Option<f64>`

  Resolution of a PNG, in dots per inch (default 150).

- `hidden_lines: Option<bool>`

  For DXF: remove the lines hidden behind opaque surfaces, leave out
  the surface fills and join the lines into polylines (default on for
  elevations, sections and 3D views, off for other views; sheets are
  always written as drawn). `false` writes the drawing's primitives as
  displayed. A view too large to clean is written as drawn, with
  `"hidden_lines": false` and a `warning` in the result. Other formats
  ignore it.


**Methods**

- `pub fn page(s: &mut Session, view: Ref) -> Result<(cc_views::Drawing2D, glam::DVec2)>`

  The view drawn on paper (millimeters) and the paper size.


<a id="cc_engine-commands-io-scheduleexportcsv"></a>

### struct `ScheduleExportCsv`

```rust
pub struct ScheduleExportCsv
```

Export a schedule view as CSV (UTF-8; semicolons when the decimal comma is used).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `view: Ref`

  Schedule view id or name.

- `path: PathBuf`

  Path of the .csv file to write.


<a id="cc_engine-commands-io-componentload"></a>

### struct `ComponentLoad`

```rust
pub struct ComponentLoad
```

Load a component file (.ccomp): its types and missing materials join the project.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `path: PathBuf`

  Path of the .ccomp file.


<a id="cc_engine-commands-io-skpimport"></a>

### struct `SkpImport`

```rust
pub struct SkpImport
```

Import a SketchUp model (.skp) into the project. Each placed component
or group becomes a component element on `level`, of a component type
holding its faces as fixed mesh pieces (one per material): placements
that differ only by a move or a plan rotation share a type, anything
else in their transform (tilt, scale, mirror) is built into the type.
Faces outside any component make one more element at the file's origin.
Missing materials are added by name, color, opacity and texture; hidden
objects and those on hidden layers are left out.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `path: PathBuf`

  Path of the .skp file.

- `level: Option<Ref>`

  Level id or name (default: the lowest level); the file's ground is at its elevation.

- `position: Option<Point>`

  Where the file's origin goes, in plan (default [0, 0]).

- `rotation: Option<f64>`

  Rotation of the whole model in plan, degrees counter-clockwise (default 0).


<a id="cc_engine-commands-io-objunits"></a>

### enum `ObjUnits`

```rust
pub enum ObjUnits
```

Units of the coordinates in an OBJ file (the format does not say).

**Traits:** `Debug`, `Clone`, `Copy`, `Default`, `PartialEq`, `Eq`, `Deserialize`, `Serialize`, `JsonSchema`

**Variants**

- `M`
- `Cm`
- `Mm`
- `In`
- `Ft`

<a id="cc_engine-commands-io-objimport"></a>

### struct `ObjImport`

```rust
pub struct ObjImport
```

Import a Wavefront OBJ model (.obj) into the project. Each object (or,
in a file without objects, each group) becomes a component element on
`level`, of a component type holding its faces as fixed mesh pieces, one
per material, inserted at the center of its footprint and the bottom of
its extent. Materials come from the `.mtl` libraries next to the file:
color (`Kd`), opacity (`d`, `Tr`) and texture (`map_Kd`, the picture next
to the file, repeating as the faces' `vt` coordinates say); missing
materials are added by name. Faces not flat are split into triangles;
lines, points and normals are ignored.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `path: PathBuf`

  Path of the .obj file.

- `level: Option<Ref>`

  Level id or name (default: the lowest level); the file's zero height is at its elevation.

- `position: Option<Point>`

  Where the file's origin goes, in plan (default [0, 0]).

- `rotation: Option<f64>`

  Rotation of the whole model in plan, degrees counter-clockwise (default 0).

- `units: ObjUnits`

  Units of the file's coordinates: "m" (default), "cm", "mm", "in" or "ft".

- `z_up: bool`

  The file's Z axis points up; by default Y does (the usual OBJ convention).

- `merge: bool`

  Make the whole file one component element, inserted at the file's origin.


<a id="cc_engine-commands-io-gltfimport"></a>

### struct `GltfImport`

```rust
pub struct GltfImport
```

Import a glTF 2.0 model (.glb, or .gltf with its buffers embedded or in
files next to it) into the project. Each node of the scene's root, with
everything below it, becomes a component element on `level`, of a
component type holding its triangles as fixed mesh pieces, one per
material, inserted at the center of its footprint and the bottom of its
extent. glTF is in meters with Y up. Materials take their base color
times its texture's average, the texture itself (repeating as the
texture coordinates say) and, when blended, their opacity; missing
materials are added by name. Lines and points are ignored;
meshes compressed with Draco (KHR_draco_mesh_compression) are decoded,
those compressed with meshopt refused.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `path: PathBuf`

  Path of the .glb or .gltf file.

- `level: Option<Ref>`

  Level id or name (default: the lowest level); the file's zero height is at its elevation.

- `position: Option<Point>`

  Where the file's origin goes, in plan (default [0, 0]).

- `rotation: Option<f64>`

  Rotation of the whole model in plan, degrees counter-clockwise (default 0).

- `merge: bool`

  Make the whole scene one component element, inserted at the file's origin.


<a id="cc_engine-commands-io-skpcomponentload"></a>

### struct `SkpComponentLoad`

```rust
pub struct SkpComponentLoad
```

Load a SketchUp model (.skp) as one component type, named after the
file, to place like any component: its faces become fixed mesh pieces
(one per material) with the file's origin as the insertion point.
Missing materials are added by name and color.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `path: PathBuf`

  Path of the .skp file.


<a id="cc_engine-commands-io-gltfcomponentload"></a>

### struct `GltfComponentLoad`

```rust
pub struct GltfComponentLoad
```

Load a glTF 2.0 model (.glb or .gltf, including Draco-compressed meshes)
as one reusable component type, ready to place like any component: its
faces become fixed mesh pieces (one per material) with the file's origin
as the insertion point. Optional `kind`, `ifc_class` and `properties`
tag the component for BIM classification, Properties and IFC4 export.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `path: PathBuf`

  Path of the .glb or .gltf file.

- `name: Option<String>`

  Component type name (default: the file stem).

- `kind: Option<String>`

  Component kind: `furniture`, `casework`, `plumbing`, `lighting`, `electrical`, or `generic` (default).

- `ifc_class: Option<String>`

  Optional IFC entity class (e.g. `IFCFURNITURE`, `IFCLIGHTFIXTURE`, `IFCSANITARYTERMINAL`).

- `properties: Option<std::collections::BTreeMap<String, std::collections::BTreeMap<String, Value>>>`

  Optional property sets (`{ "<PsetName>": { "<PropName>": <value> } }`) attached to the component type.


<a id="cc_engine-commands-io-stepcomponentload"></a>

### struct `StepComponentLoad`

```rust
pub struct StepComponentLoad
```

Load a STEP part (.step or .stp: the solids and surface models of
AP203, AP214 and AP242 files, an assembly's parts where it places them)
as one component type, ready to place like any component. Its curved
faces are tessellated within `tolerance` and scaled from the file's
length unit to meters, the file's origin as the insertion point and its
Z axis up; each surface color makes a material. Pipe ports are found
where a circular hole in a flat face opens into a cylindrical bore of
the same diameter, and each gets a connector at its center, facing out
of the face (the nearest of the six connector directions), with the
bore's diameter; change or remove them with `component_connector_set`
and `component_connector_remove`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `path: PathBuf`

  Path of the .step or .stp file.

- `name: Option<String>`

  Component type name (default: the file stem).

- `tolerance: Option<f64>`

  Largest distance between the triangles and the curved surfaces, meters (default 0.0002, from 0.000001 to 0.05).

- `kind: Option<String>`

  Component kind: `furniture`, `casework`, `plumbing`, `lighting`, `electrical`, or `generic` (default).

- `connectors: Option<bool>`

  Add a connector at each pipe port found (default true).

- `system: Option<String>`

  Kind of system of those connectors: `cold_water` (default), `hot_water`, `sanitary`, `vent`,
  `rainwater`, `power` or `lighting`.


<a id="cc_engine-commands-io-componentlibrarylist"></a>

### struct `ComponentLibraryList`

```rust
pub struct ComponentLibraryList
```

List the component library: the component files (.ccomp) in `folders`
and their subfolders, each with its component, kind, category (doors
and windows have their own), types, parameters and connectors; `search`
keeps those whose component, type names or descriptions contain it.
Files that do not load are listed with the reason.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `folders: Vec<PathBuf>`

  Folders to look in.

- `search: Option<String>`

  Text to look for (any case).


<a id="cc_engine-commands-io-componentsave"></a>

### struct `ComponentSave`

```rust
pub struct ComponentSave
```

Save a component (all its types and the materials they use) to a .ccomp file.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `component: String`

  Component name (as in a component type's `params.component`).

- `path: PathBuf`

  Path of the .ccomp file to write.


<a id="mod-cc_engine-commands-level_heads"></a>

## `cc_engine::commands::level_heads`

<sub>`crates/cc_engine/src/commands/level_heads.rs`</sub>

How elevations and sections show the levels: hide a level in one view,
choose which ends of its line carry a head, move a head up or down with
an elbow so the heads of levels close together do not overlap.

**Items:** [`LevelHeadSet`](#cc_engine-commands-level_heads-levelheadset) · [`head`](#cc_engine-commands-level_heads-head) · [`view_level_heads_json`](#cc_engine-commands-level_heads-view_level_heads_json) · [`level_head_type`](#cc_engine-commands-level_heads-level_head_type) · [`LevelHeadTypeCreate`](#cc_engine-commands-level_heads-levelheadtypecreate)

<a id="cc_engine-commands-level_heads-levelheadset"></a>

### struct `LevelHeadSet`

```rust
pub struct LevelHeadSet
```

Adjust how an elevation or a section shows some levels, in one undo
step: hide them in this view (`hidden`) or show them again, put their
heads at the `end` of the line (the right, the default), at its
`start`, at `both` ends or at `none`, and move a head up (or down,
negative) from its line by an elbow (`elbow` for the end head,
`start_elbow` for the start head, meters in the view; `0` puts it back
on the line), with `elbow_at`/`start_elbow_at` saying how far back
along the line from the head the kink reaches the head's height
(meters in the view; `null`: the default, a few paper millimeters).
`end` and `start` drag the line's right and left ends to an x of the
view's drawing (meters; `null`: back past what the view draws): give
several levels to keep their ends aligned. `reset` puts
the levels back as the view draws them by
default before the other fields apply. Each view keeps its own
settings; the category *Levels* of the view's graphics hides them all.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `view: Ref`

  Elevation or section id or name.

- `levels: Vec<Ref>`

  The levels (ids or names).

- `hidden: Option<bool>`

  Hide the levels in this view, or show them again.

- `heads: Option<String>`

  Which ends carry a head: `end`, `start`, `both` or `none`.

- `elbow: Option<f64>`

  How far the end head is moved up from the line, meters in the view (negative: down).

- `start_elbow: Option<f64>`

  How far the start head is moved up from the line, meters in the view (negative: down).

- `elbow_at: Option<Option<f64>>`

  Where the kink of the end head's elbow reaches its height, meters back along the line from the head (`null`: the default).

- `start_elbow_at: Option<Option<f64>>`

  The same for the start head.

- `end: Option<Option<f64>>`

  Where the line ends on the right, x in the view's drawing, meters (`null`: past what the view draws).

- `start: Option<Option<f64>>`

  Where the line ends on the left, x in the view's drawing, meters (`null`: past what the view draws).

- `reset: bool`

  Put the levels back as the view draws them by default, before the other fields apply.


<a id="cc_engine-commands-level_heads-head"></a>

### fn `head`

```rust
pub fn head(view: &View, level: LevelId) -> LevelHead
```

How `view` shows `level`.

<a id="cc_engine-commands-level_heads-view_level_heads_json"></a>

### fn `view_level_heads_json`

```rust
pub fn view_level_heads_json(p: &Project, view: &View) -> Value
```

How an elevation or a section shows each level, for `view_get` (`null`
for views that draw no levels).

<a id="cc_engine-commands-level_heads-level_head_type"></a>

### fn `level_head_type`

```rust
pub(crate) fn level_head_type(p: &Project, r: &Ref) -> Result<ElementTypeId>
```

A level head type by id or name.

<a id="cc_engine-commands-level_heads-levelheadtypecreate"></a>

### struct `LevelHeadTypeCreate`

```rust
pub struct LevelHeadTypeCreate
```

Create a level head type: how the heads of levels are drawn at the ends
of their lines in elevations and sections (the level head "family"). `style`
changes the default (the heads views have always drawn), shaped like
`params.style` in `type_get`: `symbol` (`Triangle`, pointing down to the
line; `Circle`, a datum target with two quarters filled; `Diamond`;
`None`, the texts alone; or `{"Component": id}` of a detail component
drawn at paper size, a component meter being 1000 paper mm, its origin
on the head's point and its texts' fields filled in), `size` (the
symbol's height, paper mm), `name` (above the line) and `elevation`
(below it), each `{text, size}` with `{Name}` and `{Elevation}`, and
`color` ([r, g, b]) and `line_weight` (mm) of the level's line and head.
A level uses its own type (`level_set` `head_type`), else the project's
first, else the default style; `type_set` changes a level head type.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: Option<String>`

  Type name (default: the language's name for a level head).

- `style: Option<Value>`

  Fields of the style to change from the default.


<a id="mod-cc_engine-commands-level_mark"></a>

## `cc_engine::commands::level_mark`

<sub>`crates/cc_engine/src/commands/level_mark.rs`</sub>

Level marks: the elevation of a point written in a plan, an elevation or
a section (see `cc_core::level_mark`).

**Items:** [`LevelMarkCreate`](#cc_engine-commands-level_mark-levelmarkcreate) · [`LevelMarkTypeCreate`](#cc_engine-commands-level_mark-levelmarktypecreate)

<a id="cc_engine-commands-level_mark-levelmarkcreate"></a>

### struct `LevelMarkCreate`

```rust
pub struct LevelMarkCreate
```

Place a level mark in a plan, an elevation or a section: the finished
level of a point above a shelf line and its raw (structural) level under
it, each after the type's datum (the value written for the project's
zero) is added. Plans draw a circle with two filled quarters on the
point and measure the top of the highest floor of the plan's level under
it (the level where there is none), with the top of that floor's
structure as the raw level; elevations and sections draw a triangle
pointing down to the point and measure its height (`position` y), with
the raw level of a floor whose top the point lies on, in sections.
`element_get` gives the levels and texts (`derived`); `element_set`
changes the mark's `params`.
A mark is one of the spot dimensions (`spot`): `elevation` (the level,
the default; in plans the top of the highest floor, roof, terrain, pad,
stair or ramp of the plan's level under the point), or in plans
`coordinates` (the point's north and east coordinates, from the type's
`origin` along the site's true north, by a cross) or `slope` (the slope
of that surface under the point as the type writes it, on an arrow
pointing down it).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `view: Ref`

  View id or name: a floor or ceiling plan, an elevation or a section.

- `position: Point`

  The point measured, in the view's drawing coordinates (in elevations
  and sections `y` is the elevation).

- `type_ref: Option<Ref>`

  Level mark type id or name (default: the default level mark type).

- `flip: Option<bool>`

  Write the values on the left of the symbol (default: on the right).

- `finished: Option<f64>`

  Finished level to write instead of the measured one, meters (an
  elevation of the project, before the datum).

- `raw: Option<f64>`

  Raw level to write instead of the measured one, meters.

- `show_raw: Option<bool>`

  Write the raw level when there is one (default true).

- `spot: Option<String>`

  What it writes: `elevation` (default), `coordinates` or `slope` (plans only).


<a id="cc_engine-commands-level_mark-levelmarktypecreate"></a>

### struct `LevelMarkTypeCreate`

```rust
pub struct LevelMarkTypeCreate
```

Create a level mark type: the text size, the datum (the value written
for the project's zero, e.g. 100 when the ground floor is +100.00) and
the suffixes after the finished and raw levels. A project gets one with
its first level mark; `type_set` changes them.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: Option<String>`

  Type name (default: the language's).

- `text_size: Option<f64>`

  Text size, paper millimeters (default 2.5; 3/32", 2.38125, in imperial projects).

- `datum: Option<f64>`

  Value written for the project's zero, meters (default 0).

- `finished_suffix: Option<String>`

  Text after the finished level (default: the language's, e.g. "(N.A.)").

- `raw_suffix: Option<String>`

  Text after the raw level (default: the language's, e.g. "(N.O.)").

- `slope_format: Option<String>`

  How spot slopes are written: `percent` (default), `degrees` or `ratio`.

- `origin: Option<Point>`

  The east and north coordinates of the project origin that spot
  coordinates start from, meters (default `[0, 0]`).


<a id="mod-cc_engine-commands-levels"></a>

## `cc_engine::commands::levels`

<sub>`crates/cc_engine/src/commands/levels.rs`</sub>

Levels: create (with their plans, also as a storey above or below
another), rename, change elevation or storey height, delete.

**Items:** [`height_above`](#cc_engine-commands-levels-height_above) · [`height_below`](#cc_engine-commands-levels-height_below) · [`LevelCreate`](#cc_engine-commands-levels-levelcreate) · [`LevelSet`](#cc_engine-commands-levels-levelset) · [`LevelDelete`](#cc_engine-commands-levels-leveldelete)

<a id="cc_engine-commands-levels-height_above"></a>

### fn `height_above`

```rust
pub fn height_above(p: &Project, id: LevelId) -> Option<f64>
```

The height from level `id` up to the next level, if there is one.

<a id="cc_engine-commands-levels-height_below"></a>

### fn `height_below`

```rust
pub fn height_below(p: &Project, id: LevelId) -> Option<f64>
```

The height from the level below `id` up to it, if there is one.

<a id="cc_engine-commands-levels-levelcreate"></a>

### struct `LevelCreate`

```rust
pub struct LevelCreate
```

Add a level (default: 3 m above the highest, named "Level n") with its
floor and ceiling plans. With `above` or `below` it is a new storey next
to that level: the levels beyond it move away by the new storey's height,
so the other storeys keep theirs and the order of the levels stays.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: Option<String>`

  Level name (default: "Level n").

- `elevation: Option<f64>`

  Elevation in meters (not with `above` or `below`).

- `above: Option<Ref>`

  Add the level above this one; the levels above it move up by `height`.

- `below: Option<Ref>`

  Add the level below this one; the levels below it move down by `height`.

- `height: Option<f64>`

  With `above` or `below`: the distance to that level, meters (default:
  the height of the storey next to it on that side, else 3 m).

- `plans: Option<bool>`

  Also create its floor and ceiling plans (default true).


<a id="cc_engine-commands-levels-levelset"></a>

### struct `LevelSet`

```rust
pub struct LevelSet
```

Rename a level, change its elevation or the height up to the next level
(what is attached to a moved level moves along). A new `height` moves
every level above it by the difference, so the levels keep their order and
the other storeys their heights. Renaming it leaves its plans' names as
they are: a level and its views are named apart.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `level: Ref`
- `name: Option<String>`

  New name.

- `elevation: Option<f64>`

  New elevation, meters (not with `height`).

- `height: Option<f64>`

  New height from this level up to the next one, meters; the levels
  above move along. Refused for the highest level.

- `head_type: Option<Option<Ref>>`

  The level head type its heads are drawn with in elevations and
  sections (id or name; `null`: the project's first).


<a id="cc_engine-commands-levels-leveldelete"></a>

### struct `LevelDelete`

```rust
pub struct LevelDelete
```

Delete a level no element is on, with its plan views; walls rising to it
keep their current height, unconnected. The last level is kept.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `level: Ref`

<a id="mod-cc_engine-commands-lightning"></a>

## `cc_engine::commands::lightning`

<sub>`crates/cc_engine/src/commands/lightning.rs`</sub>

Lightning protection: conductors on the roof, down the walls and in the
ground (an earth ring), air terminals on the roof, earth electrodes, and
a coverage check of the roofs (see `cc_core::lightning`,
`cc_geom::lightning`). Elements placed without a system join the
project's first lightning protection system, created with the first of them.

**Items:** [`new_conductor_type`](#cc_engine-commands-lightning-new_conductor_type) · [`LpsConductorCreate`](#cc_engine-commands-lightning-lpsconductorcreate) · [`EarthRingCreate`](#cc_engine-commands-lightning-earthringcreate) · [`AirTerminalPlace`](#cc_engine-commands-lightning-airterminalplace) · [`EarthElectrodePlace`](#cc_engine-commands-lightning-earthelectrodeplace) · [`LpsConductorTypeCreate`](#cc_engine-commands-lightning-lpsconductortypecreate) · [`LpsCheck`](#cc_engine-commands-lightning-lpscheck)

<a id="cc_engine-commands-lightning-new_conductor_type"></a>

### fn `new_conductor_type`

```rust
pub fn new_conductor_type(id: ElementTypeId, diameter: f64, material: String) -> ElementType
```

A conductor type of `diameter`, named by it (in millimeters, or in
inches in imperial units).

<a id="cc_engine-commands-lightning-lpsconductorcreate"></a>

### struct `LpsConductorCreate`

```rust
pub struct LpsConductorCreate
```

Create a lightning protection conductor from `start` to `end`, or a
down conductor straight down from `start` (no `end`). Without offsets, a
conductor lies on the roof under its ends (else where it starts on
another conductor, else at the level); a down conductor runs from the
roof over `start` (else the level above) down to the earthing,
0.5 m below the level. `role` is `air` (a roof conductor), `down` or
`earth`; by default vertical runs are down conductors, runs below the
level earth conductors and the others roof conductors. Conductors join
each other where their ends meet. A project without a conductor type gets
one (8 mm, copper); without a lightning protection system, one is made.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `start: Point`

  Start in plan.

- `end: Option<Point>`

  End in plan (default: the start, for a down conductor).

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `type_ref: Option<Ref>`

  Conductor type id or name (default: the first conductor type).

- `role: Option<String>`

  `air`, `down` or `earth` (default: by where it runs).

- `offset: Option<f64>`

  Elevation of the start above the level, meters.

- `end_offset: Option<f64>`

  Elevation of the end above the level, meters.

- `system: Option<Ref>`

  Lightning protection system id, name or code (default: the first).


<a id="cc_engine-commands-lightning-earthringcreate"></a>

### struct `EarthRingCreate`

```rust
pub struct EarthRingCreate
```

Create an earth ring: buried conductors (role `earth`) around `points`
(a closed outline), or by default around the walls of the level,
`distance` (default 1 m) out from their outer faces, `depth` (default
0.5 m) below the level, one conductor per side.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `points: Option<Vec<Point>>`

  The outline in plan (default: around the walls of the level).

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `depth: Option<f64>`

  Depth below the level, meters.

- `distance: Option<f64>`

  Distance out from the walls' outer faces, meters (without `points`).

- `type_ref: Option<Ref>`

  Conductor type id or name (default: the first conductor type).

- `system: Option<Ref>`

  Lightning protection system id, name or code (default: the first).


<a id="cc_engine-commands-lightning-airterminalplace"></a>

### struct `AirTerminalPlace`

```rust
pub struct AirTerminalPlace
```

Place an air terminal (a lightning rod) at `position`: on the roof (or
floor) surface under it by default, else at the level above; `height` is
the rod's height (default: its type's, 1 m for the built-in type). A
project without an air terminal type gets one.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `position: Point`

  Position in plan.

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `height: Option<f64>`

  Rod height, meters.

- `offset: Option<f64>`

  Elevation of its base above the level, meters (default: the roof under it).

- `type_ref: Option<Ref>`

  Air terminal type id or name.

- `system: Option<Ref>`

  Lightning protection system id, name or code (default: the first).


<a id="cc_engine-commands-lightning-earthelectrodeplace"></a>

### struct `EarthElectrodePlace`

```rust
pub struct EarthElectrodePlace
```

Place an earth electrode (a driven rod) at `position`: its top `depth`
(default 0.5 m) below the level, `length` long (default: its type's,
2.4 m for the built-in type). A project without an earth electrode type
gets one.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `position: Point`

  Position in plan.

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `length: Option<f64>`

  Rod length, meters.

- `depth: Option<f64>`

  Depth of its top below the level, meters.

- `type_ref: Option<Ref>`

  Earth electrode type id or name.

- `system: Option<Ref>`

  Lightning protection system id, name or code (default: the first).


<a id="cc_engine-commands-lightning-lpsconductortypecreate"></a>

### struct `LpsConductorTypeCreate`

```rust
pub struct LpsConductorTypeCreate
```

Create a lightning protection conductor type: a round conductor of
`diameter` (meters, 2 to 50 mm; default 8 mm, 3/8" in imperial projects) in `material` (default:
copper, else the first metal), named by its diameter unless `name` is given.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `diameter: Option<f64>`

  Diameter, meters (default 0.008; 3/8" in imperial projects).

- `material: Option<String>`

  Material name.

- `name: Option<String>`

  Type name.


<a id="cc_engine-commands-lightning-lpscheck"></a>

### struct `LpsCheck`

```rust
pub struct LpsCheck
```

Check how the air termination (air terminals and roof conductors)
covers the roofs, for a protection `class` (`I` to `IV`, default `III`):
the exposed upper faces of roofs (and of floors above the lowest level
that nothing covers) are sampled about `spacing` meters apart (default
1 m; more on large roofs) and each point is protected when one air
termination point protects it by itself, by the rolling sphere method
(sphere radius 20, 30, 45 or 60 m by class) over a horizontal plane at
the roof's lowest exposed point, or, on flat parts, when it lies within
half the class's mesh width (5, 10, 15 or 20 m) of a roof conductor.
Mutual protection between terminals and the shielding by the building
itself are left out, which errs on the safe side. Returns the counts,
the share protected and up to 200 unprotected points.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `class: Option<String>`

  Protection class, `I` to `IV`.

- `spacing: Option<f64>`

  Distance between the sampled points, meters.


<a id="mod-cc_engine-commands-line_style"></a>

## `cc_engine::commands::line_style`

<sub>`crates/cc_engine/src/commands/line_style.rs`</sub>

Line styles: the built-in styles and the project's own (see
`cc_core::detail`), used by detail lines and region boundaries. The
project's styles are project settings: `line_style_create`,
`line_style_set` and `line_style_delete` change them in one undo step
each; deleting a style moves what uses it to another style.

**Items:** [`pattern_code`](#cc_engine-commands-line_style-pattern_code) · [`pattern_arg`](#cc_engine-commands-line_style-pattern_arg) · [`LineStylesList`](#cc_engine-commands-line_style-linestyleslist) · [`LineStyleCreate`](#cc_engine-commands-line_style-linestylecreate) · [`LineStyleSet`](#cc_engine-commands-line_style-linestyleset) · [`LineStyleDelete`](#cc_engine-commands-line_style-linestyledelete)

<a id="cc_engine-commands-line_style-pattern_code"></a>

### fn `pattern_code`

```rust
pub fn pattern_code(p: LinePattern) -> &'static str
```

A dash pattern's code: `solid`, `dash`, `short_dash`, `dot`, `dash_dot` or `dash_dot_dot`.

<a id="cc_engine-commands-line_style-pattern_arg"></a>

### fn `pattern_arg`

```rust
pub(crate) fn pattern_arg(code: &str) -> Result<LinePattern>
```

<a id="cc_engine-commands-line_style-linestyleslist"></a>

### struct `LineStylesList`

```rust
pub struct LineStylesList
```

The line styles detail lines and region boundaries can use: the
built-in ones (by code) and the project's (by name), each with its
weight on paper (mm), color, dash pattern and how many elements and
section mark types use it.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="cc_engine-commands-line_style-linestylecreate"></a>

### struct `LineStyleCreate`

```rust
pub struct LineStyleCreate
```

Create a project line style for detail lines and region boundaries:
a unique name (not a built-in code), a weight on paper, a color and a
dash pattern. Commands then name it like a built-in style.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: String`

  Name (unique, not a built-in style's code).

- `weight: Option<f64>`

  Width on paper, millimeters (0.05 to 5; default 0.25).

- `color: Option<[u8; 3]>`

  Color `[r, g, b]`, 0 to 255 (default black).

- `pattern: Option<String>`

  Dash pattern: solid (default), dash, short_dash, dot, dash_dot or dash_dot_dot.


<a id="cc_engine-commands-line_style-linestyleset"></a>

### struct `LineStyleSet`

```rust
pub struct LineStyleSet
```

Change a project line style: name, weight, color or pattern. The lines
and boundaries drawn with it follow.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `style: Ref`

  Line style id or name.

- `name: Option<String>`

  New name.

- `weight: Option<f64>`

  Width on paper, millimeters (0.05 to 5).

- `color: Option<[u8; 3]>`

  Color `[r, g, b]`.

- `pattern: Option<String>`

  Dash pattern: solid, dash, short_dash, dot, dash_dot or dash_dot_dot.


<a id="cc_engine-commands-line_style-linestyledelete"></a>

### struct `LineStyleDelete`

```rust
pub struct LineStyleDelete
```

Delete a project line style. The detail lines and region boundaries
drawn with it move to `replace_with` (a built-in code or another
project style's name; default `thin`) in the same undo step; section
mark types drawn with it move to `replace_with` too, or, without one,
go back to their own section line pen.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `style: Ref`

  Line style id or name.

- `replace_with: Option<String>`

  The style that takes its place where it is used (default `thin`).


<a id="mod-cc_engine-commands-links"></a>

## `cc_engine::commands::links`

<sub>`crates/cc_engine/src/commands/links.rs`</sub>

Linked models (see `cc_core::link`): other projects and IFC models
shown in this one where a link places them, read from their files by the
session (`Session::read_link`).

**Items:** [`link`](#cc_engine-commands-links-link) · [`LinksList`](#cc_engine-commands-links-linkslist) · [`LinkAdd`](#cc_engine-commands-links-linkadd) · [`LinkSet`](#cc_engine-commands-links-linkset) · [`LinkRemove`](#cc_engine-commands-links-linkremove) · [`LinkReload`](#cc_engine-commands-links-linkreload)

<a id="cc_engine-commands-links-link"></a>

### fn `link`

```rust
pub(crate) fn link(p: &Project, r: &Ref) -> Result<LinkId>
```

A link by id or name.

<a id="cc_engine-commands-links-linkslist"></a>

### struct `LinksList`

```rust
pub struct LinksList
```

The project's linked models: name, path kept and file read, offset
`[x, y, z]` (meters), rotation (degrees about the vertical), whether
shown and halftone, and whether the file was read (`loaded`, with the
linked project's name, level names and elevations and element count) or
why not (`error`).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="cc_engine-commands-links-linkadd"></a>

### struct `LinkAdd`

```rust
pub struct LinkAdd
```

Link a model: another project (`.ccad`) or an IFC file (`.ifc`), shown
where `offset` and `rotation` place its origin. Views draw it with the
model; it cannot be picked or changed. The file is read now (refused if
it cannot be) and kept relative to this project's folder when it lies
under it. A linked project's own links are not shown.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `path: PathBuf`

  The file to link.

- `name: Option<String>`

  Name (unique; default: the file's name).

- `offset: Option<[f64; 3]>`

  Where its origin stands `[x, y, z]` (meters; default the origin).

- `rotation: Option<f64>`

  Its turn about the vertical (degrees, counter-clockwise).

- `halftone: bool`

  Draw its lines faint in 2D views.


<a id="cc_engine-commands-links-linkset"></a>

### struct `LinkSet`

```rust
pub struct LinkSet
```

Change a linked model: its name, file, placement, or whether it is
shown or halftone.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `link: Ref`

  The link: id or name.

- `name: Option<String>`

  New name (unique).

- `path: Option<PathBuf>`

  Another file (read now; refused if it cannot be).

- `offset: Option<[f64; 3]>`

  Where its origin stands `[x, y, z]` (meters).

- `rotation: Option<f64>`

  Its turn about the vertical (degrees, counter-clockwise).

- `visible: Option<bool>`

  Whether views show it.

- `halftone: Option<bool>`

  Draw its lines faint in 2D views.


<a id="cc_engine-commands-links-linkremove"></a>

### struct `LinkRemove`

```rust
pub struct LinkRemove
```

Remove a linked model (its file stays as it is).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `link: Ref`

  The link: id or name.


<a id="cc_engine-commands-links-linkreload"></a>

### struct `LinkReload`

```rust
pub struct LinkReload
```

Read every linked model again from its file (after it changed) and
redraw what shows them; returns the links as `links_list` does.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="mod-cc_engine-commands-macros"></a>

## `cc_engine::commands::macros`

<sub>`crates/cc_engine/src/commands/macros.rs`</sub>

Macros (scripts of `crate::script`): run one whole, check one without
running it, and write one in its canonical form.

**Items:** [`MAX_MACRO_BYTES`](#cc_engine-commands-macros-max_macro_bytes) · [`MacroRun`](#cc_engine-commands-macros-macrorun) · [`MacroCheck`](#cc_engine-commands-macros-macrocheck) · [`MacroFormat`](#cc_engine-commands-macros-macroformat)

<a id="cc_engine-commands-macros-max_macro_bytes"></a>

### const `MAX_MACRO_BYTES`

```rust
pub const MAX_MACRO_BYTES: u64
```

Largest macro file read (the app reads macros with the same bound).

<a id="cc_engine-commands-macros-macrorun"></a>

### struct `MacroRun`

```rust
pub struct MacroRun
```

Run a macro whole: all its steps, with nothing else in between, as one
undo step. If a step fails, everything the earlier ones did is taken back
and the error tells which step it was. Steps are queries and edits;
commands that work with files or replace the project, `undo`, `redo`,
`language_set` and `macro_run` itself are refused before anything runs,
since they cannot be taken back. A step uses what an earlier one made with
`{"$step": n}` (its `id`; `"path": "/created/0"` for another value of its
result). Returns the number of `steps`, their `results` in order, and
`undo_step`, which `undo` takes as `step` to undo this run and nothing
else (null when nothing changed).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `text: Option<String>`

  The macro itself: one `{"command": ..., "args": {...}}` object per
  line (`//` lines are comments), or a JSON array of them.

- `path: Option<String>`

  Path of a macro file, instead of `text`.

- `name: Option<String>`

  Name of the undo step ("Run macro" by default).

- `wait: Option<f64>`

  Over MCP, when the project is open in the app and the app is busy (a
  dialog is open, a long task runs): how many seconds the macro waits
  in line, the oldest first, before it is refused. 30 by default, at
  most 600, 0 to be refused at once. Keep it below the time your client
  waits for a tool. Nothing waits elsewhere.


<a id="cc_engine-commands-macros-macrocheck"></a>

### struct `MacroCheck`

```rust
pub struct MacroCheck
```

Check a macro without running it: lines that are not steps, commands
this session does not have, argument names a command refuses and
required arguments left out, and `$step`/`$level` placeholders that
cannot resolve. Returns the number of steps and the problems found, each
with its line (from 1; null for the array format), its step (from 1) and
its severity (`error`, or `warning` for what runs but is likely a
mistake). Nothing runs.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `text: Option<String>`

  The macro itself: one `{"command": ..., "args": {...}}` object per
  line (`//` lines are comments), or a JSON array of them.

- `path: Option<String>`

  Path of a macro file, instead of `text`.


<a id="cc_engine-commands-macros-macroformat"></a>

### struct `MacroFormat`

```rust
pub struct MacroFormat
```

Write a macro in its canonical form: one step per line, as compact JSON
the way recorded macros are saved, with comments and blank lines kept
where they are and lines that are not steps kept as they are. A macro in
the array format becomes one step per line. Returns `{text}`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `text: String`

  The macro to format.


<a id="mod-cc_engine-commands-mass"></a>

## `cc_engine::commands::mass`

<sub>`crates/cc_engine/src/commands/mass.rs`</sub>

Conceptual masses: creating them (an extrusion, or a loft to another
outline) and choosing and reading their mass floors.

**Items:** [`MassCreate`](#cc_engine-commands-mass-masscreate) · [`spanned_levels`](#cc_engine-commands-mass-spanned_levels) · [`new_mass_type`](#cc_engine-commands-mass-new_mass_type) · [`MassFloorsSet`](#cc_engine-commands-mass-massfloorsset) · [`MassFloors`](#cc_engine-commands-mass-massfloors) · [`floors_json`](#cc_engine-commands-mass-floors_json) · [`MassTypeCreate`](#cc_engine-commands-mass-masstypecreate) · [`MassFaceMove`](#cc_engine-commands-mass-massfacemove) · [`MassWallsCreate`](#cc_engine-commands-mass-masswallscreate) · [`MassSlabsCreate`](#cc_engine-commands-mass-massslabscreate) · [`MassRoofCreate`](#cc_engine-commands-mass-massroofcreate)

<a id="cc_engine-commands-mass-masscreate"></a>

### struct `MassCreate`

```rust
pub struct MassCreate
```

Create a conceptual mass: `outline` extruded `height` up from its level
(plus `base_offset`), or lofted to another outline (`top`, or the base
outline set in by `top_inset`). Mass floors are taken at every level the
mass spans unless `floors` lists them. A project without a mass type
gets one. A `material` colors this mass alone instead of its type's.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `outline: Vec<Point>`

  Base outline `[[x, y], …]` in plan, closed (at least three points); or `curves`.

- `curves: Option<Vec<super::sketch::CurveArg>>`

  The base outline drawn with curves (lines, arcs, circles, ellipses,
  rectangles, polygons) in one loop, instead of `outline`; the mass keeps them.

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `type_ref: Option<Ref>`

  Type id or name (default: the category's default type).

- `height: Option<f64>`

  Height above the base, meters (default: up to the level above, else 3; 10'-0" in imperial projects).

- `base_offset: Option<f64>`

  Offset of the base from the level elevation, meters (default 0).

- `top: Option<Vec<Point>>`

  Top outline of a loft `[[x, y], …]` (default: the base outline, an extrusion).

- `top_inset: Option<f64>`

  Loft to the base outline set in by this distance, meters (instead of `top`).

- `floors: Option<Vec<Ref>>`

  Levels (ids or names) where mass floors are taken (default: every level the mass spans).

- `plan_label: Option<String>`

  What floor plans write on the mass: `area` (of the mass floor, the default), `volume`,
  `area_and_volume` or `none`.

- `material: Option<Ref>`

  Material (index or name) of this mass alone, its color in 3D views (default: its type's material).


<a id="cc_engine-commands-mass-spanned_levels"></a>

### fn `spanned_levels`

```rust
pub fn spanned_levels(p: &Project, base: f64, top: f64) -> Vec<LevelId>
```

The levels a mass from `base` to `top` (elevations) spans: at or above
the base, below the top.

<a id="cc_engine-commands-mass-new_mass_type"></a>

### fn `new_mass_type`

```rust
pub fn new_mass_type(p: &Project, id: ElementTypeId) -> ElementType
```

A mass type for a project that has none, in its first material.

<a id="cc_engine-commands-mass-massfloorsset"></a>

### struct `MassFloorsSet`

```rust
pub struct MassFloorsSet
```

Choose the levels where a mass takes mass floors: `levels` (ids or
names), or every level it spans when `levels` is left out; an empty list
takes none.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Mass element id.

- `levels: Option<Vec<Ref>>`

  Levels (ids or names); left out: every level the mass spans.


<a id="cc_engine-commands-mass-massfloors"></a>

### struct `MassFloors`

```rust
pub struct MassFloors
```

The mass floors of a mass: for each, its level, elevation, area and
perimeter (and outline), with the gross floor area and the volume.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Mass element id.


<a id="cc_engine-commands-mass-floors_json"></a>

### fn `floors_json`

```rust
pub fn floors_json(p: &Project, g: &cc_geom::mass::MassGeom) -> Vec<Value>
```

A mass's floors as JSON.

<a id="cc_engine-commands-mass-masstypecreate"></a>

### struct `MassTypeCreate`

```rust
pub struct MassTypeCreate
```

Create a mass type, shown in `material` (default: the project's first material).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: Option<String>`

  Type name (default: the template's mass name).

- `material: Option<String>`

  Material name.


<a id="cc_engine-commands-mass-massfacemove"></a>

### struct `MassFaceMove`

```rust
pub struct MassFaceMove
```

Push or pull a face of a mass `distance` meters outward (inward when
negative): `top` changes its height, `bottom` its base offset and
height, and `side` (with `side`, the index of the base outline's edge
from that point to the next) moves that side, the sides beside it
keeping their directions. A loft's sides are not moved.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Mass element id.

- `face: String`

  `top`, `bottom` or `side`.

- `side: Option<usize>`

  The side's edge of the base outline (with `face: "side"`).

- `distance: f64`

  Distance outward, meters (negative: inward).


<a id="cc_engine-commands-mass-masswallscreate"></a>

### struct `MassWallsCreate`

```rust
pub struct MassWallsCreate
```

Walls by face: a wall over each side of a mass extruded straight up
(`sides`: the base outline's edges, by default all), its exterior face
on the mass's face, from the mass's base up its height. Walls meeting at
the mass's corners join. A loft's slanted sides take no walls.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Mass element id.

- `type_ref: Option<Ref>`

  Wall type id or name (default: the category's default type).

- `sides: Option<Vec<usize>>`

  Edges of the base outline to put walls on (default: every edge).


<a id="cc_engine-commands-mass-massslabscreate"></a>

### struct `MassSlabsCreate`

```rust
pub struct MassSlabsCreate
```

Floors from mass floors: a floor on each mass floor of a mass (or those
at `levels`), its outline the mass's at that level and its top at the level.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Mass element id.

- `type_ref: Option<Ref>`

  Floor type id or name (default: the category's default type).

- `levels: Option<Vec<Ref>>`

  Levels (ids or names) of the mass floors to build (default: all of them).


<a id="cc_engine-commands-mass-massroofcreate"></a>

### struct `MassRoofCreate`

```rust
pub struct MassRoofCreate
```

Roof by face: a flat roof on the top face of a mass, over its top
outline, on the mass's level at the height of its top.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Mass element id.

- `type_ref: Option<Ref>`

  Roof type id or name (default: the category's default type).

- `overhang: Option<f64>`

  How far the eaves reach past the top outline, meters (default 0).


<a id="mod-cc_engine-commands-materials"></a>

## `cc_engine::commands::materials`

<sub>`crates/cc_engine/src/commands/materials.rs`</sub>

Materials: create, duplicate, rename, change, delete; the material libraries.

**Items:** [`material_json`](#cc_engine-commands-materials-material_json) · [`MaterialCreate`](#cc_engine-commands-materials-materialcreate) · [`MaterialDuplicate`](#cc_engine-commands-materials-materialduplicate) · [`MaterialRename`](#cc_engine-commands-materials-materialrename) · [`MaterialSet`](#cc_engine-commands-materials-materialset) · [`MaterialDelete`](#cc_engine-commands-materials-materialdelete) · [`MaterialTextureSet`](#cc_engine-commands-materials-materialtextureset) · [`MaterialTextureClear`](#cc_engine-commands-materials-materialtextureclear) · [`MaterialCatalog`](#cc_engine-commands-materials-materialcatalog) · [`MaterialLibraryImport`](#cc_engine-commands-materials-materiallibraryimport) · [`MaterialLibraryExport`](#cc_engine-commands-materials-materiallibraryexport)

<a id="cc_engine-commands-materials-material_json"></a>

### fn `material_json`

```rust
pub(crate) fn material_json(m: &Material) -> Value
```

A material's fields as JSON, its texture's image as a summary (format,
size in pixels and bytes) instead of its bytes.

<a id="cc_engine-commands-materials-materialcreate"></a>

### struct `MaterialCreate`

```rust
pub struct MaterialCreate
```

Create a material (default name "Material"; a number is added when taken).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `name: Option<String>`

  Name (default: "Material"; a number is added when taken).

- `color: Option<[u8; 3]>`

  Shading color `[r, g, b]`, 0–255 (default light gray).


<a id="cc_engine-commands-materials-materialduplicate"></a>

### struct `MaterialDuplicate`

```rust
pub struct MaterialDuplicate
```

Copy a material under a new name (default "<name> (copy)").

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `material: Ref`
- `name: Option<String>`

  Name of the copy (default: "<name> (copy)").


<a id="cc_engine-commands-materials-materialrename"></a>

### struct `MaterialRename`

```rust
pub struct MaterialRename
```

Rename a material; every type using it follows.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `material: Ref`
- `name: String`

  New name.


<a id="cc_engine-commands-materials-materialset"></a>

### struct `MaterialSet`

```rust
pub struct MaterialSet
```

Change a material's fields (merged into what `material_get` shows:
description, class, colors, patterns, transparency, finish, physical
values…). Use `material_rename` to rename it.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `material: Ref`
- `values: Value`

  Fields to change, shaped like the result of `material_get`.


<a id="cc_engine-commands-materials-materialdelete"></a>

### struct `MaterialDelete`

```rust
pub struct MaterialDelete
```

Delete a material no type uses.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `material: Ref`

<a id="cc_engine-commands-materials-materialtextureset"></a>

### struct `MaterialTextureSet`

```rust
pub struct MaterialTextureSet
```

Give a material an image texture (shown on its faces in the textures
visual style of 3D views), or change how its texture is laid out. The
image comes from `path` or from `data` (base64); with neither, the
current texture's size, offset and rotation change. One repeat covers
`width` × `height` meters on the faces: on floors and other horizontal
faces along plan X and Y, on walls and slopes level across the face and
up it.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `material: Ref`
- `path: Option<std::path::PathBuf>`

  Path of a PNG, JPEG, GIF, BMP or WebP file.

- `data: Option<String>`

  The image file's bytes as base64 (instead of `path`).

- `width: Option<f64>`

  Width of one repeat, meters (default: the current one, else 1 m).

- `height: Option<f64>`

  Height of one repeat, meters (default: the current one, else the
  width in the image's proportions).

- `offset: Option<[f64; 2]>`

  Where a repeat starts, `[x, y]` meters along the face (default: the current one, else `[0, 0]`).

- `rotation: Option<f64>`

  Rotation of the image on the faces, degrees counter-clockwise (default: the current one, else 0).


<a id="cc_engine-commands-materials-materialtextureclear"></a>

### struct `MaterialTextureClear`

```rust
pub struct MaterialTextureClear
```

Take a material's texture away (its faces show the appearance color).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `material: Ref`

<a id="cc_engine-commands-materials-materialcatalog"></a>

### struct `MaterialCatalog`

```rust
pub struct MaterialCatalog
```

The built-in material libraries (the materials of a region or standard,
such as Brazil's structural steels, reinforcing steels and concretes):
each one's `code`, translated `name`, `region`, `standard` and number of
`materials`. With `library`, that library alone, with its `sources` and
its `materials` (name, class, color, description and physical values in
SI units: kg/m³, W/(m·K), J/(kg·K), 1/K, MPa), each saying whether the
project has a material of any of its names (`in_project`). A material's
`name` is the one of `language` (its `main_name` when it has none), and
`names` holds its translations.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `library: Option<String>`

  A built-in library's code (ignoring case): list its materials.

- `language: Option<String>`

  The language of the materials' names, a code such as `en` or `pt-BR`
  (default: the active language).


<a id="cc_engine-commands-materials-materiallibraryimport"></a>

### struct `MaterialLibraryImport`

```rust
pub struct MaterialLibraryImport
```

Import materials from a library into the project: a built-in one by
`library` (see `material_catalog`), or a library file (JSON, the format
`material_library_export` writes) by `path` or `text`. `materials` picks
some by name, in any of their languages (default: all). Materials are
named in `language` when the library has their name in it. A material
the project already has under any of its names is kept as it is. One
undo step; returns the names `imported` and `kept`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `library: Option<String>`

  A built-in library's code (or give `path` or `text`).

- `path: Option<PathBuf>`

  Path of a library file.

- `text: Option<String>`

  A library file's text.

- `materials: Option<Vec<String>>`

  The materials to import, by name (default: all of the library's).

- `language: Option<String>`

  The language to name them in, a code such as `en` or `pt-BR`
  (default: the active language).


<a id="cc_engine-commands-materials-materiallibraryexport"></a>

### struct `MaterialLibraryExport`

```rust
pub struct MaterialLibraryExport
```

Write project materials as a library file (JSON, SI units) that
`material_library_import` reads, for another project or another user:
to `path` when given; the `text` is returned either way. `materials`
picks them by name (default: all of the project's).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `code: String`

  The library's code, as importing projects see it.

- `name: String`

  The library's name.

- `region: String`

  The region it is for: `brazil`, `europe`, `us`, or empty.

- `standard: String`

  The standards its values follow.

- `sources: Vec<String>`

  The documents its values come from.

- `materials: Option<Vec<String>>`

  The materials to write, by name (default: all of the project's).

- `path: Option<PathBuf>`

  Path of the file to write.


<a id="mod-cc_engine-commands-mep"></a>

## `cc_engine::commands::mep`

<sub>`crates/cc_engine/src/commands/mep.rs`</sub>

Building services: pipes and conduits, plumbing systems and electrical
circuits, and what they add up to (lengths, loads, fixture units).

**Items:** [`parse_kind`](#cc_engine-commands-mep-parse_kind) · [`CABLED`](#cc_engine-commands-mep-cabled) · [`check_fits`](#cc_engine-commands-mep-check_fits) · [`mep_classes`](#cc_engine-commands-mep-mep_classes) · [`segment`](#cc_engine-commands-mep-segment) · [`joined_offset`](#cc_engine-commands-mep-joined_offset) · [`joined_offset_except`](#cc_engine-commands-mep-joined_offset_except) · [`PipeCreate`](#cc_engine-commands-mep-pipecreate) · [`ConduitCreate`](#cc_engine-commands-mep-conduitcreate) · [`SystemsList`](#cc_engine-commands-mep-systemslist) · [`cabling_totals`](#cc_engine-commands-mep-cabling_totals) · [`SystemCreate`](#cc_engine-commands-mep-systemcreate) · [`new_system`](#cc_engine-commands-mep-new_system) · [`SystemSet`](#cc_engine-commands-mep-systemset) · [`SystemDelete`](#cc_engine-commands-mep-systemdelete) · [`SystemAssign`](#cc_engine-commands-mep-systemassign) · [`CircuitLoads`](#cc_engine-commands-mep-circuitloads) · [`MepFittings`](#cc_engine-commands-mep-mepfittings) · [`catalog_json`](#cc_engine-commands-mep-catalog_json) · [`MepConnect`](#cc_engine-commands-mep-mepconnect) · [`nearest_on`](#cc_engine-commands-mep-nearest_on) · [`MepSizing`](#cc_engine-commands-mep-mepsizing) · [`MepSizeApply`](#cc_engine-commands-mep-mepsizeapply)

<a id="cc_engine-commands-mep-parse_kind"></a>

### fn `parse_kind`

```rust
pub(crate) fn parse_kind(name: &str) -> Result<SystemKind>
```

<a id="cc_engine-commands-mep-cabled"></a>

### const `CABLED`

```rust
pub(crate) const CABLED: &[SystemClass]
```

Runs of circuits and structured cabling: conduits and cable trays.

<a id="cc_engine-commands-mep-check_fits"></a>

### fn `check_fits`

```rust
pub(crate) fn check_fits(p: &Project, classes: &[SystemClass], system: SystemId) -> Result<()>
```

Whether `system` is of one of the families `classes` (any, when empty).

<a id="cc_engine-commands-mep-mep_classes"></a>

### fn `mep_classes`

```rust
pub(crate) fn mep_classes(mep: Option<MepData>) -> &'static [SystemClass]
```

The families of systems a component of this MEP data belongs to:
plumbing for fixtures, the device's own family for devices, any without.

<a id="cc_engine-commands-mep-segment"></a>

### fn `segment`

```rust
pub(crate) fn segment(start: Point, end: Option<Point>, offset: f64, end_offset: Option<f64>) -> Result<MepSegment>
```

Where a segment ends: `end`, or straight up or down from `start` (a riser).

<a id="cc_engine-commands-mep-joined_offset"></a>

### fn `joined_offset`

```rust
pub(crate) fn joined_offset(p: &Project, level: cc_core::LevelId, start: Point, category: Category, system: Option<SystemId>, wanted: f64) -> Option<f64>
```

The elevation above `level` where a new run starting at `start` joins a
run of its network there (runs of `category`: pipes of `system`, any
conduit or cable tray; risers of other floors included): the run's
elevation at that point, or on a riser the height nearest `wanted` within it.

<a id="cc_engine-commands-mep-joined_offset_except"></a>

### fn `joined_offset_except`

```rust
pub fn joined_offset_except(p: &Project, level: cc_core::LevelId, start: Point, category: Category, system: Option<SystemId>, wanted: f64, skip: Option<ElementId>) -> Option<f64>
```

`joined_offset` leaving out the run `skip` (a run just drawn to `start`),
so a tool can tell whether a point lies on another run of the network and
at what elevation, to join the two with a vertical run.

<a id="cc_engine-commands-mep-pipecreate"></a>

### struct `PipeCreate`

```rust
pub struct PipeCreate
```

Create a pipe from `start` to `end` (or a vertical riser at `start` up or
down to `end_offset`), in a plumbing system. Its center line starts
`offset` above the level (default: where it starts on a pipe of its
system, such as the end of a run or a riser; else 0.60 m for supply and
vent pipes, -0.30 m for drains; 2'-0" and -1'-0" in imperial projects).
Drains fall along the flow by `slope` (percent; default 2 % up to 75 mm,
1 % above; in imperial projects 1/4" per foot up to 3", 1/8" above);
other pipes are level unless `end_offset` or `slope` says otherwise.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `start: Point`

  Start of the center line in plan.

- `end: Option<Point>`

  End in plan (default: the start, for a riser).

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `type_ref: Option<Ref>`

  Pipe type id or name (default: the first pipe type).

- `system: Option<Ref>`

  Plumbing system id, name or code (e.g. "AF").

- `offset: Option<f64>`

  Elevation of the start above the level, meters.

- `end_offset: Option<f64>`

  Elevation of the end above the level, meters (overrides `slope`).

- `slope: Option<f64>`

  Fall from the start to the end, percent of the plan length.


<a id="cc_engine-commands-mep-conduitcreate"></a>

### struct `ConduitCreate`

```rust
pub struct ConduitCreate
```

Create a conduit from `start` to `end` (or a vertical drop at `start` to
`end_offset`) carrying `circuits`. It runs `offset` above the level
(default: where it starts on another conduit, such as the end of a run or
a vertical drop; else in the slab above, at the level height).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `start: Point`

  Start of the center line in plan.

- `end: Option<Point>`

  End in plan (default: the start, for a vertical drop).

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `type_ref: Option<Ref>`

  Conduit type id or name (default: the first conduit type).

- `circuits: Vec<Ref>`

  Circuits it carries: ids, names or codes.

- `offset: Option<f64>`

  Elevation of the start above the level, meters.

- `end_offset: Option<f64>`

  Elevation of the end above the level, meters (default: as the start).


<a id="cc_engine-commands-mep-systemslist"></a>

### struct `SystemsList`

```rust
pub struct SystemsList
```

List the plumbing systems and electrical circuits with what is in them:
element count, pipe or conduit length, fixture units and supply weights
of plumbing fixtures, and the devices and load of circuits.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="cc_engine-commands-mep-cabling_totals"></a>

### fn `cabling_totals`

```rust
pub(crate) fn cabling_totals(p: &Project, id: SystemId) -> serde_json::Map<String, Value>
```

What the structured cabling of a rack adds up to: its data outlets, the
cables (one per jack) and their estimated length.

<a id="cc_engine-commands-mep-systemcreate"></a>

### struct `SystemCreate`

```rust
pub struct SystemCreate
```

Create a plumbing system, an electrical circuit, the structured cabling
of a rack or a lightning protection system. `kind` is `cold_water`,
`hot_water`, `sanitary`, `vent`, `rainwater`, `power`, `lighting`, `data`
or `lightning`; circuits may name the board (`panel`, a component element;
default: the project's only board, if it has one) feeding them and their
voltage (default 127 V), and cabling the rack (`panel`; default: the only
rack) its outlets are cabled to. The code of a circuit or of cabling
defaults to the next free number on its board or rack.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `kind: String`

  What it carries.

- `name: Option<String>`

  Name (default: the code, or the kind's name).

- `code: Option<String>`

  Short code shown in tags (e.g. "AF", a circuit number).

- `color: Option<[u8; 3]>`

  Display color `[r, g, b]` (default: by kind).

- `panel: Option<u64>`

  Circuits: the distribution board feeding it (element id; default: the only board).

- `voltage: Option<f64>`

  Circuits: nominal voltage, volts.


<a id="cc_engine-commands-mep-new_system"></a>

### fn `new_system`

```rust
pub(crate) fn new_system(p: &Project, kind: SystemKind, panel: Option<ElementId>, code: Option<String>, name: Option<String>) -> Result<MepSystem>
```

A new system of `kind`: fed by `panel` (checked; default: the project's
only board or rack for circuits and cabling), with `code` (default: the
next free number on its board or rack) and `name` (default: after the
code or the kind).

<a id="cc_engine-commands-mep-systemset"></a>

### struct `SystemSet`

```rust
pub struct SystemSet
```

Change a system or circuit: `params` is a merge patch over the values
`systems_list` shows (`name`, `code`, `kind`, `color`, `panel`, `voltage`).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `system: Ref`

  System id, name or code.

- `params: Value`

  Values to change.


<a id="cc_engine-commands-mep-systemdelete"></a>

### struct `SystemDelete`

```rust
pub struct SystemDelete
```

Delete a system or circuit; its pipes, conduits and devices stay, outside any system.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `system: Ref`

  System id, name or code.


<a id="cc_engine-commands-mep-systemassign"></a>

### struct `SystemAssign`

```rust
pub struct SystemAssign
```

Put elements in a system or circuit, or take them out (`remove`). A pipe
or a lightning conductor belongs to one system (it moves); a conduit or
cable tray carries several circuits and cabling systems (one is added); a
fixture or device connects to one (a data outlet to the cabling of a rack).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `elements: Vec<u64>`

  Pipe, conduit and component ids.

- `system: Ref`

  System id, name or code.

- `remove: bool`

  Take them out instead.


<a id="cc_engine-commands-mep-circuitloads"></a>

### struct `CircuitLoads`

```rust
pub struct CircuitLoads
```

The load schedule of the circuits (of one board, or all): per circuit its
devices, installed load (VA) and current at its voltage, with the total
per board.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `panel: Option<u64>`

  Distribution board element id (default: every circuit).


<a id="cc_engine-commands-mep-mepfittings"></a>

### struct `MepFittings`

```rust
pub struct MepFittings
```

The fittings where pipes and conduits meet, counted by category, kind,
angle (elbows), diameters and system: the fittings takeoff. Pipe
fittings whose runs are all of pipe series are matched to the catalog:
they add their `name`, the series `code`, `size` and `size2`,
a `status` (`matched`, `composite`: a main fitting plus reducers and
adapters to other series, or `missing`: the series sells no such
fitting), `missing` with the `reason` (and its `reason_code`: angle,
size, sizes, or series where pipes of two series meet without a
transition, see `pipe_transition_set`), and, for composites, the
`pieces` (name, kind, size, size2).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `level: Option<Ref>`

  Level id or name (default: every level).


<a id="cc_engine-commands-mep-catalog_json"></a>

### fn `catalog_json`

```rust
pub(crate) fn catalog_json(p: &Project, f: &cc_geom::mep_net::Fitting, item: &mut serde_json::Map<String, Value>)
```

What `mep_fittings` adds for a fitting matched to its series' catalog.

<a id="cc_engine-commands-mep-mepconnect"></a>

### struct `MepConnect`

```rust
pub struct MepConnect
```

Connect plumbing fixtures and electrical devices to the nearest pipe or
conduit of their level (or riser of another floor passing through it). A fixture gets a branch to the nearest sanitary
drain (falling towards it, with a drop from the floor), and to the
nearest cold (and, when it takes it, hot) water pipe; a device gets a
conduit to the nearest conduit, with a drop from its mounting height,
carrying its circuit. A component with connectors gets a branch from
each connector to the nearest run of a system of the connector's kind,
from the connector's position and of its diameter (leaving vertically or
horizontally as the connector points). Branches end on the runs, which
forms tees. `system` connects only to that system or circuit.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `elements: Vec<u64>`

  Fixture and device ids.

- `system: Option<Ref>`

  Only to this system or circuit (id, name or code).


<a id="cc_engine-commands-mep-nearest_on"></a>

### fn `nearest_on`

```rust
pub(crate) fn nearest_on(s: &MepSegment, p: glam::DVec2, wanted_z: f64) -> (glam::DVec2, f64)
```

The nearest point in plan of run `s` to `p`, and the run's elevation there
(on a riser, the height nearest `wanted_z`).

<a id="cc_engine-commands-mep-mepsizing"></a>

### struct `MepSizing`

```rust
pub struct MepSizing
```

Size the building services from their networks (simplified tables of
common Brazilian practice): drains by the fixture units upstream, water
pipes by the flow from the fixtures' weights (at most 3 m/s), circuits
by their current (breaker, copper conductor) and the voltage drop to the
farthest device (at most 4 %). Diameters in mm, lengths in m.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="cc_engine-commands-mep-mepsizeapply"></a>

### struct `MepSizeApply`

```rust
pub struct MepSizeApply
```

Give each sized pipe the type `mep_sizing` requires. A pipe whose type is
a size of a pipe series gets that series' type of the required size,
made (named after the series and size) when the project lacks it; other
pipes get the smallest pipe type of no series at least as wide. Pipes
already wide enough keep their type unless `downsize` is set. Returns
the pipes `changed` and the types `created`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `downsize: bool`

  Also narrow pipes wider than required.


<a id="mod-cc_engine-commands-modify"></a>

## `cc_engine::commands::modify`

<sub>`crates/cc_engine/src/commands/modify.rs`</sub>

Modifying elements: delete, move, copy/array, rotate, mirror, pin, flip,
joins, trim/extend, split, offset, align, end points.

**Items:** [`not_pinned`](#cc_engine-commands-modify-not_pinned) · [`unpinned`](#cc_engine-commands-modify-unpinned) · [`ElementsDelete`](#cc_engine-commands-modify-elementsdelete) · [`ElementsMove`](#cc_engine-commands-modify-elementsmove) · [`ElementsNudge`](#cc_engine-commands-modify-elementsnudge) · [`ElementsCopy`](#cc_engine-commands-modify-elementscopy) · [`ElementsRotate`](#cc_engine-commands-modify-elementsrotate) · [`ElementsMirror`](#cc_engine-commands-modify-elementsmirror) · [`ElementsPin`](#cc_engine-commands-modify-elementspin) · [`ElementFlip`](#cc_engine-commands-modify-elementflip) · [`WallFlip`](#cc_engine-commands-modify-wallflip) · [`WallJoin`](#cc_engine-commands-modify-walljoin) · [`GeometryJoin`](#cc_engine-commands-modify-geometryjoin) · [`GeometryUnjoin`](#cc_engine-commands-modify-geometryunjoin) · [`GroupCreate`](#cc_engine-commands-modify-groupcreate) · [`GroupUngroup`](#cc_engine-commands-modify-groupungroup) · [`group_ref`](#cc_engine-commands-modify-group_ref) · [`GroupRename`](#cc_engine-commands-modify-grouprename) · [`GroupAdd`](#cc_engine-commands-modify-groupadd) · [`GroupRemove`](#cc_engine-commands-modify-groupremove) · [`GroupDelete`](#cc_engine-commands-modify-groupdelete) · [`group_base`](#cc_engine-commands-modify-group_base) · [`GroupPlace`](#cc_engine-commands-modify-groupplace) · [`TrimCorner`](#cc_engine-commands-modify-trimcorner) · [`TrimExtend`](#cc_engine-commands-modify-trimextend) · [`ElementSplit`](#cc_engine-commands-modify-elementsplit) · [`ElementOffset`](#cc_engine-commands-modify-elementoffset) · [`ElementAlign`](#cc_engine-commands-modify-elementalign) · [`SectionAlign`](#cc_engine-commands-modify-sectionalign) · [`ElementMoveEnd`](#cc_engine-commands-modify-elementmoveend) · [`GridsAlignEnds`](#cc_engine-commands-modify-gridsalignends) · [`ElementsTurn`](#cc_engine-commands-modify-elementsturn) · [`ElementsExport`](#cc_engine-commands-modify-elementsexport) · [`ElementsPaste`](#cc_engine-commands-modify-elementspaste) · [`retarget`](#cc_engine-commands-modify-retarget) · [`WallAttach`](#cc_engine-commands-modify-wallattach)

<a id="cc_engine-commands-modify-not_pinned"></a>

### fn `not_pinned`

```rust
pub(crate) fn not_pinned(p: &Project, id: ElementId) -> Result<()>
```

Refuse to edit a pinned element.

<a id="cc_engine-commands-modify-unpinned"></a>

### fn `unpinned`

```rust
pub(crate) fn unpinned(p: &Project, ids: Vec<ElementId>) -> (Vec<ElementId>, Vec<ElementId>)
```

Split `ids` into free and pinned elements (pinned ones are not changed).

<a id="cc_engine-commands-modify-elementsdelete"></a>

### struct `ElementsDelete`

```rust
pub struct ElementsDelete
```

Delete elements (doors and windows of deleted walls go too, piles with their caps; pinned
elements stay, and so do the piles of a cap that is not deleted).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `ids: Vec<u64>`

  Element ids.


<a id="cc_engine-commands-modify-elementsmove"></a>

### struct `ElementsMove`

```rust
pub struct ElementsMove
```

Move elements by `delta` (walls take their doors and windows, pipes their
valves; doors and windows alone slide along their wall, valves alone along
their pipe, to the point moved projected onto it).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `ids: Vec<u64>`

  Element ids.

- `delta: Point`

  Displacement `[dx, dy]` in meters.


<a id="cc_engine-commands-modify-elementsnudge"></a>

### struct `ElementsNudge`

```rust
pub struct ElementsNudge
```

Move elements as a view shows them: `delta` runs along the view's own
right and up. In plans that is `ElementsMove`. In elevations and
sections the elements of the model go along the view in plan and up or
down in height: walls and columns whole, doors and windows within their
wall (never under its base). What a view holds (text notes, dimensions,
detail lines, pictures, imported drawings) moves in that view only. A
dimension tied to elements that stay keeps measuring them: its line
moves. Returns the elements `changed`, the pinned ones left
(`pinned_skipped`) and those that cannot move this way (`skipped`).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `view: refs::Ref`

  The 2D view (id or name) the directions are of.

- `ids: Vec<u64>`

  Element ids.

- `delta: Point`

  Displacement `[right, up]` in the view's coordinates, meters.


<a id="cc_engine-commands-modify-elementscopy"></a>

### struct `ElementsCopy`

```rust
pub struct ElementsCopy
```

Copy elements by `delta`; with `count` > 1, a linear array of that many
copies spaced by `delta`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `ids: Vec<u64>`

  Element ids.

- `delta: Point`

  Displacement `[dx, dy]` of the first copy, meters (the next ones repeat it).

- `count: Option<u32>`

  Number of copies (default 1, at most 1000).


<a id="cc_engine-commands-modify-elementsrotate"></a>

### struct `ElementsRotate`

```rust
pub struct ElementsRotate
```

Rotate elements by `angle` degrees (counter-clockwise) about `center`
(default: the center of their extents); with `copy`, rotated copies.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `ids: Vec<u64>`

  Element ids.

- `angle: f64`

  Angle in degrees, counter-clockwise.

- `center: Option<Point>`

  Center of rotation (default: the center of the elements' extents).

- `copy: bool`

  Rotate copies, keeping the originals.


<a id="cc_engine-commands-modify-elementsmirror"></a>

### struct `ElementsMirror`

```rust
pub struct ElementsMirror
```

Mirror elements across an axis: two points, or the line of a wall, grid,
beam or railing (`axis_element`). Copies by default (`copy: false` moves them).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `ids: Vec<u64>`

  Element ids.

- `axis: Option<[Point; 2]>`

  Two points of the axis.

- `axis_element: Option<u64>`

  Id of an element whose line is the axis.

- `copy: Option<bool>`

  Keep the originals and mirror copies (default true).


<a id="cc_engine-commands-modify-elementspin"></a>

### struct `ElementsPin`

```rust
pub struct ElementsPin
```

Pin elements (they cannot be moved or deleted) or unpin them.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `ids: Vec<u64>`

  Element ids.

- `pinned: bool`

  `true` to pin, `false` to unpin.


<a id="cc_engine-commands-modify-elementflip"></a>

### struct `ElementFlip`

```rust
pub struct ElementFlip
```

Flip a door or window to the other side of its wall (`facing`) and/or to the other jamb (`hand`).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Id of the door or window.

- `facing: bool`

  Flip to the other side of the wall.

- `hand: bool`

  Flip the hinge to the other jamb.


<a id="cc_engine-commands-modify-wallflip"></a>

### struct `WallFlip`

```rust
pub struct WallFlip
```

Flip walls: swap their exterior and interior sides, their location line
staying where it is (the Space key on selected walls). The wall is
walked the other way: its layers mirror about the location line (a wall
located by a finish face keeps that face on the line, its body goes to
the other side); arcs keep their circle and splines their curve; its
doors, windows and niches stay in place facing the same way; its
profile and curtain grid stay in place along it (a curtain grid its type
lays out from one end becomes the wall's own lines); its reinforcement
stays on the faces looking the same way, its vertical bars at the same
stations; dimensions keep their points. One
undo step; pinned walls are left alone. A wall that cannot be flipped
(an arc or spline too tight for its body on the other side) fails the
command and nothing changes.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `walls: Vec<u64>`

  Ids of the walls.


<a id="cc_engine-commands-modify-walljoin"></a>

### struct `WallJoin`

```rust
pub struct WallJoin
```

Allow or disallow joining at one end of a wall or beam. A wall end joins
other walls; a beam end stops at the face of a structural column it lies
in, or meets other beams at the same depth (mitered corners, butt joints).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Wall or beam id.

- `end: String`

  `start` or `end`.

- `joined: bool`

  `true` to allow joining at that end, `false` to keep it free.


<a id="cc_engine-commands-modify-geometryjoin"></a>

### struct `GeometryJoin`

```rust
pub struct GeometryJoin
```

Join the geometry of two elements that touch or overlap (walls, floors,
ceilings, roofs, columns, beams, stairs, railings, components). Where they
overlap, one cuts the other: structural columns and beams cut walls,
floors, ceilings and roofs; floors, ceilings and roofs cut walls; walls
cut architectural columns; between equals the first cuts the second. The
shared volume is counted once, and plans and sections draw two elements
cut in the same material as one piece.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `first: u64`

  The first element.

- `second: u64`

  The second element.


<a id="cc_engine-commands-modify-geometryunjoin"></a>

### struct `GeometryUnjoin`

```rust
pub struct GeometryUnjoin
```

Unjoin the geometry of two joined elements: each keeps its whole body again.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `first: u64`

  The first element.

- `second: u64`

  The second element.


<a id="cc_engine-commands-modify-groupcreate"></a>

### struct `GroupCreate`

```rust
pub struct GroupCreate
```

Group elements: selecting one of them selects them all, so they move,
copy and rotate together. Elements already in a group leave it.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `ids: Vec<u64>`

  The elements (at least two).

- `name: Option<String>`

  Group name (default: "Group N").


<a id="cc_engine-commands-modify-groupungroup"></a>

### struct `GroupUngroup`

```rust
pub struct GroupUngroup
```

Ungroup: the group goes, its elements stay.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `group: u64`

  Group id (see `groups_list`, or `group` in `element_get`).


<a id="cc_engine-commands-modify-group_ref"></a>

### fn `group_ref`

```rust
pub(crate) fn group_ref(p: &Project, r: &crate::refs::Ref) -> Result<cc_core::GroupId>
```

The group a reference names: its id, or its name.

<a id="cc_engine-commands-modify-grouprename"></a>

### struct `GroupRename`

```rust
pub struct GroupRename
```

Rename a group. Names are unique and not empty.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `group: crate::refs::Ref`

  Group id or name (see `groups_list`).

- `name: String`

  The new name, unique among the project's groups.


<a id="cc_engine-commands-modify-groupadd"></a>

### struct `GroupAdd`

```rust
pub struct GroupAdd
```

Add elements to a group. An element in another group moves into this
one (a group left empty goes); elements already in it are ignored.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `group: crate::refs::Ref`

  Group id or name (see `groups_list`).

- `ids: Vec<u64>`

  The elements to add.


<a id="cc_engine-commands-modify-groupremove"></a>

### struct `GroupRemove`

```rust
pub struct GroupRemove
```

Take elements out of a group; a group left empty is deleted.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `group: crate::refs::Ref`

  Group id or name (see `groups_list`).

- `ids: Vec<u64>`

  The elements to take out, all members of the group.


<a id="cc_engine-commands-modify-groupdelete"></a>

### struct `GroupDelete`

```rust
pub struct GroupDelete
```

Delete a group and its elements (pinned elements stay, ungrouped); with
`elements: false`, only the group goes, as `group_ungroup` does.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `group: crate::refs::Ref`

  Group id or name (see `groups_list`).

- `elements: bool`

  Delete the group's elements too (default true).


<a id="cc_engine-commands-modify-group_base"></a>

### fn `group_base`

```rust
pub(crate) fn group_base(s: &mut Session, id: cc_core::GroupId) -> Option<DVec2>
```

A group's base point: the low corner of its members' plan extents.

<a id="cc_engine-commands-modify-groupplace"></a>

### struct `GroupPlace`

```rust
pub struct GroupPlace
```

Place a copy of a group's elements as a new group, like a component:
moved by `delta`, or with the group's base point (the low corner of its
plan extents, see `groups_list`) at `position`; on `level` when given
(as `elements_paste` does). The doors and windows of copied walls come
along. The new group is named after the original with a number
("Kitchen 2") unless `name` is given, and remembers the group it was
placed from (`source` in `groups_list`); the copies are not linked to it.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `group: crate::refs::Ref`

  Group id or name (see `groups_list`).

- `delta: Option<Point>`

  Displacement `[dx, dy]` of the copy, meters (or give `position`).

- `position: Option<Point>`

  Where the copy's base point goes, `[x, y]` in meters (or give `delta`).

- `level: Option<crate::refs::Ref>`

  Level id or name to place the copy on (default: each element's own level).

- `name: Option<String>`

  The new group's name (default: the original's name and a number).


<a id="cc_engine-commands-modify-trimcorner"></a>

### struct `TrimCorner`

```rust
pub struct TrimCorner
```

Trim or extend two linear elements (walls, beams, grids) to meet at a
corner; each pick point marks the part of its element to keep. Arc walls
meet lines and other arcs where their circles cross them. Two detail
lines meet where their lines, circles or ellipses cross.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `a: u64`

  First element id.

- `pick_a: Point`

  A point on the part of `a` to keep.

- `b: u64`

  Second element id.

- `pick_b: Point`

  A point on the part of `b` to keep.


<a id="cc_engine-commands-modify-trimextend"></a>

### struct `TrimExtend`

```rust
pub struct TrimExtend
```

Trim or extend a linear element to the line of a reference element (the
circle of an arc wall); the pick point marks the part to keep. Arc walls
trim and extend along their circle. A detail line trims or extends to
another detail line (also a circle or an ellipse) or to the line of a
wall, beam or grid.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Element to trim or extend.

- `pick: Point`

  A point on the part to keep.

- `reference: u64`

  Id of the element whose line is the boundary.


<a id="cc_engine-commands-modify-elementsplit"></a>

### struct `ElementSplit`

```rust
pub struct ElementSplit
```

Split a linear element (wall, beam, grid) or a detail line at a point;
returns the new element. A detail circle or whole ellipse splits into
halves, from the point and from the one opposite. A straight wall split
within the body of another wall that crosses it splits where their
location lines cross, so its halves meet that wall from both sides.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Element id.

- `point: Point`

  Where to split (projected on the element's line; on a straight wall, within another
  wall crossing it, the crossing of their location lines).


<a id="cc_engine-commands-modify-elementoffset"></a>

### struct `ElementOffset`

```rust
pub struct ElementOffset
```

Copy a linear element parallel at `distance` (positive: to the left of
its direction). Detail lines too: an arc's or a circle's copy is
concentric (positive: towards the center of a circle); ellipses have no
offset.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Element id.

- `distance: f64`

  Offset distance, meters: positive to the left of start→end, negative to the right.


<a id="cc_engine-commands-modify-elementalign"></a>

### struct `ElementAlign`

```rust
pub struct ElementAlign
```

Align an element onto a line of a reference element, in plan: the edge
picked on the element (a wall's face, a column's side) moves onto the
line picked on the reference: a face or side, the center of a wall or an
object, a grid, a detail line or a line of an imported drawing (or the
location line of an element picked without a point). When the two are not
parallel the element first turns about the picked point of its edge; a
door, window or opening only slides along its (straight) wall. An arc
wall or beam moves by the arc picked of it (its middle or a face) onto
a concentric arc (its radius changes). Alignment is in plan, so the elements may be on different
levels (a column above onto the face of the column below). With `view`
an elevation or a section, the picks are points of that view and the
lines those drawn there: by vertical lines (a wall's face cut, a beam's
side) the element moves across the view until its line lies on the
reference's; by horizontal lines (a beam's underside, a wall's top) a
wall's or column's top or bottom, whichever is picked, rises or drops
onto the reference's line, and other elements move up or down whole.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Element to move.

- `reference: u64`

  Element whose line it moves onto.

- `pick: Option<Point>`

  Plan point `[x, y]` near the side, line or center of `id` that moves onto the reference
  line (the one nearest to it). Without it a linear element moves its location line, and
  other elements their insertion point, onto the line.

- `reference_pick: Option<Point>`

  Plan point `[x, y]` near the line of `reference` to align to (the nearest of its sides,
  such as a wall face, its lines and its center). Without it the reference's location line is used,
  which a column or component does not have.

- `view: Option<refs::Ref>`

  The view the picks were made in. An elevation or a section takes the picks as points of
  that view (both needed); a plan, or none, as plan points. The lines drawn of imported
  drawings and regions are found only with it.


<a id="cc_engine-commands-modify-sectionalign"></a>

### struct `SectionAlign`

```rust
pub struct SectionAlign
```

Align a section on a line of a reference element, in plan: the section's
line turns (by less than a right angle, so the section keeps looking the
same way as near as it can) about the point picked on it, then moves
across onto the line picked on the reference (a wall's face or location
line, a detail line, a stair's edge, a column's side: what
`element_align` takes), at any angle. Its length, depth and split are
kept, and its detail views follow it; one undo step.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `section: refs::Ref`

  The section view (id or name) whose line moves.

- `reference: u64`

  Element whose line it moves onto.

- `pick: Option<Point>`

  Plan point `[x, y]` on the section's line that stays put while it
  turns (default: the line's middle).

- `reference_pick: Option<Point>`

  Plan point `[x, y]` near the line of `reference` to align to (the edge of its plan outline
  nearest to it). Without it the reference's location line is used.

- `view: Option<refs::Ref>`

  The plan the pick was made in (default: none): the lines drawn there of imported drawings
  and regions can be aligned to as well.


<a id="cc_engine-commands-modify-elementmoveend"></a>

### struct `ElementMoveEnd`

```rust
pub struct ElementMoveEnd
```

Move one end of a wall, beam or grid. The ends of walls joined there
follow, unless `joined` is false.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Element id.

- `end: String`

  `start` or `end`.

- `point: Point`

  New position of that end.

- `joined: bool`

  Whether the ends of walls joined with that end move with it (default true).


<a id="cc_engine-commands-modify-gridsalignends"></a>

### struct `GridsAlignEnds`

```rust
pub struct GridsAlignEnds
```

Give grids the extents of a reference grid, so their bubbles line up:
each grid parallel to the reference (within 1°) has its ends moved along
its own line onto the lines through the reference's ends perpendicular
to it (each end to the reference end on its side). Grids that are not
parallel and pinned grids are left alone.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `reference: u64`

  Id of the reference grid.

- `grids: Vec<u64>`

  Ids of the grids to align (default: every other grid parallel to the reference).

- `ends: Option<String>`

  Which ends move: `both` (default), `start` (the bubble end) or `end`.


<a id="cc_engine-commands-modify-elementsturn"></a>

### struct `ElementsTurn`

```rust
pub struct ElementsTurn
```

Turn elements a quarter: components and columns rotate 90° about their
insertion point; doors and windows flip to the other side of their wall;
walls swap their exterior and interior sides as `wall_flip` does, their
doors, windows and niches going with them, selected or not (the Space
key on a selection), in the same undo step. Others, pinned elements and
walls that cannot be flipped (`not_flipped`) are left alone.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `ids: Vec<u64>`

  Element ids.


<a id="cc_engine-commands-modify-elementsexport"></a>

### struct `ElementsExport`

```rust
pub struct ElementsExport
```

The elements as a portable set for `elements_paste`: doors and windows of
the given walls come along. The set keeps type, level and view ids, so it
pastes into this project or one sharing them.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `ids: Vec<u64>`

  Element ids.


<a id="cc_engine-commands-modify-elementspaste"></a>

### struct `ElementsPaste`

```rust
pub struct ElementsPaste
```

Paste a set from `elements_export` moved by `delta`, on `level` when
given (else on their own levels). Elements whose type, level, view or
wall does not exist here are skipped, and rooms keep only the finishes
and finish scheme this project has. Returns the new ids.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `elements: Value`

  The `elements` of an `elements_export` result.

- `delta: Option<Point>`

  Displacement `[dx, dy]`, meters (default: none).

- `level: Option<crate::refs::Ref>`

  Level id or name to paste on (default: each element's own level).

- `view: Option<crate::refs::Ref>`

  View id or name to paste the elements drawn in a view into (detail
  lines, filled and masking regions, text notes, dimensions, level
  marks, detail components and imported drawings), at the same drawing
  coordinates and on its level (default: each one's own view). Every
  such element must be one the view takes. Elements of the model ignore it.


<a id="cc_engine-commands-modify-retarget"></a>

### fn `retarget`

```rust
pub(crate) fn retarget(p: &Project, set: &mut [cc_core::Element], view: cc_core::ViewId) -> Result<()>
```

Move the view-owned elements of a copied set (see
`cc_core::Element::owner_view`) into `view`, onto its level (or the
lowest). Refused unless the view takes every one of them, as the
commands that create them would. A dimension moved between views that
do not share a drawing frame (two plans) stops measuring elements and
stays where it is drawn.

<a id="cc_engine-commands-modify-wallattach"></a>

### struct `WallAttach`

```rust
pub struct WallAttach
```

Attach the tops of walls to a roof, ceiling or floor (`top`), or take
them off it (`detach`). Under the element a wall rises or drops to its
underside, following its slope (a gable wall ends in a triangle);
elsewhere it keeps its own top. The walls follow the element when it
changes.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `ids: Vec<u64>`

  Wall ids.

- `top: Option<u64>`

  The roof, ceiling or floor to attach the tops to.

- `detach: bool`

  Take the tops off what they are attached to.


<a id="mod-cc_engine-commands-niche"></a>

## `cc_engine::commands::niche`

<sub>`crates/cc_engine/src/commands/niche.rs`</sub>

Niches (issue #304): recesses in one face of a wall, hosted like doors
and windows. A niche type is a component of `ComponentKind::Niche` whose
opening has a depth (`cc_core::openings::niche_def`); the wall's geometry
recesses its face there (`cc_geom::Recess`).

**Items:** [`SILL`](#cc_engine-commands-niche-sill) · [`NicheTypeCreate`](#cc_engine-commands-niche-nichetypecreate) · [`NicheCreate`](#cc_engine-commands-niche-nichecreate)

<a id="cc_engine-commands-niche-sill"></a>

### const `SILL`

```rust
pub const SILL: (f64, f64)
```

Sills a niche type may have, meters (the app's tools keep the sills they
place in this range too).

<a id="cc_engine-commands-niche-nichetypecreate"></a>

### struct `NicheTypeCreate`

```rust
pub struct NicheTypeCreate
```

Create a niche type: a recess `width` wide, `height` tall and `depth`
deep in one face of a wall, its bottom `sill` above the wall's base by
default. In a wall thinner than the depth plus 1 cm the niche stops 1 cm
short of the other face (an opening through a wall is a door or a
window). Place niches with `niche_create`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: Option<String>`

  Type name, unique among niche types (default: the component's name and its width, height and depth,
  in centimeters; in feet and inches in imperial projects).

- `width: Option<f64>`

  Width along the wall, meters (default 0.6; 2'-0" in imperial projects).

- `height: Option<f64>`

  Height, meters (default 0.6; 2'-0" in imperial projects).

- `depth: Option<f64>`

  How far it goes into the wall from its face, meters (default 0.1; 4" in imperial projects).

- `sill: Option<f64>`

  Height of its bottom above the wall's base in new niches, meters (default 0.9; 3'-0" in imperial
  projects; 0 for a niche from the floor).


<a id="cc_engine-commands-niche-nichecreate"></a>

### struct `NicheCreate`

```rust
pub struct NicheCreate
```

Place a niche in a wall: a recess in one of its faces, centered on the
wall unless `offset` or `point` is given. It is in the wall's left face
(seen from its start to its end), in the right one with `flip_facing`,
and with `point` in the face on the point's side. New projects carry a
niche type; a project with none (an older file) gets the same default one
(see `niche_type_create`) in the same undo step.
The wall keeps standing behind the niche: it is not split, and rooms,
joins and framing ignore it. A niche that would overlap a door, a window
or another niche of its wall cuts nothing; `element_get` then shows no
`volume`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `wall: Option<u64>`

  Id of the host wall; omit it to use the wall nearest `point`.

- `offset: Option<f64>`

  Distance along the wall from its start to the niche's center, meters.

- `point: Option<crate::refs::Point>`

  A point near the wall: the niche is centered at its projection, in the face on its side.

- `sill: Option<f64>`

  Height of its bottom above the wall's base, meters (default: the type's).

- `type_ref: Option<Ref>`

  Niche type id or name (default: the first niche type; one is made when the project has none).

- `flip_facing: Option<bool>`

  In the wall's right face instead of its left one.


<a id="mod-cc_engine-commands-pad"></a>

## `cc_engine::commands::pad`

<sub>`crates/cc_engine/src/commands/pad.rs`</sub>

Building pads: flat areas graded into a terrain, with cut and fill slopes
out to the existing ground (see `cc_core::pad`).

**Items:** [`new_pad_type`](#cc_engine-commands-pad-new_pad_type) · [`default_host`](#cc_engine-commands-pad-default_host) · [`PadCreate`](#cc_engine-commands-pad-padcreate) · [`PadTypeCreate`](#cc_engine-commands-pad-padtypecreate) · [`derived`](#cc_engine-commands-pad-derived)

<a id="cc_engine-commands-pad-new_pad_type"></a>

### fn `new_pad_type`

```rust
pub fn new_pad_type(id: ElementTypeId) -> ElementType
```

A pad type for a project that has none: slopes of 1:1 in cut and 1:1.5 in fill.

<a id="cc_engine-commands-pad-default_host"></a>

### fn `default_host`

```rust
pub fn default_host(p: &Project, level: Option<cc_core::LevelId>, outline: &[DVec2]) -> Option<ElementId>
```

The terrain a pad with `outline` grades by default: the first (in id
order) on `level` (any level when `None`) whose boundary holds the
outline's center, else the first it overlaps.

<a id="cc_engine-commands-pad-padcreate"></a>

### struct `PadCreate`

```rust
pub struct PadCreate
```

Create a building pad: a flat area at `elevation` (meters above the
terrain's level) inside a closed `outline` (or one drawn with `curves`),
graded into a terrain (`host`) with cut and fill slopes out to the
existing ground. Slopes are the horizontal run per unit of rise
(`cut_slope` 1 is 1:1); without them the pad uses its type's. Pads of
one terrain apply in creation order. A project without a pad type gets one.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `host: Option<u64>`

  Terrain element id (default: the terrain on `level` whose boundary holds the outline's center).

- `outline: Vec<Point>`

  Outline `[[x, y], …]` in plan, closed (at least three points); or `curves`.

- `curves: Option<Vec<CurveArg>>`

  The outline drawn with curves (lines, arcs, circles, rectangles…).

- `level: Option<Ref>`

  Level id or name where the default terrain is looked for (default: any level).

- `elevation: f64`

  Elevation of the pad above the terrain's level, meters.

- `cut_slope: Option<f64>`

  Run per unit of rise of the cut slope (default: the type's).

- `fill_slope: Option<f64>`

  Run per unit of rise of the fill slope (default: the type's).

- `type_ref: Option<Ref>`

  Type id or name (default: the category's default type).


<a id="cc_engine-commands-pad-padtypecreate"></a>

### struct `PadTypeCreate`

```rust
pub struct PadTypeCreate
```

Create a building pad type: the run per unit of rise of its cut and fill slopes.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: Option<String>`

  Type name (default: the template's pad name).

- `cut_slope: Option<f64>`

  Run per unit of rise of the cut slope (default 1).

- `fill_slope: Option<f64>`

  Run per unit of rise of the fill slope (default 1.5).


<a id="cc_engine-commands-pad-derived"></a>

### fn `derived`

```rust
pub(crate) fn derived(g: &cc_geom::pad::PadGeom, derived: &mut serde_json::Map<String, Value>)
```

The figures `element_get` shows for a pad, as `pad`.

<a id="mod-cc_engine-commands-paint"></a>

## `cc_engine::commands::paint`

<sub>`crates/cc_engine/src/commands/paint.rs`</sub>

Painted faces: a material on one surface of an element (see
`cc_core::paint` for how a paint finds its face after the model changes).

**Items:** [`PICK_TOLERANCE`](#cc_engine-commands-paint-pick_tolerance) · [`Paint`](#cc_engine-commands-paint-paint) · [`PaintRemove`](#cc_engine-commands-paint-paintremove) · [`PaintsList`](#cc_engine-commands-paint-paintslist)

<a id="cc_engine-commands-paint-pick_tolerance"></a>

### const `PICK_TOLERANCE`

```rust
pub const PICK_TOLERANCE: f64
```

How far from a face a point given to `paint` or `paint_remove` may be, meters.

<a id="cc_engine-commands-paint-paint"></a>

### struct `Paint`

```rust
pub struct Paint
```

Paint a face of an element with a material: the face at `point` (and
those touching it in its plane, or the rest of a curved surface). It shows
the material's colors, surface pattern and texture over the type's
material; painting a painted surface again replaces its paint. The paint
follows the face when the element changes (the face turned like it that
passes nearest its point).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `element: u64`

  Element id.

- `point: [f64; 3]`

  A point on the face, `[x, y, z]` meters (within 5 cm of it).

- `normal: Option<[f64; 3]>`

  The face's outward normal, to pick between faces meeting at the
  point (a 3D pick gives it); default: the nearest face.

- `material: Ref`

  Material name (or index in `materials_list`).


<a id="cc_engine-commands-paint-paintremove"></a>

### struct `PaintRemove`

```rust
pub struct PaintRemove
```

Take the paint off a face of an element (the one at `point`), or every
paint of the element when no point is given.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `element: u64`

  Element id.

- `point: Option<[f64; 3]>`

  A point on the painted face, `[x, y, z]` meters (default: every paint of the element).

- `normal: Option<[f64; 3]>`

  The face's outward normal (see `paint`).


<a id="cc_engine-commands-paint-paintslist"></a>

### struct `PaintsList`

```rust
pub struct PaintsList
```

The painted faces of an element (or of every element): each paint's
material, point and normal, and the faces and area it covers now (none
when no face is turned like it any more).

**Traits:** `Debug`, `Default`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `element: Option<u64>`

  Element id (default: every element with paints).


<a id="mod-cc_engine-commands-parameters"></a>

## `cc_engine::commands::parameters`

<sub>`crates/cc_engine/src/commands/parameters.rs`</sub>

Project parameters (see `cc_core::parameter`): defining them, and the
values elements and types hold for them.

**Items:** [`parameter`](#cc_engine-commands-parameters-parameter) · [`value_json`](#cc_engine-commands-parameters-value_json) · [`value_from_json`](#cc_engine-commands-parameters-value_from_json) · [`patch_values`](#cc_engine-commands-parameters-patch_values) · [`values_json`](#cc_engine-commands-parameters-values_json) · [`ParametersList`](#cc_engine-commands-parameters-parameterslist) · [`ParameterCreate`](#cc_engine-commands-parameters-parametercreate) · [`ParameterSet`](#cc_engine-commands-parameters-parameterset) · [`ParameterDelete`](#cc_engine-commands-parameters-parameterdelete) · [`ParametersExport`](#cc_engine-commands-parameters-parametersexport) · [`ParametersImport`](#cc_engine-commands-parameters-parametersimport)

<a id="cc_engine-commands-parameters-parameter"></a>

### fn `parameter`

```rust
pub fn parameter(p: &Project, r: &Ref) -> Result<ParameterId>
```

A project parameter by id or name.

<a id="cc_engine-commands-parameters-value_json"></a>

### fn `value_json`

```rust
pub fn value_json(v: &ParamValue) -> Value
```

A parameter's value as JSON: text, integer, number (SI units) or boolean.

<a id="cc_engine-commands-parameters-value_from_json"></a>

### fn `value_from_json`

```rust
pub fn value_from_json(param: &ProjectParameter, v: &Value) -> Result<Option<ParamValue>>
```

A JSON value for parameter `param`: `None` for `null` (no value).

<a id="cc_engine-commands-parameters-patch_values"></a>

### fn `patch_values`

```rust
pub fn patch_values(p: &Project, category: Category, by_type: bool, values: &ParamValues, patch: &Map<String, Value>) -> Result<ParamValues>
```

`values` with `patch` (parameter name or id → value, `null` removing
it) applied, for an element (`by_type` false) or a type of `category`.

<a id="cc_engine-commands-parameters-values_json"></a>

### fn `values_json`

```rust
pub fn values_json(p: &Project, category: Category, by_type: bool, values: &ParamValues) -> Value
```

The parameters elements (or types, `by_type`) of `category` have, by
name, with `values`' value or null.

<a id="cc_engine-commands-parameters-parameterslist"></a>

### struct `ParametersList`

```rust
pub struct ParametersList
```

The project's parameters: id, name, `kind` (`text`, `integer`,
`number`, `length`, `area`, `volume`, `angle`, `yes_no`), the
categories that have it, whether it is a type parameter, its group, the
IFC property set it is exported in and its description.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="cc_engine-commands-parameters-parametercreate"></a>

### struct `ParameterCreate`

```rust
pub struct ParameterCreate
```

Add a project parameter: a field every element of the given categories
has (or, with `by_type`, every type of them), set with `element_set`,
`elements_set` or `type_set` (`parameters`), shown in the properties,
schedules and tags, and exported to IFC. Returns the parameter.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: String`

  Its name, unique in the project (case ignored).

- `kind: Option<String>`

  What it holds: `text` (the default), `integer`, `number`, `length`
  (meters), `area` (m²), `volume` (m³), `angle` (degrees) or `yes_no`.

- `categories: Vec<String>`

  The categories that have it (`wall`, `door`, `room`…), at least one.

- `by_type: bool`

  A type parameter: one value per type instead of per element.

- `group: String`

  The heading the properties show it under (empty: *Other*).

- `pset: String`

  The IFC property set it is exported in (default `CC_ProjectParameters`).

- `description: String`

  What it is for.


<a id="cc_engine-commands-parameters-parameterset"></a>

### struct `ParameterSet`

```rust
pub struct ParameterSet
```

Change a project parameter: its name, categories (values on elements or
types of categories taken away are removed, and their schedules stop
showing it), group, property set or
description. Its kind and whether it is a type parameter stay: delete
it and create another to change them. Returns the parameter.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `parameter: Ref`

  The parameter (id or name).

- `name: Option<String>`

  New name (unique in the project).

- `categories: Option<Vec<String>>`

  The categories that have it, replacing the ones it has.

- `group: Option<String>`

  New group.

- `pset: Option<String>`

  New IFC property set.

- `description: Option<String>`

  New description.


<a id="cc_engine-commands-parameters-parameterdelete"></a>

### struct `ParameterDelete`

```rust
pub struct ParameterDelete
```

Delete a project parameter and every value of it; schedules stop
showing, filtering and sorting by it. Returns how many elements and
types held one.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `parameter: Ref`

  The parameter (id or name).


<a id="cc_engine-commands-parameters-parametersexport"></a>

### struct `ParametersExport`

```rust
pub struct ParametersExport
```

Write the project's parameters (or those named) to a JSON file other
projects import with `parameters_import`, so the same parameters (by
their unique id) are shared between projects. Returns the path and how
many it wrote.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `path: PathBuf`

  Path of the file to write (.json).

- `parameters: Option<Vec<Ref>>`

  The parameters to write, by name or id (default: all).


<a id="cc_engine-commands-parameters-parametersimport"></a>

### struct `ParametersImport`

```rust
pub struct ParametersImport
```

Add the parameters of a file `parameters_export` wrote. A parameter the
project already has (the same unique id, or the same name) is skipped,
as is one whose kind or categories are not known. One undo step.
Returns the names added and skipped.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `path: PathBuf`

  Path of the file to read.


<a id="mod-cc_engine-commands-phases"></a>

## `cc_engine::commands::phases`

<sub>`crates/cc_engine/src/commands/phases.rs`</sub>

Construction phases: the project's phases, the phases of elements
(built, demolished), phase filters and the graphics of each status
(see `cc_core::phase`).

**Items:** [`element_phases_json`](#cc_engine-commands-phases-element_phases_json) · [`view_phase_json`](#cc_engine-commands-phases-view_phase_json) · [`PhasesList`](#cc_engine-commands-phases-phaseslist) · [`PhaseCreate`](#cc_engine-commands-phases-phasecreate) · [`PhaseSet`](#cc_engine-commands-phases-phaseset) · [`PhaseDelete`](#cc_engine-commands-phases-phasedelete) · [`ElementsPhaseSet`](#cc_engine-commands-phases-elementsphaseset) · [`ElementsDemolish`](#cc_engine-commands-phases-elementsdemolish) · [`PhaseCreationSet`](#cc_engine-commands-phases-phasecreationset) · [`display_name`](#cc_engine-commands-phases-display_name) · [`status_name`](#cc_engine-commands-phases-status_name) · [`phase_filter_json`](#cc_engine-commands-phases-phase_filter_json) · [`PhaseFiltersList`](#cc_engine-commands-phases-phasefilterslist) · [`PhaseFilterCreate`](#cc_engine-commands-phases-phasefiltercreate) · [`PhaseFilterSet`](#cc_engine-commands-phases-phasefilterset) · [`PhaseFilterDelete`](#cc_engine-commands-phases-phasefilterdelete) · [`PhaseGraphicsGet`](#cc_engine-commands-phases-phasegraphicsget) · [`PhaseGraphicsSet`](#cc_engine-commands-phases-phasegraphicsset)

<a id="cc_engine-commands-phases-element_phases_json"></a>

### fn `element_phases_json`

```rust
pub(crate) fn element_phases_json(p: &Project, e: &cc_core::Element) -> (Value, Value)
```

The phases of an element as `element_get` shows them.

<a id="cc_engine-commands-phases-view_phase_json"></a>

### fn `view_phase_json`

```rust
pub(crate) fn view_phase_json(p: &Project, v: &cc_core::View) -> (Value, Value)
```

A view's phase and phase filter as `view_get` shows them.

<a id="cc_engine-commands-phases-phaseslist"></a>

### struct `PhasesList`

```rust
pub struct PhasesList
```

The project's construction phases in time order, with how many
elements each builds and demolishes and how many views show it.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="cc_engine-commands-phases-phasecreate"></a>

### struct `PhaseCreate`

```rust
pub struct PhaseCreate
```

Add a construction phase, at the end (the latest) or before another.
Elements and views keep their phases.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: String`

  Name (unique).

- `description: Option<String>`

  Description.

- `before: Option<Ref>`

  Insert before this phase (id or name; default: after the last).


<a id="cc_engine-commands-phases-phaseset"></a>

### struct `PhaseSet`

```rust
pub struct PhaseSet
```

Rename a phase, change its description, or move it to another place
in time (`index`, 0 = earliest). A move that would put an element's
demolition before its construction is refused.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `phase: Ref`

  Phase id or name.

- `name: Option<String>`

  New name.

- `description: Option<String>`

  New description.

- `index: Option<usize>`

  New position in time order (0 = earliest).


<a id="cc_engine-commands-phases-phasedelete"></a>

### struct `PhaseDelete`

```rust
pub struct PhaseDelete
```

Delete a phase. A phase that elements are built or demolished in, or
that views show, needs `merge_into`: they move to that phase (an
element then built and demolished in the same phase is temporary). The
last remaining phase cannot be deleted.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `phase: Ref`

  Phase id or name.

- `merge_into: Option<Ref>`

  Phase that takes over its elements and views.


<a id="cc_engine-commands-phases-elementsphaseset"></a>

### struct `ElementsPhaseSet`

```rust
pub struct ElementsPhaseSet
```

Set the phase elements are built in and/or demolished in (`null`: not
demolished). A demolition cannot come before the construction. Doors,
windows and rebar follow their hosts: they are never built before them
and are demolished with them (unless demolished earlier).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `ids: Vec<u64>`

  Element ids.

- `created: Option<Ref>`

  Phase built in (id or name).

- `demolished: Option<Option<Ref>>`

  Phase demolished in (id or name), or `null` to keep it standing.


<a id="cc_engine-commands-phases-elementsdemolish"></a>

### struct `ElementsDemolish`

```rust
pub struct ElementsDemolish
```

Demolish elements in a phase: `phase` when given, else the phase of
`view`, else the phase new elements are built in (the last by default).
Their doors, windows and rebar go with them (unless demolished
earlier). Elements not built by then, or already demolished earlier,
are refused.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `ids: Vec<u64>`

  Element ids.

- `phase: Option<Ref>`

  Phase id or name.

- `view: Option<Ref>`

  Or the view whose phase to use.


<a id="cc_engine-commands-phases-phasecreationset"></a>

### struct `PhaseCreationSet`

```rust
pub struct PhaseCreationSet
```

Set the phase new elements are built in by this session (the active
view's phase in the application): display state, not saved, not undone.
`phase` (id or name), or the phase of `view`; neither resets it to the
last phase.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `phase: Option<Ref>`

  Phase id or name.

- `view: Option<Ref>`

  Or the view whose phase to use.


<a id="cc_engine-commands-phases-display_name"></a>

### fn `display_name`

```rust
pub fn display_name(d: PhaseDisplay) -> &'static str
```

<a id="cc_engine-commands-phases-status_name"></a>

### fn `status_name`

```rust
pub fn status_name(st: PhaseStatus) -> &'static str
```

<a id="cc_engine-commands-phases-phase_filter_json"></a>

### fn `phase_filter_json`

```rust
pub(crate) fn phase_filter_json(p: &Project, f: &PhaseFilter) -> Value
```

<a id="cc_engine-commands-phases-phasefilterslist"></a>

### struct `PhaseFiltersList`

```rust
pub struct PhaseFiltersList
```

The phase filters: for each status (`existing`, `demolished`, `new`,
`temporary`) whether views using the filter show it `by_category`,
`overridden` (with the status graphics, see `phase_graphics_get`) or
`not_displayed`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="cc_engine-commands-phases-phasefiltercreate"></a>

### struct `PhaseFilterCreate`

```rust
pub struct PhaseFilterCreate
```

Create a phase filter; statuses not given show `by_category`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: String`

  Name (unique).

- `existing: Option<String>`

  Existing elements: `by_category`, `overridden` or `not_displayed`.

- `demolished: Option<String>`

  Demolished elements.

- `new: Option<String>`

  New elements.

- `temporary: Option<String>`

  Temporary elements.


<a id="cc_engine-commands-phases-phasefilterset"></a>

### struct `PhaseFilterSet`

```rust
pub struct PhaseFilterSet
```

Change a phase filter: its name or how it shows each status. Views
using it follow.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `filter: Ref`

  Phase filter id or name.

- `name: Option<String>`

  New name.

- `existing: Option<String>`

  Existing elements: `by_category`, `overridden` or `not_displayed`.

- `demolished: Option<String>`

  Demolished elements.

- `new: Option<String>`

  New elements.

- `temporary: Option<String>`

  Temporary elements.


<a id="cc_engine-commands-phases-phasefilterdelete"></a>

### struct `PhaseFilterDelete`

```rust
pub struct PhaseFilterDelete
```

Delete a phase filter; views and view templates using it are left
without one (showing every status by category).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `filter: Ref`

  Phase filter id or name.


<a id="cc_engine-commands-phases-phasegraphicsget"></a>

### struct `PhaseGraphicsGet`

```rust
pub struct PhaseGraphicsGet
```

The graphics of each phase status (`existing`, `demolished`, `new`,
`temporary`), used by phase filters that show a status `overridden`.
Overrides are shaped as in `view_graphics_get`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="cc_engine-commands-phases-phasegraphicsset"></a>

### struct `PhaseGraphicsSet`

```rust
pub struct PhaseGraphicsSet
```

Change the graphics of a phase status: `overrides` is merged into the
current ones (`null` resets an attribute; see `view_graphics_get`),
`reset` clears them first.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `status: String`

  `existing`, `demolished`, `new` or `temporary`.

- `overrides: Option<Value>`

  Overrides to merge.

- `reset: bool`

  Clear the status overrides before merging.


<a id="mod-cc_engine-commands-pile_rebar"></a>

## `cc_engine::commands::pile_rebar`

<sub>`crates/cc_engine/src/commands/pile_rebar.rs`</sub>

Reinforcement of pile caps and piles: a cap's bottom bars over its
piles, its top mesh, its side bars and its stirrups; a pile's bars around
its section projecting into the cap, and a spiral or ties around them.

**Items:** [`CapBottomBars`](#cc_engine-commands-pile_rebar-capbottombars) · [`CapTopBars`](#cc_engine-commands-pile_rebar-captopbars) · [`CapLoops`](#cc_engine-commands-pile_rebar-caploops) · [`PileCapRebarCreate`](#cc_engine-commands-pile_rebar-pilecaprebarcreate) · [`PileRebarCreate`](#cc_engine-commands-pile_rebar-pilerebarcreate)

<a id="cc_engine-commands-pile_rebar-capbottombars"></a>

### struct `CapBottomBars`

```rust
pub struct CapBottomBars
```

The bottom bars of a pile cap.

**Traits:** `Debug`, `Clone`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`

**Fields**

- `type_ref: Option<Ref>`

  Bar type id or name (default: the command's `type`).

- `count: Option<u32>`

  Bars in each band over two piles (caps of three and four piles), or along the line of the
  piles (caps of two piles and of a line), 1 to 50 (default 4).

- `spacing: Option<f64>`

  Distance between the bars of the mesh of the other caps (one pile, round and ring caps),
  meters (default 0.15; 6" in imperial projects).

- `diagonals: Option<bool>`

  Caps of four piles: also a band across each diagonal of the square (default false).

- `bend: Option<f64>`

  The legs the bars' ends turn up the side faces by, meters, at most to the top less the
  cover (default: 20 bar diameters; 0 for straight bars).


<a id="cc_engine-commands-pile_rebar-captopbars"></a>

### struct `CapTopBars`

```rust
pub struct CapTopBars
```

The top mesh of a pile cap.

**Traits:** `Debug`, `Clone`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`

**Fields**

- `type_ref: Option<Ref>`

  Bar type id or name (default: the type nearest 8 mm; 3/8" in imperial projects).

- `spacing: Option<f64>`

  Distance between the bars, both ways, meters (default 0.15; 6" in imperial projects).

- `bend: Option<f64>`

  The legs the bars' ends turn down the side faces by, meters, at most to the bottom bars
  (default 0: straight bars).


<a id="cc_engine-commands-pile_rebar-caploops"></a>

### struct `CapLoops`

```rust
pub struct CapLoops
```

Closed bars around a pile cap or a pile: side loops, stirrups or ties.

**Traits:** `Debug`, `Clone`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`

**Fields**

- `type_ref: Option<Ref>`

  Bar type id or name (default: the type nearest 8 mm for side bars, 5 mm for stirrups;
  3/8" in imperial projects).

- `spacing: Option<f64>`

  Their spacing, meters (default 0.15; 6" in imperial projects): side loops at most this far
  apart over the height, stirrups along the cap.

- `hook: Option<f64>`

  The angle the two hooks that close each loop are bent by, degrees, 90 to 180 (default
  135); 0 for none.

- `tail: Option<f64>`

  The straight end of each hook, in bar diameters (default 10; at least 5 cm).


<a id="cc_engine-commands-pile_rebar-pilecaprebarcreate"></a>

### struct `PileCapRebarCreate`

```rust
pub struct PileCapRebarCreate
```

Reinforce pile caps (`caps`, or those of `level` or of the project that
have no reinforcement yet), one set per family, in one undo step. The
sets are laid out from each cap's layout and outline whenever the model
changes, so they follow its type: change a cap type's layout and its
caps' bars are laid out for the new one.

- `bottom` bars over the piles: in a cap of three piles a band of
  `count` bars between each two piles (along the sides of the triangle),
  in a cap of four a band along each side of the square (and with
  `diagonals` one across each diagonal), each band as wide as a pile and
  centered on the line through the two piles; in a cap of two piles or of
  a line, `count` bars along the line of the piles across the cap's width;
  in a cap of one pile, a round cap and a ring cap, a mesh `spacing` apart
  both ways. They lie on the piles' heads (the embedment, at least the
  cover, above the cap's bottom), crossing bands one on the other, and
  their ends turn up the side faces by `bend`.
- `top`: a mesh both ways under the top, its ends turned down by `bend`.
- `sides`: horizontal closed loops around the cap's outline (both faces of
  a ring) at most `spacing` apart between the bottom and the top bars,
  closed by two hooks at a corner as stirrups are.
- `stirrups`: vertical closed stirrups across a cap of two piles or of a
  line, every `spacing` along it, as a beam's; other caps have no simple
  conventional stirrups and get none.
Each family is its values or `false` for none (all four by default;
stirrups only in caps of two piles or a line). Bars lie `cover` inside
the faces: the stirrups outermost, the side loops inside them, the bottom
and top bars inside both. Bottom and top bars longer than `max_length` are
lap spliced. Returns the sets created, the caps reinforced and those
`skipped` (`{cap, reason}`: already reinforced when chosen by level or
project, or too small for the cover).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `caps: Vec<u64>`

  Pile cap ids (default: the caps of `level`, or of the project, that have no
  reinforcement).

- `level: Option<Ref>`

  Level id or name, when no caps are given.

- `type_ref: Option<Ref>`

  Bar type id or name of the bottom bars (default: the type nearest 10 mm; 1/2" in
  imperial projects).

- `bottom: Option<Value>`

  The bottom bars: their values, or `false` for none.

- `top: Option<Value>`

  The top mesh: its values, or `false` for none.

- `sides: Option<Value>`

  The side loops: their values, or `false` for none.

- `stirrups: Option<Value>`

  The stirrups of caps of two piles or of a line: their values, or `false` for none.

- `cover: Option<f64>`

  Concrete cover, meters (default 0.025; 1 1/2" in imperial projects).

- `max_length: Option<f64>`

  Longest bottom or top bar, meters (default: the stock length, 12 m, or 40' in imperial
  projects): longer bars are lap spliced. 0 keeps whole bars.

- `lap: Option<f64>`

  Lap length of the splices, meters (default: 40 bar diameters).

- `partition: Option<String>`

  The part of the structure the sets belong to (e.g. "FOUNDATION"), which schedules filter
  and group by (default: none).


<a id="cc_engine-commands-pile_rebar-pilerebarcreate"></a>

### struct `PileRebarCreate`

```rust
pub struct PileRebarCreate
```

Reinforce piles (`piles`, the piles of `caps`, or else the piles of
`level` or of the project that have no reinforcement yet), in one undo
step: longitudinal bars around the section (`count`, or as many as keep
them at most `spacing` apart; in a square pile at its corners and between
them) from `length` below the head (0: the whole pile, to the cover above
the toe) up to `projection` above it, into the cap; under a cap they
reach at most the cap's top less the cover. Around them, over the same
length, a spiral (a helix rising `pitch` a turn, drawn in chords with the
coil's exact length, `sqrt((2πr)² + pitch²)` a turn; in a square pile on
the circle inside its sides) or closed ties every `pitch`, closed by two
hooks (`hook`, `tail`). Bars longer than `max_length` are lap spliced in
lifts. The sets follow their piles: the piles of a cap whose type changes
keep theirs, and a pile the change adds takes the sets of the cap's first
reinforced pile. Returns the sets created, the piles reinforced and those
`skipped` (`{pile, reason}`: already reinforced when chosen by level or
project).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `piles: Vec<u64>`

  Pile ids.

- `caps: Vec<u64>`

  Pile cap ids whose piles are reinforced.

- `level: Option<Ref>`

  Level id or name, when no piles or caps are given (default: the whole project).

- `type_ref: Option<Ref>`

  Bar type id or name of the longitudinal bars (default: the type nearest 10 mm; 1/2" in
  imperial projects).

- `count: Option<u32>`

  Longitudinal bars around the section, 1 to 200 (default: 6 in round piles, 4 in square
  ones, unless `spacing` is given; 0 for none).

- `spacing: Option<f64>`

  Instead of `count`, the largest distance between the bars around the section, meters.

- `length: Option<f64>`

  The length reinforced below the head, meters (default 0: the whole pile).

- `projection: Option<f64>`

  How far the longitudinal bars run on above the head into the cap, meters (default: 40
  bar diameters); under a cap, at most to its top less the cover.

- `transverse: Option<String>`

  `spiral` (default in round piles), `ties` (default in square piles) or `none`.

- `transverse_type: Option<Ref>`

  Bar type id or name of the spiral or ties (default: the type nearest 5 mm; 3/8" in
  imperial projects).

- `pitch: Option<f64>`

  The spiral's rise per turn, or the ties' spacing, meters (default 0.15; 6" in imperial
  projects).

- `hook: Option<f64>`

  Ties: the angle the two hooks that close each tie are bent by, degrees, 90 to 180
  (default 135); 0 for none.

- `tail: Option<f64>`

  Ties: the straight end of each hook, in bar diameters (default 10; at least 5 cm).

- `cover: Option<f64>`

  Concrete cover, meters (default 0.025; 1 1/2" in imperial projects).

- `max_length: Option<f64>`

  Longest longitudinal bar, meters (default: the stock length, 12 m, or 40' in imperial
  projects): longer bars are cut in lifts that lap. 0 keeps whole bars.

- `lap: Option<f64>`

  Lap length of the splices, meters (default: 40 bar diameters).

- `partition: Option<String>`

  The part of the structure the sets belong to (e.g. "FOUNDATION"), which schedules filter
  and group by (default: none).


<a id="mod-cc_engine-commands-piles"></a>

## `cc_engine::commands::piles`

<sub>`crates/cc_engine/src/commands/piles.rs`</sub>

Piles and pile caps (see `cc_core::pile`): free piles, pile and pile cap
types, caps placed one by one or under columns (their piles made with
them), and tie beams between caps.

**Items:** [`toe_arg`](#cc_engine-commands-piles-toe_arg) · [`PileTypeCreate`](#cc_engine-commands-piles-piletypecreate) · [`PileCreate`](#cc_engine-commands-piles-pilecreate) · [`PileCapTypeCreate`](#cc_engine-commands-piles-pilecaptypecreate) · [`PileCapCreate`](#cc_engine-commands-piles-pilecapcreate) · [`CapRotation`](#cc_engine-commands-piles-caprotation) · [`PileCapsUnderColumns`](#cc_engine-commands-piles-pilecapsundercolumns) · [`TieBeamsCreate`](#cc_engine-commands-piles-tiebeamscreate) · [`derived`](#cc_engine-commands-piles-derived) · [`normalize_patch`](#cc_engine-commands-piles-normalize_patch) · [`check`](#cc_engine-commands-piles-check) · [`owned_piles`](#cc_engine-commands-piles-owned_piles)

<a id="cc_engine-commands-piles-toe_arg"></a>

### fn `toe_arg`

```rust
pub(crate) fn toe_arg(cut_off: f64, toe: Option<f64>, length: Option<f64>) -> Result<f64>
```

A pile's toe from a `toe` or a `length` below `cut_off` (default: the default length).

<a id="cc_engine-commands-piles-piletypecreate"></a>

### struct `PileTypeCreate`

```rust
pub struct PileTypeCreate
```

Create a pile type: round (`diameter`) or square (`side`), made as `kind` says.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: Option<String>`

  Type name (default: from the size, e.g. `Estaca Ø40`).

- `diameter: Option<f64>`

  Diameter of a round pile, meters (default 0.4).

- `side: Option<f64>`

  Side of a square pile, meters (instead of `diameter`).

- `kind: Option<String>`

  How the piles are made: `bored` (default), `cfa` (continuous flight auger), `micro`
  (micropiles and root piles), `precast` (precast concrete, driven), `steel` (driven), `other`.

- `material: Option<String>`

  Material name (default: the first foundation type's, the template's concrete).


<a id="cc_engine-commands-piles-pilecreate"></a>

### struct `PileCreate`

```rust
pub struct PileCreate
```

Create a free pile at `position`: its head (`cut_off`) above the level and
its toe given by `toe` or by a `length` below the head. A project without
a pile type gets one (round, 40 cm, in concrete).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `position: Point`

  Axis of the pile in plan.

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `type_ref: Option<Ref>`

  Pile type id or name (default: the first pile type).

- `cut_off: Option<f64>`

  Head of the pile (its cut-off) above the level, meters (default 0).

- `toe: Option<f64>`

  Toe of the pile above the level, meters (negative: below it); or `length`.

- `length: Option<f64>`

  Length of the pile below its head, meters (default 12); or `toe`.

- `embedment: Option<f64>`

  How far the head enters a cap or slab above it, meters (default 0).

- `rotation: Option<f64>`

  Rotation of a square pile in plan, degrees (default 0).


<a id="cc_engine-commands-piles-pilecaptypecreate"></a>

### struct `PileCapTypeCreate`

```rust
pub struct PileCapTypeCreate
```

Create a pile cap type: the layout of its piles (`single`, `pair`,
`triangle`, `square`, `line` of `count`, `circle` of `count` on a
`radius`, a ring cap with `ring_width`), their spacing and edge distance,
the cap's thickness, and the type, length and embedment of its piles. The
cap's outline follows: a rectangle around one, two, four and a line of
piles; for three, a triangle with its corners cut square; on a circle, a
round cap or a ring. A project without a pile type gets one.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: Option<String>`

  Type name (default: from the number of piles, e.g. `Bloco 3 estacas`).

- `layout: Option<String>`

  `single`, `pair` (default), `triangle`, `square`, `line` or `circle`.

- `count: Option<u32>`

  Number of piles of a `line` (2 to 64) or a `circle` (3 to 64).

- `radius: Option<f64>`

  Radius of a `circle` of piles (their axes), meters.

- `ring_width: Option<f64>`

  Width of a ring cap centered on the `circle` of piles, meters (default: a round cap).

- `spacing: Option<f64>`

  Distance between neighboring piles' axes, meters (default: three pile sizes).

- `edge_distance: Option<f64>`

  Distance from a pile's axis to the cap's edge, meters (default: one pile size).

- `thickness: Option<f64>`

  Thickness of the cap, meters (default 0.8).

- `pile_type: Option<Ref>`

  The piles' type id or name (default: the first pile type).

- `pile_length: Option<f64>`

  Length of each pile below its head, meters (default 12).

- `embedment: Option<f64>`

  How far each pile's head enters the cap, meters (default 0.1).

- `material: Option<String>`

  Material name (default: the first foundation type's, the template's concrete).


<a id="cc_engine-commands-piles-pilecapcreate"></a>

### struct `PileCapCreate`

```rust
pub struct PileCapCreate
```

Place a pile cap centered at `position`, turned by `rotation` (its
layout's `u` axis along it), its top `top_offset` above the level. Its
piles are made with it, in the same undo step, and follow it: they move,
turn and are copied and deleted with it, and change with its type. A
project without a pile cap type gets one (two piles).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `position: Point`

  Center of the cap (the origin of its layout) in plan.

- `rotation: Option<f64>`

  Rotation in plan, degrees (default 0).

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `type_ref: Option<Ref>`

  Pile cap type id or name (default: the first pile cap type).

- `top_offset: Option<f64>`

  Top of the cap above the level, meters (default 0).


<a id="cc_engine-commands-piles-caprotation"></a>

### enum `CapRotation`

```rust
pub enum CapRotation
```

How caps under columns are turned: as their column, by a fixed angle, or
pointing away from a center.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Deserialize`, `Serialize`, `JsonSchema`

**Variants**

- `Angle(f64)`

  A fixed angle, degrees counter-clockwise.

- `Mode(String)`

  `column` (as each column turns) or `radial` (pointing away from `center`).


<a id="cc_engine-commands-piles-pilecapsundercolumns"></a>

### struct `PileCapsUnderColumns`

```rust
pub struct PileCapsUnderColumns
```

Place a pile cap under each column (default: every column of the level),
centered on it, its top at the column's base; its piles are made with it,
all in one undo step. `rotation` turns each cap: `column` (default) as its
column, an angle in degrees, or `radial`: its layout's `u` axis pointing
away from `center`, so caps under columns on a circle point outward (a
three-pile cap's first pile outside). Columns that already stand on a pad
footing or a pile cap are skipped.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `columns: Vec<u64>`

  Column ids (default: every column of `level`).

- `level: Option<Ref>`

  Level id or name, when no columns are given (default: the lowest level).

- `type_ref: Option<Ref>`

  Pile cap type id or name (default: the first pile cap type).

- `rotation: Option<CapRotation>`

  `column` (default), `radial`, or an angle in degrees.

- `center: Option<Point>`

  The center radial caps point away from (default: the middle of the columns).


<a id="cc_engine-commands-piles-tiebeamscreate"></a>

### struct `TieBeamsCreate`

```rust
pub struct TieBeamsCreate
```

Create tie beams between consecutive pile caps of `caps` (and from the
last back to the first when `closed`): straight, or arcs around `center`
(each between two caps at the same distance from it, the shorter way),
or of a signed `radius` (positive: counter-clockwise). Each beam runs
between the caps' centers and stops at their outlines where it frames
into their depth; its top is flush with the lower of its two caps' tops
unless `top_offset` is given. Tie beams are ordinary beams.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `caps: Vec<u64>`

  Pile cap ids, in order (at least two).

- `closed: bool`

  Also join the last cap to the first.

- `center: Option<Point>`

  Arc beams: the center of the circle the caps stand on.

- `radius: Option<f64>`

  Arc beams: the radius in meters, positive when the arcs turn counter-clockwise from cap to
  cap, negative clockwise (ignored with `center`).

- `type_ref: Option<Ref>`

  Beam type id or name (default: the first beam type).

- `level: Option<Ref>`

  Level id or name of the beams (default: the first cap's level).

- `top_offset: Option<f64>`

  Top of the beams above their level, meters (default: flush with the caps' tops).


<a id="cc_engine-commands-piles-derived"></a>

### fn `derived`

```rust
pub(crate) fn derived(p: &Project, e: &cc_core::Element, out: &mut serde_json::Map<String, Value>)
```

The derived values `element_get` shows for a pile or a pile cap.

<a id="cc_engine-commands-piles-normalize_patch"></a>

### fn `normalize_patch`

```rust
pub(crate) fn normalize_patch(e: &cc_core::Element, patch: &Value) -> Result<Value>
```

`element_set` params for a pile: `length` stands for the toe that far
below the head; a pile cap's piles follow their cap and take no params.

<a id="cc_engine-commands-piles-check"></a>

### fn `check`

```rust
pub(crate) fn check(pile: &Pile) -> Result<()>
```

Check a pile changed by `element_set`: a length within the limits.

<a id="cc_engine-commands-piles-owned_piles"></a>

### fn `owned_piles`

```rust
pub(crate) fn owned_piles(p: &Project, ids: &[ElementId]) -> Vec<ElementId>
```

Element ids of piles in `ids` that belong to a cap not in `ids` (they go with their cap only).

<a id="mod-cc_engine-commands-pipe_supports"></a>

## `cc_engine::commands::pipe_supports`

<sub>`crates/cc_engine/src/commands/pipe_supports.rs`</sub>

Supports along pipes (issue #697): a component on each pipe every so
often, as far apart as its series says for its size (see
`cc_core::pipe_support`).

**Items:** [`PipeSupportsCreate`](#cc_engine-commands-pipe_supports-pipesupportscreate) · [`remove_from`](#cc_engine-commands-pipe_supports-remove_from) · [`takeoff`](#cc_engine-commands-pipe_supports-takeoff) · [`SupportSpacing`](#cc_engine-commands-pipe_supports-supportspacing) · [`PipeSeriesSupportsSet`](#cc_engine-commands-pipe_supports-pipeseriessupportsset)

<a id="cc_engine-commands-pipe_supports-pipesupportscreate"></a>

### struct `PipeSupportsCreate`

```rust
pub struct PipeSupportsCreate
```

Set supports along pipes: one near each end (a fitting, a change of
direction), one on each side of a valve and one past each branch,
`end_distance` away, and the others shared evenly between them, no
farther apart than the pipe's size allows. That distance is its series'
(`pipe_series_supports_set`), else an indicative one for its material
and diameter, which the maker's figures should replace. Buried pipes,
and the parts of a pipe inside a floor slab, take none. Supports are
components: they follow their pipe, go with it, and hang from the slab
over them when there is one within `max_hanger`. Run again, the command
replaces the supports the pipes had, keeping their type.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `pipes: Vec<u64>`

  Pipe element ids; or `system`, or `level`.

- `system: Option<Ref>`

  Every pipe of this system: id or name.

- `level: Option<Ref>`

  Every pipe of this level: id or name.

- `type_ref: Option<Ref>`

  Component type of the supports, id or name; one whose service data is
  `PipeSupport` (default: the type the pipe's supports have, else the
  project's first, else a new clamp).

- `horizontal: Option<f64>`

  Greatest distance between supports of horizontal and sloped pipes, meters (default: by size).

- `vertical: Option<f64>`

  Greatest distance between supports of risers, meters (default: by size).

- `end_distance: Option<f64>`

  Distance from a fitting or valve to its support, meters (default 0.15; at most half the spacing).

- `temperature: Option<f64>`

  Temperature of the fluid, °C (default 60 for hot water systems, 20 for the rest).

- `max_hanger: Option<f64>`

  Longest hanger to a slab over the pipe, meters (default 2; 0 for no hangers).


<a id="cc_engine-commands-pipe_supports-remove_from"></a>

### fn `remove_from`

```rust
pub(crate) fn remove_from(e: &mut EditCtx, pipe: ElementId) -> usize
```

Take away the supports of `pipe` (one that was buried).

<a id="cc_engine-commands-pipe_supports-takeoff"></a>

### fn `takeoff`

```rust
pub(crate) fn takeoff(p: &Project, level: Option<cc_core::LevelId>) -> Vec<Value>
```

How many supports of each type hold pipes of each size, for
`pipe_takeoff`.

<a id="cc_engine-commands-pipe_supports-supportspacing"></a>

### struct `SupportSpacing`

```rust
pub struct SupportSpacing
```

The support spacing of one size of a series.

**Traits:** `Debug`, `Clone`, `Deserialize`, `Serialize`, `JsonSchema`

**Fields**

- `size: String`

  The size's label (`25`, `3/4"`…).

- `horizontal: f64`

  Greatest distance between supports along horizontal pipes, meters (0.05 to 20).

- `vertical: f64`

  Greatest distance between supports along risers, meters (0.05 to 20).

- `temperature: Option<f64>`

  The highest temperature this holds for, °C (default: any). A size may have a row for each.


<a id="cc_engine-commands-pipe_supports-pipeseriessupportsset"></a>

### struct `PipeSeriesSupportsSet`

```rust
pub struct PipeSeriesSupportsSet
```

Set how far apart the supports of the pipes of a project series stand,
by size and temperature, as its maker gives them:
`pipe_supports_create` follows them. The rows replace those the series
had; none go back to the indicative distances. They are kept in exported
series files. Supports already made stay until that command is run again.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `series: Ref`

  The series' id, code or name.

- `rows: Vec<SupportSpacing>`

  The whole table.


<a id="mod-cc_engine-commands-pipe_takeoff"></a>

## `cc_engine::commands::pipe_takeoff`

<sub>`crates/cc_engine/src/commands/pipe_takeoff.rs`</sub>

The pipe takeoff (issue #696): what to buy for the pipes of the model.
Cut lengths are packed into the lengths pipes are sold in, runs longer
than one get couplings, and these are counted with the fittings where
runs meet. The list goes to CSV, a line per item.

**Items:** [`pack`](#cc_engine-commands-pipe_takeoff-pack) · [`PipeTakeoff`](#cc_engine-commands-pipe_takeoff-pipetakeoff) · [`PipeTakeoffExport`](#cc_engine-commands-pipe_takeoff-pipetakeoffexport) · [`PipeSeriesSet`](#cc_engine-commands-pipe_takeoff-pipeseriesset)

<a id="cc_engine-commands-pipe_takeoff-pack"></a>

### fn `pack`

```rust
pub(crate) fn pack(pieces: impl IntoIterator<Item = f64>, stock: f64) -> (u64, u64)
```

How many stock lengths `pieces` are cut from, and how many couplings
join the pieces longer than one. Long pieces take whole lengths first;
what is left of them and the others go, longest first, each into the
fullest length it still fits (best fit decreasing).

<a id="cc_engine-commands-pipe_takeoff-pipetakeoff"></a>

### struct `PipeTakeoff`

```rust
pub struct PipeTakeoff
```

What to buy for the pipes of the model. For each pipe type: its `runs`,
their `length` and `cut_length` (less the laying lengths of the
fittings), the `cuts` (pieces between fittings), the `bars` of
`stock_length` they are cut from (longest piece first, each in the
fullest bar it still fits), `bars_to_buy` with the series' waste, and the
`couplings` that join pieces longer than a bar. The stock length is the
size's, else the series' (`pipe_series_set`), else the one given here
(`stock_assumed` is then true). `fittings` counts those couplings with
the fittings where pipes meet, by catalog item (composites by their
pieces); `missing` ones are not sold in the series. `supports` counts
those set on pipes (`pipe_supports_create`) by their type and the pipe's
size. Lengths in meters.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `level: Option<Ref>`

  Level id or name (default: every level).

- `stock_length: Option<f64>`

  Stock length of pipes whose series gives none, meters (0.1 to 1000; default 6).


<a id="cc_engine-commands-pipe_takeoff-pipetakeoffexport"></a>

### struct `PipeTakeoffExport`

```rust
pub struct PipeTakeoffExport
```

Write the pipe takeoff (`pipe_takeoff`) as CSV, a line per item to buy:
series code, item, size, second size, quantity, unit (bars or pieces)
and, for pipes, their cut length and stock length in meters; supports
come last. Semicolons separate the columns when the decimal comma is used.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `path: PathBuf`

  Path of the .csv file to write.

- `level: Option<Ref>`

  Level id or name (default: every level).

- `stock_length: Option<f64>`

  Stock length of pipes whose series gives none, meters (0.1 to 1000; default 6).


<a id="cc_engine-commands-pipe_takeoff-pipeseriesset"></a>

### struct `PipeSeriesSet`

```rust
pub struct PipeSeriesSet
```

Set what pipes of a series of the project are bought in: the stock
length of its bars or coils, for the series and for single sizes, and
the waste added to their number. They are kept in the project and in
exported series files. One undo step.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `series: Ref`

  The series' id, code or name.

- `stock_length: Option<f64>`

  Stock length of every size without one of its own, meters (0.1 to 1000; 0 for none).

- `sizes: BTreeMap<String, f64>`

  Stock lengths of single sizes, meters, by the size's label (0 goes back to the series').

- `waste_percent: Option<f64>`

  Percentage added to the number of bars for waste (0 to 100).


<a id="mod-cc_engine-commands-pipe_transition"></a>

## `cc_engine::commands::pipe_transition`

<sub>`crates/cc_engine/src/commands/pipe_transition.rs`</sub>

Transitions between pipe series (issue #688): the adapters that join
pipes of one series to the fittings of another, declared on the series
the fittings are of (see `cc_core::Transition`). Where pipes of two
series meet without one, `mep_fittings` reports the fitting as missing.

**Items:** [`SizePair`](#cc_engine-commands-pipe_transition-sizepair) · [`PipeTransitionSet`](#cc_engine-commands-pipe_transition-pipetransitionset) · [`PipeTransitionDelete`](#cc_engine-commands-pipe_transition-pipetransitiondelete)

<a id="cc_engine-commands-pipe_transition-sizepair"></a>

### struct `SizePair`

```rust
pub struct SizePair
```

One size of a series joined to one of another.

**Traits:** `Debug`, `Clone`, `Deserialize`, `Serialize`, `JsonSchema`

**Fields**

- `from: String`

  The size of `series`: a row's label (`d32`, `25 mm`, `3/4"`…).

- `to: String`

  The size of `to` it is joined to.


<a id="cc_engine-commands-pipe_transition-pipetransitionset"></a>

### struct `PipeTransitionSet`

```rust
pub struct PipeTransitionSet
```

Declare the adapter between a project pipe series and another one (PVC
sockets to PE compression, say), or change it. Where pipes of both meet,
the fitting is then one of `series`, and an adapter joins it to each
pipe of `to`: `mep_fittings`, `pipe_takeoff`, labels and IFC list it as a
piece of kind `transition`. Two pipes in line take the adapter alone. One
undo step; `pipe_series_get` lists a series' `transitions`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `series: Ref`

  The series the fittings are of: a project series' id, code or name.

- `to: Ref`

  The series of the pipes to adapt: a project series' id, code or name, or a built-in series' code.

- `name: Option<String>`

  The adapter's name in lists, its sizes follow it (default: a generic one with both series).

- `length: Option<f64>`

  Distance between the two pipe ends in the adapter, meters (default: half the larger outside diameter).

- `sizes: Vec<SizePair>`

  The sizes the adapter comes in; other sizes are then missing. Default: every size, each joined to
  the size of the same label or of the nearest outside diameter (within 10%).


<a id="cc_engine-commands-pipe_transition-pipetransitiondelete"></a>

### struct `PipeTransitionDelete`

```rust
pub struct PipeTransitionDelete
```

Remove the adapter between two pipe series (see `pipe_transition_set`):
fittings where their pipes meet are missing again. One undo step.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `series: Ref`

  The series that has the transition: its id, code or name.

- `to: Ref`

  The code of the series it goes to (or its id or name, when the project has it).


<a id="mod-cc_engine-commands-pipes"></a>

## `cc_engine::commands::pipes`

<sub>`crates/cc_engine/src/commands/pipes.rs`</sub>

Pipe series (see `cc_core::pipe_series`): the built-in catalog, the
project's series, their files and the pipe types that are sizes of a
series. Series are project settings; each edit is one undo step.
A pipe type that is a size of a series keeps its outside diameter at its
row's (`EditCtx::finish` re-syncs it), so `type_set` takes `series` (a
code or name, null for a free type) and `size` (a row's label) in place
of a diameter.

**Items:** [`Found`](#cc_engine-commands-pipes-found) · [`type_name`](#cc_engine-commands-pipes-type_name) · [`type_of_row`](#cc_engine-commands-pipes-type_of_row) · [`default_material`](#cc_engine-commands-pipes-default_material) · [`series_type`](#cc_engine-commands-pipes-series_type) · [`type_derived`](#cc_engine-commands-pipes-type_derived) · [`pipe_patch`](#cc_engine-commands-pipes-pipe_patch) · [`check_size`](#cc_engine-commands-pipes-check_size) · [`PipeCatalog`](#cc_engine-commands-pipes-pipecatalog) · [`PipeSeriesList`](#cc_engine-commands-pipes-pipeserieslist) · [`PipeSeriesGet`](#cc_engine-commands-pipes-pipeseriesget) · [`SeriesClash`](#cc_engine-commands-pipes-seriesclash) · [`PipeSeriesImport`](#cc_engine-commands-pipes-pipeseriesimport) · [`PipeSeriesExport`](#cc_engine-commands-pipes-pipeseriesexport) · [`PipeSeriesDelete`](#cc_engine-commands-pipes-pipeseriesdelete) · [`PipeTypeCreate`](#cc_engine-commands-pipes-pipetypecreate)

<a id="cc_engine-commands-pipes-found"></a>

### enum `Found`

```rust
pub(crate) enum Found
```

How `series_type` found a pipe type.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Existing`

  A type of that series and size.

- `Linked`

  A free pipe type of that name, now a size of the series.

- `Created`

  A new type.


<a id="cc_engine-commands-pipes-type_name"></a>

### fn `type_name`

```rust
pub(crate) fn type_name(series: &PipeSeries, size: &str) -> String
```

The name of the type of row `size` of `series`: `"{name} {size}"`.

<a id="cc_engine-commands-pipes-type_of_row"></a>

### fn `type_of_row`

```rust
pub(crate) fn type_of_row(p: &Project, sid: PipeSeriesId, size: &str) -> Option<ElementTypeId>
```

The project's pipe type of series `sid` and row `size`.

<a id="cc_engine-commands-pipes-default_material"></a>

### fn `default_material`

```rust
pub(crate) fn default_material(p: &Project, sid: PipeSeriesId) -> String
```

The material a new type of series `sid` gets: another type's of that
series, else any pipe type's, else the project's first material.

<a id="cc_engine-commands-pipes-series_type"></a>

### fn `series_type`

```rust
pub(crate) fn series_type(e: &mut EditCtx, sid: PipeSeriesId, size: &str, material: Option<String>) -> Option<(ElementTypeId, Found)>
```

The pipe type of row `size` of series `sid`: the project's type of that
row; else a free pipe type named `"{series} {size}"`, which becomes that
row; else a new type of that name in `material` (default
`default_material`). The diameter follows the row when the edit
finishes. `None` when the series or the row is missing.

<a id="cc_engine-commands-pipes-type_derived"></a>

### fn `type_derived`

```rust
pub(crate) fn type_derived(p: &Project, t: &ElementType, out: &mut serde_json::Map<String, Value>)
```

What `element_get` and `type_get` add for a pipe type: its
`inside_diameter` and `wall` (m; null when unknown), and the code of its
series and its size (null for a free type).

<a id="cc_engine-commands-pipes-pipe_patch"></a>

### fn `pipe_patch`

```rust
pub(crate) fn pipe_patch(p: &Project, data: &TypeData, patch: Value) -> Result<Value>
```

A pipe type's params patch with its `series` (a code, name or id, as
`type_get` shows it; null for a free type) turned into the series' id;
a type with no series loses its size.

<a id="cc_engine-commands-pipes-check_size"></a>

### fn `check_size`

```rust
pub(crate) fn check_size(p: &Project, data: &TypeData) -> Result<()>
```

Refuse a pipe type whose series has no row of its size.

<a id="cc_engine-commands-pipes-pipecatalog"></a>

### struct `PipeCatalog`

```rust
pub struct PipeCatalog
```

The built-in pipe series (Brazilian, European and US product lines):
each one's `code`, translated `name`, `region`, `material`, `use`
(supply, drain or any), `joint`, `pressure`, `standard`, its `sizes`
(labels) and its number of `fittings`. With `series`, that series alone,
with its `pipes` and `fittings` rows in millimeters.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `series: Option<String>`

  A built-in series' code (ignoring case): list its rows.


<a id="cc_engine-commands-pipes-pipeserieslist"></a>

### struct `PipeSeriesList`

```rust
pub struct PipeSeriesList
```

The project's pipe series: id, code, name, standard, material, use,
joint, pressure, the size labels, the number of fittings and the pipe
types that are sizes of it.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="cc_engine-commands-pipes-pipeseriesget"></a>

### struct `PipeSeriesGet`

```rust
pub struct PipeSeriesGet
```

One pipe series of the project in the file form (lengths in
millimeters: `pipes` with `de`, `e`, `di`; `fittings` with their
sockets and laying lengths), plus its `id` and the pipe `types` that are
sizes of it.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `series: Ref`

  The series' id, code or name.


<a id="cc_engine-commands-pipes-seriesclash"></a>

### enum `SeriesClash`

```rust
pub enum SeriesClash
```

What to do with an imported series whose code the project already has.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`, `Deserialize`, `Serialize`, `JsonSchema`

**Variants**

- `Skip`

  Keep the project's series (types are still made from it).

- `Replace`

  Put the imported rows in place of the project's, keeping its id: its
  types follow their rows (a type whose size is gone becomes free).

- `Rename`

  Import it under the code with a number (`-2`, `-3`…).


<a id="cc_engine-commands-pipes-pipeseriesimport"></a>

### struct `PipeSeriesImport`

```rust
pub struct PipeSeriesImport
```

Import a pipe series into the project: a built-in one by `code` (see
`pipe_catalog`), or a series file (JSON, millimeters, the format
`pipe_series_export` writes) by `path` or `text`. With `sizes`, also
make the pipe types of those sizes, named `"{series} {size}"`: a type of
that row is reused, and a free pipe type of that name becomes the row.
One undo step; returns the `series` id and the types `created` and
`linked`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `code: Option<String>`

  A built-in series' code (or give `path` or `text`).

- `path: Option<PathBuf>`

  Path of a series file.

- `text: Option<String>`

  A series file's text.

- `on_clash: SeriesClash`

  When the project has a series of the same code: `skip` (default),
  `replace` or `rename`.

- `sizes: Option<Vec<String>>`

  Sizes to make pipe types of: labels of the series' rows, or `["all"]`
  (default: none).


<a id="cc_engine-commands-pipes-pipeseriesexport"></a>

### struct `PipeSeriesExport`

```rust
pub struct PipeSeriesExport
```

Write a project pipe series as a series file (JSON, millimeters): to
`path` when given; the `text` is returned either way.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `series: Ref`

  The series' id, code or name.

- `path: Option<PathBuf>`

  Path of the file to write.


<a id="cc_engine-commands-pipes-pipeseriesdelete"></a>

### struct `PipeSeriesDelete`

```rust
pub struct PipeSeriesDelete
```

Delete a pipe series from the project. Refused while pipe types are
sizes of it, unless `detach`: they then become free types keeping their
outside and inside diameters. One undo step.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `series: Ref`

  The series' id, code or name.

- `detach: bool`

  Turn the pipe types of the series into free types instead of refusing.


<a id="cc_engine-commands-pipes-pipetypecreate"></a>

### struct `PipeTypeCreate`

```rust
pub struct PipeTypeCreate
```

Make a pipe type that is a size of a pipe series: `series` is a project
series (id, code or name) or a built-in code, which is then imported in
the same undo step. The type is named `name` (default `"{series}
{size}"`, numbered when taken) and its outside diameter is the row's.
Returns the type's `id` and the `series` id.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `series: Ref`

  A project series' id, code or name, or a built-in series' code.

- `size: String`

  The size: a row's label (`25 mm`, `DN 100`, `d63`, `3/4"`…).

- `name: Option<String>`

  The type's name (default: the series' name and the size).

- `material: Option<Ref>`

  Material name or index (default: another pipe type's).


<a id="mod-cc_engine-commands-plugin_data"></a>

## `cc_engine::commands::plugin_data`

<sub>`crates/cc_engine/src/commands/plugin_data.rs`</sub>

Data plugins keep in the project, per element and per project, namespaced
by plugin id (see `cc_core::plugin_data`).

**Items:** [`PluginDataGet`](#cc_engine-commands-plugin_data-plugindataget) · [`PluginDataSet`](#cc_engine-commands-plugin_data-plugindataset) · [`PluginDataList`](#cc_engine-commands-plugin_data-plugindatalist)

<a id="cc_engine-commands-plugin_data-plugindataget"></a>

### struct `PluginDataGet`

```rust
pub struct PluginDataGet
```

The JSON value a plugin keeps on an element or on the project, or `null`
when it keeps none.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `plugin: String`

  Plugin id (lowercase letters, digits and single underscores, starting with a letter; at most 32).

- `element: Option<u64>`

  Element id (default: the project's own data).


<a id="cc_engine-commands-plugin_data-plugindataset"></a>

### struct `PluginDataSet`

```rust
pub struct PluginDataSet
```

Keep a JSON value for a plugin on an element or on the project, replacing
what that plugin kept there (`data: null` removes it). Saved in the
project file; one undo step.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `plugin: String`

  Plugin id (lowercase letters, digits and single underscores, starting with a letter; at most 32).

- `element: Option<u64>`

  Element id (default: the project's own data).

- `data: Value`

  The value to keep (any JSON, at most 256 KiB as compact JSON text and nested at most 64 deep); `null` removes the plugin's data.


<a id="cc_engine-commands-plugin_data-plugindatalist"></a>

### struct `PluginDataList`

```rust
pub struct PluginDataList
```

Where a plugin keeps data: whether the project has some (`project`) and
the ids of the elements that do (`elements`, ascending).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `plugin: String`

  Plugin id (lowercase letters, digits and single underscores, starting with a letter; at most 32).


<a id="mod-cc_engine-commands-profiles"></a>

## `cc_engine::commands::profiles`

<sub>`crates/cc_engine/src/commands/profiles.rs`</sub>

Structural profiles (see `cc_core::structural_profile`): the named
cross-sections column and beam types are drawn and built with. A profile
is a standard parametric shape (`i`, `channel`, `rect_tube`, `rect`…) of
a material (`steel`, `cold_formed`, `timber`, `concrete`) or a sketch
whose points are expressions over its own parameters. Profiles are
project settings: each command changes them in one undo step, and the
types using a changed profile follow it (their width and height become
its bounding box).

**Items:** [`TypeSectionInfo`](#cc_engine-commands-profiles-typesectioninfo) · [`section`](#cc_engine-commands-profiles-section) · [`ProfilesList`](#cc_engine-commands-profiles-profileslist) · [`ProfileGet`](#cc_engine-commands-profiles-profileget) · [`SketchParamArg`](#cc_engine-commands-profiles-sketchparamarg) · [`ProfileCreate`](#cc_engine-commands-profiles-profilecreate) · [`ProfileSet`](#cc_engine-commands-profiles-profileset) · [`ProfileDuplicate`](#cc_engine-commands-profiles-profileduplicate) · [`ProfileDelete`](#cc_engine-commands-profiles-profiledelete) · [`ProfileCatalog`](#cc_engine-commands-profiles-profilecatalog) · [`ProfileImport`](#cc_engine-commands-profiles-profileimport) · [`ProfileTypeCreate`](#cc_engine-commands-profiles-profiletypecreate)

<a id="cc_engine-commands-profiles-typesectioninfo"></a>

### struct `TypeSectionInfo`

```rust
pub(crate) struct TypeSectionInfo
```

The section of a column or beam type as element and analytical queries show it.

**Fields**

- `profile: Option<String>`

  The profile's name; `None` for a type drawn from its own section.

- `properties: cc_core::section_props::SectionProperties`

  Properties with the density of the type's material.

- `has_density: bool`

  Whether the type's material has a usable density (else `linear_mass` is 0).


<a id="cc_engine-commands-profiles-section"></a>

### fn `section`

```rust
pub(crate) fn section(p: &Project, data: &TypeData) -> Option<TypeSectionInfo>
```

The section of a column or beam type: its profile's (turned and mirrored),
or its own legacy section's when it has none.

<a id="cc_engine-commands-profiles-profileslist"></a>

### struct `ProfilesList`

```rust
pub struct ProfilesList
```

The project's structural profiles, optionally of one material or shape:
id, name, material, shape, area (m²), mass per meter in steel (kg/m) and
the number of column and beam types using each.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `material: Option<String>`

  Only profiles of this material: `steel`, `cold_formed`, `timber` or `concrete`.

- `shape: Option<String>`

  Only profiles of this shape code (`i`, `channel`, `rect`, `sketch`…).


<a id="cc_engine-commands-profiles-profileget"></a>

### struct `ProfileGet`

```rust
pub struct ProfileGet
```

One structural profile: its material, shape and parameters (and the
sketch of a sketched one), the outline (outer loop counter-clockwise,
holes clockwise, meters, centered on its bounding box), its section
properties (SI units; mass per length with the usual density of its
material), its catalog entry and the names of the types using it.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `profile: Ref`

  Profile id or name.


<a id="cc_engine-commands-profiles-sketchparamarg"></a>

### struct `SketchParamArg`

```rust
pub struct SketchParamArg
```

A numeric parameter of a sketched profile.

**Traits:** `Debug`, `Clone`, `Deserialize`, `Serialize`, `JsonSchema`

**Fields**

- `name: String`

  Name used in the points' expressions.

- `value: f64`

  Value, meters.


<a id="cc_engine-commands-profiles-profilecreate"></a>

### struct `ProfileCreate`

```rust
pub struct ProfileCreate
```

Create a structural profile: a standard shape of a material (its default
dimensions, changed by `params`), or a sketch drawn with `curves` (and
`openings`), whose points keep the drawn coordinates and which declares
`sketch_params`. Without a name it gets one from its shape and size.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: Option<String>`

  Name (unique, ignoring case; default: from the shape and its size).

- `material: String`

  Material: `steel`, `cold_formed`, `timber` or `concrete`.

- `shape: Option<String>`

  Shape code: `i`, `i_asym`, `channel`, `t`, `angle`, `cold_u`,
  `cold_lipped_u`, `cold_z`, `cold_hat`, `rect_tube`, `round_tube`,
  `rect`, `round`, `concrete_t`, `concrete_l`, `annular_sector` (the piece of a ring between
  `r_in` and `r_out` turning by `sweep` degrees) or `sketch` (the default with `curves`;
  required without them).

- `params: Option<BTreeMap<String, f64>>`

  Parameter values by name, meters (degrees for `angle`), over the
  shape's defaults; see `profile_get` `params` for the names.

- `curves: Option<Vec<CurveArg>>`

  The closed outline of a sketched profile, in meters.

- `openings: Option<Vec<Vec<CurveArg>>>`

  The openings of a sketched profile: each a closed loop of curves inside the outline.

- `sketch_params: Option<Vec<SketchParamArg>>`

  Numeric parameters a sketched profile declares (lengths).


<a id="cc_engine-commands-profiles-profileset"></a>

### struct `ProfileSet`

```rust
pub struct ProfileSet
```

Change a structural profile: its name, material, parameter values or,
for a sketched one, its sketch (a merge patch over the `sketch` that
`profile_get` shows: `params`, `outline` and `openings`). A change that
leaves no valid outline is refused. The column and beam types using it
follow; a profile whose size or material changes is no longer its
catalog entry.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `profile: Ref`

  Profile id or name.

- `name: Option<String>`

  New name (unique, ignoring case).

- `material: Option<String>`

  New material: `steel`, `cold_formed`, `timber` or `concrete`.

- `params: Option<BTreeMap<String, f64>>`

  Parameter values by name, meters (degrees for `angle`).

- `sketch: Option<Value>`

  Merge patch over a sketched profile's sketch.


<a id="cc_engine-commands-profiles-profileduplicate"></a>

### struct `ProfileDuplicate`

```rust
pub struct ProfileDuplicate
```

Copy a structural profile under a new name (default: the name with a number).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `profile: Ref`

  Profile id or name.

- `name: Option<String>`

  Name of the copy (unique, ignoring case).


<a id="cc_engine-commands-profiles-profiledelete"></a>

### struct `ProfileDelete`

```rust
pub struct ProfileDelete
```

Delete a structural profile. Refused while column or beam types use it,
unless `replace_with` names the profile they take instead, in the same
undo step.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `profile: Ref`

  Profile id or name.

- `replace_with: Option<Ref>`

  The profile (id or name) the types using it take instead.


<a id="cc_engine-commands-profiles-profilecatalog"></a>

### struct `ProfileCatalog`

```rust
pub struct ProfileCatalog
```

The built-in profile catalogs (standard steel, cold-formed, timber and
hollow sections). Without `series`: each series' `code`, `name`,
`material`, `shape` and row `count`. With it: the series' `code`,
`name` and `rows`, each a `designation`, the `name` an imported profile
gets and its `params` (meters; degrees for `angle`). Catalogs are not
part of the project; `profile_import` copies rows in.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `series: Option<String>`

  Series code (`W`, `HP`, `IPE`, `HEA`, `HEB`, `NBR6355-Ue`, `SHS`…; ignoring case).

- `search: Option<String>`

  Only rows whose designation contains this text (ignoring case).


<a id="cc_engine-commands-profiles-profileimport"></a>

### struct `ProfileImport`

```rust
pub struct ProfileImport
```

Copy rows of a built-in catalog series into the project as profiles that
remember their catalog entry, in one undo step (none when nothing is
imported). A row whose profile name is taken keeps the existing profile
(`on_clash: "keep"`, the default) or comes in under a free name
(`"rename"`). Returns the `imported` profiles (`id`, `name`), the names
`kept` and the designations the series does not have (`unknown`).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `series: String`

  Series code (see `profile_catalog`).

- `designations: Vec<String>`

  Designations to import, as `profile_catalog` lists them (ignoring case).

- `on_clash: Option<String>`

  `keep` (default) or `rename`.


<a id="cc_engine-commands-profiles-profiletypecreate"></a>

### struct `ProfileTypeCreate`

```rust
pub struct ProfileTypeCreate
```

Make a column or beam type of a structural profile: a copy of the
category's first type given the profile, its width and height becoming
the profile's bounding box. Returns its `id` and `name`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `profile: Ref`

  Profile id or name.

- `category: String`

  `column` or `beam`.

- `name: Option<String>`

  Type name (unique in its category; default: the profile's name, made unique).

- `material: Option<String>`

  Material name (default: the first project material of the profile's
  class, metal, wood or concrete; else the template's concrete).


<a id="mod-cc_engine-commands-project"></a>

## `cc_engine::commands::project`

<sub>`crates/cc_engine/src/commands/project.rs`</sub>

The session's project: new, open, save, information, undo, units, language.

**Items:** [`ProjectNew`](#cc_engine-commands-project-projectnew) · [`ProjectOpen`](#cc_engine-commands-project-projectopen) · [`ProjectSave`](#cc_engine-commands-project-projectsave) · [`ProjectInfoGet`](#cc_engine-commands-project-projectinfoget) · [`ProjectInfoSet`](#cc_engine-commands-project-projectinfoset) · [`Undo`](#cc_engine-commands-project-undo) · [`Redo`](#cc_engine-commands-project-redo) · [`UnitsGet`](#cc_engine-commands-project-unitsget) · [`UnitsSet`](#cc_engine-commands-project-unitsset) · [`LanguageSet`](#cc_engine-commands-project-languageset)

<a id="cc_engine-commands-project-projectnew"></a>

### struct `ProjectNew`

```rust
pub struct ProjectNew
```

Start a new project from a template (unsaved changes are discarded).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `template: Option<String>`

  The template: `metric` (the default; meters, metric sizes) or
  `imperial` (feet and inches, round imperial sizes).

- `file: Option<PathBuf>`

  Instead of `template`: the path of a template file (.cctpl, see `project_template_save`) or of a
  project to start from. The new project has no file yet; that one is left as it is.


<a id="cc_engine-commands-project-projectopen"></a>

### struct `ProjectOpen`

```rust
pub struct ProjectOpen
```

Open a ConstructCraft project (.ccad), replacing the session's project.
Damaged files are repaired and the number of repairs reported. Fonts the
project uses that this computer lacks are listed in `missing_fonts`:
their texts are drawn in Inter, and the file keeps their names.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `path: PathBuf`

  Path of the .ccad file.


<a id="cc_engine-commands-project-projectsave"></a>

### struct `ProjectSave`

```rust
pub struct ProjectSave
```

Save the project to its file, or to `path` (which becomes its file).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `path: Option<PathBuf>`

  Where to save; required when the project has no file yet.


<a id="cc_engine-commands-project-projectinfoget"></a>

### struct `ProjectInfoGet`

```rust
pub struct ProjectInfoGet
```

Project information, file, unsaved state and counts.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

<a id="cc_engine-commands-project-projectinfoset"></a>

### struct `ProjectInfoSet`

```rust
pub struct ProjectInfoSet
```

Change the project information (title block fields).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `name: Option<String>`

  Project name.

- `number: Option<String>`

  Project number.

- `client: Option<String>`

  Client name.

- `address: Option<String>`

  Project address.

- `author: Option<String>`

  Author of the drawings.

- `fields: Option<serde_json::Map<String, Value>>`

  Project fields by name: a text sets the field (adding it; a new name holds no braces and at most 192 bytes), `null` removes it.


<a id="cc_engine-commands-project-undo"></a>

### struct `Undo`

```rust
pub struct Undo
```

Undo the last edit.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `step: Option<u64>`

  Undo only if the last edit is this one: the `undo_step` a `macro_run`
  returned. Refused when something else changed the model since, so an
  agent never undoes the work of the user or of another agent.


<a id="cc_engine-commands-project-redo"></a>

### struct `Redo`

```rust
pub struct Redo
```

Redo the last undone edit.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

<a id="cc_engine-commands-project-unitsget"></a>

### struct `UnitsGet`

```rust
pub struct UnitsGet
```

The project units (length, area, volume, angle, slope, currency, number format).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

<a id="cc_engine-commands-project-unitsset"></a>

### struct `UnitsSet`

```rust
pub struct UnitsSet
```

Change the project units: `values` is merged into the object `units_get`
returns (only the fields given change), after `preset` when given.
Length units are `Millimeter`, `Centimeter`, `Meter`, `Foot`, `Inch`,
`FeetInches` (`12'-6 1/2"`) and `FractionalInch`; for the last two,
`decimals` is the precision, 1/2^decimals of an inch, and
`suppress_zero_feet` writes feet and inches under a foot without the
feet (`5"` instead of `0'-5"`).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `values: Value`

  Fields to change, shaped like the result of `units_get`.

- `preset: Option<String>`

  Start from `metric` (the defaults) or `imperial` (feet and inches to 1/16", square and cubic feet).


<a id="cc_engine-commands-project-languageset"></a>

### struct `LanguageSet`

```rust
pub struct LanguageSet
```

Language of default names, messages and sheet labels (`en`, `pt-BR`, `es`, `fr`, `de`, `it`, `lo`, `pl`, `uk-UA`, `ru`, `zh-TW`, `zh-CN` or `ja`).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `language: String`

  Language code: `en`, `pt-BR`, `es`, `fr`, `de`, `it`, `lo`, `pl`, `uk-UA`, `ru`, `zh-TW`, `zh-CN` or `ja`.


<a id="mod-cc_engine-commands-project_template"></a>

## `cc_engine::commands::project_template`

<sub>`crates/cc_engine/src/commands/project_template.rs`</sub>

Project templates of the user (issue #633): a project's setup kept in a
file of its own (`.cctpl`, the project format) that new projects start
from. Starting one never opens the file itself, so saving the new project
cannot overwrite it.

**Items:** [`EXTENSION`](#cc_engine-commands-project_template-extension) · [`template_of`](#cc_engine-commands-project_template-template_of) · [`project_from_template`](#cc_engine-commands-project_template-project_from_template) · [`templates_in`](#cc_engine-commands-project_template-templates_in) · [`ProjectTemplateSave`](#cc_engine-commands-project_template-projecttemplatesave)

<a id="cc_engine-commands-project_template-extension"></a>

### const `EXTENSION`

```rust
pub const EXTENSION: &str
```

The extension of template files.

<a id="cc_engine-commands-project_template-template_of"></a>

### fn `template_of`

```rust
pub fn template_of(project: &Project, elements: bool) -> Project
```

The template `project` makes: its setup (units, levels, materials, types,
views, sheets, styles), without its name, number, client, address and
place, and without the model's elements unless `elements`.

<a id="cc_engine-commands-project_template-project_from_template"></a>

### fn `project_from_template`

```rust
pub fn project_from_template(path: &Path) -> Result<(Project, usize)>
```

A new project from the template file `path` (a project file does too):
with ids of its own, so it is another project for the programs it is
exported to, and the number of repairs the file needed.

<a id="cc_engine-commands-project_template-templates_in"></a>

### fn `templates_in`

```rust
pub fn templates_in(folder: &Path) -> Vec<PathBuf>
```

The template files of `folder`, by name; empty when it cannot be read.

<a id="cc_engine-commands-project_template-projecttemplatesave"></a>

### struct `ProjectTemplateSave`

```rust
pub struct ProjectTemplateSave
```

Save the project's setup as a template for new projects (`project_new`
with `file`): its units, levels, materials, types, views and view
templates, schedules, sheets and title blocks, styles, filters, phases
and author; not its name, number, client, address or place, nor the
model's elements. The open project, its file and its unsaved changes
stay as they are.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `path: PathBuf`

  Path of the template file to write (.cctpl; the extension is added when there is none).

- `elements: bool`

  Keep the model's elements too: grids, a base building (default: only the setup).


<a id="mod-cc_engine-commands-property_line"></a>

## `cc_engine::commands::property_line`

<sub>`crates/cc_engine/src/commands/property_line.rs`</sub>

Property lines: the boundaries of lots on the site, sketched or entered
as a table of courses (see `cc_core::property_line`).

**Items:** [`BearingArg`](#cc_engine-commands-property_line-bearingarg) · [`TurnArg`](#cc_engine-commands-property_line-turnarg) · [`CourseArg`](#cc_engine-commands-property_line-coursearg) · [`PropertyLineCreate`](#cc_engine-commands-property_line-propertylinecreate) · [`PropertyLineTypeCreate`](#cc_engine-commands-property_line-propertylinetypecreate) · [`PropertyLineSet`](#cc_engine-commands-property_line-propertylineset) · [`PropertyLineGet`](#cc_engine-commands-property_line-propertylineget) · [`report`](#cc_engine-commands-property_line-report)

<a id="cc_engine-commands-property_line-bearingarg"></a>

### enum `BearingArg`

```rust
pub enum BearingArg
```

A bearing: a quadrant bearing or an azimuth.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Clone`, `PartialEq`

**Variants**

- `Azimuth(f64)`

  Azimuth in degrees, clockwise from north.

- `Text(String)`

  A quadrant bearing (`N 45°30'00" E`, `S 12 15 30 W`, `N45.5E`) or an
  azimuth as text (`225°30'`).


<a id="cc_engine-commands-property_line-turnarg"></a>

### enum `TurnArg`

```rust
pub enum TurnArg
```

Which way a curve turns, seen travelling along the line.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`

**Variants**

- `Left`

  Counter-clockwise.

- `Right`

  Clockwise.


<a id="cc_engine-commands-property_line-coursearg"></a>

### struct `CourseArg`

```rust
pub struct CourseArg
```

A course of a traverse: a distance on a bearing, straight or curved.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Clone`, `PartialEq`

**Fields**

- `distance: f64`

  Length of the course, meters; of its chord, for a curve.

- `bearing: BearingArg`

  Bearing from true north (Site Location; the project's north without
  a site): a quadrant bearing such as `"N 45°30'00\" E"`, `"S 12 15 30 W"`
  or `"N45.5E"`, or an azimuth in degrees clockwise from north (`45.5`,
  `"225°30'"`). For a curve, the bearing of its chord.

- `radius: Option<f64>`

  Radius of a curve, meters (the shorter arc between the course's
  ends, at least half the distance); none for a straight course.

- `turn: Option<TurnArg>`

  The way a curve turns, seen along the line: `left` or `right` (default).

- `long: Option<bool>`

  A curve longer than a half circle: the longer of the two arcs of
  `radius` between the course's ends (default false, the shorter).

- `azimuth: Option<f64>`

  Given back by `property_line_get` (azimuth in degrees); ignored here,
  `bearing` gives the direction, so a course read can be sent back.

- `length: Option<f64>`

  Given back by `property_line_get` (length along a curve, meters);
  ignored here, `distance` is the chord.


<a id="cc_engine-commands-property_line-propertylinecreate"></a>

### struct `PropertyLineCreate`

```rust
pub struct PropertyLineCreate
```

Create a property line, the boundary of a lot on the site: either drawn
with `curves` (lines and arcs chained end to end, open or closed), or
entered as a table of `courses` from `start`, each a distance on a
bearing measured from true north (as Site Location sets it; the
project's north without a site), a curve by its chord's bearing and
distance, its radius and turn. The line keeps its place in plan. A
traverse is kept as entered: when its end does not come back to its
start the answer's `property_line.misclosure` gives the gap (distance,
bearing from the end back to the start, precision 1:N) and plans draw
it open; it is closed, with an area, when the gap is at most 0.01 m.
Plans of its level draw it in a dash-dot-dot line with each segment's
bearing and distance. A project without a property line type gets one.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `curves: Option<Vec<CurveArg>>`

  The line drawn with curves (lines and arcs; rectangles and polygons as lines); or `courses`.

- `start: Option<Point>`

  Where the first course starts `[x, y]` (default `[0, 0]`).

- `courses: Option<Vec<CourseArg>>`

  The table of courses, in order; or `curves`.

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `labels: Option<bool>`

  Write each segment's bearing and distance along it in plans (default true).


<a id="cc_engine-commands-property_line-propertylinetypecreate"></a>

### struct `PropertyLineTypeCreate`

```rust
pub struct PropertyLineTypeCreate
```

Create a property line type (they have no parameters; the type groups
lines in schedules). `property_line_create` makes one when the project
has none.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: Option<String>`

  Type name (default: the template's property line name).


<a id="cc_engine-commands-property_line-propertylineset"></a>

### struct `PropertyLineSet`

```rust
pub struct PropertyLineSet
```

Change a property line: redraw it with `curves`, or enter its table of
`courses` again (from `start`, else from its current start); `start`
alone moves it; `labels` shows or hides its bearings and distances in
plans. One undo step. The answer is the line as `property_line_get` reads it.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `id: u64`

  Property line element id.

- `curves: Option<Vec<CurveArg>>`

  The line drawn with curves (lines and arcs); or `courses`.

- `start: Option<Point>`

  New start `[x, y]`: of the courses given, or where the line moves.

- `courses: Option<Vec<CourseArg>>`

  The table of courses, replacing the line's segments.

- `labels: Option<bool>`

  Write each segment's bearing and distance along it in plans.


<a id="cc_engine-commands-property_line-propertylineget"></a>

### struct `PropertyLineGet`

```rust
pub struct PropertyLineGet
```

Read a property line as a surveyor's table: its `start`, each course
(`distance` and `bearing` of the chord, `azimuth` in degrees, `length`
along it, a curve's `radius` and `turn`), the bearings from `true_north`
(degrees counter-clockwise from the project's north); whether it is
`closed`, its `area` (closed only), `perimeter`, and `misclosure`: the
gap from its end back to its start (`distance`, `bearing`, `azimuth`,
`precision` as perimeter over the gap, 1:N).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `id: u64`

  Property line element id.


<a id="cc_engine-commands-property_line-report"></a>

### fn `report`

```rust
pub(crate) fn report(p: &Project, line: &PropertyLine) -> Value
```

The figures of a property line, as `property_line_get` and `element_get`
(`derived.property_line`) give them.

<a id="mod-cc_engine-commands-query"></a>

## `cc_engine::commands::query`

<sub>`crates/cc_engine/src/commands/query.rs`</sub>

Reading the model: categories, levels, types, elements, views, materials, schedules.

**Items:** [`snake`](#cc_engine-commands-query-snake) · [`view_category`](#cc_engine-commands-query-view_category) · [`CategoriesList`](#cc_engine-commands-query-categorieslist) · [`LevelsList`](#cc_engine-commands-query-levelslist) · [`TypesList`](#cc_engine-commands-query-typeslist) · [`type_json`](#cc_engine-commands-query-type_json) · [`TypeGet`](#cc_engine-commands-query-typeget) · [`ElementsList`](#cc_engine-commands-query-elementslist) · [`element_json`](#cc_engine-commands-query-element_json) · [`ElementGet`](#cc_engine-commands-query-elementget) · [`view_json`](#cc_engine-commands-query-view_json) · [`ViewsList`](#cc_engine-commands-query-viewslist) · [`ViewGet`](#cc_engine-commands-query-viewget) · [`MaterialsList`](#cc_engine-commands-query-materialslist) · [`MaterialGet`](#cc_engine-commands-query-materialget) · [`ScheduleTable`](#cc_engine-commands-query-scheduletable) · [`GroupsList`](#cc_engine-commands-query-groupslist) · [`Measure`](#cc_engine-commands-query-measure)

<a id="cc_engine-commands-query-snake"></a>

### fn `snake`

```rust
pub(crate) fn snake(name: &str) -> String
```

`FloorPlan` → `floor_plan`.

<a id="cc_engine-commands-query-view_category"></a>

### fn `view_category`

```rust
pub(crate) fn view_category(name: &str) -> Result<ViewCategory>
```

<a id="cc_engine-commands-query-categorieslist"></a>

### struct `CategoriesList`

```rust
pub struct CategoriesList
```

Element categories with their display names and how many elements and types each has.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

<a id="cc_engine-commands-query-levelslist"></a>

### struct `LevelsList`

```rust
pub struct LevelsList
```

Levels from the lowest, with their elevations (meters).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

<a id="cc_engine-commands-query-typeslist"></a>

### struct `TypesList`

```rust
pub struct TypesList
```

Types, optionally of one category.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `category: Option<String>`

  Category name (`wall`, `door`, `component`…).


<a id="cc_engine-commands-query-type_json"></a>

### fn `type_json`

```rust
pub(crate) fn type_json(s: &Session, id: cc_core::ElementTypeId) -> Option<Value>
```

<a id="cc_engine-commands-query-typeget"></a>

### struct `TypeGet`

```rust
pub struct TypeGet
```

A type with all its parameters (`params`, editable with `type_set`) and identity data (`info`).
A title block's pictures show as `format`, `width`, `height` (pixels) and `bytes`, not their
bytes; `component_sheet_piece_set` replaces them.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  Type id or name.


<a id="cc_engine-commands-query-elementslist"></a>

### struct `ElementsList`

```rust
pub struct ElementsList
```

Elements, optionally of one category, level and/or type, or only those
shown in a view (all the instances of a type visible in it, for example),
with a short summary each.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `category: Option<String>`

  Category name (`wall`, `door`, `component`…); see `categories_list`.

- `level: Option<Ref>`

  Level id or name.

- `type_ref: Option<Ref>`

  Type id or name: only its instances.

- `view: Option<Ref>`

  View id or name: only the elements the view shows.


<a id="cc_engine-commands-query-element_json"></a>

### fn `element_json`

```rust
pub(crate) fn element_json(s: &mut Session, id: ElementId) -> Option<Value>
```

<a id="cc_engine-commands-query-elementget"></a>

### struct `ElementGet`

```rust
pub struct ElementGet
```

An element with all its parameters (`params`, editable with `element_set`) and derived values
(length, height, thickness, volume, room area and perimeter; for beams the length after joins
and what each end is framed into; for columns and beams the `section`: profile name, area,
mass per length with the material's density (null without one), `ix`, `iy`, `wx`, `wy`).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Element id.


<a id="cc_engine-commands-query-view_json"></a>

### fn `view_json`

```rust
pub(crate) fn view_json(s: &Session, id: ViewId) -> Option<Value>
```

<a id="cc_engine-commands-query-viewslist"></a>

### struct `ViewsList`

```rust
pub struct ViewsList
```

Views (plans, ceiling plans, elevations, sections, 3D, legends, drafting views, schedules, sheets),
optionally of one category.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `category: Option<String>`

  `floor_plan`, `ceiling_plan`, `three_d`, `elevation`, `section`, `legend`, `drafting`, `schedule`,
  `diagram` or `sheet`.


<a id="cc_engine-commands-query-viewget"></a>

### struct `ViewGet`

```rust
pub struct ViewGet
```

A view with all its parameters (`params`, editable with `view_set`), its
`scale` denominator and `scale_text`, the scale as the project writes it
(`1:50`, or `1/4" = 1'-0"` in imperial projects), and its `sun`: null,
or the settings `view_set` takes plus `derived` (azimuth and altitude,
`above_horizon`, the current frame's `date` and `time`, `sunrise` and
`sunset`, the number of `frames`, `site_known` and whether it is the
`conventional` sun), and its `shading` (`ambient` and `shadow`, null for
views that take no sun).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `view: Ref`

  View id or name.


<a id="cc_engine-commands-query-materialslist"></a>

### struct `MaterialsList`

```rust
pub struct MaterialsList
```

Materials with their colors and how many types use each.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

<a id="cc_engine-commands-query-materialget"></a>

### struct `MaterialGet`

```rust
pub struct MaterialGet
```

A material with all its fields (editable with `material_set`).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `material: Ref`

  Material name (or index in `materials_list`).


<a id="cc_engine-commands-query-scheduletable"></a>

### struct `ScheduleTable`

```rust
pub struct ScheduleTable
```

The table of a schedule view: headers, one row per element (with its id) and totals,
formatted with the project units.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `view: Ref`

  Schedule view id or name.


<a id="cc_engine-commands-query-groupslist"></a>

### struct `GroupsList`

```rust
pub struct GroupsList
```

The project's groups, by name: id, name, members, the group each was
placed from (`source`, or null) and its base point (`base`, the low
corner of its members' plan extents, where `group_place` puts `position`).

**Traits:** `Debug`, `Default`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

<a id="cc_engine-commands-query-measure"></a>

### struct `Measure`

```rust
pub struct Measure
```

Measure between two points of a view (meters on its plane: plan
coordinates in plans): the distance, its horizontal and vertical parts
and its angle. When both points lie on lines (`line_a`, `line_b`, each two
points) that are parallel, the distance between the lines is given too.
Nothing is created.

**Traits:** `Debug`, `Default`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `a: [f64; 2]`

  First point `[x, y]`.

- `b: [f64; 2]`

  Second point `[x, y]`.

- `line_a: Option<[[f64; 2]; 2]>`

  The line the first point was taken on, as two points.

- `line_b: Option<[[f64; 2]; 2]>`

  The line the second point was taken on, as two points.


<a id="mod-cc_engine-commands-ramp"></a>

## `cc_engine::commands::ramp`

<sub>`crates/cc_engine/src/commands/ramp.rs`</sub>

Ramps: creating them in any shape and checking them against the
accessibility rules of their type.

**Items:** [`SHAPES`](#cc_engine-commands-ramp-shapes) · [`RampCreate`](#cc_engine-commands-ramp-rampcreate) · [`new_ramp_type`](#cc_engine-commands-ramp-new_ramp_type) · [`RampCheck`](#cc_engine-commands-ramp-rampcheck) · [`issue_text`](#cc_engine-commands-ramp-issue_text) · [`RampTypeCreate`](#cc_engine-commands-ramp-ramptypecreate)

<a id="cc_engine-commands-ramp-shapes"></a>

### const `SHAPES`

```rust
pub const SHAPES: [(&str, RampShape); 4]
```

Names of the ramp shapes in commands.

<a id="cc_engine-commands-ramp-rampcreate"></a>

### struct `RampCreate`

```rust
pub struct RampCreate
```

Create a ramp starting at `start` (the middle of its foot) and rising
along `direction` up to the level above (or `height`). Flights follow the
type's rules: at most its steepest slope and its highest rise per flight,
with landings between them; `shape` lays them out in line, L- or
U-shaped (switchback), or as a helix. A project without a ramp type gets one.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `start: Point`

  Foot of the ramp (middle of its lower edge).

- `direction: Option<f64>`

  Direction of the first flight in plan, degrees counter-clockwise from +X.

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `type_ref: Option<Ref>`

  Type id or name (default: the category's default type).

- `height: Option<f64>`

  Height when there is no level above (default 3; 10'-0" in imperial projects).

- `top_level: Option<Ref>`

  Level the ramp rises to (default: the level above).

- `shape: Option<String>`

  Plan shape: `straight` (default), `l_shaped`, `u_shaped` or `spiral`.

- `turn: Option<String>`

  Side the ramp turns to, going up: `left` (default) or `right`.

- `slope: Option<f64>`

  Slope of the flights, percent (default: the steepest the type allows).

- `landing: Option<f64>`

  Landing length, meters (default: the type's shortest landing).

- `gap: Option<f64>`

  Clear gap between the flights of a U-shaped ramp, meters (default 0.1; 4" in imperial projects).

- `inner_radius: Option<f64>`

  Radius of the inner edge of a spiral ramp, meters (default 1.5; 5'-0" in imperial projects).


**Methods**

- `pub fn layout(&self, defaults: &cc_core::Defaults) -> Result<RampLayout>`

  The plan layout these parameters ask for.


<a id="cc_engine-commands-ramp-new_ramp_type"></a>

### fn `new_ramp_type`

```rust
pub fn new_ramp_type(p: &Project, id: ElementTypeId) -> ElementType
```

A ramp type for a project that has none: 1.20 m wide, a 15 cm slab of
the stairs' material, the default rules (4'-0", a 6" slab and the
customary rules in imperial projects; see `cc_core::Defaults::ramp`).

<a id="cc_engine-commands-ramp-rampcheck"></a>

### struct `RampCheck`

```rust
pub struct RampCheck
```

Check a ramp: its slope, flights (count, rise and run of each) and the
rules of its type it breaks (too steep, a flight rising too high, a
short landing).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Ramp element id.


<a id="cc_engine-commands-ramp-issue_text"></a>

### fn `issue_text`

```rust
pub fn issue_text(issue: &cc_core::RampIssue) -> String
```

A broken ramp rule in words.

<a id="cc_engine-commands-ramp-ramptypecreate"></a>

### struct `RampTypeCreate`

```rust
pub struct RampTypeCreate
```

Create a ramp type: a slab `thickness` thick and `width` wide, within the
accessibility rules given (by default 8.33 % slope, 0.80 m rise per flight
and 1.20 m landings).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: Option<String>`

  Type name (default: the template's ramp name).

- `width: Option<f64>`

  Width, meters (default 1.2; 4'-0" in imperial projects).

- `thickness: Option<f64>`

  Slab thickness, meters (default 0.15; 6" in imperial projects).

- `max_slope: Option<f64>`

  Steepest slope, percent (default 8.33).

- `max_flight_rise: Option<f64>`

  Highest rise of one flight, meters (default 0.80; 30" in imperial projects).

- `min_landing: Option<f64>`

  Shortest landing, meters (default 1.20; 60" in imperial projects).


<a id="mod-cc_engine-commands-rebar"></a>

## `cc_engine::commands::rebar`

<sub>`crates/cc_engine/src/commands/rebar.rs`</sub>

Reinforcement: sets of bars in beams and columns, and copying a host's sets to others.

**Items:** [`bar_type`](#cc_engine-commands-rebar-bar_type) · [`AnchorArg`](#cc_engine-commands-rebar-anchorarg) · [`anchorage`](#cc_engine-commands-rebar-anchorage) · [`FaceRef`](#cc_engine-commands-rebar-faceref) · [`check_tie_faces`](#cc_engine-commands-rebar-check_tie_faces) · [`stirrup_hooks`](#cc_engine-commands-rebar-stirrup_hooks) · [`partition_arg`](#cc_engine-commands-rebar-partition_arg) · [`StaggerArg`](#cc_engine-commands-rebar-staggerarg) · [`check_stagger`](#cc_engine-commands-rebar-check_stagger) · [`splice`](#cc_engine-commands-rebar-splice) · [`RebarCreate`](#cc_engine-commands-rebar-rebarcreate) · [`RebarTypical`](#cc_engine-commands-rebar-rebartypical) · [`RebarCopy`](#cc_engine-commands-rebar-rebarcopy)

<a id="cc_engine-commands-rebar-bar_type"></a>

### fn `bar_type`

```rust
pub(crate) fn bar_type(p: &Project, diameter: f64) -> Result<ElementTypeId>
```

The bar type nearest `diameter`.

<a id="cc_engine-commands-rebar-anchorarg"></a>

### enum `AnchorArg`

```rust
pub enum AnchorArg
```

The anchorage of a beam's bars as commands take it.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Deserialize`, `Serialize`, `JsonSchema`

**Variants**

- `On(bool)`

  `true` for the default anchorage (40 bar diameters), `false` for none.

- `Diameters(f64)`

  The anchorage length, bar diameters.


<a id="cc_engine-commands-rebar-anchorage"></a>

### fn `anchorage`

```rust
pub(crate) fn anchorage(anchor: Option<&AnchorArg>, hook: Option<&str>) -> Result<Option<Anchorage>>
```

The anchorage `anchor` asks for (none for none or `false`), its bars
bending as `hook` says (`auto` by default).

<a id="cc_engine-commands-rebar-faceref"></a>

### enum `FaceRef`

```rust
pub enum FaceRef
```

A face of a column's section: its index or its name in the column's
`derived.faces`.

**Traits:** `Debug`, `Clone`, `Deserialize`, `Serialize`, `JsonSchema`

**Variants**

- `Index(u32)`
- `Name(String)`

<a id="cc_engine-commands-rebar-check_tie_faces"></a>

### fn `check_tie_faces`

```rust
pub(crate) fn check_tie_faces(p: &Project, host: ElementId, faces: &[u32]) -> Result<()>
```

Check the faces a column's ties are limited to (`RebarLayout::Ties`'
`faces`): a column with a section, at least one face, each within its
section's faces (`rebar_create` and `element_set` alike).

<a id="cc_engine-commands-rebar-stirrup_hooks"></a>

### fn `stirrup_hooks`

```rust
pub(crate) fn stirrup_hooks(hook: Option<f64>, tail: Option<f64>) -> Result<Option<StirrupHooks>>
```

The hooks of new stirrups: bent by `hook` degrees (default 135; 0 for
none), with straight ends of `tail` bar diameters (default 10).

<a id="cc_engine-commands-rebar-partition_arg"></a>

### fn `partition_arg`

```rust
pub(crate) fn partition_arg(text: Option<&str>) -> Result<String>
```

A partition as it is kept: trimmed, at most `cc_core::bar_marks::MAX_MARK_TEXT` characters.

<a id="cc_engine-commands-rebar-staggerarg"></a>

### enum `StaggerArg`

```rust
pub enum StaggerArg
```

A stagger of a column's splices as commands take it.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Deserialize`, `Serialize`, `JsonSchema`

**Variants**

- `Offset(f64)`

  An offset, meters.

- `Name(String)`

  `none` or `half_lap`.


<a id="cc_engine-commands-rebar-check_stagger"></a>

### fn `check_stagger`

```rust
pub(crate) fn check_stagger(splice: &Splice) -> Result<()>
```

A stagger offset is above zero and at most half of what a piece holds past its lap.

<a id="cc_engine-commands-rebar-splice"></a>

### fn `splice`

```rust
pub(crate) fn splice(p: &Project, type_id: ElementTypeId, max_length: Option<f64>, lap: Option<f64>) -> Result<Option<Splice>>
```

The lap splices of bars of `type_id` running along a beam: `max_length`
(default: the stock length; 0 for whole bars) and `lap` (default: 40 bar
diameters).

<a id="cc_engine-commands-rebar-rebarcreate"></a>

### struct `RebarCreate`

```rust
pub struct RebarCreate
```

Add a set of bars to a beam or column: `layout` is `top` or `bottom`
(beams), `perimeter` (columns) with `count` bars, `sides` (beams: `count`
side bars on each side face, or as many as keep them `spacing` apart over
the height), or `stirrups` every `spacing`. The bars are `cover` inside
the faces (default 2.5 cm) and follow the host: along an arc beam they
follow the arc, each at its own radius, and the stirrups are radial. Top
and bottom bars that do not fit side by side (a clear distance of the bar
diameter, at least 2 cm) go in a second layer. Bars along a beam longer
than `max_length` are made of pieces overlapping by `lap`, the splices of
neighbouring bars staggered.
A column's `perimeter` bars are `count` spread around its section, or
given face by face with `faces` (a bar count for each face of the
section, its two corner bars included, the corner bars shared between
faces; the column's `derived.faces` lists the faces in order) or
`face_spacing`; on a curved face they stand at even angles. Its
`stirrups` follow the section's outline, and `ties` adds cross-ties every
`spacing`: a hooked bar from each bar between the corners to the bar
opposite, or only from the bars on the faces listed in `tie_faces`.
With `max_length` a column's vertical bars are cut in lifts
that lap by `lap`, all at the same heights unless `stagger` moves the
splices of every other bar around the section up (half a lap, or an
offset). `same_type` gives the set to every column (or beam) of the
host's type.
Stirrups are closed by two hooks at one corner, bent into the section
by `hook` degrees with straight ends of `tail` bar diameters (at least
5 cm), counted in their length and weight.
With `anchor`, a beam's top, bottom and side bars run on into the
columns and pile caps its ends frame into (along an arc beam, on their
own circles): up to the support's far face less the cover, at most the
anchorage length past its near face. Where that does not fit, top and
bottom bars end in a 90° hook (`anchor_hook`) whose leg makes up the
anchorage (at least 8 bar diameters, inside the support's height less
the cover). Where another beam carries on in line from the other side of
the support, the bars of both run half a lap past its middle, so they lap
inside it (or reach its far face less the cover when it is not that
deep). The anchorage counts in the bars' length before they are spliced.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `host: u64`

  Beam or column id.

- `layout: String`

  `top`, `bottom`, `perimeter`, `sides`, `stirrups` or `ties`.

- `count: Option<u32>`

  Number of longitudinal bars (default: 2 in beams, 4 in columns), or of side bars on each
  side face (default 1, unless `spacing` is given).

- `spacing: Option<f64>`

  Stirrup spacing, meters (default 0.15; 6" in imperial projects), or the largest distance
  between side bars over the height when no `count` is given.

- `type_ref: Option<Ref>`

  Bar type id or name (default: the type nearest 10 mm, or 5 mm for stirrups; 1/2" and 3/8" in imperial
  projects).

- `cover: Option<f64>`

  Concrete cover, meters (default 0.025; 1 1/2" in imperial projects).

- `max_length: Option<f64>`

  Longest bar along a beam, meters (default: the stock length, 12 m, or 40' in imperial
  projects): longer bars are lap spliced. 0 keeps whole bars.

- `lap: Option<f64>`

  Lap length of the splices, meters (default: 40 bar diameters).

- `lap_at_joins: Option<bool>`

  Beams, bars along the beam: run them half a lap past each end joined to another
  beam that carries on in the same line (the beams of a ring), so the bars of the
  two lap there (default false: they stop the cover short of the end). The lap is `lap`,
  or 40 bar diameters where bars are kept whole (`max_length` 0).

- `anchor: Option<AnchorArg>`

  Beams, `top`, `bottom` and `sides`: anchor the bars into the columns and pile caps the
  beam's ends frame into: `true` for 40 bar diameters past the support's near face, or the
  anchorage length in bar diameters, 10 to 100 (default false: the bars stop the cover short
  of the ends). Where another beam carries on in line beyond the support, the bars of the
  two lap inside it by `lap` (40 bar diameters where bars are kept whole). At an end joined to
  another beam, `lap_at_joins` applies instead.

- `anchor_hook: Option<String>`

  With `anchor`: how top and bottom bars bend where the support is too shallow for the
  straight anchorage: `auto` (default: top bars down, bottom bars up), `down`, `up` or
  `none` (straight to the far face less the cover). Side bars never bend.

- `overlapping: Option<bool>`

  Columns, `stirrups`: several closed stirrups that overlap, one around each of the
  rectangles the section is made of (two in an L or a T, three in a U), instead of one
  following the whole outline. The section must have only square corners.

- `legs: Option<u32>`

  Beams, `stirrups`: the vertical legs of each stirrup, an even number, 2 (default) to 20:
  the outer loop has two and each closed loop inside it two more, around the beam's inner
  bottom bars (spread evenly across the beam where it has none).

- `tie_bars: Option<Vec<u32>>`

  Beams, `ties`: the bars of the bottom set's lowest layer that get a tie up to the top bar
  above, 0 at the left of the beam's axis (default: all but the two in the stirrup's
  corners).

- `partition: Option<String>`

  The part of the structure the sets belong to (e.g. "FOUNDATION", "WALL"), which
  schedules filter and group by (default: none).

- `lifts: Option<Vec<f64>>`

  Columns, `perimeter`: heights above the column's base where its vertical bars are
  cut, rising (the construction joints): the bars of each lift run `lap` past the next
  height. Instead of the equal lifts of `max_length`.

- `stagger: Option<StaggerArg>`

  Columns, `perimeter` cut in lifts (`max_length` or `lifts`): splice every other bar
  around the section higher, so neighbouring bars do not lap at the same heights:
  `none` (default), `half_lap` (half the lap length) or an offset in meters, above 0 and
  at most `(max_length - lap) / 2`. A staggered bar still runs from the base to the top:
  its first piece is longer by the offset and its last shorter (a splice moved to less
  than a lap below the top is left out); with `max_length` the lifts are made shorter
  where needed so the longer first piece stays within it.

- `faces: Option<Vec<u32>>`

  Columns, `perimeter`: the number of bars on each face of the section, in the order of
  the column's `derived.faces`, the two corner bars of a face included (at least 2).

- `face_spacing: Option<f64>`

  Columns, `perimeter`: instead of `faces`, the largest distance between bars on every
  face, meters.

- `tie_faces: Option<Vec<FaceRef>>`

  Columns, `ties`: tie only the bars on these faces of the section, by their name or
  index in the column's `derived.faces` (an annular sector's `outer_arc`, `end_side`,
  `inner_arc` and `start_side`, 0 to 3; a rectangle's `x_max`, `y_max`, `x_min`, `y_min`),
  e.g. the two arcs of an annular sector `["outer_arc", "inner_arc"]`. Default: every
  face, as before (so a sector's radial sides are tied too). Each tie still runs to the
  bar opposite.

- `same_type: Option<bool>`

  Also give the set to every other column (or beam) of the host's type (default false).

- `hook: Option<f64>`

  `stirrups`: the angle the two hooks that close each stirrup are bent by, degrees, 90 to
  180 (default 135); 0 for none (the closed outline alone).

- `tail: Option<f64>`

  `stirrups`: the straight end of each hook, in bar diameters (default 10; at least 5 cm).


<a id="cc_engine-commands-rebar-rebartypical"></a>

### struct `RebarTypical`

```rust
pub struct RebarTypical
```

Give beams and columns without reinforcement a typical one: beams two
(three when 20 cm wide or more) 10 mm bars at the bottom, two 8 mm at the
top (both lap spliced past the stock length) and 5 mm stirrups every 15 cm; columns four 10 mm bars (six in round
ones) and 5 mm ties every 15 cm. The stirrups are closed by two hooks
(`hook`, `tail`). With `anchor`, the beams' top and bottom bars run into
the columns and pile caps their ends frame into, as `rebar_create`'s.
Default: every beam and column of `level` (or of the project).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `elements: Vec<u64>`

  Beam and column ids (default: all of `level`, or of the project).

- `level: Option<Ref>`

  Level id or name, when no elements are given.

- `hook: Option<f64>`

  The angle the two hooks that close each stirrup are bent by, degrees, 90 to 180
  (default 135); 0 for none.

- `tail: Option<f64>`

  The straight end of each hook, in bar diameters (default 10; at least 5 cm).

- `anchor: Option<AnchorArg>`

  Anchor the beams' top and bottom bars into the columns and pile caps their ends frame
  into: `true` for 40 bar diameters, or the anchorage length in bar diameters, 10 to 100
  (default false). Columns are not affected.

- `anchor_hook: Option<String>`

  With `anchor`: how the bars bend where a support is too shallow for the straight
  anchorage: `auto` (default: top bars down, bottom bars up), `down`, `up` or `none`.


<a id="cc_engine-commands-rebar-rebarcopy"></a>

### struct `RebarCopy`

```rust
pub struct RebarCopy
```

Copy the reinforcement sets of one host (all, or those of `sets`) to other
hosts of the same kind and section in one step: columns and beams of the
same type or of types with the same section, walls, strip footings, pile
caps and piles of the same type. Each copy keeps its bar type, layout, cover, splices,
partition and hand-given mark. Floors and slab foundations, whose sets keep
plan points, are not copied. With `replace`, each target's own sets go
first. Nothing is changed when a target does not match. Returns the
created set ids and those replaced.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `from: u64`

  The host whose sets are copied: a column, beam, wall, strip footing, pile cap or pile.

- `to: Vec<u64>`

  The hosts that receive them.

- `sets: Vec<u64>`

  The sets of `from` to copy (default all).

- `replace: Option<bool>`

  Delete the targets' own sets first (default false: add beside them).


<a id="mod-cc_engine-commands-region"></a>

## `cc_engine::commands::region`

<sub>`crates/cc_engine/src/commands/region.rs`</sub>

Filled and masking regions: 2D areas drawn in one view (see
`cc_core::region`), sketched like floors (`curves`: an outline and
the loops inside it as openings). They are moved, copied, rotated,
mirrored and deleted with the generic commands; `sketch_get`/`sketch_set`
read and redraw the boundary; `element_set` changes the boundary style
(`"boundary": "<style>"` or `"none"`) and `element_set`'s `type` (or
`type_set` on the type) the fill.

**Items:** [`region_view`](#cc_engine-commands-region-region_view) · [`FilledRegionCreate`](#cc_engine-commands-region-filledregioncreate) · [`MaskingRegionCreate`](#cc_engine-commands-region-maskingregioncreate) · [`FilledRegionTypeCreate`](#cc_engine-commands-region-filledregiontypecreate) · [`normalize_patch`](#cc_engine-commands-region-normalize_patch) · [`check`](#cc_engine-commands-region-check) · [`redraw`](#cc_engine-commands-region-redraw)

<a id="cc_engine-commands-region-region_view"></a>

### fn `region_view`

```rust
pub(crate) fn region_view(p: &Project, r: &Ref) -> Result<(cc_core::ViewId, cc_core::LevelId)>
```

The view (and its level) regions go in: a plan, ceiling plan,
elevation, section, legend or drafting view.

<a id="cc_engine-commands-region-filledregioncreate"></a>

### struct `FilledRegionCreate`

```rust
pub struct FilledRegionCreate
```

Draw a filled region in a 2D view (plan, ceiling plan, elevation,
section, legend or drafting view): the closed loops of `curves` in the
view's drawing coordinates (meters), the largest the outline and those
inside it openings, filled as its type says (a pattern over a
background, or a solid color) and edged in a line style. It is drawn
only in that view, over the model and under the view's annotations. A
project without a filled region type gets one (diagonal lines over white).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `view: Ref`

  View id or name.

- `curves: Vec<CurveArg>`

  The curves, closed into loops, as for sketches (`line`, `arc`,
  `circle`, `ellipse`, `rectangle`, `polygon`).

- `type_ref: Option<Ref>`

  Filled region type id or name (default: the project's first).

- `boundary: Option<String>`

  Boundary line style (a built-in code or a project style's name;
  default `thin`), or `none` for no boundary.


<a id="cc_engine-commands-region-maskingregioncreate"></a>

### struct `MaskingRegionCreate`

```rust
pub struct MaskingRegionCreate
```

Draw a masking region in a 2D view: an opaque white area (the closed
loops of `curves`, openings inside the outline) that hides the model's
linework of the view under it, while the view's annotations (detail
lines, dimensions, texts, tags) stay on top. Drawn only in that view.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `view: Ref`

  View id or name.

- `curves: Vec<CurveArg>`

  The curves, closed into loops, as for sketches.

- `boundary: Option<String>`

  Boundary line style (a built-in code or a project style's name), or
  `none` (the default) for no boundary.


<a id="cc_engine-commands-region-filledregiontypecreate"></a>

### struct `FilledRegionTypeCreate`

```rust
pub struct FilledRegionTypeCreate
```

Create a filled region type: a foreground pattern over a background
pattern, each with its color (a `solid` pattern fills with its color; a
`none` background leaves the model visible between the pattern lines).
Change it later with `type_set` (`{"fill": {...}}`).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: Option<String>`

  Type name (default: the template's filled region name).

- `foreground: Option<String>`

  Foreground pattern (default `diagonal`): none, solid, diagonal,
  diagonal_back, crosshatch, horizontal, vertical, grid, brick,
  concrete, sand, insulation or earth.

- `foreground_color: Option<[u8; 3]>`

  Foreground color `[r, g, b]` (default black).

- `background: Option<String>`

  Background pattern (default `solid`), as for `foreground`.

- `background_color: Option<[u8; 3]>`

  Background color `[r, g, b]` (default white).


<a id="cc_engine-commands-region-normalize_patch"></a>

### fn `normalize_patch`

```rust
pub(crate) fn normalize_patch(p: &Project, patch: &Value) -> Result<Value>
```

A `params` patch for a region with its boundary given by code
(`"boundary": "wide"`, or `"none"`) turned into the model's form.

<a id="cc_engine-commands-region-check"></a>

### fn `check`

```rust
pub(crate) fn check(old: &Region, new: &Region) -> Result<()>
```

Check a patched region: the view stays, the outline is valid, the
openings lie inside it apart.

<a id="cc_engine-commands-region-redraw"></a>

### fn `redraw`

```rust
pub(crate) fn redraw(r: &mut Region, sketch: cc_core::sketch::Sketch) -> Result<()>
```

Redraw a region's outline and openings from a sketch (`sketch_set`).

<a id="mod-cc_engine-commands-render"></a>

## `cc_engine::commands::render`

<sub>`crates/cc_engine/src/commands/render.rs`</sub>

Photorealistic rendering of 3D views (path tracing, `cc_raytracing`).

**Items:** [`ViewRender`](#cc_engine-commands-render-viewrender)

<a id="cc_engine-commands-render-viewrender"></a>

### struct `ViewRender`

```rust
pub struct ViewRender
```

Render a 3D view photorealistically (path tracing on the processor, no
GPU) and write the image: `.png`, `.jpg`/`.jpeg` exposed, tone mapped and
sRGB encoded, `.exr` and `.hdr` in linear light. The view's render
settings are used (the defaults when it has none), patched by `settings`
for this render only; its camera is the one kept in the view, fitted to
the model when it was never moved, as the 3D view does. The view is
rendered as printed, without temporary hiding. Changes nothing in the
model. Returns the path, the image size, the samples per pixel, the
seconds spent and the triangles rendered.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `view: Ref`

  3D view id or name.

- `path: PathBuf`

  Path of the image to write (.png, .jpg, .jpeg, .exr or .hdr).

- `settings: Option<Value>`

  Render settings for this render only, not kept in the view: the
  fields to change over the view's settings (or the defaults when it
  has none), shaped and bounded like `render` in `view_set`.

- `region: Option<[u32; 4]>`

  Render only this rectangle of the image, `[x, y, width, height]` in
  pixels from its top left corner (inside the image); the rest stays
  black.


<a id="mod-cc_engine-commands-revisions"></a>

## `cc_engine::commands::revisions`

<sub>`crates/cc_engine/src/commands/revisions.rs`</sub>

Revisions and revision clouds (see `cc_core::revision`): the project's
sequence of revisions, the clouds that mark a revision's changes in a
view, and the revisions of each sheet.

**Items:** [`revision`](#cc_engine-commands-revisions-revision) · [`revision_json`](#cc_engine-commands-revisions-revision_json) · [`RevisionTexts`](#cc_engine-commands-revisions-revisiontexts) · [`RevisionsList`](#cc_engine-commands-revisions-revisionslist) · [`RevisionCreate`](#cc_engine-commands-revisions-revisioncreate) · [`RevisionSet`](#cc_engine-commands-revisions-revisionset) · [`RevisionDelete`](#cc_engine-commands-revisions-revisiondelete) · [`check_open`](#cc_engine-commands-revisions-check_open) · [`Clouds`](#cc_engine-commands-revisions-clouds) · [`issued_clouds`](#cc_engine-commands-revisions-issued_clouds) · [`check_issued`](#cc_engine-commands-revisions-check_issued) · [`RevisionCloudCreate`](#cc_engine-commands-revisions-revisioncloudcreate) · [`sheet_revisions_json`](#cc_engine-commands-revisions-sheet_revisions_json) · [`revision_list`](#cc_engine-commands-revisions-revision_list) · [`normalize_patch`](#cc_engine-commands-revisions-normalize_patch)

<a id="cc_engine-commands-revisions-revision"></a>

### fn `revision`

```rust
pub(crate) fn revision(p: &Project, r: &Ref) -> Result<RevisionId>
```

A revision by id, or by its number as written (`"B"`, `"3"`) or its description.

<a id="cc_engine-commands-revisions-revision_json"></a>

### fn `revision_json`

```rust
pub(crate) fn revision_json(p: &Project, r: &Revision) -> Value
```

A revision as the commands show it.

<a id="cc_engine-commands-revisions-revisiontexts"></a>

### struct `RevisionTexts`

```rust
pub struct RevisionTexts
```

The texts a revision command may change, checked.

**Traits:** `Debug`, `Default`, `Deserialize`, `Serialize`, `JsonSchema`

**Fields**

- `date: Option<String>`

  Date, `YYYY-MM-DD`; empty to clear.

- `description: Option<String>`

  What the revision changes.

- `issued_to: Option<String>`

  Who it is issued to.

- `issued_by: Option<String>`

  Who issues it.


<a id="cc_engine-commands-revisions-revisionslist"></a>

### struct `RevisionsList`

```rust
pub struct RevisionsList
```

The project's revisions in sequence, each with its number as written,
date, description, who it is issued to and by, whether it is issued,
how many clouds mark it and the sheets that list it; and how revisions
are numbered.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="cc_engine-commands-revisions-revisioncreate"></a>

### struct `RevisionCreate`

```rust
pub struct RevisionCreate
```

Add a revision at the end of the sequence (its number is the next one).
Revision clouds drawn after it mark it by default.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `texts: RevisionTexts`

<a id="cc_engine-commands-revisions-revisionset"></a>

### struct `RevisionSet`

```rust
pub struct RevisionSet
```

Change a revision: its texts, whether it is issued (the clouds of an
issued revision cannot be changed, moved or deleted until it is
reopened), or its place in the sequence (`index`, from 1; the numbers
follow). `numbering` sets how all revisions are numbered.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `revision: Option<Ref>`

  The revision: id, number as written, or description.

- `texts: RevisionTexts`
- `issued: Option<bool>`

  Issued: its clouds are kept as they are.

- `index: Option<usize>`

  Move it to this place in the sequence (1 is the first).

- `numbering: Option<String>`

  How revisions are numbered: `numeric` (1, 2…) or `alphabetic` (A, B…).


<a id="cc_engine-commands-revisions-revisiondelete"></a>

### struct `RevisionDelete`

```rust
pub struct RevisionDelete
```

Delete a revision. Refused while clouds mark it, unless they are
deleted too (`delete_clouds`) or given to another revision (`move_to`).
Sheets stop listing it; the numbers of the later ones go down by one.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `revision: Ref`

  The revision: id, number as written, or description.

- `delete_clouds: bool`

  Delete its clouds too.

- `move_to: Option<Ref>`

  Give its clouds to this revision instead.


<a id="cc_engine-commands-revisions-check_open"></a>

### fn `check_open`

```rust
pub(crate) fn check_open(p: &Project, revision: Option<RevisionId>) -> Result<()>
```

Refuse a change to a cloud of an issued revision.

<a id="cc_engine-commands-revisions-clouds"></a>

### struct `Clouds`

```rust
pub(crate) struct Clouds
```

The revision clouds before an edit: copies of those of issued
revisions, and the revision of each.

**Traits:** `Default`

*Some fields are private.*

<a id="cc_engine-commands-revisions-issued_clouds"></a>

### fn `issued_clouds`

```rust
pub(crate) fn issued_clouds(p: &Project) -> Clouds
```

The revision clouds of `p`, to compare after an edit.

<a id="cc_engine-commands-revisions-check_issued"></a>

### fn `check_issued`

```rust
pub(crate) fn check_issued(before: &Clouds, p: &Project) -> Result<()>
```

Refuse an edit that changed, moved or deleted a cloud of a revision
still issued after it, or put a cloud into an issued revision.

<a id="cc_engine-commands-revisions-revisioncloudcreate"></a>

### struct `RevisionCloudCreate`

```rust
pub struct RevisionCloudCreate
```

Draw a revision cloud in a 2D view (plan, ceiling plan, elevation,
section, legend or drafting view) around what a revision changes: the
closed loops of `curves` in the view's drawing coordinates (meters),
drawn with scalloped edges and the revision's number in a triangle.
Sheets list the revisions of the clouds in the views placed on them.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `view: Ref`

  View id or name.

- `curves: Vec<CurveArg>`

  The curves, closed into loops, as for sketches (`line`, `arc`,
  `circle`, `ellipse`, `rectangle`, `polygon`).

- `revision: Option<Ref>`

  The revision it marks: id, number as written, or description
  (default: the last revision not issued). A project with no
  revision gets one.


<a id="cc_engine-commands-revisions-sheet_revisions_json"></a>

### fn `sheet_revisions_json`

```rust
pub(crate) fn sheet_revisions_json(p: &Project, sheet: cc_core::ViewId) -> Value
```

The revisions a sheet lists: those of the clouds in the views placed
on it, then the ones set on it by hand; `sheet_set { revisions }` sets
the latter.

<a id="cc_engine-commands-revisions-revision_list"></a>

### fn `revision_list`

```rust
pub(crate) fn revision_list(p: &Project, refs_: &[Ref]) -> Result<Vec<RevisionId>>
```

Revisions by reference, each once.

<a id="cc_engine-commands-revisions-normalize_patch"></a>

### fn `normalize_patch`

```rust
pub(crate) fn normalize_patch(p: &Project, patch: &Value) -> Result<Value>
```

A `params` patch for a revision cloud with its revision given by id,
number as written or description turned into the model's form.

<a id="mod-cc_engine-commands-roof_join"></a>

## `cc_engine::commands::roof_join`

<sub>`crates/cc_engine/src/commands/roof_join.rs`</sub>

Roof joins: a cross wing or bay joined to the roof it meets (see
`cc_geom::roof_join`, which works out what each roof keeps).

**Items:** [`check`](#cc_engine-commands-roof_join-check) · [`RoofJoin`](#cc_engine-commands-roof_join-roofjoin) · [`RoofUnjoin`](#cc_engine-commands-roof_join-roofunjoin) · [`join_json`](#cc_engine-commands-roof_join-join_json)

<a id="cc_engine-commands-roof_join-check"></a>

### fn `check`

```rust
pub(crate) fn check(p: &Project, roof: ElementId, to: ElementId) -> Result<()>
```

Whether roof `roof` may be joined to `to`: both roofs, distinct, and no
loop of joins (`to` is not joined to `roof`, directly or through others).

<a id="cc_engine-commands-roof_join-roofjoin"></a>

### struct `RoofJoin`

```rust
pub struct RoofJoin
```

Join a roof to another it meets (a cross wing or bay against a main
roof): its end runs on into the other roof, or is cut, until it meets
that roof's surface, forming valleys, and the other roof is cut away
under it. They stay joined when either changes; walls attached to either
follow; areas, tiles, framing, schedules and IFC count each part once.
Joining it again replaces the join.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `roof: u64`

  The roof whose end runs into the other (the wing or bay).

- `to: u64`

  The roof it meets (the main roof), cut away under it.


<a id="cc_engine-commands-roof_join-roofunjoin"></a>

### struct `RoofUnjoin`

```rust
pub struct RoofUnjoin
```

Unjoin a roof from the roof it was joined to: both are built as drawn again.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `roof: u64`

  Roof id.


<a id="cc_engine-commands-roof_join-join_json"></a>

### fn `join_json`

```rust
pub(crate) fn join_json(j: &RoofJoinGeom) -> Value
```

A roof's joins as JSON (`element_get`'s `derived.join`): the roof it is
joined to, whether the join is built (`active`), why not (`issue`: the
state), the valleys (3D, on the tops) and their length, and the roofs
joined to it that cut it.

<a id="mod-cc_engine-commands-roofing"></a>

## `cc_engine::commands::roofing`

<sub>`crates/cc_engine/src/commands/roofing.rs`</sub>

Roof coverings and framing: checking a roof against its tiles.

**Items:** [`RoofCheck`](#cc_engine-commands-roofing-roofcheck) · [`roof_json`](#cc_engine-commands-roofing-roof_json)

<a id="cc_engine-commands-roofing-roofcheck"></a>

### struct `RoofCheck`

```rust
pub struct RoofCheck
```

Check a roof against its covering: the least slope its tiles take and
the roof's slopes, the area covered, the number of tiles and their
weight, and its framing (purlins, rafters, battens and truss members:
lengths, the number of trusses and the volume). The covering and framing are set on the roof's type
(`type_set` with `covering` and `framing`). A roof joined to another
(`roof_join`) that does not meet it is an issue; `join` gives its join.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Roof element id.


<a id="cc_engine-commands-roofing-roof_json"></a>

### fn `roof_json`

```rust
pub fn roof_json(covering: Option<TileKind>, system: FramingSystem, g: &RoofFramingGeom) -> Value
```

A roof's covering and framing figures as JSON, with the rules it breaks.

<a id="mod-cc_engine-commands-room_colors"></a>

## `cc_engine::commands::room_colors`

<sub>`crates/cc_engine/src/commands/room_colors.rs`</sub>

Rooms colored by a value in floor plans, with a legend (see
`cc_core::room_colors`).

**Items:** [`RoomColorsSet`](#cc_engine-commands-room_colors-roomcolorsset) · [`RoomColorsGet`](#cc_engine-commands-room_colors-roomcolorsget)

<a id="cc_engine-commands-room_colors-roomcolorsset"></a>

### struct `RoomColorsSet`

```rust
pub struct RoomColorsSet
```

Color the rooms of a floor plan by a value of theirs, with a legend: by
`name`, `number`, `comments` or `area` (ranges of `area_step` square
meters). Rooms of one value share a color: one picked for the value, or
one given in `colors` (by the value's `key`, as `room_colors_get` lists
them, or by its text; `null` gives a value its picked color back).
`remove` stops coloring the plan. One undo step.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `view: Ref`

  The floor plan (id or name).

- `by: Option<String>`

  The value that picks the color: `name`, `number`, `comments` or `area`
  (needed when the plan colors no rooms yet; changing it keeps the colors given).

- `colors: Option<BTreeMap<String, Option<String>>>`

  Colors of values, `#rrggbb` (or `null` to drop one), by key or text.

- `area_step: Option<f64>`

  Size of each range of areas, square meters (0.1 to 100000; default 10).

- `legend: Option<bool>`

  Draw the legend (default true).

- `legend_at: Option<Option<Point>>`

  The legend's top left corner in the plan (`[x, y]`, meters), or `null` for beside the rooms.

- `title: Option<String>`

  The legend's title (empty: the value's name).

- `remove: bool`

  Stop coloring the plan's rooms.


<a id="cc_engine-commands-room_colors-roomcolorsget"></a>

### struct `RoomColorsGet`

```rust
pub struct RoomColorsGet
```

How a floor plan colors its rooms (`room_colors`, `null` when it does
not) and the values of its rooms, in the legend's order: each with its
`key`, the `label` the legend writes, its `color`, whether the color was
given (`own_color`), and the number of `rooms` and their `area`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `view: Ref`

  The floor plan (id or name).


<a id="mod-cc_engine-commands-schedule"></a>

## `cc_engine::commands::schedule`

<sub>`crates/cc_engine/src/commands/schedule.rs`</sub>

Schedule definitions (see `cc_core::schedule`): the fields a schedule
shows, its filters, its sorting and grouping, how each column is written
and how the table looks on paper.

**Items:** [`ScheduleGet`](#cc_engine-commands-schedule-scheduleget) · [`ScheduleSet`](#cc_engine-commands-schedule-scheduleset) · [`RoomFinishingScheduleCreate`](#cc_engine-commands-schedule-roomfinishingschedulecreate)

<a id="cc_engine-commands-schedule-scheduleget"></a>

### struct `ScheduleGet`

```rust
pub struct ScheduleGet
```

A schedule's definition: the `fields` it shows in order, its `filters`
(`field`, `op`, `value`), its `sorting` levels (`field`, `descending`,
`header`, `footer`, `blank_line`), whether every element has its own row
(`itemize`), whether the totals row shows (`totals`), each column's
format (`columns`: `heading`, `align`, `hidden`, `total`) and the table's
`appearance` on paper; and the fields `available` to schedules of its
category. `schedule_set` changes any of them.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `view: Ref`

  Schedule view id or name.


<a id="cc_engine-commands-schedule-scheduleset"></a>

### struct `ScheduleSet`

```rust
pub struct ScheduleSet
```

Change a schedule's definition; every part is optional and replaces the
part it names, the others staying as they are. `fields` are the columns
in order. `filters` keep the rows that pass every one: each compares a
`field` with a `value` by `op` (`equals`, `not_equals`, `contains`,
`not_contains`, `begins_with`, `not_begins_with`, `greater`,
`greater_or_equal`, `less`, `less_or_equal`, `has_value`,
`has_no_value`); numbers compare as numbers in SI units (lengths and
diameters in meters, slopes as rise over run), also when the column
writes them otherwise (`Ø 12.5`), texts without case; a `value` may be
a JSON number or a text. `sorting` orders the rows by up to four
levels, the first outermost; a level with `header`, `footer` or
`blank_line` groups the rows alike in it under a heading, over a footer
(the group's count and totals) or apart by a blank line. With `itemize`
false, the elements alike in every sorting level share one row (with no
sorting, those alike in every column shown but `Count` and the totaled
ones): values that differ among them read as varying and totaled columns
add up (the `Count` field says how many). `columns` formats the columns of the fields
named (`heading`, `align`: `Auto`, `Left`, `Center`, `Right`; `hidden`: a
hidden field still sorts and filters; `total`: add the column up in
footers and totals), `totals` shows or hides the totals row, and
`appearance` is how the table is drawn on sheets and exports
(`grid_lines`, `outline`, `show_title`, `show_headers`, and the
`title_size`, `header_size` and `text_size` in millimeters, and the
`font` of its texts, `{"family", "bold", "italic"}`). A bending
schedule's `bending` options change by a patch too (`partitions`,
`group_by_partition`, `waste_percent`, `row_height`: the height of every
row with a sketch in millimeters, 4 to 50, `null` for each row as its
sketch needs). One undo step; returns the definition as `schedule_get`
does.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `view: Ref`

  Schedule view id or name.

- `fields: Option<Vec<String>>`

  The fields shown, in order (names as `schedule_get` lists them in `available`).

- `filters: Option<Value>`

  The filters, `[{"field": "Level", "op": "equals", "value": "Térreo"}, {"field": "Diameter", "op":
  "greater_or_equal", "value": 0.008}, …]` (at most 8; `[]` for none).

- `sorting: Option<Value>`

  The sorting levels, `[{"field": "Type", "header": true, "footer": true}, …]` (at most 4; `[]` for none).

- `itemize: Option<bool>`

  One row per element (default true); false gathers the elements alike in every sorting level in one row
  (with no sorting, those alike in every column shown but the count and the totaled ones).

- `totals: Option<bool>`

  Show the totals row.

- `columns: Option<Value>`

  Column formats, `[{"field": "Area", "heading": "Net area", "align": "Right", "total": true}, …]`: the fields named take the format given, the others keep theirs (`[]` clears every format).

- `appearance: Option<Value>`

  How the table looks on paper: a patch over `{grid_lines, outline, show_title, show_headers, title_size, header_size, text_size, font}`.

- `bending: Option<Value>`

  A bending schedule's options: a patch over `{partitions, group_by_partition, waste_percent, row_height}`
  (`row_height`: millimeters, 4 to 50, or `null` for each row as its sketch needs).


<a id="cc_engine-commands-schedule-roomfinishingschedulecreate"></a>

### struct `RoomFinishingScheduleCreate`

```rust
pub struct RoomFinishingScheduleCreate
```

Create the ready-made Room Finishing Schedule: a Room schedule with the
room number, name and level, then each surface's finish name and measured
quantity (floor, wall, ceiling areas and base length), with the finish
measurement note. Like any schedule it is placed on sheets, exported and
written to CSV; `schedule_set` changes its fields, grouping, sorting,
totals and formatting later. Returns the new view.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: Option<String>`

  View name (default: the language's).


<a id="mod-cc_engine-commands-section_box"></a>

## `cc_engine::commands::section_box`

<sub>`crates/cc_engine/src/commands/section_box.rs`</sub>

The section box of 3D views (see `cc_core::section_box`).

**Items:** [`SectionBoxSet`](#cc_engine-commands-section_box-sectionboxset) · [`box_side`](#cc_engine-commands-section_box-box_side)

<a id="cc_engine-commands-section_box-sectionboxset"></a>

### struct `SectionBoxSet`

```rust
pub struct SectionBoxSet
```

Set a 3D view's section box: the box the view shows the model inside
of, everything outside it cut away (in the view, its renders, its
exports and on sheets). Give `corners` for a new box, `elements` to fit
one around them (0.3 m past them on every side), or neither to fit one
around the whole model when the view has none; `side` and `offset` move
one side of the box; `rotation` turns it about the vertical through its
middle; `active` turns the cut on or off, keeping the box; `remove`
takes it away. One undo step. Returns the view, its `section_box` among
its `params`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `view: Ref`

  The 3D view (id or name).

- `corners: Option<[[f64; 3]; 2]>`

  Two opposite corners `[x, y, z]` of a new box square to the project's
  axes (unless `rotation` turns it), meters; each side at least 0.1 m long.

- `elements: Option<Vec<u64>>`

  Element ids to fit a new box around.

- `side: Option<String>`

  The side of the box to move: `left`, `right` (along the box's X),
  `front`, `back` (along its Y), `bottom` or `top`.

- `offset: Option<f64>`

  How far to move `side` out of the box (negative: into it), meters;
  the opposite side stays and the box keeps at least 0.1 m.

- `rotation: Option<f64>`

  The box's turn about the vertical, degrees counter-clockwise (-180 to 180).

- `active: Option<bool>`

  Cut the model by the box (`true`) or show it whole, keeping the box (`false`).

- `remove: bool`

  Take the box away.


<a id="cc_engine-commands-section_box-box_side"></a>

### fn `box_side`

```rust
pub fn box_side(name: &str) -> Result<BoxSide>
```

A side of a section box by its name.

<a id="mod-cc_engine-commands-shaft"></a>

## `cc_engine::commands::shaft`

<sub>`crates/cc_engine/src/commands/shaft.rs`</sub>

Shaft openings: vertical openings through the floors, ceilings and roofs
between their base and top (see `cc_core::shaft`).

**Items:** [`new_shaft_type`](#cc_engine-commands-shaft-new_shaft_type) · [`ShaftCreate`](#cc_engine-commands-shaft-shaftcreate) · [`ShaftTypeCreate`](#cc_engine-commands-shaft-shafttypecreate)

<a id="cc_engine-commands-shaft-new_shaft_type"></a>

### fn `new_shaft_type`

```rust
pub fn new_shaft_type(id: ElementTypeId) -> ElementType
```

The shaft type a project gets with its first shaft.

<a id="cc_engine-commands-shaft-shaftcreate"></a>

### struct `ShaftCreate`

```rust
pub struct ShaftCreate
```

Create a shaft: a vertical opening with `outline` in plan (or drawn
with `curves`), from its level plus `base_offset` up to `top_level`
(plus `top_offset`) or `height`. Every floor, ceiling and roof it passes
through is cut where the outline lies inside it, clear of its own
openings; the cuts follow the shaft when it moves, changes or is
deleted. A project without a shaft type gets one.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `outline: Vec<Point>`

  Outline `[[x, y], …]` in plan, closed (at least three points); or `curves`.

- `curves: Option<Vec<CurveArg>>`

  The outline drawn with curves (lines, arcs, circles, rectangles…).

- `level: Option<Ref>`

  Level id or name of the bottom (default: the lowest level).

- `base_offset: Option<f64>`

  Bottom above the level, meters (default 0).

- `top_level: Option<Ref>`

  Level the shaft rises to (default: the highest level above its own).

- `top_offset: Option<f64>`

  Top above `top_level`, meters (default 0).

- `height: Option<f64>`

  Height when there is no level above, meters (default 3; 10'-0" in imperial projects).

- `type_ref: Option<Ref>`

  Type id or name (default: the category's default type).


<a id="cc_engine-commands-shaft-shafttypecreate"></a>

### struct `ShaftTypeCreate`

```rust
pub struct ShaftTypeCreate
```

Create a shaft type (shafts have no properties of their own; types name them).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: Option<String>`

  Type name (default: the template's shaft name).


<a id="mod-cc_engine-commands-sheets"></a>

## `cc_engine::commands::sheets`

<sub>`crates/cc_engine/src/commands/sheets.rs`</sub>

Sheets and their title blocks: paper, title block, fields and issue
date of a sheet; title block components and their 2D pieces.

**Items:** [`SizeArg`](#cc_engine-commands-sheets-sizearg) · [`title_block_type`](#cc_engine-commands-sheets-title_block_type) · [`rename_sheet_fields`](#cc_engine-commands-sheets-rename_sheet_fields) · [`SheetSet`](#cc_engine-commands-sheets-sheetset) · [`SheetFields`](#cc_engine-commands-sheets-sheetfields) · [`TitleBlockCreate`](#cc_engine-commands-sheets-titleblockcreate) · [`SheetPieceArg`](#cc_engine-commands-sheets-sheetpiecearg) · [`pattern_arg`](#cc_engine-commands-sheets-pattern_arg) · [`def_json`](#cc_engine-commands-sheets-def_json) · [`push_pieces`](#cc_engine-commands-sheets-push_pieces) · [`ComponentSheetPieceAdd`](#cc_engine-commands-sheets-componentsheetpieceadd) · [`check_nested`](#cc_engine-commands-sheets-check_nested) · [`check_nested_in`](#cc_engine-commands-sheets-check_nested_in) · [`ComponentSheetPieceSet`](#cc_engine-commands-sheets-componentsheetpieceset) · [`ComponentSheetPieceDelete`](#cc_engine-commands-sheets-componentsheetpiecedelete)

<a id="cc_engine-commands-sheets-sizearg"></a>

### enum `SizeArg`

```rust
pub enum SizeArg
```

A paper size by name (`"A0"`…`"A4"`, `"ANSI A"`…`"ANSI E"`,
`"ARCH A"`…`"ARCH E1"`, `"ARCH E"`), or `{width, height}` in millimeters.

**Traits:** `Debug`, `Clone`, `Deserialize`, `Serialize`, `JsonSchema`

**Variants**

- `Iso(String)`

  A named size, any case, spaces or `_` optional: `"A0"`…`"A4"`,
  `"ANSI A"`…`"ANSI E"`, `"ARCH A"`…`"ARCH D"`, `"ARCH E1"`, `"ARCH E"`.

- `Custom { width: f64, height: f64, }`

  A custom paper, millimeters.


**Methods**

- `pub(crate) fn size(&self) -> Result<SheetSize>`

<a id="cc_engine-commands-sheets-title_block_type"></a>

### fn `title_block_type`

```rust
pub(crate) fn title_block_type(p: &Project, r: &Ref) -> Result<ElementTypeId>
```

A title block type by id or name.

<a id="cc_engine-commands-sheets-rename_sheet_fields"></a>

### fn `rename_sheet_fields`

```rust
pub(crate) fn rename_sheet_fields(e: &mut EditCtx, types: &[ElementTypeId], renames: &[(String, String)])
```

Sheets on any of the title block `types` keep their per-sheet values
under the parameters' new names (`renames`, `[old, new]` in order).

<a id="cc_engine-commands-sheets-sheetset"></a>

### struct `SheetSet`

```rust
pub struct SheetSet
```

Change a sheet: its number, paper (`size`, `portrait`), title block,
per-sheet field values and issue date.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `sheet: Ref`

  The sheet: id or name.

- `number: Option<String>`

  Sheet number.

- `size: Option<SizeArg>`

  Paper: `"A0"`…`"A4"`, `"ANSI A"`…`"ANSI E"`, `"ARCH A"`…`"ARCH E1"`, `"ARCH E"`,
  or `{width, height}` in millimeters (50 to 5000).

- `portrait: Option<bool>`

  The long side runs up.

- `title_block: Option<Option<Ref>>`

  The title block type (id or name), or `null` for none.

- `fields: Option<serde_json::Map<String, Value>>`

  Values of the title block's per-sheet fields by parameter name: a text sets one, `null` clears it.

- `issue_date: Option<String>`

  Issue date, `YYYY-MM-DD`; empty to clear.

- `revisions: Option<Vec<Ref>>`

  The revisions set on the sheet by hand (id, number as written or
  description), besides those of the clouds in its views; `[]` clears them.


<a id="cc_engine-commands-sheets-sheetfields"></a>

### struct `SheetFields`

```rust
pub struct SheetFields
```

A sheet's title block fields: every field key (`fields`, as `{key}`
in title block texts reads it) with its value on this sheet, the title
block's per-sheet parameters (`params`: name, label, the sheet's value
and the type's default), and the title block's pieces that do not
resolve on this paper (`errors`).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `sheet: Ref`

  The sheet: id or name.


<a id="cc_engine-commands-sheets-titleblockcreate"></a>

### struct `TitleBlockCreate`

```rust
pub struct TitleBlockCreate
```

Create a title block component: a copy of the standard one, or empty
with `empty`. Sheets use it through `sheet_set` `title_block`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `name: String`

  Name of the component and of its first type.

- `empty: bool`

  Start with no pieces.


<a id="cc_engine-commands-sheets-sheetpiecearg"></a>

### enum `SheetPieceArg`

```rust
pub enum SheetPieceArg
```

A 2D piece of a title block or a detail component. A title block's
coordinates are millimeters from the paper's bottom-left corner
(numbers or expressions over the parameters, `SheetWidth` and
`SheetHeight`); a detail component's are meters in its own frame, text
heights too (numbers or expressions over its parameters).

**Traits:** `Debug`, `Clone`, `Deserialize`, `Serialize`, `JsonSchema`

**Variants**

- `Stroke { points: Vec<SketchPointArg>, #[serde(default)] closed: bool, #[serde(default)] weight: Option<ExprArg>, #[serde(default)] color: Option<[u8; 3]>, #[serde(default)] fill: Option<[u8; 3]>, #[serde(default)] pattern: Option<String>, }`

  Lines and arcs through `points`.

- `Nested { component: String, x: ExprArg, y: ExprArg, #[serde(default)] rotation: Option<ExprArg>, #[serde(default)] scale: Option<ExprArg>, #[serde(default)] mirrored: bool, }`

  Another detail component placed inside this one (detail components only).

- `Text { x: ExprArg, y: ExprArg, text: String, #[serde(default)] size: Option<ExprArg>, #[serde(default)] anchor: Option<String>, #[serde(default)] rotation: Option<ExprArg>, }`

  Text with `{fields}`; line breaks start new lines.

- `Image { x: ExprArg, y: ExprArg, width: ExprArg, height: ExprArg, #[serde(default)] image_path: Option<PathBuf>, #[serde(default)] image: Option<String>, }`

  A PNG, JPEG, GIF, BMP or WebP picture filling a rectangle from its bottom-left corner (x, y).


**Methods**

- `pub(crate) fn shape(&self, s: &Session) -> Result<SheetShape>`

<a id="cc_engine-commands-sheets-pattern_arg"></a>

### fn `pattern_arg`

```rust
pub(crate) fn pattern_arg(code: &str) -> Result<cc_core::LinePattern>
```

A dash pattern by its code.

<a id="cc_engine-commands-sheets-def_json"></a>

### fn `def_json`

```rust
pub(crate) fn def_json(def: &ComponentDef) -> Value
```

A definition as queries show it: each title block picture as its
format, size in pixels and `bytes`, not the bytes themselves.

<a id="cc_engine-commands-sheets-push_pieces"></a>

### fn `push_pieces`

```rust
pub(crate) fn push_pieces(def: &mut ComponentDef, shapes: Vec<SheetShape>, name: Option<&str>) -> Result<Vec<usize>>
```

Push `shapes` onto a title block's or detail component's pieces, the
first named `name` (the others `Piece1`, `Piece2`…), and return their
indices; refused whole when they would pass the most pieces it holds.

<a id="cc_engine-commands-sheets-componentsheetpieceadd"></a>

### struct `ComponentSheetPieceAdd`

```rust
pub struct ComponentSheetPieceAdd
```

Add 2D pieces to a title block or detail component (every type of it), in one step.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the title block or detail component: id or name.

- `piece: Option<SheetPieceArg>`

  The piece, by `kind`: `stroke` (`points` as [{u, v, radius}], `closed`,
  `weight`, `color`, `fill`, `pattern`), `text` (`x`, `y`, `text` with
  `{fields}`, `size`, `anchor`: left, center, right or middle,
  `rotation`), `image` (`x`, `y`, `width`, `height`, and `image_path` or
  base64 `image`) or, in a detail component, `nested` (`component`,
  `x`, `y`, `rotation`, `scale`, `mirrored`). A title block's are
  millimeters from the paper's bottom-left corner, as numbers or
  expressions over the parameters, `SheetWidth` and `SheetHeight`; a
  detail component's are meters in its frame.

- `pieces: Vec<SheetPieceArg>`

  More pieces (each as `piece`), added after it in the same step: all
  of them or, when one is refused, none.

- `name: Option<String>`

  Name of the first piece added (default `Piece1`, `Piece2`…).


<a id="cc_engine-commands-sheets-check_nested"></a>

### fn `check_nested`

```rust
pub(crate) fn check_nested(p: &Project, type_ref: &Ref, shapes: &[SheetShape]) -> Result<()>
```

Nested pieces must name detail components that do not hold the
component of `type_ref` (a cycle).

<a id="cc_engine-commands-sheets-check_nested_in"></a>

### fn `check_nested_in`

```rust
pub(crate) fn check_nested_in(p: &Project, component: &str, shapes: &[SheetShape]) -> Result<()>
```

Nested pieces of `shapes` must name detail components that do not hold `component`.

<a id="cc_engine-commands-sheets-componentsheetpieceset"></a>

### struct `ComponentSheetPieceSet`

```rust
pub struct ComponentSheetPieceSet
```

Change a 2D piece of a title block or detail component: `piece` is a merge patch over its
form in `component_get` `def.sheet` (e.g. `{"Text": {"size": "4"}}`, or
`{"Text": {"font": {"family": "Inter", "bold": true}}}`);
an image piece's picture is replaced with `image_path` or `image`, not
by the patch.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the title block: id or name.

- `index: usize`

  The piece's index (in `component_get` `def.sheet`).

- `piece: Option<Value>`

  Merge patch over the piece's shape (without a picture).

- `name: Option<String>`

  New name.

- `image_path: Option<PathBuf>`

  A new picture for an image piece: its file (PNG, JPEG, GIF, BMP or WebP).

- `image: Option<String>`

  A new picture for an image piece: its bytes, base64.

- `add: Vec<SheetPieceArg>`

  Pieces added in the same step (each as `component_sheet_piece_add`
  `piece`; e.g. the other chains of a redrawn sketch); the result lists
  their indices in `added`.


<a id="cc_engine-commands-sheets-componentsheetpiecedelete"></a>

### struct `ComponentSheetPieceDelete`

```rust
pub struct ComponentSheetPieceDelete
```

Delete 2D pieces of a title block or detail component, in one step.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  A type of the title block: id or name.

- `index: Option<usize>`

  The piece's index (in `component_get` `def.sheet`).

- `indices: Vec<usize>`

  More pieces' indices, deleted with `index` in the same step: all of
  them or, when one does not exist, none.


<a id="mod-cc_engine-commands-site"></a>

## `cc_engine::commands::site`

<sub>`crates/cc_engine/src/commands/site.rs`</sub>

The site location (latitude, longitude, elevation, true north and the
postal address) and the map data brought in around it (a site drawing
and context masses from OpenStreetMap).

**Items:** [`site_json`](#cc_engine-commands-site-site_json) · [`SiteGet`](#cc_engine-commands-site-siteget) · [`SiteSet`](#cc_engine-commands-site-siteset) · [`SiteContextImport`](#cc_engine-commands-site-sitecontextimport)

<a id="cc_engine-commands-site-site_json"></a>

### fn `site_json`

```rust
pub fn site_json(s: &Session) -> Value
```

The site as commands show it (`null` when the project has no location).

<a id="cc_engine-commands-site-siteget"></a>

### struct `SiteGet`

```rust
pub struct SiteGet
```

The project's site location: latitude and longitude of the project
origin (degrees, WGS 84), its elevation above sea level (meters), the
angle from project north to true north (degrees counter-clockwise),
the place name, the parts of the postal address, and local time's
offset from UTC in hours (`utc_offset`, null when not set, and
`utc_offset_used`: the one set, else the longitude's nominal time zone,
which the sun uses); `site` is null when no location is set. `address` is the project address line.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

<a id="cc_engine-commands-site-siteset"></a>

### struct `SiteSet`

```rust
pub struct SiteSet
```

Set the project's site location, in one undo step: the latitude and
longitude of the project origin (both needed when the project has no
location yet), its elevation above sea level, true north and the
place and address found by a map search, and the offset from UTC.
Fields left out keep their values. When address parts are given the project address (title
blocks, IFC) is rewritten from them unless `project_address` is false.
`clear` removes the location.

**Traits:** `Debug`, `Default`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `latitude: Option<f64>`

  Latitude of the project origin, degrees (WGS 84, -90 to 90, north positive).

- `longitude: Option<f64>`

  Longitude of the project origin, degrees (WGS 84, -180 to 180, east positive).

- `elevation: Option<f64>`

  Height of the project's elevation 0 above sea level, meters (-500 to 9000).

- `true_north: Option<f64>`

  Angle from project north (+Y) to true north, degrees counter-clockwise.

- `place: Option<String>`

  The place as the map search named it.

- `address: Option<serde_json::Map<String, Value>>`

  Address parts by key (`street`, `number`, `district`, `city`, `region`, `postcode`, `country`); others are refused.

- `project_address: Option<bool>`

  Rewrite the project address from the address parts (default true when `address` is given).

- `utc_offset: Option<Option<f64>>`

  Local time's offset from UTC, hours (-12 to 14; fractions allowed),
  or `null` for the longitude's nominal time zone.

- `clear: Option<bool>`

  Remove the site location (nothing else may be given).


<a id="cc_engine-commands-site-sitecontextimport"></a>

### struct `SiteContextImport`

```rust
pub struct SiteContextImport
```

Bring OpenStreetMap data around the site into a floor plan, in one undo
step: a site drawing (an imported drawing in meters, pinned, under the
model: layers for buildings, streets, paths, railways, water, green
areas, trees and street names) and, unless `masses` is false, a
context mass per building footprint (height from the map's `height` or
`building:levels`, else `default_levels` storeys; no mass floors) of
the "Context" mass type. `data` is the JSON an Overpass query answers
(`[out:json]`, `out geom` or ways with their nodes; the program builds
the query for the square it shows); points are placed with the site
location, which must be set. Map data © OpenStreetMap contributors (ODbL).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `data: Option<String>`

  Overpass JSON text (or `path`).

- `path: Option<PathBuf>`

  Path of a file holding Overpass JSON (or `data`).

- `view: Option<Ref>`

  Floor plan id or name (default: the first floor plan of the lowest level).

- `extent: Option<f64>`

  Half the side of the square kept around the project origin, meters (default: everything given).

- `masses: Option<bool>`

  Make context masses from the building footprints (default true).

- `level_height: Option<f64>`

  Height of a storey, meters, for `building:levels` (default 3).

- `default_levels: Option<f64>`

  Storeys of a building whose height the map does not give (default 2).

- `text_height: Option<f64>`

  Height of street names, meters (default 2).


<a id="mod-cc_engine-commands-sketch"></a>

## `cc_engine::commands::sketch`

<sub>`crates/cc_engine/src/commands/sketch.rs`</sub>

Sketched outlines: the curves of floors, ceilings, roofs and masses
(see `cc_core::sketch`), given to the commands that create them as
`curves`, read with `sketch_get` and drawn again with `sketch_set`.

**Items:** [`CurveArg`](#cc_engine-commands-sketch-curvearg) · [`sketch_of`](#cc_engine-commands-sketch-sketch_of) · [`sketch_error`](#cc_engine-commands-sketch-sketch_error) · [`profile`](#cc_engine-commands-sketch-profile) · [`outline`](#cc_engine-commands-sketch-outline) · [`SketchGet`](#cc_engine-commands-sketch-sketchget) · [`SketchSet`](#cc_engine-commands-sketch-sketchset)

<a id="cc_engine-commands-sketch-curvearg"></a>

### enum `CurveArg`

```rust
pub enum CurveArg
```

A curve of a sketch. Rectangles and polygons become their sides (lines).

**Traits:** `Debug`, `Clone`, `Deserialize`, `Serialize`, `JsonSchema`

**Variants**

- `Line { start: Point, end: Point, }`

  A straight line.

- `Arc { start: Point, end: Point, #[serde(default)] bulge: Option<f64>, #[serde(default)] through: Option<Point>, }`

  A circular arc between two points: by its `bulge` (tan of a quarter of
  the turn, positive counter-clockwise, 1 for a half circle) or a point
  it passes `through`.

- `Circle { center: Point, radius: f64, }`

  A whole circle.

- `Ellipse { center: Point, radii: Point, #[serde(default)] rotation: f64, #[serde(default)] start: f64, #[serde(default)] sweep: Option<f64>, }`

  An ellipse, or a part of it from `start` turning by `sweep` degrees
  (of its parameter angle).

- `Rectangle { corner: Point, opposite: Point, #[serde(default)] rotation: f64, }`

  A rectangle from a corner to the opposite one, turned `rotation`
  degrees about the first corner: four lines.

- `Polygon { center: Point, radius: f64, sides: usize, #[serde(default = "yes")] inscribed: bool, #[serde(default)] rotation: f64, }`

  A regular polygon: its sides as lines.

- `Spline { #[serde(default)] through: Option<Vec<Point>>, #[serde(default)] control: Option<Vec<Point>>, #[serde(default)] closed: bool, }`

  A smooth curve: `through` the points given (at least 2), or by the
  `control` points of its cubic Bézier segments (`p0, c1, c2, p1, c1,
  c2, p2…`, 3n + 1 of them, as `sketch_get` gives it); closed back to
  its first point with `closed` (through points only).


**Methods**

- `pub fn curves(&self) -> Result<Vec<SketchCurve>>`

  The sketch curves this argument draws.

- `pub fn of(curve: &SketchCurve) -> Self`

  The argument that gives back `curve`.


<a id="cc_engine-commands-sketch-sketch_of"></a>

### fn `sketch_of`

```rust
pub fn sketch_of(args: &[CurveArg]) -> Result<Sketch>
```

The sketch the arguments draw.

<a id="cc_engine-commands-sketch-sketch_error"></a>

### fn `sketch_error`

```rust
pub fn sketch_error(e: SketchError) -> EngineError
```

A sketch's error as a command error.

<a id="cc_engine-commands-sketch-profile"></a>

### fn `profile`

```rust
pub fn profile(sketch: &Sketch) -> Result<Profile>
```

The outline and openings of a sketch.

<a id="cc_engine-commands-sketch-outline"></a>

### fn `outline`

```rust
pub fn outline(sketch: &Sketch) -> Result<Vec<DVec2>>
```

The outline of a sketch that takes no openings.

<a id="cc_engine-commands-sketch-sketchget"></a>

### struct `SketchGet`

```rust
pub struct SketchGet
```

The curves an element's outline is drawn with: its sketch, or lines along
its outline and openings when it has none (floors, ceilings, roofs,
masses and the other sketched elements, regions among them). For a wall,
its elevation profile in the wall's elevation frame (`[u, z]`: meters
along its location line from its start and above its base; `frame` is
`wall_elevation`), or the rectangle of its length and height when it has
none (`profile` false). For a property line, its segments in order
(lines and arcs, open or closed).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Element id.


<a id="cc_engine-commands-sketch-sketchset"></a>

### struct `SketchSet`

```rust
pub struct SketchSet
```

Draw an element's outline again from curves (edit its boundary): floors,
roofs and regions take the loops inside the outline as their openings; ceilings
and masses take one loop. The element keeps the curves, so `sketch_get`
gives them back. A terrain's measured points can change in the same
step (`points`). A wall takes the curves as its elevation profile, in its
elevation frame (as `wall_profile_set` does). A property line takes
the curves as its chain of segments, open or closed.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Element id (a floor, ceiling, roof, mass, shaft, terrain, pad, a
  filled or masking region, a property line, or a wall).

- `curves: Vec<CurveArg>`

  The curves, closed into loops.

- `points: Option<Vec<super::topography::Point3>>`

  Terrain only: measured points `[[x, y, z], …]` replacing the current
  ones (points that repeat another in plan are dropped).


<a id="mod-cc_engine-commands-slab_rebar"></a>

## `cc_engine::commands::slab_rebar`

<sub>`crates/cc_engine/src/commands/slab_rebar.rs`</sub>

Slab reinforcement: a mesh, or ring and radial bars, in the top and
bottom layers of floors and foundation slabs, and trimming bars around
their openings.

**Items:** [`TrimBars`](#cc_engine-commands-slab_rebar-trimbars) · [`SlabRebarCreate`](#cc_engine-commands-slab_rebar-slabrebarcreate)

<a id="cc_engine-commands-slab_rebar-trimbars"></a>

### struct `TrimBars`

```rust
pub struct TrimBars
```

Trimming bars around the openings of a slab.

**Traits:** `Debug`, `Clone`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`

**Fields**

- `type_ref: Option<Ref>`

  Bar type id or name (default: the type of the slab's bars).

- `count: Option<u32>`

  Bars along each side of an opening (default 2).

- `spacing: Option<f64>`

  Distance between them, meters (default 0.05; 2" in imperial projects).

- `anchorage: Option<f64>`

  How far each bar reaches past the opening, meters (default: 40 bar diameters).

- `diagonals: Option<bool>`

  A diagonal bar across each corner of the opening (default true).


<a id="cc_engine-commands-slab_rebar-slabrebarcreate"></a>

### struct `SlabRebarCreate`

```rust
pub struct SlabRebarCreate
```

Reinforce slabs: floors and foundation slabs of any boundary. `layout`
is `mesh` (default): straight bars in two directions, `angle` and square
to it, `spacing` (and `cross_spacing`) apart; or `radial`: ring bars
`spacing` apart around `center` and `radial_count` radial bars, with
shorter bars from `intermediate` between them. The bars go in the `top`
and `bottom` layers (`layers`), `cover` inside the faces of the slab's
structure, its edge and its openings: each bar is clipped to the true
boundary (arcs and circles as drawn), so every bar has its own length
(`element_get` lists a set's `derived.bars` by length). `hook` bends the
ends of mesh bars at the slab's edge. Bars longer than `max_length` are
lap spliced, neighbouring splices staggered. A slab with openings gets
trimming bars around them (`trim`; `false` for none). One set per layer
and direction, in one undo step; the bars follow the slab. Without
`slabs`, the structural floors (`floor_create` `structural`) and the
foundation slabs are reinforced.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `slabs: Vec<u64>`

  Floor and foundation slab ids (default: the structural floors and the foundation slabs
  of `level`, or of the project).

- `level: Option<Ref>`

  Level id or name, when no slabs are given.

- `layout: Option<String>`

  `mesh` (default) or `radial`.

- `layers: Option<String>`

  The layers reinforced: `both` (default), `top` or `bottom`.

- `type_ref: Option<Ref>`

  Bar type id or name (default: the type nearest 10 mm; 1/2" in imperial projects).

- `cross_type: Option<Ref>`

  Bar type of the second direction of a mesh, or of the radial bars (default: `type`).

- `spacing: Option<f64>`

  Distance between the bars of a mesh, or between ring bars, meters (default 0.15; 6" in
  imperial projects).

- `cross_spacing: Option<f64>`

  Distance between the bars of the second direction of a mesh (default: `spacing`).

- `angle: Option<f64>`

  Direction of the first bars of a mesh, degrees from the plan's X axis (default 0); the
  second direction is square to it. The first direction is the outer layer.

- `hook: Option<f64>`

  Bend at the ends of mesh bars on the slab's edge, meters: positive towards the middle of
  the slab (down for top bars, up for bottom ones), negative out of it (into the wall
  above or below). Default 0: straight ends.

- `center: Option<[f64; 2]>`

  `radial`: the center of the rings and radial bars (default: the middle of the slab).

- `radial_count: Option<u32>`

  `radial`: the number of radial bars (default: as many as keep them `spacing` apart at
  the edge).

- `start: Option<f64>`

  `radial`: the radius the radial bars start at, meters (default 0: the center).

- `intermediate: Option<f64>`

  `radial`: the radius from which a shorter bar runs between each two radial bars (default
  0: none).

- `cover: Option<f64>`

  Concrete cover, meters (default 0.025; 1 1/2" in imperial projects).

- `trim: Option<Value>`

  Trimming bars around openings: their values, or `false` for none (default: two bars along
  each side reaching 40 diameters past the opening, and a diagonal across each corner).

- `max_length: Option<f64>`

  Longest bar, meters (default: the stock length, 12 m, or 40' in imperial projects):
  longer bars are lap spliced. 0 keeps whole bars.

- `lap: Option<f64>`

  Lap length of the splices, meters (default: 40 bar diameters).

- `partition: Option<String>`

  The part of the structure the sets belong to (e.g. "FOUNDATION", "BOTTOM SLAB"), which
  schedules filter and group by (default: none).


<a id="mod-cc_engine-commands-stair"></a>

## `cc_engine::commands::stair`

<sub>`crates/cc_engine/src/commands/stair.rs`</sub>

Stairs: creating them in any shape, checking their steps and adding the
railings that follow them.

**Items:** [`SHAPES`](#cc_engine-commands-stair-shapes) · [`StairCreate`](#cc_engine-commands-stair-staircreate) · [`StairCheck`](#cc_engine-commands-stair-staircheck) · [`issue_text`](#cc_engine-commands-stair-issue_text) · [`StairRailingsAdd`](#cc_engine-commands-stair-stairrailingsadd) · [`RailingHostSet`](#cc_engine-commands-stair-railinghostset)

<a id="cc_engine-commands-stair-shapes"></a>

### const `SHAPES`

```rust
pub const SHAPES: [(&str, StairShape); 6]
```

Names of the stair shapes in commands.

<a id="cc_engine-commands-stair-staircreate"></a>

### struct `StairCreate`

```rust
pub struct StairCreate
```

Create a stair starting at `start` (the middle of its first riser) and
rising along `direction` up to the level above (or `height`). Risers and
treads follow the type (the fewest risers within its maximum, and a fixed
tread or one from Blondel's formula `2 × riser + tread`) unless `risers`
or `tread` set them: the riser height is then the height over the risers.
`shape` lays it out straight, with a landing, L- or U-shaped, in three
flights round two landings, or around a center. The top floor is the last
step: a stair ends with a riser, not a tread.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `start: Point`

  Start of the run (center of the first step's edge).

- `direction: Option<f64>`

  Direction of the first flight in plan, degrees counter-clockwise from +X.

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `type_ref: Option<Ref>`

  Type id or name (default: the category's default type).

- `height: Option<f64>`

  Height when there is no level above (default 3; 10'-0" in imperial projects).

- `top_level: Option<Ref>`

  Level the stair rises to (default: the level above).

- `shape: Option<String>`

  Plan shape: `straight` (default), `straight_landing`, `l_shaped`,
  `u_shaped`, `three_flight` (up, across and back, with a landing at
  each corner) or `spiral`.

- `turn: Option<String>`

  Side the stair turns to, walking up: `left` (default) or `right`.

- `risers: Option<u32>`

  Riser count (default: the fewest within the type's maximum riser).

- `tread: Option<f64>`

  Tread depth, meters (default: the type's).

- `split: Option<u32>`

  Risers of the first flight (default: half of them; a third on a three-flight stair).

- `split2: Option<u32>`

  Risers of the middle flight of a three-flight stair (default: half of those left).

- `landing: Option<f64>`

  Landing depth along the first flight, meters (default: the stair width).

- `gap: Option<f64>`

  Clear gap between the flights of a U-shaped stair, meters (default 0.1; 4" in imperial projects).

- `winders: Option<u32>`

  Winder treads in the corner of an L-shaped stair instead of a landing (2 to 6).

- `inner_radius: Option<f64>`

  Radius of the inner edge of a spiral stair, meters (default 0.15; 6" in imperial projects).

- `posts: Option<Vec<Vec<String>>>`

  Posts under the landings of an assembled stair, down to its base: a
  list per landing (up the stair) of places round its edge, named
  walking onto it (front: where the stair arrives; inner: the side it
  turns to): `front_outer`, `front`, `front_inner`, `inner`,
  `back_inner`, `back`, `back_outer`, `outer`. Only places its beams
  reach take a post (see `stair_check`); none by default.

- `numbers: Option<bool>`

  Number the steps in plans: the treads (winders included, landings
  not) and the floor the stair arrives at (default false).

- `number_start: Option<i32>`

  Number of the first tread (default 1), from -9999 to 9999: another
  value continues the count of a stair below, for instance.


**Methods**

- `pub fn layout(&self, defaults: &cc_core::Defaults) -> Result<StairLayout>`

  The plan layout these parameters ask for.


<a id="cc_engine-commands-stair-staircheck"></a>

### struct `StairCheck`

```rust
pub struct StairCheck
```

Check a stair's steps: riser count and height, tread on the walking line,
Blondel's step `2 × riser + tread` and the rules of its type they break
(riser out of range, short tread, step out of the Blondel range, short
landing). `landings` lists each landing's elevation and the places round
its edge where a post can stand under an assembled stair (where its
beams reach the edge), with their plan points and whether one stands there.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Stair element id.


<a id="cc_engine-commands-stair-issue_text"></a>

### fn `issue_text`

```rust
pub fn issue_text(issue: &cc_core::StairIssue) -> String
```

A broken stair rule in words.

<a id="cc_engine-commands-stair-stairrailingsadd"></a>

### struct `StairRailingsAdd`

```rust
pub struct StairRailingsAdd
```

Add railings along the sides of a stair or a ramp: they follow its
flights, landings and turns (at the pitch of the nosings on stairs), and
go with it when it changes, moves or is deleted.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Stair or ramp element id.

- `side: Option<String>`

  `left`, `right` or `both` (default), walking up.

- `type_ref: Option<Ref>`

  Railing type id or name (default: the category's default type).

- `inset: Option<f64>`

  Distance in from the edge of the stair, meters (default 0.05).

- `near: Option<Point>`

  A point `[x, y]` in plan: without `side`, the railing goes on the
  side nearest it (where a click picked the stair).


<a id="cc_engine-commands-stair-railinghostset"></a>

### struct `RailingHostSet`

```rust
pub struct RailingHostSet
```

Put a railing on a stair or ramp (`host`), or take it off (`detach`).
On a host it follows the host's `side` (default: the side its path runs
nearest), `inset` in from the edge, and moves, turns and goes with it;
taken off, it keeps the path it had in plan, at its level plus
`base_offset`. A hosted railing can also change only its side or inset.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `id: u64`

  Railing element id.

- `host: Option<u64>`

  Stair or ramp element id to follow.

- `detach: bool`

  Take the railing off its host.

- `side: Option<String>`

  `left` or `right`, walking up.

- `inset: Option<f64>`

  Distance in from the edge of the host, meters (default 0.05, or the railing's own).


<a id="mod-cc_engine-commands-steel_building"></a>

## `cc_engine::commands::steel_building`

<sub>`crates/cc_engine/src/commands/steel_building.rs`</sub>

Parametric steel buildings (see `cc_core::steel_building`): the host
element and the catalog types its members get by default.

**Items:** [`FRAME_DEFAULT`](#cc_engine-commands-steel_building-frame_default) · [`SECONDARY_DEFAULT`](#cc_engine-commands-steel_building-secondary_default) · [`new_steel_building_type`](#cc_engine-commands-steel_building-new_steel_building_type) · [`SecondaryMembers`](#cc_engine-commands-steel_building-secondarymembers) · [`SteelBuildingCreate`](#cc_engine-commands-steel_building-steelbuildingcreate) · [`derived`](#cc_engine-commands-steel_building-derived)

<a id="cc_engine-commands-steel_building-frame_default"></a>

### const `FRAME_DEFAULT`

```rust
pub const FRAME_DEFAULT: (&str, &str)
```

Columns and rafters by default: (series, designation).

<a id="cc_engine-commands-steel_building-secondary_default"></a>

### const `SECONDARY_DEFAULT`

```rust
pub const SECONDARY_DEFAULT: (&str, &str)
```

Purlins and girts by default.

<a id="cc_engine-commands-steel_building-new_steel_building_type"></a>

### fn `new_steel_building_type`

```rust
pub fn new_steel_building_type(id: ElementTypeId) -> ElementType
```

The type a project gets with its first steel building.

<a id="cc_engine-commands-steel_building-secondarymembers"></a>

### struct `SecondaryMembers`

```rust
pub struct SecondaryMembers
```

Purlins or girts.

**Traits:** `Debug`, `Clone`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`

**Fields**

- `type_ref: Option<Ref>`

  Beam type id or name (default: the catalog's `Ue 150x60x20x2,00`, made when missing).

- `spacing: Option<f64>`

  Distance between lines, meters, 0.3 to 10 (default 1.5): purlins
  along the rafter's plan run, girts up the wall.


<a id="cc_engine-commands-steel_building-steelbuildingcreate"></a>

### struct `SteelBuildingCreate`

```rust
pub struct SteelBuildingCreate
```

Create a parametric steel building: portal frames (two columns and the
rafters of a gable or mono-pitch roof) every `bay_spacing` along it,
purlins on the roof and girts on both long sides, as ordinary columns
and beams the building keeps in step with its parameters (`element_set`
regenerates them, keeping their ids). A member edited or deleted by hand
is detached and left alone. Default types come from the profile catalog
(`W310x38,7` for columns and rafters, `Ue 150x60x20x2,00` for purlins and
girts), made when missing. Out-of-range values are refused. One undo
step; returns the building's `id` and its `members`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `origin: Option<Point>`

  Plan point `[x, y]` of the first frame's left column (default `[0, 0]`).

- `rotation: Option<f64>`

  Turn of the span direction, degrees counter-clockwise (default 0).

- `span: Option<f64>`

  Column axis to column axis, meters, 2 to 100 (default 20).

- `eave_height: Option<f64>`

  Underside of the rafters at the columns above the level, meters, 1 to 50 (default 6).

- `slope_percent: Option<f64>`

  Roof slope, percent, 0 to 100 (default 10).

- `roof: Option<String>`

  `gable` (ridge at mid-span, default) or `mono` (rising toward the far columns).

- `bays: Option<u32>`

  Bays, 1 to 100 (default 5); there is one frame more.

- `bay_spacing: Option<f64>`

  Frame to frame, meters, 1 to 30 (default 6).

- `column_type: Option<Ref>`

  Column type id or name (default: catalog `W310x38,7`).

- `rafter_type: Option<Ref>`

  Rafter (beam) type id or name (default: catalog `W310x38,7`).

- `purlins: Option<Option<SecondaryMembers>>`

  Purlins `{ "type", "spacing" }`, or `null` for none (default: on).

- `girts: Option<Option<SecondaryMembers>>`

  Girts on both long sides `{ "type", "spacing" }`, or `null` for none (default: on).


<a id="cc_engine-commands-steel_building-derived"></a>

### fn `derived`

```rust
pub(crate) fn derived(p: &cc_core::Project, b: &SteelBuilding, out: &mut serde_json::Map<String, Value>)
```

`element_get`'s derived values of a building: its member ids by role
kind, how many roles are detached and whether the layout reached the
member limit (`at_limit`).

<a id="mod-cc_engine-commands-strip_rebar"></a>

## `cc_engine::commands::strip_rebar`

<sub>`crates/cc_engine/src/commands/strip_rebar.rs`</sub>

Strip footing reinforcement: bars across and along the footing slab,
and stirrups, side bars and longitudinal bars for the beam on top.

**Items:** [`StripBeamBars`](#cc_engine-commands-strip_rebar-stripbeambars) · [`StripRebarCreate`](#cc_engine-commands-strip_rebar-striprebarcreate)

<a id="cc_engine-commands-strip_rebar-stripbeambars"></a>

### struct `StripBeamBars`

```rust
pub struct StripBeamBars
```

The bars of the beam on top of a strip footing (or of the whole section
of a strip without one).

**Traits:** `Debug`, `Clone`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`

**Fields**

- `type_ref: Option<Ref>`

  Bar type id or name of the longitudinal and side bars (default: the type nearest 10 mm;
  1/2" in imperial projects).

- `top: Option<u32>`

  Longitudinal bars along the top of the beam (default 2; 0 for none).

- `bottom: Option<u32>`

  Longitudinal bars along its bottom, in the footing (default 0: the footing's own bars).

- `sides: Option<u32>`

  Side bars on each side face (default 0).

- `stirrup_type: Option<Ref>`

  Stirrup type id or name (default: the type nearest 5 mm; 3/8" in imperial projects).

- `stirrups: Option<f64>`

  Stirrup spacing along the strip, meters (default 0.15; 6" in imperial projects; 0 for
  none). The stirrups run over the full height of the section, in the width of the beam.

- `hook: Option<f64>`

  The angle the two hooks that close each stirrup are bent by, degrees, 90 to 180
  (default 135); 0 for none.

- `tail: Option<f64>`

  The straight end of each stirrup hook, in bar diameters (default 10; at least 5 cm).


<a id="cc_engine-commands-strip_rebar-striprebarcreate"></a>

### struct `StripRebarCreate`

```rust
pub struct StripRebarCreate
```

Reinforce strip footings, straight or arc: bars across the footing
(`transverse_spacing` apart along it; radial in an arc strip) and bars
along it (`longitudinal_spacing` apart across it; ring bars in an arc
strip, each as long as the arc at its own radius), in the bottom and
top `layers`. A top bar across the footing follows its top, up the
slopes of a haunched section and flat between the faces of its beam, and
its ends turn down to the bottom layer, closing the edges. The bars
along a haunched footing follow the slopes, and leave the beam to its
own: `beam` gives it stirrups over the full height of the section
(closed by two hooks, `hook` and `tail`), top,
bottom and side bars (a haunched strip gets stirrups and two top bars
by default; `false` for none). Bars along the strip longer than
`max_length` are lap spliced, neighbouring splices staggered. One set
per layer and direction, in one undo step; the bars follow the strip.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `strips: Vec<u64>`

  Strip footing ids (default: those of `level`, or of the project).

- `level: Option<Ref>`

  Level id or name, when no strips are given.

- `layers: Option<String>`

  The layers of the footing reinforced: `both` (default), `top` or `bottom`.

- `type_ref: Option<Ref>`

  Bar type id or name of the bars across the footing (default: the type nearest 10 mm; 1/2"
  in imperial projects).

- `longitudinal_type: Option<Ref>`

  Bar type of the bars along the footing (default: `type`).

- `transverse_spacing: Option<f64>`

  Distance between the bars across the footing, along it, meters (default 0.15; 6" in
  imperial projects; 0 for none).

- `longitudinal_spacing: Option<f64>`

  Distance between the bars along the footing, across it, meters (default 0.15; 0 for
  none).

- `beam: Option<Value>`

  The bars of the beam part: their values, or `false` for none.

- `cover: Option<f64>`

  Concrete cover, meters (default 0.025; 1 1/2" in imperial projects).

- `max_length: Option<f64>`

  Longest bar along the strip, meters (default: the stock length, 12 m, or 40' in imperial
  projects): longer bars are lap spliced. 0 keeps whole bars.

- `lap: Option<f64>`

  Lap length of the splices, meters (default: 40 bar diameters).

- `lap_at_joins: Option<bool>`

  Run the bars along the strip half a lap past each end joined to another strip that
  carries on in the same line (the strips of a ring footing), so the bars of the two
  lap there (default false: they stop the cover short of the end). The lap is `lap`,
  or 40 bar diameters where bars are kept whole (`max_length` 0).

- `partition: Option<String>`

  The part of the structure the sets belong to (e.g. "FOUNDATION", "WALL"), which
  schedules filter and group by (default: none).


<a id="mod-cc_engine-commands-structure"></a>

## `cc_engine::commands::structure`

<sub>`crates/cc_engine/src/commands/structure.rs`</sub>

Structural layout from grids: columns at grid intersections and beams
between the columns along grid lines or in a given order.

**Items:** [`SAME`](#cc_engine-commands-structure-same) · [`grids_with_ids`](#cc_engine-commands-structure-grids_with_ids) · [`crossing`](#cc_engine-commands-structure-crossing) · [`intersections`](#cc_engine-commands-structure-intersections) · [`columns_on`](#cc_engine-commands-structure-columns_on) · [`beam_exists`](#cc_engine-commands-structure-beam_exists) · [`ColumnsAtGrids`](#cc_engine-commands-structure-columnsatgrids) · [`BeamsOnGrids`](#cc_engine-commands-structure-beamsongrids) · [`BeamsBetweenColumns`](#cc_engine-commands-structure-beamsbetweencolumns) · [`SlabJoinSupports`](#cc_engine-commands-structure-slabjoinsupports) · [`StructureNumber`](#cc_engine-commands-structure-structurenumber)

<a id="cc_engine-commands-structure-same"></a>

### const `SAME`

```rust
pub(crate) const SAME: f64
```

Points closer than this are the same place (1 cm).

<a id="cc_engine-commands-structure-grids_with_ids"></a>

### fn `grids_with_ids`

```rust
pub(crate) fn grids_with_ids(p: &Project, ids: &[u64]) -> Result<Vec<(ElementId, (DVec2, DVec2))>>
```

The grids named by `ids` with their lines, or every grid when none are given.

<a id="cc_engine-commands-structure-crossing"></a>

### fn `crossing`

```rust
pub(crate) fn crossing((a0, a1): (DVec2, DVec2), (b0, b1): (DVec2, DVec2)) -> Option<DVec2>
```

Where segments `a` and `b` cross (ends included), if they are not parallel.

<a id="cc_engine-commands-structure-intersections"></a>

### fn `intersections`

```rust
pub(crate) fn intersections(lines: &[(DVec2, DVec2)]) -> Vec<DVec2>
```

Every intersection of the lines, each place once.

<a id="cc_engine-commands-structure-columns_on"></a>

### fn `columns_on`

```rust
pub(crate) fn columns_on(p: &Project, level: LevelId) -> Vec<(ElementId, DVec2)>
```

Columns of `level` with their centers.

<a id="cc_engine-commands-structure-beam_exists"></a>

### fn `beam_exists`

```rust
pub(crate) fn beam_exists(p: &Project, level: LevelId, a: DVec2, b: DVec2) -> bool
```

Whether a beam of `level` already runs between `a` and `b` (either way).

<a id="cc_engine-commands-structure-columnsatgrids"></a>

### struct `ColumnsAtGrids`

```rust
pub struct ColumnsAtGrids
```

Place a column at every intersection of grid lines on a level, skipping
places that already have a column. Returns the new ids (`created`) and how
many intersections were skipped.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `grids: Vec<u64>`

  Grid ids (default: every grid).

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `type_ref: Option<Ref>`

  Column type id or name (default: the category's default type).

- `rotation: Option<f64>`

  Rotation in plan, degrees.

- `height: Option<f64>`

  Unconnected height (default: the level's height).

- `top_level: Option<Ref>`

  Level the tops are attached to (default: the level above).

- `top_offset: Option<f64>`

  Offset of the tops from `top_level`, meters.

- `structural: Option<bool>`

  Load-bearing (default true).


<a id="cc_engine-commands-structure-beamsongrids"></a>

### struct `BeamsOnGrids`

```rust
pub struct BeamsOnGrids
```

Place beams along grid lines: on each grid, a beam between each pair of
neighboring columns of the level whose centers lie on it. Spans that
already have a beam are skipped.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `grids: Vec<u64>`

  Grid ids (default: every grid).

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `type_ref: Option<Ref>`

  Beam type id or name (default: the category's default type).

- `top_offset: Option<f64>`

  Top of the beams above the level, meters (default: the level height).


<a id="cc_engine-commands-structure-beamsbetweencolumns"></a>

### struct `BeamsBetweenColumns`

```rust
pub struct BeamsBetweenColumns
```

Place beams from column to column in the order given (a chain), on the
level of the first column. Spans that already have a beam are skipped.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `columns: Vec<u64>`

  Column ids, at least two, in the order to connect.

- `type_ref: Option<Ref>`

  Beam type id or name (default: the category's default type).

- `top_offset: Option<f64>`

  Top of the beams above the level, meters (default: the level height).


<a id="cc_engine-commands-structure-slabjoinsupports"></a>

### struct `SlabJoinSupports`

```rust
pub struct SlabJoinSupports
```

Join each slab with the structure that carries it: beams, structural
columns and structural walls whose bodies overlap it (default: every
floor, or every floor of `level`). Beams and columns cut the slab, the
slab cuts walls, and the shared volume counts once. Pairs already joined
are left as they are.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `floors: Vec<u64>`

  Floor ids (default: every floor, or those of `level`).

- `level: Option<Ref>`

  Level id or name, when no floors are given.


<a id="cc_engine-commands-structure-structurenumber"></a>

### struct `StructureNumber`

```rust
pub struct StructureNumber
```

Number the marks of beams, columns and pad footings (default: all three)
in reading order: horizontal beams top to bottom then left to right,
the other beams left to right then top to bottom, columns and footings
top to bottom then left to right. Marks are a prefix per category (`V`,
`P`, `S` in Portuguese; `B`, `C`, `F` in English) and a number.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `categories: Vec<String>`

  Categories to number: `beam`, `column` and/or `foundation` (default: all three).

- `level: Option<Ref>`

  Level id or name (default: every level, numbered as one sequence per category).


<a id="mod-cc_engine-commands-structure_material"></a>

## `cc_engine::commands::structure_material`

<sub>`crates/cc_engine/src/commands/structure_material.rs`</sub>

Column and beam types by structural material (concrete, steel, timber):
the first type of a material, else a default made from the profile
catalog (steel `W200x26,6`, timber `MLC 9x32`) or a 20 x 40 concrete
rectangle, in one undo step.

**Items:** [`material_arg`](#cc_engine-commands-structure_material-material_arg) · [`member_category`](#cc_engine-commands-structure_material-member_category) · [`structural_type`](#cc_engine-commands-structure_material-structural_type) · [`catalog_type`](#cc_engine-commands-structure_material-catalog_type) · [`catalog_type_turned`](#cc_engine-commands-structure_material-catalog_type_turned) · [`catalog_type_placed`](#cc_engine-commands-structure_material-catalog_type_placed) · [`StructuralTypeFor`](#cc_engine-commands-structure_material-structuraltypefor) · [`type_or_row`](#cc_engine-commands-structure_material-type_or_row) · [`type_or_turned_row`](#cc_engine-commands-structure_material-type_or_turned_row)

<a id="cc_engine-commands-structure_material-material_arg"></a>

### fn `material_arg`

```rust
pub(crate) fn material_arg(code: &str) -> Result<StructuralMaterial>
```

<a id="cc_engine-commands-structure_material-member_category"></a>

### fn `member_category`

```rust
pub(crate) fn member_category(code: &str) -> Result<Category>
```

<a id="cc_engine-commands-structure_material-structural_type"></a>

### fn `structural_type`

```rust
pub(crate) fn structural_type(s: &mut Session, category: Category, material: StructuralMaterial) -> Result<(ElementTypeId, bool)>
```

The type of `category` new `material` members get: the first one of the
material, else a default made in one undo step. Returns it and whether it was made.

<a id="cc_engine-commands-structure_material-catalog_type"></a>

### fn `catalog_type`

```rust
pub(crate) fn catalog_type(s: &mut Session, category: Category, series: &str, designation: &str) -> Result<ElementTypeId>
```

The first `category` type whose profile is catalog row `designation` of
`series`, its profile not turned, else one made from the row (the
profile imported when the project lacks it). What it makes takes undo
steps of its own: callers squash them into theirs.

<a id="cc_engine-commands-structure_material-catalog_type_turned"></a>

### fn `catalog_type_turned`

```rust
pub(crate) fn catalog_type_turned(s: &mut Session, category: Category, row: (&str, &str), rotation_deg: f64) -> Result<ElementTypeId>
```

`catalog_type` with the profile turned `rotation_deg` (90 lays a
beam's section on its side: its depth runs across, its width up).

<a id="cc_engine-commands-structure_material-catalog_type_placed"></a>

### fn `catalog_type_placed`

```rust
pub(crate) fn catalog_type_placed(s: &mut Session, category: Category, (series, designation): (&str, &str), rotation_deg: f64, mirror: bool) -> Result<ElementTypeId>
```

`catalog_type_turned` with the profile also mirrored when `mirror`
(before it is turned: a channel laid on its side with 90 opens upward,
and downward when mirrored).

<a id="cc_engine-commands-structure_material-structuraltypefor"></a>

### struct `StructuralTypeFor`

```rust
pub struct StructuralTypeFor
```

The column or beam type new members of a structural material get: the
first type of that material, else a default made in one undo step
(steel `W200x26,6`, timber `MLC 9x32` from the profile catalog, concrete
a 0.20 x 0.40 rectangle named `20x40`). Returns its `id`, `name` and
whether it was `created`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `category: String`

  `column` or `beam`.

- `material: String`

  `concrete`, `steel` or `timber`.


<a id="cc_engine-commands-structure_material-type_or_row"></a>

### fn `type_or_row`

```rust
pub(crate) fn type_or_row(s: &mut Session, given: Option<ElementTypeId>, category: Category, (series, row): (&str, &str)) -> Result<ElementTypeId>
```

The given type, else the catalog row's (made when missing).

<a id="cc_engine-commands-structure_material-type_or_turned_row"></a>

### fn `type_or_turned_row`

```rust
pub(crate) fn type_or_turned_row(s: &mut Session, given: Option<ElementTypeId>, category: Category, row: (&str, &str), rotation_deg: f64) -> Result<ElementTypeId>
```

`type_or_row` with the row's type turned `rotation_deg` (see `catalog_type_turned`).

<a id="mod-cc_engine-commands-sun"></a>

## `cc_engine::commands::sun`

<sub>`crates/cc_engine/src/commands/sun.rs`</sub>

The sun of a view (see `cc_core::sun`): its settings as commands show
and take them (`view_get`, `view_set`), where it stands, the frames of a
study, and the project's named presets.

**Items:** [`SunArg`](#cc_engine-commands-sun-sunarg) · [`apply_sun`](#cc_engine-commands-sun-apply_sun) · [`mode_json`](#cc_engine-commands-sun-mode_json) · [`sun_json`](#cc_engine-commands-sun-sun_json) · [`sun_arg`](#cc_engine-commands-sun-sun_arg) · [`view_sun_json`](#cc_engine-commands-sun-view_sun_json) · [`SunPosition`](#cc_engine-commands-sun-sunposition) · [`utc_offset`](#cc_engine-commands-sun-utc_offset) · [`SunFrames`](#cc_engine-commands-sun-sunframes) · [`SunPresetsList`](#cc_engine-commands-sun-sunpresetslist) · [`SunPresetSave`](#cc_engine-commands-sun-sunpresetsave) · [`SunPresetRename`](#cc_engine-commands-sun-sunpresetrename) · [`SunPresetDelete`](#cc_engine-commands-sun-sunpresetdelete)

<a id="cc_engine-commands-sun-sunarg"></a>

### struct `SunArg`

```rust
pub struct SunArg
```

A view's sun as commands take it (`view_set` `sun`, `sun_preset_save`):
every field is optional and changes only what it names. The fields a
mode has: `still` `date` and `time`; `single_day` `date`, `from`, `to`,
`sunrise_to_sunset` and `interval`; `multi_day` `from_date`, `to_date`,
`from`, `to`, `sunrise_to_sunset` and `interval`; `lighting` `azimuth`,
`altitude` and `relative_to_view`. `frame`, `show_path`, `shadows` and
`ground` belong to every mode. Dates and times are local to the site.

**Traits:** `Debug`, `Clone`, `Default`, `PartialEq`, `Deserialize`, `Serialize`, `JsonSchema`

**Fields**

- `preset: Option<String>`

  Take the mode and its values from this project preset (by name); the other fields given apply on top.

- `mode: Option<String>`

  `still` (one moment), `single_day` (a study over one day), `multi_day`
  (a study over several days), `lighting` (a light from a direction
  given by hand) or `conventional`: the façade drawing's sun, a
  lighting relative to the view (azimuth 225, altitude atan(1/√2) ≈
  35.26) whose rays run along a cube's diagonal from over the viewer's
  left shoulder, so a shadow falls down and to the right as far as its
  caster stands in front of the face (`view_get` shows it as
  `lighting`, with `derived.conventional`). Another mode starts from
  its defaults, keeping the date; `conventional` always resets the
  light's direction.

- `date: Option<String>`

  Still and single day: the date, `YYYY-MM-DD`.

- `time: Option<String>`

  Still: the time of day, `HH:MM`.

- `from_date: Option<String>`

  Multi day: the first date, `YYYY-MM-DD`.

- `to_date: Option<String>`

  Multi day: the last date, `YYYY-MM-DD` (not before `from_date`).

- `from: Option<String>`

  Single and multi day: the first time of each day, `HH:MM` (with a
  day, week or month step, the time of every frame).

- `to: Option<String>`

  Single and multi day: the last time of each day, `HH:MM` (not before `from`).

- `sunrise_to_sunset: Option<bool>`

  Single and multi day: from sunrise to sunset instead of `from` to `to`
  (12:00 with a day, week or month step).

- `interval: Option<String>`

  Single and multi day: the step between frames: `minutes_15`,
  `minutes_30`, `minutes_45` or `hour`; several days also take `day`,
  `week` or `month`.

- `azimuth: Option<f64>`

  Lighting: degrees clockwise seen from above, from true north or, with
  `relative_to_view`, from the direction the view looks along (any
  number, kept within 0 to 360).

- `altitude: Option<f64>`

  Lighting: degrees above the horizon, 0 to 90.

- `relative_to_view: Option<bool>`

  Lighting: measure the azimuth from the direction the view looks along (default true).

- `frame: Option<u32>`

  The frame of a study shown, from 0 (kept within the frames when read).

- `show_path: Option<bool>`

  Draw the sun path diagram.

- `shadows: Option<bool>`

  Cast shadows: in 3D views, and in plans, elevations and sections
  drawn in the shaded, consistent colors or textures style.

- `ground: Option<Option<Ref>>`

  The level whose plane receives the shadows (id or name), or `null` for the lowest level.


<a id="cc_engine-commands-sun-apply_sun"></a>

### fn `apply_sun`

```rust
pub(crate) fn apply_sun(p: &Project, current: Option<&SunSettings>, arg: &SunArg) -> Result<SunSettings>
```

`current` (or the default sun) changed by `arg`, checked: unknown names,
unreadable dates and times, fields the mode does not have and values out
of range are refused, never repaired.

<a id="cc_engine-commands-sun-mode_json"></a>

### fn `mode_json`

```rust
pub fn mode_json(mode: &SunMode) -> Map<String, Value>
```

A mode in the friendly form: `mode` and the fields it has.

<a id="cc_engine-commands-sun-sun_json"></a>

### fn `sun_json`

```rust
pub fn sun_json(project: &Project, sun: &SunSettings) -> Value
```

A view's sun in the friendly form (what `view_get` shows and `view_set` takes).

<a id="cc_engine-commands-sun-sun_arg"></a>

### fn `sun_arg`

```rust
pub fn sun_arg(project: &Project, sun: &SunSettings) -> SunArg
```

The argument that makes `sun` from any settings: every field of its
mode and the common ones (the inverse of applying a `SunArg`).

<a id="cc_engine-commands-sun-view_sun_json"></a>

### fn `view_sun_json`

```rust
pub(crate) fn view_sun_json(p: &Project, v: &View) -> Value
```

A view's sun as `view_get` shows it: `null`, or the friendly form plus
`derived` (where it stands for the current frame).

<a id="cc_engine-commands-sun-sunposition"></a>

### struct `SunPosition`

```rust
pub struct SunPosition
```

Where the sun stands: for a view with a sun, at its current frame (or
its lighting direction); else on `date` at `time` (local) at the
project's site, or at `latitude`, `longitude` and `utc_offset` given
here (a longitude given without an offset takes its nominal time zone).
Returns the azimuth (degrees clockwise from true north), the altitude
(degrees above the horizon, no refraction), `above_horizon`, the unit
`direction` towards the sun in project coordinates (true north
applied), sunrise and sunset that day (`HH:MM`, or null with `polar`
`day` or `night`), and `site_known` (false: the equator at Greenwich).

**Traits:** `Debug`, `Default`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `view: Option<Ref>`

  A view with a sun (id or name); or give `date` and `time`.

- `date: Option<String>`

  The date, `YYYY-MM-DD`.

- `time: Option<String>`

  The local time of day, `HH:MM`.

- `latitude: Option<f64>`

  Latitude, degrees (-90 to 90, north positive), instead of the site's.

- `longitude: Option<f64>`

  Longitude, degrees (-180 to 180, east positive), instead of the site's.

- `utc_offset: Option<f64>`

  Local time's offset from UTC, hours (-12 to 14), instead of the site's.


<a id="cc_engine-commands-sun-utc_offset"></a>

### fn `utc_offset`

```rust
pub(crate) fn utc_offset(v: f64) -> Result<f64>
```

An offset from UTC within range.

<a id="cc_engine-commands-sun-sunframes"></a>

### struct `SunFrames`

```rust
pub struct SunFrames
```

The frames of a view's sun study, in time order: `count` (all of them,
at most 5000; 0 for lighting, 1 for a still sun) and the first `limit`
as `{index, date, time, azimuth, altitude}`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `view: Ref`

  A view with a sun (id or name).

- `limit: Option<usize>`

  Most frames listed (default 500, at most 5000).


<a id="cc_engine-commands-sun-sunpresetslist"></a>

### struct `SunPresetsList`

```rust
pub struct SunPresetsList
```

The project's sun presets: each `name` with its mode in the form
`view_set` `sun` takes (a view takes one with `"sun": {"preset": name}`).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

<a id="cc_engine-commands-sun-sunpresetsave"></a>

### struct `SunPresetSave`

```rust
pub struct SunPresetSave
```

Save a sun preset, in one undo step: the mode and its values (dates,
times, step or light direction; not the frame, path, shadows or
ground) of a view's sun, or of `sun` applied to the default sun. A
preset of the same name is replaced only with `replace`; a project
keeps at most 200.

**Traits:** `Debug`, `Default`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `name: String`

  Name of the preset.

- `view: Option<Ref>`

  A view whose sun is saved (id or name); or give `sun`.

- `sun: Option<SunArg>`

  The sun to save, as `view_set` takes it.

- `replace: bool`

  Replace a preset of the same name (default false: refused).


<a id="cc_engine-commands-sun-sunpresetrename"></a>

### struct `SunPresetRename`

```rust
pub struct SunPresetRename
```

Rename a sun preset, in one undo step.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `name: String`

  The preset's name.

- `new_name: String`

  Its new name (no other preset's).


<a id="cc_engine-commands-sun-sunpresetdelete"></a>

### struct `SunPresetDelete`

```rust
pub struct SunPresetDelete
```

Delete a sun preset, in one undo step (views that took it keep their sun).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `name: String`

  The preset's name.


<a id="mod-cc_engine-commands-sweep"></a>

## `cc_engine::commands::sweep`

<sub>`crates/cc_engine/src/commands/sweep.rs`</sub>

Swept profiles: a profile (a closed outline held by the type) carried
along a path in plan, for baseboards, crown moldings, fascias, gutters and
copings. Creating them, creating their types and redrawing a type's profile.

**Items:** [`new_sweep_type`](#cc_engine-commands-sweep-new_sweep_type) · [`SweepCreate`](#cc_engine-commands-sweep-sweepcreate) · [`SweepTypeCreate`](#cc_engine-commands-sweep-sweeptypecreate) · [`SweepProfileSet`](#cc_engine-commands-sweep-sweepprofileset)

<a id="cc_engine-commands-sweep-new_sweep_type"></a>

### fn `new_sweep_type`

```rust
pub fn new_sweep_type(p: &Project, id: ElementTypeId) -> ElementType
```

The sweep type a project gets with its first sweep: a baseboard (10 cm
tall, 4" in imperial projects; see `cc_core::Defaults::baseboard`).

<a id="cc_engine-commands-sweep-sweepcreate"></a>

### struct `SweepCreate`

```rust
pub struct SweepCreate
```

Create a swept profile: the profile of its type carried along `path` in
plan, `base_offset` above the level, on the left of the path walking
along it (`flip` puts it on the right); `closed` runs the path back to
its first point (around a room). Instead of points, the path may be
drawn with `curves` (lines and arcs chained end to end, or one circle),
as `floor_create` takes them: arcs stay arcs (the profile follows them
square to the path, and the volume is exact), the path runs the way the
first curve runs and is closed when the chain closes; a circle runs
counter-clockwise, so the profile is inside it unless flipped. A
project without a sweep type gets one (a baseboard).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `path: Vec<Point>`

  Points of the path in plan (at least 2; 3 when closed). Give these or `curves`.

- `curves: Option<Vec<CurveArg>>`

  The path drawn with curves instead of points: lines, arcs (`bulge` or `through`) and
  circles (alone), as in `floor_create`; rectangles and polygons make closed paths of lines.

- `closed: bool`

  Run the path back to its first point (with `curves`: the curves must close).

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `type_ref: Option<Ref>`

  Type id or name (default: the category's default type).

- `base_offset: Option<f64>`

  Height of the path above the level, meters (default 0).

- `flip: bool`

  Put the profile on the right of the path.


<a id="cc_engine-commands-sweep-sweeptypecreate"></a>

### struct `SweepTypeCreate`

```rust
pub struct SweepTypeCreate
```

Create a sweep type: its profile drawn as points `[x, y]` (x across, to
the left of the path; y up from it, meters) or as `curves` (lines, arcs,
circles, rectangles… making one closed outline), shown in `material`.
Without a profile it is a baseboard 1.5 cm × 10 cm.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: Option<String>`

  Type name (default: the template's baseboard name).

- `profile: Option<Vec<Point>>`

  The profile's points, in order (a closed outline that does not cross itself).

- `curves: Option<Vec<CurveArg>>`

  The profile drawn with curves instead of points.

- `material: Option<String>`

  Material name (default: the project's first material).


<a id="cc_engine-commands-sweep-sweepprofileset"></a>

### struct `SweepProfileSet`

```rust
pub struct SweepProfileSet
```

Redraw the profile of a sweep type, as points `[x, y]` or `curves`; every
sweep of the type follows. The type keeps the curves (`type_get` shows
them as its `sketch`), so arcs stay arcs when the profile is edited again.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

  Sweep type id or name.

- `profile: Option<Vec<Point>>`

  The profile's points, in order.

- `curves: Option<Vec<CurveArg>>`

  The profile drawn with curves instead of points.


<a id="mod-cc_engine-commands-tags"></a>

## `cc_engine::commands::tags`

<sub>`crates/cc_engine/src/commands/tags.rs`</sub>

Tags of elements in plans (see `cc_core::tag`): tag types, and how each
floor or ceiling plan adjusts the tag of an element (moved, turned,
another type, hidden, its leader).

**Items:** [`target`](#cc_engine-commands-tags-target) · [`tag_type`](#cc_engine-commands-tags-tag_type) · [`TagTypeCreate`](#cc_engine-commands-tags-tagtypecreate) · [`TagSet`](#cc_engine-commands-tags-tagset) · [`TagGet`](#cc_engine-commands-tags-tagget) · [`view_tag_types_json`](#cc_engine-commands-tags-view_tag_types_json) · [`apply_view_tag_types`](#cc_engine-commands-tags-apply_view_tag_types) · [`FittingTagSet`](#cc_engine-commands-tags-fittingtagset) · [`FittingTags`](#cc_engine-commands-tags-fittingtags)

<a id="cc_engine-commands-tags-target"></a>

### fn `target`

```rust
pub(crate) fn target(name: &str) -> Result<TagTarget>
```

A tag target by name: `door`, `window`, `room`, `column`, `beam`,
`foundation` (pad footings and pile caps), `pipe`, `conduit` or `cable_tray`.

<a id="cc_engine-commands-tags-tag_type"></a>

### fn `tag_type`

```rust
pub(crate) fn tag_type(p: &Project, target: TagTarget, r: &Ref) -> Result<ElementTypeId>
```

A tag type of `target`, by id or name.

<a id="cc_engine-commands-tags-tagtypecreate"></a>

### struct `TagTypeCreate`

```rust
pub struct TagTypeCreate
```

Create a tag type: what plans write by the elements of `target` and
how. `style` changes the target's default style (the tags plans have
always drawn), shaped like `params.style` in `type_get`: `lines` (up to
8 of `{text, size}`: text with `{Field}` placeholders, a schedule field
by name such as `{Width}`, `{Height}` or `{Comments}`, or `{Mark}`,
`{TypeName}`, `{Name}`, `{Number}`, `{Area}`, `{Section}`, `{Level}`,
and for pipes, conduits and cable trays `{Systems}` (the systems'
codes), `{Circuits}` (the codes in parentheses), `{DiameterMark}`
(`Ø25`), `{SlopeMark}` (`i = 1 %`, sloped pipes) and `{TraySize}`
(`300×100`); two spaces between words are kept;
`{{` and `}}` write braces; size in paper mm), `symbol` (`None`,
`Circle`, `Hexagon`, `Rectangle`, `RoundedRectangle`, `Ellipse`,
`Diamond`, `Triangle`, `Underline`, or `{"Component": id}` of a detail
component drawn at paper size, a component meter being 1000 paper mm,
with its texts' fields filled in), `width` and `height` (paper mm; 0 fits
the text plus `padding`), `pen` (mm), `color` and `text_color` ([r, g, b]),
`fill` (a white box under the text), `leader` (`Auto`, `Always`, `Never`),
`leader_end` (a leader symbol), `orientation` (`Horizontal`, `AlongHost`)
and `crossed_when_unplaced`. A plan tags a target with its own choice
(`view_set` `tag_types`), else the project's first tag type of it, else
the default style; `type_set` changes a tag type.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `target: String`

  What the type tags: `door`, `window`, `room`, `column`, `beam`,
  `foundation` (pad footings and pile caps), `pipe`, `conduit` or `cable_tray`.

- `name: Option<String>`

  Type name (default: the language's name for the target's tag).

- `style: Option<Value>`

  Fields of the style to change from the target's default.


<a id="cc_engine-commands-tags-tagset"></a>

### struct `TagSet`

```rust
pub struct TagSet
```

Adjust the tags of elements in a floor or ceiling plan, in one undo
step: move them (`offset` from the default spot or `delta` from where
they are, meters in plan), turn them (`rotation`, degrees
counter-clockwise, instead of the style's orientation), tag them with
another tag type of their target (`type`), hide them (`hidden`) or set
when they get a leader to their element (`leader`: `auto`, when moved;
`always`; `never`). `null` clears a field (`offset` back home); `reset`
clears everything first. Each plan keeps its own adjustments.
Grids take part too, in plans and in the elevations and sections that
show them: `offset` and `delta` move a grid's end bubble (the top one in
elevations and sections) and `start_offset` its start bubble (the bottom
one), each with an elbow leader back to the line; `hidden` hides the
bubbles (the line stays). Grids take no `rotation`, `type` or `leader`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `view: Ref`

  Plan id or name (or an elevation or a section, for grids only).

- `ids: Vec<u64>`

  Ids of the tagged elements (doors, windows, rooms, columns, beams,
  pad footings, pile caps, pipes, conduits and cable trays) or of grids.

- `offset: Option<Option<Point>>`

  Place the tags `[dx, dy]` meters from their default spot (`null`: back there).

- `delta: Option<Point>`

  Move the tags by `[dx, dy]` meters from where they are.

- `start_offset: Option<Option<Point>>`

  Grids only: place the start bubble `[dx, dy]` meters (in the view's
  drawing coordinates) from where it sits (`null`: back there).

- `rotation: Option<Option<f64>>`

  The tags' angle, degrees counter-clockwise (`null`: as their style orients them).

- `type_ref: Option<Option<Ref>>`

  Tag type id or name, of the elements' target (`null`: the plan's for the target).

- `hidden: Option<bool>`

  Hide the tags, or show them again.

- `leader: Option<Option<String>>`

  `auto`, `always` or `never` (`null`: as the style says).

- `reset: bool`

  Put the tags back as the plan draws them by default, before the other fields apply.


<a id="cc_engine-commands-tags-tagget"></a>

### struct `TagGet`

```rust
pub struct TagGet
```

The tag of an element in a floor or ceiling plan: the plan's
adjustments (`placement`, see `tag_set`), the tag type it is drawn with
(`type`: null when the project has no tag type of the target and the
default style applies), its `target`, the `texts` its lines write
(empty lines included), whether it is `drawn` (hidden tags and tags
writing nothing are not), and, when drawn, its box (`center`, `half` its
size along and across the tag, meters in plan, and `rotation`,
degrees). For a grid (in a plan, an elevation or a section): its
`placement`, the `ends` with a bubble and the `bubbles` drawn (`start`,
`center`, `radius`).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `view: Ref`

  Plan id or name (or an elevation or a section, for a grid).

- `id: u64`

  Id of the tagged element or of a grid.


<a id="cc_engine-commands-tags-view_tag_types_json"></a>

### fn `view_tag_types_json`

```rust
pub(crate) fn view_tag_types_json(p: &Project, v: &View) -> Value
```

A view's tag type per target, as `view_get` shows them.

<a id="cc_engine-commands-tags-apply_view_tag_types"></a>

### fn `apply_view_tag_types`

```rust
pub(crate) fn apply_view_tag_types(p: &Project, v: &View, patch: &BTreeMap<String, Option<Ref>>) -> Result<BTreeMap<TagTarget, ElementTypeId>>
```

The tag types `patch` (target name → type id or name, or `null` to
follow the project's first) makes of a plan's.

<a id="cc_engine-commands-tags-fittingtagset"></a>

### struct `FittingTagSet`

```rust
pub struct FittingTagSet
```

Adjust the labels of fittings in a services floor plan (shown with
`view_set` `fitting_tags`), in one undo step: move them (`offset` from
their default spot or `delta` from where they are, meters in plan; a
label moved off its fitting gets a leader to it), turn them
(`rotation`), hide them (`hidden`) or set when they get a leader
(`leader`: `auto`, `always`, `never`); `reset` clears everything first.
Fittings are not elements: a fitting is named by its `key`, the ids of
the runs meeting at it joined by `-` (`fitting_tags` lists them), and
its label keeps its adjustments while those runs meet there (they go
when one of the runs is deleted).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `view: Ref`

  Services plan id or name.

- `keys: Vec<String>`

  Keys of the fittings (`"12-15"`), of the plan's level and discipline.

- `offset: Option<Option<Point>>`

  Place the labels `[dx, dy]` meters from their default spot (`null`: back there).

- `delta: Option<Point>`

  Move the labels by `[dx, dy]` meters from where they are.

- `rotation: Option<Option<f64>>`

  The labels' angle, degrees counter-clockwise (`null`: level).

- `hidden: Option<bool>`

  Hide the labels, or show them again.

- `leader: Option<Option<String>>`

  `auto`, `always` or `never` (`null`: auto).

- `reset: bool`

  Put the labels back as the plan draws them by default, before the other fields apply.


<a id="cc_engine-commands-tags-fittingtags"></a>

### struct `FittingTags`

```rust
pub struct FittingTags
```

The fittings of a services floor plan (its level's fittings of its
discipline) and their labels: each fitting's `key` (the runs meeting
there, as `fitting_tag_set` takes it), `runs`, `kind`, `point`, the
label's `texts` (the catalog pieces' names, else the kind and sizes;
a `missing` fitting adds why), the plan's `placement`, and whether the
label is `drawn` (the plan's `fitting_tags` is on and it is not hidden)
with its box (`center`, `half`, `rotation` degrees).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `view: Ref`

  Services plan id or name.


<a id="mod-cc_engine-commands-topography"></a>

## `cc_engine::commands::topography`

<sub>`crates/cc_engine/src/commands/topography.rs`</sub>

Terrain: topography surfaces from measured points inside a boundary
(see `cc_core::topography`).

**Items:** [`Point3`](#cc_engine-commands-topography-point3) · [`checked_points`](#cc_engine-commands-topography-checked_points) · [`new_topography_type`](#cc_engine-commands-topography-new_topography_type) · [`ensure_earth`](#cc_engine-commands-topography-ensure_earth) · [`TopographyCreate`](#cc_engine-commands-topography-topographycreate) · [`PointElevation`](#cc_engine-commands-topography-pointelevation) · [`TopographyPointsSet`](#cc_engine-commands-topography-topographypointsset) · [`TopographyTypeCreate`](#cc_engine-commands-topography-topographytypecreate) · [`derived`](#cc_engine-commands-topography-derived)

<a id="cc_engine-commands-topography-point3"></a>

### type alias `Point3`

```rust
pub type Point3 = [f64; 3]
```

A measured point `[x, y, z]`: plan position and elevation above the level, meters.

<a id="cc_engine-commands-topography-checked_points"></a>

### fn `checked_points`

```rust
pub(crate) fn checked_points(list: &[Point3]) -> Result<Vec<DVec3>>
```

A terrain's new points: at most `MAX_POINTS`, finite, and those that
repeat another in plan dropped.

<a id="cc_engine-commands-topography-new_topography_type"></a>

### fn `new_topography_type`

```rust
pub fn new_topography_type(id: ElementTypeId, material: String, system: cc_core::MeasurementSystem) -> ElementType
```

A terrain type for a project of `system` that has none, in `material`
(contours every meter, every foot in imperial projects).

<a id="cc_engine-commands-topography-ensure_earth"></a>

### fn `ensure_earth`

```rust
pub(crate) fn ensure_earth(e: &mut cc_core::EditCtx) -> String
```

The earth material for a new terrain type, added to the project when it has none.

<a id="cc_engine-commands-topography-topographycreate"></a>

### struct `TopographyCreate`

```rust
pub struct TopographyCreate
```

Create a terrain surface (topography): measured `points` `[x, y, z]`
inside a closed `boundary` (or one drawn with `curves`; with neither,
the convex hull of the points). The points are triangulated with the
boundary, whose vertices take the elevations the points give them; the
earth closes down to a flat base `base_depth` below the lowest point.
Points outside the boundary are kept: they give the boundary its
elevations but are not vertices of the surface.
A project without a terrain type gets one (and an earth material).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `points: Vec<Point3>`

  Measured points `[[x, y, z], …]`: plan position and elevation above the level, meters.

- `boundary: Vec<Point>`

  Boundary `[[x, y], …]` in plan, closed (at least three points); or `curves`.

- `curves: Option<Vec<CurveArg>>`

  The boundary drawn with curves (lines, arcs, circles, rectangles…).

- `level: Option<Ref>`

  Level id or name the elevations are measured from (default: the lowest level).

- `base_depth: Option<f64>`

  Depth of the flat base below the lowest point of the surface, meters (default 2; 6'-0" in imperial
  projects).

- `type_ref: Option<Ref>`

  Type id or name (default: the category's default type).


<a id="cc_engine-commands-topography-pointelevation"></a>

### struct `PointElevation`

```rust
pub struct PointElevation
```

A new elevation for one point.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Clone`, `Copy`

**Fields**

- `index: usize`

  Index of the point in the surface's `points`.

- `z: f64`

  Elevation above the level, meters.


<a id="cc_engine-commands-topography-topographypointsset"></a>

### struct `TopographyPointsSet`

```rust
pub struct TopographyPointsSet
```

Edit the measured points of a terrain surface: replace them all
(`points`), or change elevations (`set`), remove points (`remove`, by
index) and add new ones (`add`), in that order. Indices refer to the
points before `remove` and `add`: the current ones, or `points` when it
is given. Points that repeat another in plan
are dropped (the first is kept); the answer says how many.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `id: u64`

  Terrain element id.

- `points: Option<Vec<Point3>>`

  All the points `[[x, y, z], …]`, replacing the current ones.

- `set: Vec<PointElevation>`

  New elevations `[{index, z}, …]`.

- `remove: Vec<usize>`

  Indices of points to remove.

- `add: Vec<Point3>`

  Points `[[x, y, z], …]` to add.


<a id="cc_engine-commands-topography-topographytypecreate"></a>

### struct `TopographyTypeCreate`

```rust
pub struct TopographyTypeCreate
```

Create a terrain type: the earth `material` sections cut it in, and its
contour lines every `contour_interval` meters, every `major_every`-th a
major (heavier) one.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: Option<String>`

  Type name (default: the template's terrain name).

- `material: Option<String>`

  Material name (default: the project's earth material, added if missing).

- `contour_interval: Option<f64>`

  Spacing of the contour lines, meters (default 1; 1'-0" in imperial projects).

- `major_every: Option<u32>`

  Every this many contours, a major one (default 5).


<a id="cc_engine-commands-topography-derived"></a>

### fn `derived`

```rust
pub(crate) fn derived(g: &cc_geom::topography::TopoGeom, derived: &mut serde_json::Map<String, Value>)
```

The figures `element_get` shows for a terrain surface, as `topography`.

<a id="mod-cc_engine-commands-trench"></a>

## `cc_engine::commands::trench`

<sub>`crates/cc_engine/src/commands/trench.rs`</sub>

Trenches along buried pipes, or along a path (issue #690): their width,
layers and depth come from their type, their quantities from the pipes
and the ground (see `cc_geom::trench`).

**Items:** [`check_spec`](#cc_engine-commands-trench-check_spec) · [`TrenchCreate`](#cc_engine-commands-trench-trenchcreate) · [`TrenchTypeCreate`](#cc_engine-commands-trench-trenchtypecreate) · [`derived`](#cc_engine-commands-trench-derived) · [`TrenchTakeoff`](#cc_engine-commands-trench-trenchtakeoff)

<a id="cc_engine-commands-trench-check_spec"></a>

### fn `check_spec`

```rust
pub(crate) fn check_spec(spec: &TrenchSpec) -> Result<()>
```

<a id="cc_engine-commands-trench-trenchcreate"></a>

### struct `TrenchCreate`

```rust
pub struct TrenchCreate
```

Dig a trench for `pipes`, or along a `path` at a `depth`. Pipes that run
side by side, near enough for their trenches to overlap, share it. Its
width, bedding, cover and sides are its type's (`trench_type_create`,
`type_set`); it is measured to the terrain over it, else to its level,
and follows the pipes and the terrain. Vertical pipes take no trench, and
a pipe is in one trench at most. `element_get` gives its quantities,
`trench_takeoff` those of all. A project without a trench type gets one.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `pipes: Vec<u64>`

  Pipe element ids; or `path`.

- `path: Vec<Point>`

  Center line `[[x, y], …]` in plan of a trench without pipes.

- `depth: Option<f64>`

  With `path`: meters from the ground to the bottom.

- `level: Option<Ref>`

  With `path`: level id or name (default: the first).

- `type_ref: Option<Ref>`

  Type id or name (default: the category's default type).


<a id="cc_engine-commands-trench-trenchtypecreate"></a>

### struct `TrenchTypeCreate`

```rust
pub struct TrenchTypeCreate
```

Create a trench type. Lengths in meters.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: Option<String>`

  Type name (default: the template's trench name).

- `width: Option<f64>`

  Width of the bottom (default: from the pipes and the clearances).

- `side_clearance: Option<f64>`

  Free width on each side of the pipes (default 0.15).

- `min_width: Option<f64>`

  Least width, when it is taken from the pipes (default 0.4).

- `pipe_spacing: Option<f64>`

  Least free width between pipes sharing the trench (default 0.1).

- `bedding: Option<f64>`

  Thickness of the bedding under the pipes (default 0.1).

- `bedding_material: Option<Ref>`

  Material of the bedding (default: sand).

- `surround: Option<f64>`

  Thickness of the selected fill over the pipes (default 0.15).

- `surround_material: Option<Ref>`

  Material of the selected fill (default: sand).

- `backfill_material: Option<Ref>`

  Material of the backfill (default: earth).

- `min_cover: Option<f64>`

  Dig at least to where the top of the pipes would lie this deep under
  the ground (default: to the bedding under the pipes where they are).

- `side_angle: Option<f64>`

  Lean of the sides from the vertical, degrees (default 0, vertical; up to 80).


<a id="cc_engine-commands-trench-derived"></a>

### fn `derived`

```rust
pub(crate) fn derived(g: &TrenchGeom, derived: &mut serde_json::Map<String, Value>)
```

The figures `element_get` shows for a trench, as `trench`, with its legs.

<a id="cc_engine-commands-trench-trenchtakeoff"></a>

### struct `TrenchTakeoff`

```rust
pub struct TrenchTakeoff
```

The quantities of the trenches: for each its `length`, greatest `width`
and `depth`, and the volumes of the `excavation` (up to the terrain, or
the level where there is none), of the `bedding`, of the `surround` (the
selected fill, without the pipes), of the `backfill` over it and of the
`pipes`; then the `total`. Meters and cubic meters, as dug: no bulking.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `level: Option<Ref>`

  Level id or name (default: every level).


<a id="mod-cc_engine-commands-types"></a>

## `cc_engine::commands::types`

<sub>`crates/cc_engine/src/commands/types.rs`</sub>

Types and components: change, duplicate, delete, create components.

**Items:** [`validate`](#cc_engine-commands-types-validate) · [`type_out`](#cc_engine-commands-types-type_out) · [`TypeSet`](#cc_engine-commands-types-typeset) · [`CoarseFill`](#cc_engine-commands-types-coarsefill) · [`TypeDuplicate`](#cc_engine-commands-types-typeduplicate) · [`TypeDelete`](#cc_engine-commands-types-typedelete) · [`ComponentCreate`](#cc_engine-commands-types-componentcreate) · [`starter_def`](#cc_engine-commands-types-starter_def)

<a id="cc_engine-commands-types-validate"></a>

### fn `validate`

```rust
pub(crate) fn validate(def: &ComponentDef) -> Result<()>
```

Parameter names valid and unique, sound reference planes, lines and
dimensions, the right kind of pieces (a title block: sheet pieces only,
within their limits; a detail component at least one), every piece
resolves. A component may have no pieces while it is shaped: it starts
empty, and `component_place` refuses it until it has one.

<a id="cc_engine-commands-types-type_out"></a>

### fn `type_out`

```rust
pub(crate) fn type_out(s: &Session, id: ElementTypeId) -> Value
```

<a id="cc_engine-commands-types-typeset"></a>

### struct `TypeSet`

```rust
pub struct TypeSet
```

Change a type: its name, its parameters (`params`, merged into what
`type_get` shows: layers, sizes, materials, a component's `def`…) and its
identity data (`info`: type mark, description, manufacturer, cost…).
A column or beam type takes `profile` (a structural profile's name or id;
null is refused: these types always point to a profile),
`profile_rotation_deg` and `profile_mirror`. `width`/`height` are the box of
the turned profile; changing them alone re-points the type to a profile of
that section, unturned and unmirrored.
A pipe type takes `series` (a pipe series' code, name or id; null makes
it a free type) and `size` (a row of the series), its diameter then
following the row; a size the series lacks is refused (`unknown_size`).
A wall type's `layers` (the whole list, exterior first) each take
`material`, `thickness`, `function` and their own vertical extent:
`base_offset` (meters from the wall's bottom: positive starts higher,
negative runs below; within ±100 m; 0 when left out) and `height` (meters
from the layer's own bottom, 0.001 to 1000, never past the wall's top;
null or left out: up to the wall's top). Floors and roofs take neither.
A text type takes `size` (paper mm), `symbol` (of new leaders) and `color`
(`[r, g, b]`, 0–255; null: the annotation ink), and its notes follow.
Every type that writes text takes `font`, `{"family": "Arial", "bold":
true, "italic": false}`: the family by the name programs list it by
(bundled: `Inter`, `IBM Plex Sans`, `IBM Plex Sans Condensed`, `Liberation
Sans`, `Architects Daughter`, `Source Serif 4`, `IBM Plex Mono`; else one
installed); `{"family": ""}` goes back to the default font, which has no
bold or italic. It is in `params` of text, level mark and bar tag types
and in `style` of dimension, tag, grid, view mark and level head types.
A dimension type's `style` takes `color` (its lines and marks) and
`text_color` (its text), each `[r, g, b]` or null for the annotation ink.
A view mark type's `style` takes what `view_mark_type_create` does, its
`line_style` by code or name.
Changing a component's definition updates every type of that component,
each keeping its own parameter values.
A wall (not curtain), floor, ceiling or roof type takes `coarse_fill`:
how its cut is filled at the coarse detail level, where its layers are
not drawn (plans and sections); `{"pattern": "none"}` brings back the
neutral poche.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`
- `name: Option<String>`

  New name (unique in its category).

- `params: Option<Value>`

  Fields of the type's parameters to change, shaped like `params` in `type_get`.

- `info: Option<Value>`

  Fields of the identity data to change, shaped like `info` in `type_get`.

- `renames: Vec<[String; 2]>`

  Component parameters renamed by a new `def`, as `[old, new]` pairs in
  order, so the component's other types keep their values.

- `coarse_fill: Option<CoarseFill>`

  The fill of the cut at the coarse detail level (layered types only):
  `pattern` (a built-in code or a project fill pattern's name; `none`
  clears it), `color` and `background` (`[r, g, b]`, 0–255).

- `parameters: Option<serde_json::Map<String, Value>>`

  Values of project parameters to change, by parameter name or id
  (`null` removes a value; see `parameters_list`): text, a whole number,
  a number (meters, m², m³ or degrees for measures) or true/false.


<a id="cc_engine-commands-types-coarsefill"></a>

### struct `CoarseFill`

```rust
pub struct CoarseFill
```

How the cut of a layered type is filled at the coarse detail level.

**Traits:** `Debug`, `Default`, `Deserialize`, `Serialize`, `JsonSchema`

**Fields**

- `pattern: Option<String>`

  The pattern: a built-in code (`solid`, `diagonal`, `crosshatch`,
  `brick`, `concrete`…) or a project fill pattern's name; `none` clears
  the coarse fill (the neutral poche). Left out: unchanged.

- `color: Option<[u8; 3]>`

  The pattern's color, `[r, g, b]` (0–255); for `solid`, the region's
  color. Left out: unchanged.

- `background: Option<[u8; 3]>`

  A solid color under the pattern's lines, `[r, g, b]` (0–255). Left
  out: unchanged; with no background the lines are drawn over white.


<a id="cc_engine-commands-types-typeduplicate"></a>

### struct `TypeDuplicate`

```rust
pub struct TypeDuplicate
```

Copy a type under a new name (default "<name> (copy)"); the given elements of the type switch to the copy.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`
- `name: Option<String>`

  Name of the copy (default: "<name> (copy)").

- `elements: Vec<u64>`

  Elements of the type to switch to the copy.


<a id="cc_engine-commands-types-typedelete"></a>

### struct `TypeDelete`

```rust
pub struct TypeDelete
```

Delete a type that no element uses (the last type of a category is kept,
except a title block: sheets on a deleted title block move to the first
other one, or to none).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `type_ref: Ref`

<a id="cc_engine-commands-types-componentcreate"></a>

### struct `ComponentCreate`

```rust
pub struct ComponentCreate
```

Create a component type: `def` holds its parameters and pieces, shaped
like a component type's `params.def` in `type_get`. A piece's `shape` is
a `Box` {x, y, z, width, depth, height}, a `Cylinder` {x, y, z, radius,
height}, an `Extrusion` {points: [[x, y], …], z, height} (a plan outline
extruded up), a `Profile` {plane: `Plan`, `Front` or `Side`, points:
[{u, v, radius}, …], offset, depth} (lines and arcs drawn on a plane:
u, v are x, y in plan, x, z from the front and y, z from the side; the
plane stands at `offset` on the remaining axis and extrudes `depth` along
it; a point's optional `radius` makes the segment to the next point an
arc, positive bulging outwards) or a `Revolution` {plane, points, offset, axis, angle}
(the profile turned about the line u = axis of its plane). Every field
is an expression over the parameters (meters, degrees). A piece with
`void: true` is cut out of the solid pieces it overlaps; one with
`plan_only: true` is a plan symbol (a door's swing), drawn in plans and
not a solid. A `kind` of
`Door` or `Window` with an `opening` {width, height, sill, own_symbol,
own_swing, operation, door_operation} (expressions, then `own_symbol:
true` for plans that draw its `in_plan` pieces instead of the usual
symbol, with the swing arcs too with `own_swing: true`, a window's `operation`:
`Fixed`, `SideHungLeft`, `SideHungRight` or `DoubleSideHung`, drawn as
swings in plans and written as IFC panel properties, and a door's
`door_operation`: `SingleSwingLeft` (default), `SingleSwingRight` or
`DoubleDoor`, one swing per leaf in plans and the IFC operation type;
`door_type_create` makes the built-in ones) makes a door or window type,
placed with `door_create` or `window_create`: it cuts that opening in its
wall; its frame has x along the wall from the opening's center, y across
it (towards the side a door or window opens to), z up from the sill, and
`WallThickness` is the wall's thickness.
`connectors` [{name, system: `ColdWater`, `HotWater`, `Sanitary`, `Vent`,
`Rainwater`, `Power` or `Lighting`, x, y, z, direction: `Down`, `Up`,
`Front` (-y), `Back` (+y), `Left` (-x) or `Right` (+x), diameter}] are
where `mep_connect` joins pipes and conduits (a toilet's inlet and outlet).
With a `kind` in place of `def` the component starts from that kind's
own parameters and pieces, to be shaped in the component environment or
with the `component_*` commands.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `name: String`

  Name of the component and of its first type.

- `def: Value`

  The definition: `params` (name, value, kind, instance) and `items` (pieces), shaped like a component type's `params.def` in `type_get`. Left out, the component starts from its `kind`.

- `kind: Option<String>`

  The kind a component made without a `def` starts from: `Furniture`, `Casework`, `Plumbing` and `Electrical` (a box sized by width, depth and height parameters), `Lighting` (a cylinder sized by diameter and height), `Door` (width and height) and `Window` (width, height and sill), which cut their opening in a wall, or `Generic` (the default: a fixed box and no parameters, which are yours to add). Not given together with `def`, whose own `kind` says it.


<a id="cc_engine-commands-types-starter_def"></a>

### fn `starter_def`

```rust
pub fn starter_def(kind: ComponentKind) -> Option<ComponentDef>
```

The definition a new component of `kind` starts from: the kind's own
parameters, named in the current language, and pieces sized by them. A
generic component has no parameters (they are the user's to add) and one
fixed box, since a component needs a piece. `None` for the 2D kinds,
which are made by `title_block_create` and `detail_component_create`.

<a id="mod-cc_engine-commands-valve"></a>

## `cc_engine::commands::valve`

<sub>`crates/cc_engine/src/commands/valve.rs`</sub>

Valves on pipes: inline accessories hosted by a pipe at a distance along
its run (see `cc_core::mep::Valve`). A valve takes its pipe's diameter
and system, is a node of its network, and moves, is copied and is
deleted with the pipe.

**Items:** [`parse_kind`](#cc_engine-commands-valve-parse_kind) · [`new_valve_type`](#cc_engine-commands-valve-new_valve_type) · [`ValvePlace`](#cc_engine-commands-valve-valveplace) · [`ValveTypeCreate`](#cc_engine-commands-valve-valvetypecreate)

<a id="cc_engine-commands-valve-parse_kind"></a>

### fn `parse_kind`

```rust
pub(crate) fn parse_kind(name: &str) -> Result<ValveKind>
```

<a id="cc_engine-commands-valve-new_valve_type"></a>

### fn `new_valve_type`

```rust
pub fn new_valve_type(id: ElementTypeId, kind: ValveKind, material: String) -> ElementType
```

A valve type of `kind`, named after it.

<a id="cc_engine-commands-valve-valveplace"></a>

### struct `ValvePlace`

```rust
pub struct ValvePlace
```

Place a valve on a pipe, at `point` (the nearest point of the pipe in
plan, within 0.5 m) or `distance` meters along the pipe from its start
(default: its middle). `type` picks a valve type; else `kind` (`gate`,
`ball`, `check` or `globe`) picks the first type of that kind, created
when the project has none; else the first valve type (a gate valve type
is created when there is none). `rotation` turns the stem and handle
about the pipe, to face a room or a wall (`element_set` changes it later,
as `rotation_deg`). The valve takes the pipe's diameter and system and
splits its network there; it moves, is copied and is deleted with the
pipe.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `pipe: u64`

  Pipe element id.

- `point: Option<Point>`

  A point in plan on (or near) the pipe.

- `distance: Option<f64>`

  Distance from the pipe's start along it, meters.

- `kind: Option<String>`

  `gate`, `ball`, `check` or `globe`.

- `type_ref: Option<Ref>`

  Valve type id or name.

- `rotation: Option<f64>`

  Turn of the stem about the pipe, degrees, counterclockwise seen from
  the pipe's end looking back to its start (default 0: the stem points
  up, or to +Y on a vertical pipe).


<a id="cc_engine-commands-valve-valvetypecreate"></a>

### struct `ValveTypeCreate`

```rust
pub struct ValveTypeCreate
```

Create valve types, one per kind in `kinds` (`gate`, `ball`, `check`,
`globe`; default: a gate valve), named after their kind (or `name`, for
one kind), in `material` (default: the project's first metal).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `kinds: Vec<String>`

  Kinds of valve to create a type for.

- `name: Option<String>`

  Type name (only with one kind).

- `material: Option<String>`

  Material name.


<a id="mod-cc_engine-commands-view_marks"></a>

## `cc_engine::commands::view_marks`

<sub>`crates/cc_engine/src/commands/view_marks.rs`</sub>

Marks of sections and elevations in plans (see `cc_core::view_mark`):
view mark types, the type a section or an elevation is marked with, and
where each floor plan puts the marker of an elevation.

**Items:** [`resolve_line_style`](#cc_engine-commands-view_marks-resolve_line_style) · [`check_style`](#cc_engine-commands-view_marks-check_style) · [`ViewMarkTypeCreate`](#cc_engine-commands-view_marks-viewmarktypecreate) · [`view_mark_type_json`](#cc_engine-commands-view_marks-view_mark_type_json) · [`apply_view_mark_type`](#cc_engine-commands-view_marks-apply_view_mark_type) · [`MarkMove`](#cc_engine-commands-view_marks-markmove)

<a id="cc_engine-commands-view_marks-resolve_line_style"></a>

### fn `resolve_line_style`

```rust
pub(crate) fn resolve_line_style(p: &Project, patch: &Value) -> Result<Value>
```

`patch` (a style's fields) with a `line_style` given by code (a built-in
line style's code or a project line style's name, as detail lines take
them) and a `line_pattern` by code turned into what the style holds.

<a id="cc_engine-commands-view_marks-check_style"></a>

### fn `check_style`

```rust
pub(crate) fn check_style(p: &Project, style: &MarkStyle) -> Result<()>
```

The style is within its limits, a component symbol is a detail
component and a line style exists.

<a id="cc_engine-commands-view_marks-viewmarktypecreate"></a>

### struct `ViewMarkTypeCreate`

```rust
pub struct ViewMarkTypeCreate
```

Create a view mark type: how plans mark sections (`kind: "section"`)
or elevations (`"elevation"`). `style` changes the kind's default style
(the marks plans have always drawn), shaped like `params.style` in
`type_get`: `head` (diameter, paper mm; 0 draws it 0.5 m across in the
model, as elevation markers always were), `symbol` (`Circle`, `Hexagon`,
`Rectangle`, `RoundedRectangle`, `Ellipse`, `Diamond`, `Triangle`,
`Underline`, `None`, or `{"Component": id}` of a detail component drawn
at paper size, a component meter being 1000 paper mm, its texts' fields
filled in), `split` (a line across the head), `top`, `bottom` (the texts
in the head's halves) and `label` (beside it), each `{text, size}` with
`{Number}` (the drawing's number on its sheet, else a dash),
`{Sheet}` (its sheet's number, else a dash), `{Name}` and `{Letter}`
(the last word of the name), `arrow` (`Filled`, `Narrow`, `Open`,
`None`), `heads` (the ends of a section line with a head: `End`,
`Start`, `Both`, `None`), `line_weight` (mm), `line_pattern` (the
section line's dashes: `solid`, `dash`, `short_dash`, `dot`, `dash_dot`,
the default), `line_style` (a line style the section line is drawn with,
its weight, color and pattern taking the place of the type's: a built-in
code such as `dashed` or a project line style's name; null for the
type's own pen), `color` and `arrow_color` ([r, g, b]). A section or an elevation is marked with its own type
(`view_set` `mark_type`), else the project's first of its kind, else the
default style; `type_set` changes a mark type.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `kind: String`

  What the type marks: `section` or `elevation`.

- `name: Option<String>`

  Type name (default: the language's name for the kind's mark).

- `style: Option<Value>`

  Fields of the style to change from the kind's default.


<a id="cc_engine-commands-view_marks-view_mark_type_json"></a>

### fn `view_mark_type_json`

```rust
pub(crate) fn view_mark_type_json(p: &Project, v: &View) -> Value
```

A section's or an elevation's own mark type, as `view_get` shows it
(null for other views and for one marked with the project's first).

<a id="cc_engine-commands-view_marks-apply_view_mark_type"></a>

### fn `apply_view_mark_type`

```rust
pub(crate) fn apply_view_mark_type(p: &Project, v: &View, r: Option<&Ref>) -> Result<Option<ElementTypeId>>
```

The mark type `r` (a type id or name, or `None` for the project's first
of the kind) makes of a section's or an elevation's.

<a id="cc_engine-commands-view_marks-markmove"></a>

### struct `MarkMove`

```rust
pub struct MarkMove
```

Move the marker of an elevation in a floor plan: by `delta` from where
it is, to `offset` from where it sits by default (outside the model,
looking at it), or back there with `reset`. Each plan keeps its own
positions, in one undo step.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `plan: Ref`

  Floor plan id or name.

- `view: Ref`

  The elevation view (id or name) whose marker moves.

- `delta: Option<Point>`

  Move by `[dx, dy]` meters in plan.

- `offset: Option<Point>`

  Place the marker `[dx, dy]` meters from where it sits by default.

- `reset: bool`

  Put the marker back where it sits by default.


<a id="mod-cc_engine-commands-views"></a>

## `cc_engine::commands::views`

<sub>`crates/cc_engine/src/commands/views.rs`</sub>

Views and sheets: create, change, duplicate, delete, place on sheets.

**Items:** [`view_out`](#cc_engine-commands-views-view_out) · [`ViewCreate`](#cc_engine-commands-views-viewcreate) · [`next_sheet_number`](#cc_engine-commands-views-next_sheet_number) · [`ViewSet`](#cc_engine-commands-views-viewset) · [`apply_render`](#cc_engine-commands-views-apply_render) · [`crop_settings_arg`](#cc_engine-commands-views-crop_settings_arg) · [`apply_crop_settings`](#cc_engine-commands-views-apply_crop_settings) · [`apply_shading`](#cc_engine-commands-views-apply_shading) · [`ViewDuplicate`](#cc_engine-commands-views-viewduplicate) · [`ViewDelete`](#cc_engine-commands-views-viewdelete) · [`sheet_of`](#cc_engine-commands-views-sheet_of) · [`sheet`](#cc_engine-commands-views-sheet) · [`SheetPlaceView`](#cc_engine-commands-views-sheetplaceview) · [`SheetViewportSet`](#cc_engine-commands-views-sheetviewportset) · [`SheetRemoveViewport`](#cc_engine-commands-views-sheetremoveviewport)

<a id="cc_engine-commands-views-view_out"></a>

### fn `view_out`

```rust
pub(crate) fn view_out(s: &Session, id: ViewId) -> Value
```

<a id="cc_engine-commands-views-viewcreate"></a>

### struct `ViewCreate`

```rust
pub struct ViewCreate
```

Create a view. `kind` is `floor_plan` or `ceiling_plan` (with `level`),
`section` (with `start`, `end` and optional `depth`), `elevation` (with
`direction`: north, south, east or west), `structural_plan` (with `level`:
a formwork plan of the structure, tagged), `roof_plan` (with `level`: the model
seen from above, uncut, roofs hiding what is under them), `plumbing_plan`,
`electrical_plan`, `communications_plan` and `lightning_plan` (with
`level`: the pipes, the conduits and devices, the structured cabling, or
the lightning protection, over the architecture, tagged), `three_d`, `analytical` (a 3D
view of the analytical model), `rebar` (a 3D view of the reinforcement), `legend` (all types),
`drafting` (a 2D view independent of the model, showing only the text,
dimensions and imported drawings placed in it; 1:10 by default), `schedule` (with `category`), `panel_diagram` (with `panel`: the
single-line diagram and load schedule of a distribution board; default
the only board) or `sheet` (with the paper and title block of the last sheet created and
the next number in its numbering, `E-01` → `E-02`; the first sheet is A3, ANSI B in
imperial projects, numbered `A101`, with the first title block type; `size`, `number`
and `title_block` choose them).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `kind: String`

  `floor_plan`, `ceiling_plan`, `structural_plan`, `roof_plan`, `plumbing_plan`, `electrical_plan`,
  `communications_plan`, `lightning_plan`, `section`, `elevation`, `three_d`, `analytical`, `rebar`, `legend`, `drafting`, `schedule`, `panel_diagram` or `sheet`.

- `name: Option<String>`

  View name (default: by kind).

- `level: Option<Ref>`

  Plans: level id or name (default: the lowest).

- `category: Option<String>`

  Schedules: the category scheduled (default `wall`).

- `start: Option<Point>`

  Sections: start of the cut line.

- `end: Option<Point>`

  Sections: end of the cut line.

- `depth: Option<f64>`

  Section depth beyond the cut line, meters (default 8).

- `direction: Option<String>`

  Elevations: `north`, `south` (default), `east` or `west`.

- `scale: Option<ScaleArg>`

  Scale: the denominator (e.g. 50 for 1:50), or text such as `"1:50"`
  or an imperial label like `"1/4\" = 1'-0\""` (48).

- `panel: Option<u64>`

  Distribution board element id, for a panel diagram.

- `size: Option<super::sheets::SizeArg>`

  Sheets: paper, `"A0"`…`"A4"`, `"ANSI A"`…`"ANSI E"`, `"ARCH A"`…`"ARCH E1"`, `"ARCH E"`,
  or `{width, height}` in millimeters (50 to 5000) (default: that of the last sheet created).

- `number: Option<String>`

  Sheets: the sheet number, not used by another sheet (default: the next in the
  numbering of the last sheet created).

- `title_block: Option<Option<Ref>>`

  Sheets: the title block type (id or name), or `null` for none (default: that of
  the last sheet created).


<a id="cc_engine-commands-views-next_sheet_number"></a>

### fn `next_sheet_number`

```rust
pub(crate) fn next_sheet_number(p: &Project) -> String
```

The number of a new sheet: the one after the last sheet created's
(`E-01` → `E-02`, `A099` → `A100`: its prefix and its trailing number plus
one, as many digits at least), skipping numbers in use. Without a last
sheet, or when its number does not end in digits, `A101` onward.

<a id="cc_engine-commands-views-viewset"></a>

### struct `ViewSet`

```rust
pub struct ViewSet
```

Change a view: name, scale, phase and phase filter, and its `params` as
`view_get` shows them (merged: cut height, a floor plan's `view_depth`
(meters below its level, more than 0 and at most 100, or `null` for none:
what lies under the level's floor down to it is drawn dashed, as seen
beyond, in services plans), section depth, legend types,
schedule fields, sort, filter and totals, sheet number and size,
viewport positions…), the crop, the sun, the render settings and the shading.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `view: Ref`
- `name: Option<String>`

  New name. A plan's name is its own: its level and the level's other
  plans keep theirs.

- `scale: Option<ScaleArg>`

  Scale: the denominator (e.g. 100 for 1:100), or text such as
  `"1:100"` or an imperial label like `"1/8\" = 1'-0\""` (96).

- `params: Option<Value>`

  Fields of the view's parameters to change, shaped like `params` in `view_get`.
  A 3D view's `camera` takes `projection`: `Perspective` or `Orthographic` (parallel,
  seeing at its target the height the perspective sees there); its `home` is the camera
  the view cube's home goes back to (`null`: the default view, framing the model).

- `phase: Option<Ref>`

  Phase the view shows (id or name; plans, elevations, sections, 3D views, schedules).

- `detail: Option<String>`

  Detail level: `coarse` (layered elements cut as one plain region;
  component pieces set for it), `medium` or `fine`.

- `visual_style: Option<String>`

  Visual style: `wireframe` (every edge, no faces), `hidden_line` (white
  faces), `shaded` (white faces greyed by the light, with the sun's
  shadows), `consistent_colors` (material colors, unlit),
  `textures` (appearance colors and surface patterns), or `default`
  (plans hidden line, other views shaded).

- `phase_filter: Option<Option<Ref>>`

  Phase filter (id or name), or `null` for none (every status by category).

- `crop: Option<Option<[Point; 2]>>`

  Crop rectangle: two opposite corners in the view's drawing
  coordinates (plans, sections and elevations draw nothing of the model
  outside it), or `null` to show everything. A 3D view's crop goes with
  its camera: meters across and up the screen about the camera's target,
  so it stays put as the view orbits and pans. For a detail view this is
  its callout in the parent; for a drafting view a callout points to,
  it moves that callout.

- `crop_settings: Option<Value>`

  How the view uses its crop (plans, sections and elevations): the
  fields to change, shaped like `crop_settings` in `view_get`:
  `active` (Clip to Crop: the crop clips the model; off, it is kept but
  clips nothing), `visible` (Show Crop Outline: its boundary shows in
  the view, never on sheets or exports unless `printed`), `annotation`
  (Annotation Margin: annotations are kept within a second boundary
  `offsets` outside the crop, and dropped whole beyond it, instead of
  being cut at the crop), `offsets` (`left`, `bottom`, `right`, `top`,
  paper millimeters, 0 to 200; default 10), `printed`, `rotation` (turns
  the view: the crop turns this far counter-clockwise about its center
  on the model and the view is drawn turned back, so the crop stays
  upright and the model shows turned; degrees, -180 to 180; its breaks
  stay where they were on the crop), `shape` (Edit
  Crop Shape: a simple polygon `[[x, y], …]` of 3 to 256 points the view is
  clipped to instead, its bounds becoming the crop; `null` goes back to
  the rectangle; moving the crop moves it, resizing it drops it),
  `breaks` (view breaks, at most 8: `{"axis": "vertical" | "horizontal",
  "start", "end"}` in meters of the turned view, strips left out where the view is
  placed on sheets, the parts on either side drawn 6 mm apart) and
  `far_clip` (elevations: nothing farther than this from the marker in
  plan, meters, 0.1 to 10000; `null` draws all). None of it moves
  the view's marks in other views.

- `sun: Option<Option<super::sun::SunArg>>`

  The view's sun (plans, ceiling plans, 3D views, elevations and
  sections): the fields to change, shaped like `sun` in `view_get`
  (a view without a sun starts from a still sun on 2026-06-21 at
  10:00), `{"preset": name}` to take a preset, or `null` to remove it.
  With `shadows`, the sun casts shadows in 3D views and, in the
  shaded, consistent colors and textures styles, in plans, elevations
  and sections (a floor plan from the whole model, a section from
  what lies beyond its line, neither onto what is indoors; ceiling
  plans draw none).

- `render: Option<Option<Value>>`

  The view's photorealistic render settings (3D views only): the fields
  to change, shaped like `render` in `view_get` (`samples` 1 to 16384,
  `max_depth` 1 to 64, `width`/`height` 16 to 8192 pixels and at most
  7680x4320 in all, `fov_deg` 10 to 120, `exposure` -10 to 10 stops,
  `tone_map` `Filmic` or `Standard` (or lowercase), `clamp` 0 (off) to 1000, `clay`,
  and `environment` with `sky_strength` and `sun_strength` 0 to 100,
  `ground_color` [r, g, b] and `ground_plane`); a view without settings
  starts from the defaults. `null` removes them.

- `shading: Option<Value>`

  How the view shades faces and casts shadows in the shaded,
  consistent colors and textures styles (plans, ceiling plans, 3D
  views, elevations and sections; not photorealistic renders): the
  fields to change, shaped like `shading` in `view_get`: `ambient`,
  the light of a face turned away from the light, 0.3 (dark grey) to
  1 (no shading; default 0.6), and `shadow`, how dark cast shadows
  are, 0 (none) to 1 (black; default 0.55, a shaded shadow's grey
  being `1 - shadow`).

- `tag_types: Option<std::collections::BTreeMap<String, Option<Ref>>>`

  Floor and ceiling plans: the tag type the plan tags each target
  with, by target (`door`, `window`, `room`, `column`, `beam`,
  `foundation`): a tag type id or name, or `null` to use the
  project's first tag type of the target. Targets left out keep theirs.

- `mark_type: Option<Option<Ref>>`

  Sections and elevations: the view mark type (id or name, of the
  view's kind) their mark in plans is drawn with, or `null` for the
  project's first of the kind (see `view_mark_type_create`).

- `rebar: Option<bool>`

  Show the reinforcement: in a floor plan, elevation or section, every bar within the
  view's range drawn over the model (bars the cut plane crosses as dots as wide as the
  bar, the rest as thin lines, up to the plan's level below or the section's depth); in a
  3D view, its own reinforcement switch (its `rebar` parameter).

- `fitting_tags: Option<bool>`

  Services floor plans: label each fitting of the plan's discipline
  with its catalog piece's name (else its kind and size; a fitting the
  catalog has no piece for in red, circled, with why). `fitting_tags`
  lists them and `fitting_tag_set` moves, turns or hides them.


<a id="cc_engine-commands-views-apply_render"></a>

### fn `apply_render`

```rust
pub(crate) fn apply_render(current: Option<&RenderSettings>, patch: &Value) -> Result<RenderSettings>
```

The render settings `patch` makes of `current` (the defaults when none):
a merge patch over their serde form, refused when it names an unknown
field or leaves a value out of range.

<a id="cc_engine-commands-views-crop_settings_arg"></a>

### fn `crop_settings_arg`

```rust
pub fn crop_settings_arg(settings: &CropSettings) -> Value
```

Crop settings as `view_set` takes them, every field written out (those
the saved form leaves out at their default too), so that as a patch
they also set a rotation back to 0 or take away a shape, far clip or
the last break.

<a id="cc_engine-commands-views-apply_crop_settings"></a>

### fn `apply_crop_settings`

```rust
pub(crate) fn apply_crop_settings(current: &CropSettings, patch: &Value) -> Result<CropSettings>
```

The crop settings `patch` makes of `current`: a merge patch over their
serde form, refused when it names an unknown field or leaves an offset out of range.

<a id="cc_engine-commands-views-apply_shading"></a>

### fn `apply_shading`

```rust
pub(crate) fn apply_shading(current: &ShadingSettings, patch: &Value) -> Result<ShadingSettings>
```

The shading `patch` makes of `current`: a merge patch over its serde
form, refused when it names an unknown field or leaves a value out of range.

<a id="cc_engine-commands-views-viewduplicate"></a>

### struct `ViewDuplicate`

```rust
pub struct ViewDuplicate
```

Copy a view (a copied sheet starts without viewports), in one undo step.
With `detailing`, what is drawn in it comes along: detail lines, filled
and masking regions, text notes, dimensions (still measuring the same
elements), level marks, detail components and imported drawings; the
result lists them in `copied`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `view: Ref`

  The view to copy (id or name).

- `detailing: bool`

  Copy the elements drawn in the view too (default: only the view).


<a id="cc_engine-commands-views-viewdelete"></a>

### struct `ViewDelete`

```rust
pub struct ViewDelete
```

Delete a view (and its viewports on sheets; dimensions drawn in it go too).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `view: Ref`

<a id="cc_engine-commands-views-sheet_of"></a>

### fn `sheet_of`

```rust
pub fn sheet_of(project: &Project, view: ViewId) -> Option<ViewId>
```

The sheet that shows `view`, if any.

<a id="cc_engine-commands-views-sheet"></a>

### fn `sheet`

```rust
pub(crate) fn sheet(p: &Project, r: &Ref) -> Result<ViewId>
```

<a id="cc_engine-commands-views-sheetplaceview"></a>

### struct `SheetPlaceView`

```rust
pub struct SheetPlaceView
```

Place a view on a sheet at `center` (paper millimeters; default left of
center). A view can be on only one sheet; sheets cannot be placed. With
`move_from_sheet`, a view already on another sheet is moved here.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `sheet: Ref`
- `view: Ref`
- `center: Option<Point>`

  Center of the viewport on the sheet, paper millimeters.

- `move_from_sheet: bool`

  Move the view here when it is already on another sheet (one undo
  step), instead of refusing.

- `show_title: Option<bool>`

  Draw the viewport's title: the view's name and scale over a line
  (default true; schedules have none).


<a id="cc_engine-commands-views-sheetviewportset"></a>

### struct `SheetViewportSet`

```rust
pub struct SheetViewportSet
```

Change a view's viewport on a sheet: move it (`center`), show or hide
its title (`show_title`), and split a
schedule into columns side by side (`max_height`, `columns`): the rows
that do not fit a column continue at the top of the next one to the
right, each column with the schedule's title and headers, the totals
and a bending schedule's summary only at the end of the last; a group
heading stays with the row after it, and each column holds at least one
row. The viewport's extent on the sheet is all its columns. One undo
step; returns the sheet.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `sheet: Ref`

  The sheet: id or name.

- `view: Ref`

  The view placed on it: id or name.

- `center: Option<Point>`

  Center of the viewport on the sheet, paper millimeters.

- `show_title: Option<bool>`

  Draw the viewport's title: the view's name and scale over a line
  (schedules have none).

- `max_height: Option<Option<f64>>`

  Schedules: the tallest column, paper millimeters with the title and
  headers (10 to 5000), or `null` for no limit.

- `columns: Option<Option<u32>>`

  Schedules: the rows balanced over this many columns (1 to 50; more
  when a column would be taller than `max_height`), or `null` for one.


<a id="cc_engine-commands-views-sheetremoveviewport"></a>

### struct `SheetRemoveViewport`

```rust
pub struct SheetRemoveViewport
```

Remove a view from a sheet.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `sheet: Ref`
- `view: Ref`

<a id="mod-cc_engine-commands-wall_draw"></a>

## `cc_engine::commands::wall_draw`

<sub>`crates/cc_engine/src/commands/wall_draw.rs`</sub>

Walls drawn as shapes (issue #497): the wall tool's lines, rectangles,
polygons, circles, arcs, ellipses, splines and picked lines become
walls joined end to end, in one undo step. The shape is the location
line of the walls; a `radius` rounds the corners between joined lines
and an `offset` moves the whole chain sideways. Walls are straight, arcs
or splines, so a circle becomes two half-circle walls, an arc of more
than half a turn two walls, an ellipse spline walls of up to a quarter
turn each, and a closed spline two walls.

**Items:** [`MAX_WALLS`](#cc_engine-commands-wall_draw-max_walls) · [`WallsCreate`](#cc_engine-commands-wall_draw-wallscreate) · [`WallFillet`](#cc_engine-commands-wall_draw-wallfillet) · [`RoundedCorner`](#cc_engine-commands-wall_draw-roundedcorner) · [`round_corner`](#cc_engine-commands-wall_draw-round_corner) · [`location_curves`](#cc_engine-commands-wall_draw-location_curves)

<a id="cc_engine-commands-wall_draw-max_walls"></a>

### const `MAX_WALLS`

```rust
pub const MAX_WALLS: usize
```

Most walls one command makes.

<a id="cc_engine-commands-wall_draw-wallscreate"></a>

### struct `WallsCreate`

```rust
pub struct WallsCreate
```

Create walls along curves on a level: lines, arcs, circles, ellipses,
rectangles, polygons and splines, the walls' location line. Curves
joined end to end make walls joined end to end; `radius` rounds the
corners between joined straight lines with arcs, and `offset` moves each
chain of curves sideways (its corners meeting again). A circle becomes
two half-circle walls, an arc of more than half a turn two arc walls, an
ellipse spline walls of a quarter turn at most, a closed spline two
spline walls. All the walls are one undo step; their ids come back in
the order made.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `curves: Vec<CurveArg>`

  The curves the walls' location line follows (as `floor_create` takes them).

- `offset: Option<f64>`

  Distance in meters the walls lie from the curves: to the left of an open chain
  (looking from its start), outside a closed one; negative the other way (default 0).

- `radius: Option<f64>`

  Radius in meters of the arcs that round the corners between joined straight
  lines (default 0: sharp corners).

- `level: Option<Ref>`

  Level id or name (default: the lowest level).

- `type_ref: Option<Ref>`

  Wall type id or name (default: the default wall type).

- `height: Option<f64>`

  Unconnected height in meters (default 3; 10'-0" in imperial projects).

- `top_level: Option<Ref>`

  Level the tops are attached to, instead of a height.

- `top_offset: Option<f64>`

  Offset of the tops from `top_level`, meters.

- `base_offset: Option<f64>`

  Base offset from the level, meters.

- `location_line: Option<String>`

  Which line of the walls the curves are: `Centerline` (default), `CoreCenter`,
  `FinishExterior`, `FinishInterior`, `CoreExterior` or `CoreInterior`.

- `structural: Option<bool>`

  Structural walls (default: as the wall type says).

- `join: Option<bool>`

  The walls' ends may join other walls (default true); false keeps them square.


<a id="cc_engine-commands-wall_draw-wallfillet"></a>

### struct `WallFillet`

```rust
pub struct WallFillet
```

Round the corner between two straight walls with an arc wall of
`radius`: both walls are trimmed or extended to meet (keeping the part
each pick point is on, as `trim_corner` does), then cut back to where an
arc of `radius` tangent to both leaves them, and the arc, a wall like
the first, fills the gap. One undo step; returns the arc wall.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `a: u64`

  First wall id.

- `pick_a: Point`

  A point on the part of `a` to keep.

- `b: u64`

  Second wall id.

- `pick_b: Point`

  A point on the part of `b` to keep.

- `radius: f64`

  Radius of the arc's location line, meters.


<a id="cc_engine-commands-wall_draw-roundedcorner"></a>

### struct `RoundedCorner`

```rust
pub(crate) struct RoundedCorner
```

Where an arc of `radius` rounds the corner between two straight
segments that meet at an end: which end of each is at the corner, the
points the arc leaves them (from `a` to `b`) and its bulge.

**Fields**

- `a_start: bool`
- `b_start: bool`
- `ta: DVec2`
- `tb: DVec2`
- `bulge: f64`

<a id="cc_engine-commands-wall_draw-round_corner"></a>

### fn `round_corner`

```rust
pub(crate) fn round_corner(a: (DVec2, DVec2), b: (DVec2, DVec2), radius: f64, what: &str) -> Result<RoundedCorner>
```

The arc of `radius` between segments `a` and `b` (their two ends) that
meet at a corner; `what` names them in errors ("walls", "lines").

<a id="cc_engine-commands-wall_draw-location_curves"></a>

### fn `location_curves`

```rust
pub fn location_curves(curves: &[SketchCurve], offset: f64, radius: f64) -> Result<Vec<SketchCurve>>
```

The location lines of the walls drawn along `curves`: ellipses as
splines, the corners between joined lines rounded to `radius`, and each
chain moved `offset` to its left (outward when closed). What the wall
tool previews and `WallsCreate` builds on, and the shapes
`detail_line_create` draws with an offset or a radius.

<a id="mod-cc_engine-commands-wall_framing"></a>

## `cc_engine::commands::wall_framing`

<sub>`crates/cc_engine/src/commands/wall_framing.rs`</sub>

Light steel and wood framing of walls (see `cc_core::wall_framing`):
the host element and the catalog types its members get by default.

**Items:** [`FramingRows`](#cc_engine-commands-wall_framing-framingrows) · [`framing_rows`](#cc_engine-commands-wall_framing-framing_rows) · [`new_wall_framing_type`](#cc_engine-commands-wall_framing-new_wall_framing_type) · [`WallFramingCreate`](#cc_engine-commands-wall_framing-wallframingcreate) · [`derived`](#cc_engine-commands-wall_framing-derived)

<a id="cc_engine-commands-wall_framing-framingrows"></a>

### struct `FramingRows`

```rust
pub struct FramingRows
```

The catalog rows a system's members get by default: (series, designation).

**Traits:** `Debug`, `Clone`, `Copy`

**Fields**

- `stud: (&'static str, &'static str)`

  A column type of this row.

- `track: (&'static str, &'static str)`

  Beam types of these rows: the track turned 90 degrees to lie flat.

- `header: (&'static str, &'static str)`

<a id="cc_engine-commands-wall_framing-framing_rows"></a>

### fn `framing_rows`

```rust
pub fn framing_rows(system: FramingSystem) -> FramingRows
```

<a id="cc_engine-commands-wall_framing-new_wall_framing_type"></a>

### fn `new_wall_framing_type`

```rust
pub fn new_wall_framing_type(id: ElementTypeId) -> ElementType
```

The type a project gets with its first wall framing.

<a id="cc_engine-commands-wall_framing-wallframingcreate"></a>

### struct `WallFramingCreate`

```rust
pub struct WallFramingCreate
```

Frame straight walls in light steel or wood, one framing per wall. Studs
stand every `spacing` from the wall start (plus one flush with each end)
between a bottom track or plate and one top track (two plates for wood).
Each door or window gets king and jack studs, a header, a sill (windows)
and cripples. Blocking at mid-height is optional. The studs are columns
and the rest are beams, all ordinary elements that the framing keeps in
step with its parameters, its wall and the wall's doors and windows
(`element_set` on the framing regenerates them, keeping their ids). A
member edited or deleted by hand is detached and left alone, and
deleting the wall deletes its framing and members. The framing and its
members follow the wall's phases, design option and level. Default types come
from the profile catalog, made when missing:

- light steel: `Ue 90x40x12x0,95` studs, `U 92x38x0,95` tracks and `Ue 140x40x12x0,95` headers;
- wood: `Peça 6x8` studs and plates, and `Peça 6x16` headers.
The tracks and plates lie flat: their default beam type has the profile
turned 90 degrees, so its depth runs across the wall and its width
(38 mm, 6 cm) is their height. A given type is used as it draws: the
height of its section is the height of the track.
Curved walls, walls already framed and out-of-range values are refused
before anything is made. One undo step; returns `framings`, each with its
`id`, `wall` and `members`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `walls: Vec<u64>`

  Ids of the straight walls to frame (each gets its own framing).

- `system: Option<String>`

  `light_steel` (default) or `wood`.

- `spacing: Option<f64>`

  Stud spacing on center from the wall start, meters, 0.2 to 1.2 (default 0.4 for light steel, 0.6 for wood).

- `stud_type: Option<Ref>`

  Column type of the studs, id or name (default: the system's catalog stud).

- `track_type: Option<Ref>`

  Beam type of the tracks or plates and of the blocking, id or name (default: the system's catalog track or plate).

- `header_type: Option<Ref>`

  Beam type of the headers and sills, id or name (default: the system's catalog header).

- `double_top: Option<bool>`

  An extra top plate (wood only; default on for wood).

- `blocking: Option<bool>`

  A row of blocking at mid-height between the studs (default off).


<a id="cc_engine-commands-wall_framing-derived"></a>

### fn `derived`

```rust
pub(crate) fn derived(p: &cc_core::Project, f: &WallFraming, out: &mut serde_json::Map<String, Value>)
```

`element_get`'s derived values of a framing: its member ids by role
kind, how many roles are detached, its wall's length and whether the
layout would pass the member limit, so it has no members (`at_limit`).

<a id="mod-cc_engine-commands-wall_opening"></a>

## `cc_engine::commands::wall_opening`

<sub>`crates/cc_engine/src/commands/wall_opening.rs`</sub>

Wall openings (issue #567): plain rectangular holes through a wall (a
passage with no door leaf or frame), hosted like doors and windows. A
wall opening type is a component of `ComponentKind::WallOpening` with an
opening and no pieces (`cc_core::openings::wall_opening_def`); the wall's
geometry opens through there as it does for a door (`cc_geom::Opening`).
A wall opening's size is its type's: `wall_opening_create` and
`wall_opening_set` given a width or a height pick the wall opening type
of that size, or make one in the same undo step.

**Items:** [`SILL`](#cc_engine-commands-wall_opening-sill) · [`WallOpeningTypeCreate`](#cc_engine-commands-wall_opening-wallopeningtypecreate) · [`WallOpeningCreate`](#cc_engine-commands-wall_opening-wallopeningcreate) · [`WallOpeningSet`](#cc_engine-commands-wall_opening-wallopeningset)

<a id="cc_engine-commands-wall_opening-sill"></a>

### const `SILL`

```rust
pub const SILL: (f64, f64)
```

Sills a wall opening may have, meters.

<a id="cc_engine-commands-wall_opening-wallopeningtypecreate"></a>

### struct `WallOpeningTypeCreate`

```rust
pub struct WallOpeningTypeCreate
```

Create a wall opening type: a plain hole `width` wide and `height` tall
through a wall, with no door, window or frame in it, its bottom `sill`
above the wall's base by default. Place wall openings with
`wall_opening_create`.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: Option<String>`

  Type name, unique among wall opening types (default: the component's name and its width and height, in
  centimeters; in feet and inches in imperial projects).

- `width: Option<f64>`

  Width along the wall, meters (default 0.9; 3'-0" in imperial projects).

- `height: Option<f64>`

  Height, meters (default 2.1; 7'-0" in imperial projects).

- `sill: Option<f64>`

  Height of its bottom above the wall's base in new wall openings, meters (default 0: from the floor).


<a id="cc_engine-commands-wall_opening-wallopeningcreate"></a>

### struct `WallOpeningCreate`

```rust
pub struct WallOpeningCreate
```

Place a wall opening in a wall: a plain rectangular hole through it (a
passage with no door leaf or frame), centered on the wall unless `offset`
or `point` is given. Its size is its type's: given `width` or `height`,
it takes the wall opening type of that size (the other one from `type`,
or the first wall opening type), made in the same undo step when the
project has none. A project with no wall opening type gets a default one
(90 x 210 cm from the floor; 3'-0" x 7'-0" in imperial projects). The
wall opens through as it does for a door: plans show a gap where the cut
passes through the opening, 3D views, elevations and sections a hole.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `wall: Option<u64>`

  Id of the host wall; omit it to use the wall nearest `point`.

- `offset: Option<f64>`

  Distance along the wall from its start to the opening's center, meters.

- `point: Option<crate::refs::Point>`

  A point near the wall: the opening is centered at its projection.

- `sill: Option<f64>`

  Height of its bottom above the wall's base, meters (default: the type's; 0 from the floor).

- `width: Option<f64>`

  Width along the wall, meters (default: the type's).

- `height: Option<f64>`

  Height, meters (default: the type's).

- `type_ref: Option<Ref>`

  Wall opening type id or name (default: the first wall opening type; one is made when the project has
  none).


<a id="cc_engine-commands-wall_opening-wallopeningset"></a>

### struct `WallOpeningSet`

```rust
pub struct WallOpeningSet
```

Change the size or the sill of wall openings. A new `width` or `height`
gives each opening the wall opening type of its new size (its type when
that is the size already, else the first of that size, else a new one
made in the same undo step), so the other openings of its old type keep
theirs. `sill` moves the openings up or down in their walls, `offset`
along them: with a new `width` it says where the resized opening's
center goes, so one jamb can move while the other stays (one undo step
for a jamb dragged in a view). An opening is never put past an end of
its wall.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `ids: Vec<u64>`

  Ids of the wall openings.

- `width: Option<f64>`

  New width along the wall, meters.

- `height: Option<f64>`

  New height, meters.

- `sill: Option<f64>`

  New height of the bottom above the wall's base, meters.

- `offset: Option<f64>`

  New distance from the wall's start to the opening's center, along
  the wall, meters; the opening must lie wholly inside its wall.


<a id="mod-cc_engine-commands-wall_profile"></a>

## `cc_engine::commands::wall_profile`

<sub>`crates/cc_engine/src/commands/wall_profile.rs`</sub>

Wall elevation profiles (see `cc_core::wall_profile`): the outline of a
wall's face in its own elevation plane, `u` meters along its location
line from its start and `z` meters above its base, so its base and top
need not be level. `wall_profile_set` draws it (also `sketch_set` on a
wall, and `wall_create`'s `profile`), `wall_profile_slope` sets a base and
a top running straight from one end to the other, `wall_profile_remove`
takes it off; `sketch_get` gives its curves back.

**Items:** [`profile_error`](#cc_engine-commands-wall_profile-profile_error) · [`check_takes_profile`](#cc_engine-commands-wall_profile-check_takes_profile) · [`set_profile`](#cc_engine-commands-wall_profile-set_profile) · [`profile_of`](#cc_engine-commands-wall_profile-profile_of) · [`derived`](#cc_engine-commands-wall_profile-derived) · [`WallProfileSet`](#cc_engine-commands-wall_profile-wallprofileset) · [`WallProfileSlope`](#cc_engine-commands-wall_profile-wallprofileslope) · [`WallProfileRemove`](#cc_engine-commands-wall_profile-wallprofileremove)

<a id="cc_engine-commands-wall_profile-profile_error"></a>

### fn `profile_error`

```rust
pub(crate) fn profile_error(e: ProfileError) -> EngineError
```

A profile's error as a command error.

<a id="cc_engine-commands-wall_profile-check_takes_profile"></a>

### fn `check_takes_profile`

```rust
pub(crate) fn check_takes_profile(p: &Project, e: &Element, wall: &Wall) -> Result<()>
```

Whether `wall` (of `e`) may take a profile: straight, not a curtain wall
(`curtain`: its type is one), not attached to a roof.

<a id="cc_engine-commands-wall_profile-set_profile"></a>

### fn `set_profile`

```rust
pub(crate) fn set_profile(s: &mut Session, id: ElementId, profile: Option<WallProfile>) -> Result<()>
```

Give a wall the profile, in one undo step.

<a id="cc_engine-commands-wall_profile-profile_of"></a>

### fn `profile_of`

```rust
pub(crate) fn profile_of(wall: &Wall, curves: Option<&[CurveArg]>, pts: Option<&[Point]>) -> Result<WallProfile>
```

The profile `curves` or `points` draw for `wall`.

<a id="cc_engine-commands-wall_profile-derived"></a>

### fn `derived`

```rust
pub(crate) fn derived(profile: &WallProfile) -> Value
```

What `element_get` shows of a wall's profile: the area of its face, its
lowest and highest points above the wall's base (`min_z`, `max_z`), and
where it starts and ends along the wall.

<a id="cc_engine-commands-wall_profile-wallprofileset"></a>

### struct `WallProfileSet`

```rust
pub struct WallProfileSet
```

Give a wall an elevation profile: the outline of its face drawn in its
own elevation plane, `u` meters along its location line from its start
and `z` meters above its base (`[u, z]` points), so its base and top need
not be level (a top following sloping ground, a stepped base, a gable, an
arched top). The outline is one closed loop that does not cross itself
and that every vertical line crosses at most twice (a bottom and a top
line along the wall, vertical ends and steps allowed), with no holes, at
most 100 m below and 1000 m above its base. It may stop short of the
wall's ends or run on past them, at most 100 m (`u` below 0 or above the
wall's length): the body runs along the wall's line as far as the
outline does, and an end it stops short of or runs on past joins no other
wall. Straight walls only, not curtain walls, framed walls or walls whose
top is attached to a roof. The wall's body is the outline across its
thickness; its height, length and top constraint stay its nominal box.
Doors and windows that do not lie inside the outline cut nothing. When
the wall's length changes the profile stays where it is along the wall,
is cut at the wall's ends and follows an end it reached when the wall
grows there; what runs on past an end goes with that end.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `wall: u64`

  Wall id.

- `curves: Option<Vec<CurveArg>>`

  The outline as curves in the wall's elevation frame (`[u, z]`
  coordinates; lines, arcs, splines, rectangles and polygons), kept
  so `sketch_get` gives them back.

- `points: Option<Vec<Point>>`

  The outline as points `[[u, z], …]`, instead of `curves`.


<a id="cc_engine-commands-wall_profile-wallprofileslope"></a>

### struct `WallProfileSlope`

```rust
pub struct WallProfileSlope
```

Give a wall a base and a top running straight from one end to the other
(an elevation profile, see `wall_profile_set`): heights above the wall's
base at its start and at its end. The base defaults to 0 and the top to
the wall's height at both ends, so `{"wall": 5, "top_end": 1.2}` slopes
the top down to 1.2 m at the end (a wall along sloping ground).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `wall: u64`

  Wall id.

- `top_start: Option<f64>`

  Height of the top at the wall's start, meters above its base (default: its height).

- `top_end: Option<f64>`

  Height of the top at the wall's end, meters above its base (default: its height).

- `base_start: Option<f64>`

  Height of the base at the wall's start, meters above its base (default 0).

- `base_end: Option<f64>`

  Height of the base at the wall's end, meters above its base (default 0).


<a id="cc_engine-commands-wall_profile-wallprofileremove"></a>

### struct `WallProfileRemove`

```rust
pub struct WallProfileRemove
```

Take a wall's elevation profile off: its base and top are level again,
at its base and its height.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Command`

**Fields**

- `wall: u64`

  Wall id.


<a id="mod-cc_engine-commands-wall_rebar"></a>

## `cc_engine::commands::wall_rebar`

<sub>`crates/cc_engine/src/commands/wall_rebar.rs`</sub>

Wall reinforcement: horizontal (ring) and vertical bars near each face
of a wall, and ties between the faces.

**Items:** [`ZoneArg`](#cc_engine-commands-wall_rebar-zonearg) · [`HorizontalBars`](#cc_engine-commands-wall_rebar-horizontalbars) · [`EndArg`](#cc_engine-commands-wall_rebar-endarg) · [`VerticalBars`](#cc_engine-commands-wall_rebar-verticalbars) · [`TieBars`](#cc_engine-commands-wall_rebar-tiebars) · [`WallRebarCreate`](#cc_engine-commands-wall_rebar-wallrebarcreate)

<a id="cc_engine-commands-wall_rebar-zonearg"></a>

### struct `ZoneArg`

```rust
pub struct ZoneArg
```

The spacing of horizontal bars up to a height.

**Traits:** `Debug`, `Clone`, `Copy`, `Deserialize`, `Serialize`, `JsonSchema`

**Fields**

- `up_to: f64`

  Height above the wall's base up to which the spacing applies, meters.

- `spacing: f64`

  Distance between the bars that start below that height, meters.


<a id="cc_engine-commands-wall_rebar-horizontalbars"></a>

### struct `HorizontalBars`

```rust
pub struct HorizontalBars
```

A wall's horizontal bars (ring bars in an arc wall).

**Traits:** `Debug`, `Clone`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`

**Fields**

- `type_ref: Option<Ref>`

  Bar type id or name (default: the type nearest 10 mm; 1/2" in imperial projects).

- `spacing: Option<f64>`

  Distance between the bars up the wall, meters (default 0.15; 6" in imperial projects).

- `zones: Vec<ZoneArg>`

  Instead of one `spacing`: spacings by height from the base, closest at the bottom, for
  example `[{"up_to": 2, "spacing": 0.10}, {"up_to": 4, "spacing": 0.12}, {"up_to": 6,
  "spacing": 0.15}]`; the last runs to the top of the wall.


<a id="cc_engine-commands-wall_rebar-endarg"></a>

### struct `EndArg`

```rust
pub struct EndArg
```

How an end of a vertical bar is bent.

**Traits:** `Debug`, `Clone`, `Copy`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`

**Fields**

- `across: f64`

  Leg across the wall, meters: towards the outside of the bar's own face when positive
  (into the slab beyond it), towards the other face when negative.

- `along: f64`

  A second leg after it, meters: back beside the bar when positive (up again at the
  bottom end), on past its end when negative. 0 for an L hook.


<a id="cc_engine-commands-wall_rebar-verticalbars"></a>

### struct `VerticalBars`

```rust
pub struct VerticalBars
```

A wall's vertical bars.

**Traits:** `Debug`, `Clone`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`

**Fields**

- `type_ref: Option<Ref>`

  Bar type id or name (default: the type nearest 10 mm; 1/2" in imperial projects).

- `spacing: Option<f64>`

  Distance between the bars along the wall, on its centerline, meters (default 0.15; 6"
  in imperial projects).

- `offset: Option<f64>`

  Distance of the first bar after the start of the wall, meters (default 0): half the
  spacing puts the bars of an additional set between those of the first.

- `from: Option<f64>`

  Height above the base the bars start at, meters (default: the base).

- `to: Option<f64>`

  Height above the base the bars end at, meters (default: the top): `1.5` makes the
  additional bars of the bottom 1.5 m.

- `bottom: Option<EndArg>`

  The bottom end (default: straight).

- `top: Option<EndArg>`

  The top end (default: straight).


<a id="cc_engine-commands-wall_rebar-tiebars"></a>

### struct `TieBars`

```rust
pub struct TieBars
```

Ties between the two faces of a wall.

**Traits:** `Debug`, `Clone`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`

**Fields**

- `type_ref: Option<Ref>`

  Bar type id or name (default: the type nearest 5 mm; 3/8" in imperial projects).

- `every_horizontal: Option<u32>`

  A tie at every this many horizontal bars (default 1: every one).

- `every_vertical: Option<u32>`

  A tie at every this many vertical bars (default 2: every other one).

- `hooks: Option<[f64; 2]>`

  The angles the tie's two ends are hooked by, degrees, 90 to 180: at the exterior
  face, then the interior (default `[135, 135]`; `[135, 90]` or `[135, 180]` are
  common). The hooks count in the tie's length.


<a id="cc_engine-commands-wall_rebar-wallrebarcreate"></a>

### struct `WallRebarCreate`

```rust
pub struct WallRebarCreate
```

Reinforce walls, straight or arc: `horizontal` bars up the wall (ring
bars in an arc wall, each as long as the arc at its own radius) and
`vertical` bars along it near each face, and `ties` between the faces.
With none of the three given, horizontal and vertical bars every 15 cm
on both faces. Bars lie `cover` inside the faces of the wall's structure
(its core layers), stop at its ends and around its doors and windows,
and those longer than `max_length` are lap spliced, neighbouring splices
staggered. Horizontal bars may close up towards the base (`zones`);
vertical bars may cover part of the height, start between those of
another set (`offset`) and have bent ends. Each call adds sets, so a
second call makes the additional bars of a zone. One set per family and
face, in one undo step; the bars follow the wall. Without `walls`, only
structural walls are reinforced: the others that could take bars are
listed in `not_structural`, with a `warning` when no wall was reinforced.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `walls: Vec<u64>`

  Wall ids (default: the structural walls of `level`, or of the project).

- `level: Option<Ref>`

  Level id or name, when no walls are given.

- `faces: Option<String>`

  The faces reinforced: `both` (default), `exterior` or `interior`.

- `cover: Option<f64>`

  Concrete cover of both faces, meters (default 0.025; 1 1/2" in imperial projects).

- `cover_exterior: Option<f64>`

  Cover of the exterior face, when it differs.

- `cover_interior: Option<f64>`

  Cover of the interior face, when it differs.

- `horizontal: Option<HorizontalBars>`

  The horizontal bars.

- `vertical: Option<VerticalBars>`

  The vertical bars.

- `ties: Option<TieBars>`

  The ties between the faces, at the horizontal and vertical bars of the exterior face.

- `outer: Option<String>`

  The bars nearest the faces: `horizontal` (default) or `vertical`; the other family lies
  inside them.

- `max_length: Option<f64>`

  Longest bar, meters (default: the stock length, 12 m, or 40' in imperial projects):
  longer bars are lap spliced. 0 keeps whole bars.

- `lap: Option<f64>`

  Lap length of the splices, meters (default: 40 bar diameters).

- `lap_at_joins: Option<bool>`

  Run the horizontal bars half a lap past each end joined to another wall that carries
  on in the same line (the walls of a cylinder), so the bars of the two lap there
  (default false: they meet end to end at the joint). The lap is `lap`,
  or 40 bar diameters where bars are kept whole (`max_length` 0).

- `partition: Option<String>`

  The part of the structure the sets belong to (e.g. "FOUNDATION", "WALL"), which
  schedules filter and group by (default: none).


<a id="mod-cc_engine-commands-wall_slant"></a>

## `cc_engine::commands::wall_slant`

<sub>`crates/cc_engine/src/commands/wall_slant.rs`</sub>

Slanted walls (see `cc_core::wall_slant`): a wall whose whole body
leans by an angle from the vertical about its base. `wall_create` takes
`cross_section` and `slant_angle`, `element_set` patches the same fields
of `params`, and `element_get` shows the lean in `derived.slant`.
Only straight walls that are not curtain walls lean, with no elevation
profile and no attached top; a slanted wall takes no reinforcement and
no framing yet. The commands that would give it one say so, through the
checks here.

**Items:** [`cross_section_arg`](#cc_engine-commands-wall_slant-cross_section_arg) · [`check_wall`](#cc_engine-commands-wall_slant-check_wall) · [`refuse`](#cc_engine-commands-wall_slant-refuse) · [`derived`](#cc_engine-commands-wall_slant-derived)

<a id="cc_engine-commands-wall_slant-cross_section_arg"></a>

### fn `cross_section_arg`

```rust
pub(crate) fn cross_section_arg(name: &str) -> Result<CrossSection>
```

The cross-section named (`Vertical` or `Slanted`, any case).

<a id="cc_engine-commands-wall_slant-check_wall"></a>

### fn `check_wall`

```rust
pub(crate) fn check_wall(p: &Project, id: Option<ElementId>, type_id: ElementTypeId, wall: &Wall) -> Result<()>
```

Whether `wall` of type `type_id` may stand as it says: its angle within
the limit, and, slanted, a straight wall that is no curtain wall, with
no profile or attached top and (`id`: the wall it already is) no
reinforcement or framing.

<a id="cc_engine-commands-wall_slant-refuse"></a>

### fn `refuse`

```rust
pub(crate) fn refuse(p: &Project, id: ElementId, what: &str) -> Result<()>
```

Refuse `what` (a sentence fragment: what slanted walls do not take)
when `id` is a slanted wall.

<a id="cc_engine-commands-wall_slant-derived"></a>

### fn `derived`

```rust
pub(crate) fn derived(p: &Project, e: &cc_core::Element, w: &Wall) -> Option<Value>
```

`derived.slant` of `element_get` for a slanted wall: its `angle` from
the vertical (degrees), how far its top stands out from its base along
its exterior normal (`offset`, meters), and its thickness square to
its faces (`normal_thickness`).

<a id="mod-cc_engine-commands-wall_spline"></a>

## `cc_engine::commands::wall_spline`

<sub>`crates/cc_engine/src/commands/wall_spline.rs`</sub>

Spline walls (see `cc_core::wall_spline`): a wall whose location line
is a smooth free-form curve, a chain of cubic Bézier segments.
`wall_create` draws one from `start` `through` points to `end`, or by its `control` points,
`element_get` shows the control points in `params.spline` (and the
curve's figures in `derived.spline`) and `element_set` patches them.
First stage: a spline wall takes no doors, windows or niches, no
attached top, no elevation profile, no curtain wall type, no
reinforcement and no framing, and is not trimmed, extended or aligned;
the commands that would give it one say so, through the checks here.

**Items:** [`spline_error`](#cc_engine-commands-wall_spline-spline_error) · [`spline_arg`](#cc_engine-commands-wall_spline-spline_arg) · [`check_wall`](#cc_engine-commands-wall_spline-check_wall) · [`refuse`](#cc_engine-commands-wall_spline-refuse) · [`derived`](#cc_engine-commands-wall_spline-derived)

<a id="cc_engine-commands-wall_spline-spline_error"></a>

### fn `spline_error`

```rust
pub(crate) fn spline_error(e: SplineError) -> EngineError
```

A spline's error as a command error.

<a id="cc_engine-commands-wall_spline-spline_arg"></a>

### fn `spline_arg`

```rust
pub(crate) fn spline_arg(start: DVec2, end: DVec2, through: Option<&[Point]>, control: Option<&[Point]>) -> Result<Option<WallSpline>>
```

The spline from `start` to `end` that the `through` points between them
or the `control` points draw, when either is given. The ends may be
repeated among the points through (points repeated in a row count
once); the control points start at `start` and end at `end`.

<a id="cc_engine-commands-wall_spline-check_wall"></a>

### fn `check_wall`

```rust
pub(crate) fn check_wall(p: &Project, id: Option<ElementId>, type_id: ElementTypeId, wall: &Wall) -> Result<()>
```

Whether `wall` of type `type_id` may be the spline wall it says (any
other wall passes): its type is no curtain wall, it has no bulge,
profile or attached top, its curve fits its thickness, and (`id`: the
wall it already is) it hosts nothing spline walls do not take yet.

<a id="cc_engine-commands-wall_spline-refuse"></a>

### fn `refuse`

```rust
pub(crate) fn refuse(p: &Project, id: ElementId, what: &str) -> Result<()>
```

Refuse `what` (a sentence fragment: what spline walls do not take yet)
when `id` is a spline wall.

<a id="cc_engine-commands-wall_spline-derived"></a>

### fn `derived`

```rust
pub(crate) fn derived(p: &Project, e: &Element, w: &Wall) -> Option<Value>
```

`derived.spline` of `element_get`: the number of segments, the least
radius of curvature of the location line (`min_radius`) and the least
radius left to a face inside a bend (`face_radius`; both null for a
straight curve), and the points the segments join at (`knots`).

<a id="mod-cc_engine-commands-zones"></a>

## `cc_engine::commands::zones`

<sub>`crates/cc_engine/src/commands/zones.rs`</sub>

Zones of rooms (see `cc_core::zone`): named groups of rooms with a
number, a color and a description, and their area and volume.

**Items:** [`zone`](#cc_engine-commands-zones-zone) · [`zone_json`](#cc_engine-commands-zones-zone_json) · [`ZonesList`](#cc_engine-commands-zones-zoneslist) · [`ZoneCreate`](#cc_engine-commands-zones-zonecreate) · [`ZoneSet`](#cc_engine-commands-zones-zoneset) · [`ZoneDelete`](#cc_engine-commands-zones-zonedelete) · [`normalize_patch`](#cc_engine-commands-zones-normalize_patch)

<a id="cc_engine-commands-zones-zone"></a>

### fn `zone`

```rust
pub(crate) fn zone(p: &Project, r: &Ref) -> Result<ZoneId>
```

A zone by id, or by its name or number.

<a id="cc_engine-commands-zones-zone_json"></a>

### fn `zone_json`

```rust
pub(crate) fn zone_json(s: &mut Session, id: ZoneId) -> Value
```

A zone as the commands show it, with its rooms, area and volume.

<a id="cc_engine-commands-zones-zoneslist"></a>

### struct `ZonesList`

```rust
pub struct ZonesList
```

The project's zones, each with its rooms (number, name, area) and its
area and volume (the sum of its rooms').

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

<a id="cc_engine-commands-zones-zonecreate"></a>

### struct `ZoneCreate`

```rust
pub struct ZoneCreate
```

Create a zone of rooms. A room leaves its old zone for this one.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `name: String`

  Name (unique).

- `number: Option<String>`

  Number.

- `color: Option<[u8; 3]>`

  Color `[r, g, b]` (default: the next of a palette).

- `description: Option<String>`

  Description.

- `rooms: Vec<u64>`

  Room ids to put in it.


<a id="cc_engine-commands-zones-zoneset"></a>

### struct `ZoneSet`

```rust
pub struct ZoneSet
```

Change a zone: its name, number, color or description, and which rooms
it holds (`add` moves rooms into it from their zones; `remove` leaves
them in none).

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `zone: Ref`

  The zone: id, name or number.

- `name: Option<String>`

  New name (unique).

- `number: Option<String>`

  Number.

- `color: Option<[u8; 3]>`

  Color `[r, g, b]`.

- `description: Option<String>`

  Description.

- `add: Vec<u64>`

  Room ids to put in it.

- `remove: Vec<u64>`

  Room ids to take out of it.


<a id="cc_engine-commands-zones-zonedelete"></a>

### struct `ZoneDelete`

```rust
pub struct ZoneDelete
```

Delete a zone; its rooms stay, in no zone.

**Traits:** `Debug`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`, `Command`

**Fields**

- `zone: Ref`

  The zone: id, name or number.


<a id="cc_engine-commands-zones-normalize_patch"></a>

### fn `normalize_patch`

```rust
pub(crate) fn normalize_patch(p: &Project, patch: &Value) -> Result<Value>
```

A `params` patch for a room with its zone given by id, name or number
turned into the model's form.

<a id="mod-cc_engine-defaults"></a>

## `cc_engine::defaults`

<sub>`crates/cc_engine/src/defaults.rs`</sub>

Defaults applied when elements are created (shared by the drawing tools).

**Items:** [`default_top`](#cc_engine-defaults-default_top) · [`default_roof_base`](#cc_engine-defaults-default_roof_base) · [`pipe_offset`](#cc_engine-defaults-pipe_offset) · [`drain_slope`](#cc_engine-defaults-drain_slope) · [`conduit_offset`](#cc_engine-defaults-conduit_offset) · [`tray_offset`](#cc_engine-defaults-tray_offset) · [`device_height`](#cc_engine-defaults-device_height) · [`next_number`](#cc_engine-defaults-next_number) · [`walls_loop`](#cc_engine-defaults-walls_loop) · [`walls_loop_at`](#cc_engine-defaults-walls_loop_at) · [`default_wall_face`](#cc_engine-defaults-default_wall_face)

<a id="cc_engine-defaults-default_top"></a>

### fn `default_top`

```rust
pub fn default_top(project: &Project, level: LevelId) -> WallTop
```

Top constraint for new columns and stairs: the level above, if any.

<a id="cc_engine-defaults-default_roof_base"></a>

### fn `default_roof_base`

```rust
pub fn default_roof_base(project: &Project, level: LevelId) -> f64
```

Default roof base: the top of the tallest wall on the level (else a
story: 3 m, 10'-0" in imperial projects).

<a id="cc_engine-defaults-pipe_offset"></a>

### fn `pipe_offset`

```rust
pub fn pipe_offset(project: &Project, kind: Option<cc_core::SystemKind>) -> f64
```

Elevation of a new pipe's center line above its level: supply pipes run
in the walls (0.6 m up, 2'-0" in imperial projects), drains under the
floor (0.3 m down, 1'-0").

<a id="cc_engine-defaults-drain_slope"></a>

### fn `drain_slope`

```rust
pub fn drain_slope(project: &Project, diameter: f64) -> f64
```

Minimum fall of a horizontal drain of outside `diameter`, as in common
drainage practice: 2 % up to 75 mm, 1 % from 100 mm (in imperial
projects 1/4" per foot up to 3", 1/8" per foot from 4").

<a id="cc_engine-defaults-conduit_offset"></a>

### fn `conduit_offset`

```rust
pub fn conduit_offset(project: &Project, level: LevelId) -> f64
```

Elevation of a new conduit above its level: in the slab above (the level
height, else 2.80 m; 9'-0" in imperial projects).

<a id="cc_engine-defaults-tray_offset"></a>

### fn `tray_offset`

```rust
pub fn tray_offset(project: &Project, level: LevelId) -> f64
```

Elevation of a new cable tray's center line above its level: under the
slab above, clear of it by 0.3 m (1'-0" in imperial projects).

<a id="cc_engine-defaults-device_height"></a>

### fn `device_height`

```rust
pub fn device_height(project: &Project, level: LevelId, device: cc_core::DeviceKind) -> f64
```

Usual mounting height of an electrical device above its level (lights:
the ceiling, at the level height); round inches in imperial projects
(see `cc_core::Defaults::devices`).

<a id="cc_engine-defaults-next_number"></a>

### fn `next_number`

```rust
pub fn next_number<'a>(existing: impl Iterator<Item = &'a str>) -> String
```

Next free number among `existing` names (1 when none is numeric).

<a id="cc_engine-defaults-walls_loop"></a>

### fn `walls_loop`

```rust
pub fn walls_loop(project: &Project, level: LevelId, outward: f64) -> Option<Vec<DVec2>>
```

Closed loop around the walls of `level`, offset to the exterior faces
(`outward > 0`) or interior faces (`outward < 0`): the outer boundary of
their location lines, so interior walls (even those meeting its corners)
and walls hanging off it are left out; with several separate loops, the
largest. The offset is half the thickest wall on the boundary.

<a id="cc_engine-defaults-walls_loop_at"></a>

### fn `walls_loop_at`

```rust
pub fn walls_loop_at(project: &Project, level: LevelId, face: LocationLine) -> Option<Vec<DVec2>>
```

Closed loop around the walls of `level` along one `face` of each wall on
it (issue #311): the outer boundary of their location lines, as
`walls_loop` finds it, with every side moved to that face of its own
wall, whatever its thickness, layers and location line. *Exterior* is
the side of a wall outside the loop and *interior* the side inside it
(not the wall's own exterior side, which depends on how it was drawn):
the finish faces are the wall's two faces, the core faces those of its
structure layers (the finish faces of a wall with no other layer).
Where walls in a line differ, the loop steps from one face to the next.

<a id="cc_engine-defaults-default_wall_face"></a>

### fn `default_wall_face`

```rust
pub fn default_wall_face(category: cc_core::Category) -> LocationLine
```

The face a loop of walls follows when none is asked for: the outside
faces, or the inside ones for ceilings.

<a id="mod-cc_engine-dimensions"></a>

## `cc_engine::dimensions`

<sub>`crates/cc_engine/src/dimensions.rs`</sub>

Dimensions that follow and drive the model.
Placing: each end of a new dimension follows the element (or, in
elevations and sections, the level line) whose linework in the view
passes through it. Editing the value: the moving end's element moves —
elements crossing the measured direction translate; walls, beams and
grids along it stretch their nearest end. In elevations and sections a
dimension between level lines raises or lowers the upper level.

**Items:** [`point_on_segment`](#cc_engine-dimensions-point_on_segment) · [`associate`](#cc_engine-dimensions-associate) · [`set_value`](#cc_engine-dimensions-set_value)

<a id="cc_engine-dimensions-point_on_segment"></a>

### fn `point_on_segment`

```rust
pub fn point_on_segment(a: DVec2, b: DVec2, p: DVec2, tol: f64) -> bool
```

<a id="cc_engine-dimensions-associate"></a>

### fn `associate`

```rust
pub fn associate(project: &Project, drawing: &Drawing2D, dim: &Dimension) -> Dimension
```

References for the ends of a dimension being placed: each end follows
the element whose linework passes through it, preferring lines across
the measured direction (the faces being measured) and, among those,
walls, columns and grids. Radial and diameter dimensions follow the
element of their arc; angular ones the elements along each measured line.

<a id="cc_engine-dimensions-set_value"></a>

### fn `set_value`

```rust
pub fn set_value(s: &mut Session, id: ElementId, value: f64) -> Result<()>
```

Give dimension `id` the measured `value` (meters, or radians for angles),
moving what its moving end touches (see the module docs). One undo step.

<a id="mod-cc_engine-draco"></a>

## `cc_engine::draco`

<sub>`crates/cc_engine/src/draco.rs`</sub>

Draco mesh compression (Google's open bitstream, the glTF extension
`KHR_draco_mesh_compression`) over the pure Rust `draco-core` crate:
`encode` compresses a triangle mesh with positions, normals and
texture coordinates, `decode` reads one back.
Streams are hostile input: the decoder's counts are bounded
(`MAX_POINTS`, `MAX_FACES`, `MAX_DECODED_BYTES`) and both
directions run behind `catch_unwind`, so a crafted stream or a bug in the
codec is an error, never a crash.
Decoded meshes can be kept in a local cache folder (`set_cache_dir`;
the app uses `draco-cache` in its data folder): each entry is named by
the SHA-256 of its stream and holds that hash and the SHA-256 of its own
contents, checked before it is used, so a damaged or stale entry is
never read; it is decoded again and rewritten. The folder is trimmed to
`CACHE_MAX_BYTES`, oldest entries first. The hashes guard against
damage, not against someone who can write the folder: entries are read
with the same bounds as streams.

**Items:** [`MAX_POINTS`](#cc_engine-draco-max_points) · [`MAX_FACES`](#cc_engine-draco-max_faces) · [`MAX_DECODED_BYTES`](#cc_engine-draco-max_decoded_bytes) · [`POSITION_BITS`](#cc_engine-draco-position_bits) · [`NORMAL_BITS`](#cc_engine-draco-normal_bits) · [`UV_BITS`](#cc_engine-draco-uv_bits) · [`Decoded`](#cc_engine-draco-decoded) · [`decode`](#cc_engine-draco-decode) · [`CACHE_MAX_BYTES`](#cc_engine-draco-cache_max_bytes) · [`set_cache_dir`](#cc_engine-draco-set_cache_dir) · [`decode_cached`](#cc_engine-draco-decode_cached) · [`Encoded`](#cc_engine-draco-encoded) · [`encode`](#cc_engine-draco-encode)

<a id="cc_engine-draco-max_points"></a>

### const `MAX_POINTS`

```rust
pub const MAX_POINTS: u64
```

Most points a decoded stream may have.

<a id="cc_engine-draco-max_faces"></a>

### const `MAX_FACES`

```rust
pub const MAX_FACES: u64
```

Most triangles a decoded stream may have.

<a id="cc_engine-draco-max_decoded_bytes"></a>

### const `MAX_DECODED_BYTES`

```rust
pub const MAX_DECODED_BYTES: u64
```

Most bytes of decoded attribute values.

<a id="cc_engine-draco-position_bits"></a>

### const `POSITION_BITS`

```rust
pub const POSITION_BITS: i32
```

Quantization bits of positions: over each mesh's extent, so a 100 m
element keeps positions to about 1.5 mm.

<a id="cc_engine-draco-normal_bits"></a>

### const `NORMAL_BITS`

```rust
pub const NORMAL_BITS: i32
```

Quantization bits of normals (octahedral).

<a id="cc_engine-draco-uv_bits"></a>

### const `UV_BITS`

```rust
pub const UV_BITS: i32
```

Quantization bits of texture coordinates.

<a id="cc_engine-draco-decoded"></a>

### struct `Decoded`

```rust
pub struct Decoded
```

A mesh read from a stream.

**Traits:** `Debug`, `Clone`, `PartialEq`

*Some fields are private.*

**Methods**

- `pub fn points(&self) -> usize`

  Points (vertices) of the mesh; attributes have one value per point.

- `pub fn triangles(&self) -> Vec<[usize; 3]>`

  The triangles, as point indices.

- `pub fn attribute(&self, unique_id: u32, width: usize) -> Option<Vec<f64>>`

  The values of the attribute with the stream's `unique_id`, `width`
  per point (normalized integers mapped to 0..1 or -1..1); `None` when
  the stream has no such attribute or it has another width.


<a id="cc_engine-draco-decode"></a>

### fn `decode`

```rust
pub fn decode(bytes: &[u8]) -> Option<Decoded>
```

Decode a Draco mesh stream; `None` when it is broken, not a triangle
mesh or past the limits. With a cache folder set (`set_cache_dir`),
a stream decoded before is read back from it (see `decode_cached`).

<a id="cc_engine-draco-cache_max_bytes"></a>

### const `CACHE_MAX_BYTES`

```rust
pub const CACHE_MAX_BYTES: u64
```

Total size the cache folder is trimmed to, oldest entries first.

<a id="cc_engine-draco-set_cache_dir"></a>

### fn `set_cache_dir`

```rust
pub fn set_cache_dir(dir: Option<PathBuf>)
```

Keep decoded meshes in `dir` (created when needed), or keep none.
Process-wide, so imports running on other threads use it too.

<a id="cc_engine-draco-decode_cached"></a>

### fn `decode_cached`

```rust
pub fn decode_cached(bytes: &[u8], dir: &Path) -> Option<Decoded>
```

Decode `bytes` through the cache in `dir`: the entry is named by the
SHA-256 of the stream and holds that hash again and the SHA-256 of its
contents; it is used only when both match and its contents read whole
and in bounds. Otherwise the stream is decoded and the entry (re)written.
The cache is best effort: a folder that cannot be written only means
decoding every time.

<a id="cc_engine-draco-encoded"></a>

### struct `Encoded`

```rust
pub struct Encoded
```

A compressed mesh: the stream and what a container needs to describe it.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `bytes: Vec<u8>`
- `points: usize`

  Points the decoder gives back (the accessors' count).

- `faces: usize`

  Triangles the decoder gives back.

- `position: u32`

  The stream's unique ids of the position, normal and texture
  coordinate attributes (those that were given).

- `normal: Option<u32>`
- `uv: Option<u32>`

<a id="cc_engine-draco-encode"></a>

### fn `encode`

```rust
pub fn encode(positions: &[[f32; 3]], normals: &[[f32; 3]], uvs: &[[f32; 2]], indices: &[u32]) -> Result<Encoded, String>
```

Compress a triangle mesh: `positions` (and `normals`, `uvs` when not
empty, one per position) and `indices`, three per triangle. Positions,
normals and texture coordinates are quantized (`POSITION_BITS`,
`NORMAL_BITS`, `UV_BITS`); the same mesh always gives the same bytes.

<a id="mod-cc_engine-error"></a>

## `cc_engine::error`

<sub>`crates/cc_engine/src/error.rs`</sub>

**Items:** [`ErrorCode`](#cc_engine-error-errorcode) · [`EngineError`](#cc_engine-error-engineerror) · [`Result`](#cc_engine-error-result)

<a id="cc_engine-error-errorcode"></a>

### enum `ErrorCode`

```rust
pub enum ErrorCode
```

What kind of failure a command met.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Serialize`

**Variants**

- `UnknownCommand`

  No command has this name.

- `InvalidArguments`

  The arguments do not match the command's schema.

- `NotFound`

  A referenced element, type, level, view or material does not exist.

- `Rejected`

  The edit would leave the model invalid, or is not allowed now.

- `Io`

  Reading or writing a file failed.

- `Internal`

  An internal error (a bug); the session is kept as it was.

- `Script`

  A Lua script or plugin failed: a syntax or run-time error, or one of
  its limits (instructions, memory) reached.

- `Pending`

  A plugin command waits for an external program and goes on in the
  background: the session is not blocking, and
  [`Session::poll_job`](crate::Session::poll_job) gives its result.

- `Cancelled`

  The command was cancelled while it waited (see
  [`Session::cancel_job`](crate::Session::cancel_job)).


<a id="cc_engine-error-engineerror"></a>

### struct `EngineError`

```rust
pub struct EngineError
```

A command failure: a code for programs and a message for people.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`, `Serialize`, `fmt::Display`, `std::error::Error`, `From<cc_core::PersistError>`, `From<cc_core::component_file::ComponentFileError>`, `From<cc_ifc::ImportError>`, `From<cc_rvt::RvtError>`, `From<std::io::Error>`, `From<cc_core::wall_ops::EditError>`

**Fields**

- `code: ErrorCode`
- `message: String`

**Methods**

- `pub fn new(code: ErrorCode, message: impl Into<String>) -> Self`
- `pub fn invalid(message: impl Into<String>) -> Self`
- `pub fn not_found(message: impl Into<String>) -> Self`
- `pub fn rejected(message: impl Into<String>) -> Self`
- `pub fn io(message: impl Into<String>) -> Self`

<a id="cc_engine-error-result"></a>

### type alias `Result`

```rust
pub type Result<T> = std::result::Result<T, EngineError>
```

<a id="mod-cc_engine-extension"></a>

## `cc_engine::extension`

<sub>`crates/cc_engine/src/extension.rs`</sub>

Commands added at run time (plugins). An `Extension` set on a
`Session` lists its commands next to the built-in catalog and runs them
when `Session::execute` is asked for one of their names, so plugin
commands reach the GUI, the command line and the MCP server like the
built-in ones.
A command of an extension is one undo step however many commands it
runs, and a failed one leaves nothing behind.
An extension also hears `Event`s (`Extension::on_event`), which the
session fires itself, so every caller (GUI, `ccad`, scripts, MCP) gets
them:

- `Event::ProjectOpened` after `project_new`, `project_open` or any
  other command that replaces the document (an import), and once when the
  extension is set (`Session::set_extension`);
- `Event::ProjectSaving` before `project_save` writes, and
  `Event::ProjectSaved` after it wrote;
- `Event::ModelChanged` after each command that changed the document
  (`undo` and `redo` included), with the elements added, modified and
  removed, from the document's journal (`cc_core::Document::start_journal`),
  kept only while the extension listens to it.
Events fire only for top-level commands: never while an extension's
command or an event handler runs (what those run is part of them), so a
handler cannot start a loop. Each step of a script or macro run by
`ccad script`, `ccad lua` or the macro editor is a top-level command: it
is its own undo step, and fires its own events. Handlers run in
`Session::with_event_scope`: queries, plus `plugin_data_set` for their
own plugin (none after `undo`/`redo`), no files. Their edits after
`model_changed` join the undo step of the command that fired it (a
dragged value stays one merged step); after the other events they are one
undo step of their own. They are never recorded in a macro.
A command of an extension may also wait for work outside the session (a
plugin running an external program): `Extension::start` reports
`Outcome::Pending` and the session keeps the command open (its undo
step, its journal) until `Extension::resume` reports it done; see
`Session::poll_job`. Meanwhile the session runs only queries, and no
event fires.

**Items:** [`SEPARATOR`](#cc_engine-extension-separator) · [`MAX_EVENT_IDS`](#cc_engine-extension-max_event_ids) · [`EventKind`](#cc_engine-extension-eventkind) · [`ModelChange`](#cc_engine-extension-modelchange) · [`Event`](#cc_engine-extension-event) · [`Outcome`](#cc_engine-extension-outcome) · [`JobInfo`](#cc_engine-extension-jobinfo) · [`Extension`](#cc_engine-extension-extension) · [`is_extension_name`](#cc_engine-extension-is_extension_name)

<a id="cc_engine-extension-separator"></a>

### const `SEPARATOR`

```rust
pub const SEPARATOR: &str
```

Separates an extension's id from its command's name in the full name
(`<id>__<name>`). Built-in names never contain it.

<a id="cc_engine-extension-max_event_ids"></a>

### const `MAX_EVENT_IDS`

```rust
pub const MAX_EVENT_IDS: usize
```

Most ids in each list of a `ModelChange`; longer lists are cut and
marked `truncated`.

<a id="cc_engine-extension-eventkind"></a>

### enum `EventKind`

```rust
pub enum EventKind
```

The kinds of `Event`, by the names plugins use.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`

**Variants**

- `ProjectOpened`
- `ProjectSaving`
- `ProjectSaved`
- `ModelChanged`

**Methods**

- `pub const ALL: [EventKind; 4]`
- `pub fn name(self) -> &'static str`

  Its name (`model_changed`…).

- `pub fn from_name(name: &str) -> Option<EventKind>`

  The kind named `name`.


<a id="cc_engine-extension-modelchange"></a>

### struct `ModelChange`

```rust
pub struct ModelChange
```

What changed in the document during one command.

**Traits:** `Debug`, `Clone`, `Default`, `PartialEq`, `Eq`

**Fields**

- `command: String`

  The command's name (`undo`, `redo`, a plugin's `<id>__<name>`…).

- `added: Vec<ElementId>`

  Elements added, modified and removed, each list in ascending order and
  at most `MAX_EVENT_IDS` long.

- `modified: Vec<ElementId>`
- `removed: Vec<ElementId>`
- `truncated: bool`

  A list was cut at `MAX_EVENT_IDS`.

- `other: bool`

  Something other than elements changed (types, views, levels,
  settings, the project's plugin data).


**Methods**

- `pub fn new(command: &str, changes: cc_core::ElementChanges) -> ModelChange`

  The change of `command` from the document's journal, its lists cut at
  `MAX_EVENT_IDS`.

- `pub fn is_history(&self) -> bool`

  Whether it is an `undo` or a `redo`.


<a id="cc_engine-extension-event"></a>

### enum `Event`

```rust
pub enum Event
```

Something that happened to the session's project.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`

**Variants**

- `ProjectOpened { path: Option<PathBuf>, new: bool }`

  A project was opened or started (`new`: it has no file yet).

- `ProjectSaving { path: PathBuf }`

  The project is about to be written to `path`.

- `ProjectSaved { path: PathBuf }`

  The project was written to `path`.

- `ModelChanged(ModelChange)`

  A command changed the document.


**Methods**

- `pub fn kind(&self) -> EventKind`
- `pub fn payload(&self) -> Value`

  What a handler gets, as JSON: `{ path?, new }`, `{ path }`, or
  `{ command, added, modified, removed, truncated?, other? }` (ids as
  numbers; `path`, `truncated` and `other` only when set).


<a id="cc_engine-extension-outcome"></a>

### enum `Outcome`

```rust
pub enum Outcome
```

What starting or resuming an extension's command gives.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Variants**

- `Done(Result<Value>)`

  The command ended, with its result.

- `Pending`

  The command waits for work outside the session (an external
  program); the session goes on with it through `Extension::resume`.


<a id="cc_engine-extension-jobinfo"></a>

### struct `JobInfo`

```rust
pub struct JobInfo
```

A command left waiting, as its extension describes it (see
`Session::job`).

**Traits:** `Debug`, `Clone`, `Default`, `PartialEq`, `Eq`

**Fields**

- `plugin: String`

  The plugin's id.

- `plugin_name: String`

  The plugin's name, in the current language.

- `tool: String`

  What it waits for (a program's name), in the current language.

- `last_line: String`

  The last line that work wrote (empty when none yet).


<a id="cc_engine-extension-extension"></a>

### trait `Extension`

```rust
pub trait Extension
```

A source of commands beyond the built-in catalog.

**Implemented by (1):** [`cc_plugins::plugin::PluginHost`](cc_plugins.md#cc_plugins-plugin-pluginhost)

**Required and provided items**

- `fn commands(&self) -> Vec<CommandInfo>`

  The commands it adds, with their full names.

- `fn run(&mut self, session: &mut Session, name: &str, args: Value) -> Option<Result<Value>>`

  Run the command `name` (one of `Extension::commands`) on `session`,
  or `None` when the name is not one of its own. The extension is taken
  out of the session while it runs, so commands it runs through
  `Session::execute` reach the built-in catalog only.

- `fn start(&mut self, session: &mut Session, name: &str, args: Value) -> Option<Outcome>`

  Start the command `name`, like `Extension::run`, except that it may
  leave the command waiting for work outside the session
  (`Outcome::Pending`); the session then calls `Extension::resume`
  until it is done, or `Extension::cancel`. The default runs it at
  once.

- `fn resume(&mut self, _session: &mut Session, _wait: Duration) -> Outcome`

  Go on with the command left waiting: wait at most `wait` for what it
  waits for, and when that is done, run the command on (in its scope
  again) until it ends or waits again. The extension is taken out of
  the session meanwhile, as in `Extension::run`.

- `fn cancel(&mut self, _session: &mut Session)`

  Stop the command left waiting and what it waits for; the session
  fails it as cancelled and undoes what it did.

- `fn job(&self) -> Option<JobInfo>`

  The command left waiting, if any.

- `fn take_messages(&mut self) -> Vec<String>`

  Messages for the user since the last call (what plugins printed).

- `fn listens(&self, _kind: EventKind) -> bool`

  Whether it handles events of `kind`: the session fires only those
  (and keeps the document's journal for `Event::ModelChanged` only
  then).

- `fn on_event(&mut self, _session: &mut Session, _event: &Event)`

  Handle `event`, after the command that caused it finished (before
  `project_save` writes, for `Event::ProjectSaving`). The extension is
  taken out of the session meanwhile, and nothing it does fails that
  command. Run handlers in `Session::with_event_scope`.


<a id="cc_engine-extension-is_extension_name"></a>

### fn `is_extension_name`

```rust
pub fn is_extension_name(name: &str) -> bool
```

Whether `name` could be the full name of an extension command.

<a id="mod-cc_engine-files"></a>

## `cc_engine::files`

<sub>`crates/cc_engine/src/files.rs`</sub>

What files the commands running may read and write (`FileAccess`), and
the scope a plugin command or event handler runs in (`PluginScope`).
A [`Session`](crate::Session) keeps the access of the commands running:
everything for the user's own commands; nothing inside a graph run
without `allow_files` (see [`Session::with_files`](crate::Session::with_files));
and, inside a plugin command whose plugin was not granted the `files`
permission, only the paths its arguments grant (`Grants`), the ones the
user named in its `save_path` (write) and `open_path` (read) parameters.
Every command that reads or writes a path checks it with
[`Session::require_read`](crate::Session::require_read) or
[`Session::require_write`](crate::Session::require_write).
Paths are compared by a key: the canonical path of a file to read (it
must exist), and the canonical folder plus the file name of a file to
write (the canonical path when it exists), so `a/../b.idf`, `./b.idf` and
an absolute spelling are the same file.

**Items:** [`Grants`](#cc_engine-files-grants) · [`FileAccess`](#cc_engine-files-fileaccess) · [`PluginScope`](#cc_engine-files-pluginscope) · [`ScopeEdits`](#cc_engine-files-scopeedits) · [`lexical`](#cc_engine-files-lexical) · [`read_key`](#cc_engine-files-read_key) · [`write_key`](#cc_engine-files-write_key) · [`extension_of`](#cc_engine-files-extension_of)

<a id="cc_engine-files-grants"></a>

### struct `Grants`

```rust
pub struct Grants
```

Paths a run may read and paths it may write, by their keys
(`read_key`, `write_key`).

**Traits:** `Debug`, `Clone`, `Default`, `PartialEq`, `Eq`

*Some fields are private.*

**Methods**

- `pub fn new() -> Grants`
- `pub fn grant_read(&mut self, path: &Path) -> Result<PathBuf, String>`

  Grant reading `path` (an existing file); returns its key.

- `pub fn grant_read_dir(&mut self, dir: &Path) -> Result<PathBuf, String>`

  Grant reading any existing file inside `dir` (for example, a plugin's
  own isolated download cache).

- `pub fn grant_write(&mut self, path: &Path) -> Result<PathBuf, String>`

  Grant writing `path` (a file in an existing folder); returns its key.

- `pub fn may_read(&self, path: &Path) -> bool`

  Whether `path` may be read.

- `pub fn may_write(&self, path: &Path) -> bool`

  Whether `path` may be written.

- `pub fn reads(&self) -> impl Iterator<Item = &Path>`

  The keys of the paths that may be read.

- `pub fn writes(&self) -> impl Iterator<Item = &Path>`

  The keys of the paths that may be written.


<a id="cc_engine-files-fileaccess"></a>

### enum `FileAccess`

```rust
pub enum FileAccess
```

What files the commands running may read and write.

**Traits:** `Debug`, `Clone`, `Default`, `PartialEq`, `Eq`

**Variants**

- `All`

  Any file (the user's own commands, plugins with the `files` permission).

- `None`

  No file (a graph run without `allow_files`).

- `Granted(Grants)`

  Only these paths, each in its direction (a plugin command without the
  `files` permission: the paths of its `save_path` and `open_path`
  arguments).


**Methods**

- `pub fn is_all(&self) -> bool`

  Whether any file may be read and written.

- `pub fn narrow(&self, other: &FileAccess) -> FileAccess`

  What both allow (access is only ever narrowed).

- `pub fn may_read(&self, path: &Path) -> bool`

  Whether `path` may be read.

- `pub fn may_write(&self, path: &Path) -> bool`

  Whether `path` may be written.


<a id="cc_engine-files-pluginscope"></a>

### struct `PluginScope`

```rust
pub struct PluginScope
```

What a plugin command (or event handler) may do while it runs: every
command run during it (also by graphs, scripts or macros it starts) is
checked against this by [`Session::execute`](crate::Session::execute).

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`

**Fields**

- `plugin: String`

  The plugin's id: its `plugin_data_*` calls must name it.

- `edits: ScopeEdits`

  Which commands that change the model may run.

- `files: FileAccess`

  The files it may read and write.


<a id="cc_engine-files-scopeedits"></a>

### enum `ScopeEdits`

```rust
pub enum ScopeEdits
```

Which commands that change the model a `PluginScope` lets run.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `None`

  None (a query command).

- `OwnData`

  Only `plugin_data_set` for the scope's own plugin (an event handler
  keeping its data up to date).

- `All`

  Any (an edit or file command).


<a id="cc_engine-files-lexical"></a>

### fn `lexical`

```rust
pub fn lexical(path: &Path) -> Result<PathBuf, String>
```

`path` made absolute (from the current folder) with `.` and `..` resolved
by name.

<a id="cc_engine-files-read_key"></a>

### fn `read_key`

```rust
pub fn read_key(path: &Path) -> Result<PathBuf, String>
```

The key of a file to read: its canonical path (it must be a file).

<a id="cc_engine-files-write_key"></a>

### fn `write_key`

```rust
pub fn write_key(path: &Path) -> Result<PathBuf, String>
```

The key of a file to write: its canonical folder plus its name (its
canonical path when it exists, which must not be a folder).

<a id="cc_engine-files-extension_of"></a>

### fn `extension_of`

```rust
pub fn extension_of(path: &Path) -> String
```

The extension of `path`, lowercase (empty when it has none).

<a id="mod-cc_engine-gltf"></a>

## `cc_engine::gltf`

<sub>`crates/cc_engine/src/gltf.rs`</sub>

glTF 2.0 models (`.glb`, or `.gltf` with its buffers embedded as data
URIs or in files next to it) as component types: each node of the scene's
root, with everything below it, becomes a type of fixed mesh pieces, one
per material, placed by an element at the center of its footprint and the
bottom of its extent. glTF lengths are meters and its Y axis points up,
so nothing needs asking. Materials take their base color and its
texture (a picture in a buffer, a data URI or a file next to the model),
repeating as the texture coordinates say (see `crate::import_material`),
and their opacity when blended.
Files are hostile input: every index, offset and count is checked, the
node graph is walked with a depth limit and a visited set, and the sizes
read are bounded. Meshes compressed with Draco
(`KHR_draco_mesh_compression`) are decoded (see `crate::draco`);
meshopt-compressed ones are refused.

**Items:** [`MAX_BYTES`](#cc_engine-gltf-max_bytes) · [`GltfError`](#cc_engine-gltf-gltferror) · [`convert`](#cc_engine-gltf-convert)

<a id="cc_engine-gltf-max_bytes"></a>

### const `MAX_BYTES`

```rust
pub const MAX_BYTES: u64
```

Largest file read, in bytes (also each external buffer).

<a id="cc_engine-gltf-gltferror"></a>

### enum `GltfError`

```rust
pub enum GltfError
```

**Traits:** `Debug`, `Clone`, `PartialEq`

**Variants**

- `Invalid`

  Not a glTF 2.0 file, or its structure is broken.

- `Unsupported(String)`

  The meshes need an extension this reader lacks (its name).

- `MissingBuffer(String)`

  A buffer the meshes read could not be found or read (its URI).

- `TooLarge`

  More faces or objects than an import takes.


<a id="cc_engine-gltf-convert"></a>

### fn `convert`

```rust
pub fn convert(bytes: &[u8], dir: Option<&Path>, name: &str, merge: bool) -> Result<Converted, GltfError>
```

Convert the glTF file `bytes` (external buffers looked for in `dir`) to
types and placements; `merge` makes the whole scene one type at the
file's origin, named `name`.

<a id="mod-cc_engine-gltf_export"></a>

## `cc_engine::gltf_export`

<sub>`crates/cc_engine/src/gltf_export.rs`</sub>

glTF 2.0 export (binary `.glb`) of what a 3D view shows, for
visualization programs (real-time renderers such as Twinmotion, game
engines, web viewers).
The file is laid out so that exporting the same model again gives the
same names: the scene holds one node per level (named after it), and
under it one node per element, named `<type> [<id>]`, with the element's
id, unique id, category, type, mark and level in its `extras`. Each
element's mesh has one primitive per material, and materials are named
after the project's (faces of no project material are named by their
color), so a program that reimports the file can keep the materials it
replaced. glTF is in meters with Y up: the model's (x, y, z) becomes
(x, z, -y).
Materials are metallic-roughness from the material's appearance: its
color, its finish as roughness (the path tracer's table), metal for
class `Metal`, blended opacity for transparent ones, and its texture
(PNG and JPEG as they are, other pictures re-encoded as PNG). Every face
has texture coordinates: in repeats of the texture where it has one, in
meters along the face otherwise, so materials applied later are laid at
their real size.
On request the meshes are compressed with Draco
(`KHR_draco_mesh_compression`): files several times smaller, read by web
viewers and most engines, at the precision `crate::draco` keeps.

**Items:** [`MAX_TRIANGLES`](#cc_engine-gltf_export-max_triangles) · [`MAX_TEXTURES`](#cc_engine-gltf_export-max_textures) · [`Exported`](#cc_engine-gltf_export-exported) · [`export`](#cc_engine-gltf_export-export)

<a id="cc_engine-gltf_export-max_triangles"></a>

### const `MAX_TRIANGLES`

```rust
pub const MAX_TRIANGLES: usize
```

The most triangles a file takes; a view showing more is refused.

<a id="cc_engine-gltf_export-max_textures"></a>

### const `MAX_TEXTURES`

```rust
pub const MAX_TEXTURES: usize
```

The most textures embedded; materials past them keep their color.

<a id="cc_engine-gltf_export-exported"></a>

### struct `Exported`

```rust
pub struct Exported
```

What `export` wrote.

**Traits:** `Debug`, `Clone`, `Default`, `PartialEq`

**Fields**

- `bytes: Vec<u8>`

  The `.glb` file.

- `elements: usize`

  Element nodes written.

- `materials: usize`
- `textures: usize`
- `triangles: usize`

<a id="cc_engine-gltf_export-export"></a>

### fn `export`

```rust
pub fn export(project: &Project, geom: &ModelGeometry, view: &View, draco: bool) -> Result<Exported, String>
```

The `.glb` of what `view` shows of the model: `geom` is the geometry of
the view (its phase and design options), and the elements its graphics
hide are left out, as are conceptual masses and pieces not shown at its
detail level. `draco` compresses every mesh with Draco
(`KHR_draco_mesh_compression`, then required to read the file; see
`crate::draco` for the precision kept). Errors past `MAX_TRIANGLES`.

<a id="mod-cc_engine-graph"></a>

## `cc_engine::graph`

<sub>`crates/cc_engine/src/graph/mod.rs`</sub>

Visual programming graphs: nodes joined by wires, evaluated as a
dataflow over the engine's commands.
Every command of the catalog is a node (its parameters are the inputs,
its result the outputs), next to built-in nodes (inputs, math, lists,
geometry as JSON values) and Lua nodes (pure functions run in the
sandbox). A node given lists where it takes single values runs once per
item (`lace`). Elements an edit node creates are bound to its call
(`cc_core::graph_binding`), so running the graph again changes them in
place, makes the new ones and deletes the ones no longer made (`eval`).
A graph is a `.ccgraph` file (JSON, `Graph`); files are hostile input:
`Graph::from_json` bounds sizes, drops dangling wires and refuses
cycles.

**Re-exports**

- `pub use eval::{Evaluator, NodeResult, RunReport}`
- `pub use lace::Lacing`
- `pub use ports::{Port, PortType}`

**Items:** [`GRAPH_FORMAT`](#cc_engine-graph-graph_format) · [`MAX_NODES`](#cc_engine-graph-max_nodes) · [`MAX_WIRES`](#cc_engine-graph-max_wires) · [`MAX_TEXT`](#cc_engine-graph-max_text) · [`MAX_FILE`](#cc_engine-graph-max_file) · [`MAX_LIST`](#cc_engine-graph-max_list) · [`MAX_CALLS`](#cc_engine-graph-max_calls) · [`RunMode`](#cc_engine-graph-runmode) · [`NodeKind`](#cc_engine-graph-nodekind) · [`Node`](#cc_engine-graph-node) · [`Wire`](#cc_engine-graph-wire) · [`Note`](#cc_engine-graph-note) · [`Group`](#cc_engine-graph-group) · [`Graph`](#cc_engine-graph-graph) · [`Repairs`](#cc_engine-graph-repairs)

<a id="cc_engine-graph-graph_format"></a>

### const `GRAPH_FORMAT`

```rust
pub const GRAPH_FORMAT: u32
```

Current `.ccgraph` format version.

<a id="cc_engine-graph-max_nodes"></a>

### const `MAX_NODES`

```rust
pub const MAX_NODES: usize
```

Most nodes in a graph.

<a id="cc_engine-graph-max_wires"></a>

### const `MAX_WIRES`

```rust
pub const MAX_WIRES: usize
```

Most wires in a graph.

<a id="cc_engine-graph-max_text"></a>

### const `MAX_TEXT`

```rust
pub const MAX_TEXT: usize
```

Largest text in a node (Lua code, notes), in bytes.

<a id="cc_engine-graph-max_file"></a>

### const `MAX_FILE`

```rust
pub const MAX_FILE: usize
```

Largest `.ccgraph` file, in bytes.

<a id="cc_engine-graph-max_list"></a>

### const `MAX_LIST`

```rust
pub const MAX_LIST: usize
```

Most items a list value may hold.

<a id="cc_engine-graph-max_calls"></a>

### const `MAX_CALLS`

```rust
pub const MAX_CALLS: usize
```

Most node calls in one run.

<a id="cc_engine-graph-runmode"></a>

### enum `RunMode`

```rust
pub enum RunMode
```

When a graph runs.

**Traits:** `Debug`, `Clone`, `Copy`, `Default`, `PartialEq`, `Eq`, `Serialize`, `Deserialize`

**Variants**

- `Manual`

  When asked to.

- `Automatic`

  After every change of the graph.


<a id="cc_engine-graph-nodekind"></a>

### enum `NodeKind`

```rust
pub enum NodeKind
```

What a node is.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Serialize`, `Deserialize`

**Variants**

- `Command(String)`

  An engine command (built-in, or a plugin's `<id>__<name>`).

- `Builtin(String)`

  A built-in node (`builtin::catalog`).

- `Lua(String)`

  A Lua function; its inputs and outputs are the node's `inputs` and
  `outputs`.


<a id="cc_engine-graph-node"></a>

### struct `Node`

```rust
pub struct Node
```

A box of the graph.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Serialize`, `Deserialize`

**Fields**

- `id: u64`

  Unique in the graph; bindings refer to it.

- `kind: NodeKind`
- `pos: [f32; 2]`

  Position on the canvas.

- `name: String`

  A label shown instead of the node's name; on an input node, the name
  of the graph input it is.

- `lacing: Lacing`
- `values: BTreeMap<String, Value>`

  Values of inputs left unwired (and the value of input nodes).

- `inputs: Vec<String>`

  Lua nodes: names of the inputs.

- `outputs: Vec<String>`

  Lua nodes: names of the outputs.

- `expanded: bool`

  Shows all its inputs (a command node otherwise shows the required,
  wired and set ones).


**Methods**

- `pub fn new(id: u64, kind: NodeKind, pos: [f32; 2]) -> Self`

<a id="cc_engine-graph-wire"></a>

### struct `Wire`

```rust
pub struct Wire
```

An output of one node joined to an input of another.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Serialize`, `Deserialize`

**Fields**

- `from: (u64, String)`

  Node id and output name.

- `to: (u64, String)`

  Node id and input name.


<a id="cc_engine-graph-note"></a>

### struct `Note`

```rust
pub struct Note
```

A text on the canvas.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Serialize`, `Deserialize`

**Fields**

- `pos: [f32; 2]`
- `text: String`

<a id="cc_engine-graph-group"></a>

### struct `Group`

```rust
pub struct Group
```

Nodes framed together under a title.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Serialize`, `Deserialize`

**Fields**

- `title: String`
- `nodes: BTreeSet<u64>`
- `color: [u8; 3]`

  Color as `[r, g, b]`.


<a id="cc_engine-graph-graph"></a>

### struct `Graph`

```rust
pub struct Graph
```

A visual programming graph (`.ccgraph`).

**Traits:** `Debug`, `Clone`, `PartialEq`, `Serialize`, `Deserialize`, `Default`

**Fields**

- `format: u32`
- `uid: Uid`

  Persistent id: the elements it made are bound to it.

- `name: String`
- `run_mode: RunMode`
- `allow_files: bool`

  Whether its commands may read and write files: a grant of the run
  (`graph_run`'s `allow_files`, the editor's checkbox), never read from
  or written to a file, so a graph cannot give itself file access. Old
  files that hold the field load with it ignored.

- `nodes: Vec<Node>`
- `wires: Vec<Wire>`
- `notes: Vec<Note>`
- `groups: Vec<Group>`

**Methods**

- `pub fn new(name: &str) -> Self`
- `pub fn from_json(text: &str) -> Result<(Graph, Repairs), String>`

  Read a graph (a file is hostile input) and fix what can be fixed.

- `pub fn from_value(value: Value) -> Result<(Graph, Repairs), String>`

  Read a graph from a JSON value (a command's argument).

- `pub fn to_json(&self) -> String`
- `pub fn repair(&mut self) -> Result<Repairs, String>`

  Make the graph consistent: bounded sizes, unique node ids, wires
  between existing nodes, one wire per input, no cycles.

- `pub fn node(&self, id: u64) -> Option<&Node>`
- `pub fn node_mut(&mut self, id: u64) -> Option<&mut Node>`
- `pub fn next_id(&self) -> u64`

  A free node id.

- `pub fn wire_into(&self, node: u64, input: &str) -> Option<&Wire>`

  The wire into an input, if any.

- `pub fn reaches(&self, from: u64, to: u64) -> bool`

  Whether `to` can be reached from `from` along wires.

- `pub fn connect(&mut self, from: (u64, String), to: (u64, String)) -> Result<(), String>`

  Join an output to an input, replacing the input's wire; refused when
  it would close a cycle.

- `pub fn remove_node(&mut self, id: u64)`

  Remove a node and its wires.

- `pub fn order(&self) -> Vec<u64>`

  The nodes in an order where every node comes after the nodes wired
  into it (the graph has no cycles once repaired; a cycle's nodes are
  left out).


<a id="cc_engine-graph-repairs"></a>

### struct `Repairs`

```rust
pub struct Repairs
```

What reading a graph file fixed.

**Traits:** `Debug`, `Clone`, `Default`, `PartialEq`, `Eq`

**Fields**

- `wires: usize`

  Wires dropped (dangling, repeated, a second wire into one input, or
  closing a cycle).

- `nodes: usize`

  Nodes dropped (repeated ids, oversized text).


**Methods**

- `pub fn total(&self) -> usize`

<a id="mod-cc_engine-graph-builtin"></a>

## `cc_engine::graph::builtin`

<sub>`crates/cc_engine/src/graph/builtin.rs`</sub>

The built-in nodes: input values, math, lists, geometry (as the JSON
values commands take: points `[x, y]` and curves) and element
parameters.

**Items:** [`Outputs`](#cc_engine-graph-builtin-outputs) · [`PureFn`](#cc_engine-graph-builtin-purefn) · [`SessionFn`](#cc_engine-graph-builtin-sessionfn) · [`Eval`](#cc_engine-graph-builtin-eval) · [`Builtin`](#cc_engine-graph-builtin-builtin) · [`GROUPS`](#cc_engine-graph-builtin-groups) · [`catalog`](#cc_engine-graph-builtin-catalog) · [`find`](#cc_engine-graph-builtin-find) · [`number`](#cc_engine-graph-builtin-number) · [`point`](#cc_engine-graph-builtin-point) · [`at_path`](#cc_engine-graph-builtin-at_path)

<a id="cc_engine-graph-builtin-outputs"></a>

### type alias `Outputs`

```rust
pub type Outputs = Result<Vec<Value>, String>
```

The outputs of one call, or why it failed.

<a id="cc_engine-graph-builtin-purefn"></a>

### type alias `PureFn`

```rust
pub type PureFn = fn(&[Option<Value>], &Node) -> Outputs
```

A node that reads only its inputs.

<a id="cc_engine-graph-builtin-sessionfn"></a>

### type alias `SessionFn`

```rust
pub type SessionFn = fn(&mut Session, &[Option<Value>], &Node) -> Outputs
```

A node that reads or changes the model.

<a id="cc_engine-graph-builtin-eval"></a>

### enum `Eval`

```rust
pub enum Eval
```

What running a built-in node needs.

**Traits:** `Clone`, `Copy`

**Variants**

- `Pure(PureFn)`

  A function of its inputs (and the node's stored values).

- `Query(SessionFn)`

  Reads the model.

- `Edit(SessionFn)`

  Changes the model (never creates elements).


<a id="cc_engine-graph-builtin-builtin"></a>

### struct `Builtin`

```rust
pub struct Builtin
```

A built-in node's definition.

**Traits:** `Clone`

**Fields**

- `name: &'static str`
- `group: &'static str`
- `description: &'static str`
- `inputs: Vec<Port>`
- `outputs: Vec<Port>`
- `eval: Eval`
- `input: bool`

  An input node: its value is `values.value`, and when the node has a
  name it is an input of the graph (`graph_run`'s `inputs`).


<a id="cc_engine-graph-builtin-groups"></a>

### const `GROUPS`

```rust
pub const GROUPS: [&str; 7]
```

Groups of built-in nodes, in the order the node search shows them.

<a id="cc_engine-graph-builtin-catalog"></a>

### fn `catalog`

```rust
pub fn catalog() -> Vec<Builtin>
```

Every built-in node.

<a id="cc_engine-graph-builtin-find"></a>

### fn `find`

```rust
pub fn find(name: &str) -> Option<Builtin>
```

One built-in node by name.

<a id="cc_engine-graph-builtin-number"></a>

### fn `number`

```rust
pub(crate) fn number(v: &Option<Value>) -> Result<f64, String>
```

<a id="cc_engine-graph-builtin-point"></a>

### fn `point`

```rust
pub(crate) fn point(v: &Option<Value>) -> Result<[f64; 2], String>
```

<a id="cc_engine-graph-builtin-at_path"></a>

### fn `at_path`

```rust
pub(crate) fn at_path<'a>(mut v: &'a Value, path: &str) -> Option<&'a Value>
```

The value at a dotted path (`params.height`, `ids.0`).

<a id="mod-cc_engine-graph-eval"></a>

## `cc_engine::graph::eval`

<sub>`crates/cc_engine/src/graph/eval.rs`</sub>

Running a graph: nodes in dataflow order, lists mapped over, the
elements edit nodes create bound to their calls.
A run is one undo step. For each call of a command that creates
elements, the elements made by the same call in an earlier run (the same
node and lacing path) take the new content and keep their ids, persistent
ids, marks, comments and phases, so what refers to them stays; new calls
make new elements, and after the run the elements of calls no longer
made are deleted. Running again with nothing changed changes nothing.

**Items:** [`DefKind`](#cc_engine-graph-eval-defkind) · [`NodeDef`](#cc_engine-graph-eval-nodedef) · [`command_def`](#cc_engine-graph-eval-command_def) · [`node_def`](#cc_engine-graph-eval-node_def) · [`NodeResult`](#cc_engine-graph-eval-noderesult) · [`RunReport`](#cc_engine-graph-eval-runreport) · [`Evaluator`](#cc_engine-graph-eval-evaluator) · [`is_identifier`](#cc_engine-graph-eval-is_identifier)

<a id="cc_engine-graph-eval-defkind"></a>

### enum `DefKind`

```rust
pub enum DefKind
```

What a node is, resolved against the session's catalog.

**Traits:** `Clone`

**Variants**

- `Command { name: String, kind: CommandKind, }`
- `Builtin(Builtin)`
- `Lua`
- `Missing(String)`

  A node that cannot run here (unknown, refused, a file command in a
  graph that does not allow them), and why.


<a id="cc_engine-graph-eval-nodedef"></a>

### struct `NodeDef`

```rust
pub struct NodeDef
```

A node's ports and what running it does.

**Traits:** `Clone`

**Fields**

- `title: String`
- `group: String`
- `description: String`
- `inputs: Vec<Port>`
- `outputs: Vec<Port>`
- `kind: DefKind`

**Methods**

- `pub fn edits(&self) -> bool`

  Whether running it may change the model.


<a id="cc_engine-graph-eval-command_def"></a>

### fn `command_def`

```rust
pub fn command_def(info: &crate::CommandInfo) -> NodeDef
```

The ports of a command, from its catalog entry.

<a id="cc_engine-graph-eval-node_def"></a>

### fn `node_def`

```rust
pub fn node_def(session: &Session, graph: &Graph, node: &Node) -> NodeDef
```

The definition of `node` in `graph`, against `session`'s commands.

<a id="cc_engine-graph-eval-noderesult"></a>

### struct `NodeResult`

```rust
pub struct NodeResult
```

How one node fared in a run.

**Traits:** `Debug`, `Clone`, `Default`, `Serialize`

**Fields**

- `outputs: BTreeMap<String, Value>`

  Its outputs by name.

- `error: Option<String>`

  Why it failed.

- `skipped: Option<String>`

  Not run, and why: an input failed or has no value.

- `cached: bool`

  Reused from the previous run (nothing it depends on changed).


<a id="cc_engine-graph-eval-runreport"></a>

### struct `RunReport`

```rust
pub struct RunReport
```

What a run did.

**Traits:** `Debug`, `Clone`, `Default`, `Serialize`

**Fields**

- `nodes: BTreeMap<u64, NodeResult>`
- `outputs: BTreeMap<String, Value>`

  The values of the graph's `output` nodes, by name.

- `created: usize`
- `changed: usize`
- `deleted: usize`
- `errors: usize`

  Nodes that failed.

- `messages: Vec<String>`

  What Lua nodes printed.


<a id="cc_engine-graph-eval-evaluator"></a>

### struct `Evaluator`

```rust
pub struct Evaluator
```

Runs graphs; keeps each node's last outputs, so a run after a change of
the graph alone re-runs only the nodes it affects.

**Traits:** `Default`

*Some fields are private.*

**Methods**

- `pub fn new() -> Self`
- `pub fn clear(&mut self)`

  Forget the cached outputs (the next run runs every node).

- `pub fn run(&mut self, session: &mut Session, graph: &Graph, inputs: &BTreeMap<String, Value>) -> RunReport`

  Run `graph` on `session` as one undo step; `inputs` set the graph's
  named input nodes.


<a id="cc_engine-graph-eval-is_identifier"></a>

### fn `is_identifier`

```rust
pub fn is_identifier(name: &str) -> bool
```

Whether `name` can be a Lua local's name.

<a id="mod-cc_engine-graph-lace"></a>

## `cc_engine::graph::lace`

<sub>`crates/cc_engine/src/graph/lace.rs`</sub>

Lacing: a node given lists where it takes single values runs once per
item, and its outputs become lists of the same shape.

**Items:** [`MAX_LEVELS`](#cc_engine-graph-lace-max_levels) · [`Lacing`](#cc_engine-graph-lace-lacing) · [`Arg`](#cc_engine-graph-lace-arg) · [`map`](#cc_engine-graph-lace-map)

<a id="cc_engine-graph-lace-max_levels"></a>

### const `MAX_LEVELS`

```rust
pub const MAX_LEVELS: usize
```

Deepest list nesting a node maps over.

<a id="cc_engine-graph-lace-lacing"></a>

### enum `Lacing`

```rust
pub enum Lacing
```

How the items of several lists pair up.

**Traits:** `Debug`, `Clone`, `Copy`, `Default`, `PartialEq`, `Eq`, `Serialize`, `Deserialize`, `JsonSchema`

**Variants**

- `Shortest`

  Item by item, as many times as the shortest list.

- `Longest`

  Item by item, as many times as the longest list (the shorter ones
  repeat their last item).

- `Cross`

  Every combination: one more list level per list.


<a id="cc_engine-graph-lace-arg"></a>

### struct `Arg`

```rust
pub struct Arg
```

An input of one mapping: its value and how many list levels it runs
past what its port takes.

**Traits:** `Debug`, `Clone`

**Fields**

- `value: Option<Value>`
- `levels: usize`

<a id="cc_engine-graph-lace-map"></a>

### fn `map`

```rust
pub fn map(args: Vec<Arg>, lacing: Lacing, outputs: usize, budget: &mut usize, call: &mut Call) -> Result<Vec<Value>, String>
```

Run `call` once per combination of items and gather its outputs
(`outputs` of them per call) into lists. `call` gets the values and the
path of indices of the call; `budget` counts calls down.

<a id="mod-cc_engine-graph-ports"></a>

## `cc_engine::graph::ports`

<sub>`crates/cc_engine/src/graph/ports.rs`</sub>

Ports of graph nodes: their types, read from command schemas, and how
deep a value runs past what a port takes (the lists a node maps over).

**Items:** [`PortType`](#cc_engine-graph-ports-porttype) · [`Port`](#cc_engine-graph-ports-port) · [`type_of_schema`](#cc_engine-graph-ports-type_of_schema) · [`depth`](#cc_engine-graph-ports-depth)

<a id="cc_engine-graph-ports-porttype"></a>

### enum `PortType`

```rust
pub enum PortType
```

What a port carries. Values are JSON; the type says how they read.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`, `Serialize`

**Variants**

- `Any`

  Anything, passed through whole (never mapped over).

- `Number`
- `Integer`
- `Bool`
- `Text`
- `Point`

  A point `[x, y]` (or `[x, y, z]`).

- `Element`

  An element id.

- `Ref`

  A level, type, view or material: its id or its name.

- `Object`

  A JSON object (a command result, a curve).

- `List(Box<PortType>)`

**Methods**

- `pub fn rank(&self) -> Option<usize>`

  How many list levels the port takes as one value; `None` takes any
  value whole.

- `pub fn fits(&self, to: &PortType) -> bool`

  Whether an output of type `self` may be wired to an input of type
  `to`, counting lists the input maps over.

- `pub fn label(&self) -> String`

  A short name for the type (shown by the editor and `graph_nodes`).


<a id="cc_engine-graph-ports-port"></a>

### struct `Port`

```rust
pub struct Port
```

An input or output of a node.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Serialize`

**Fields**

- `name: String`
- `ty: PortType`
- `required: bool`

  An input the node cannot run without.

- `default: Option<Value>`

  The value of an input left unwired.

- `description: String`

**Methods**

- `pub fn new(name: &str, ty: PortType) -> Self`
- `pub fn required(mut self) -> Self`
- `pub fn default(mut self, v: Value) -> Self`
- `pub fn describe(mut self, d: &str) -> Self`

<a id="cc_engine-graph-ports-type_of_schema"></a>

### fn `type_of_schema`

```rust
pub fn type_of_schema(name: &str, schema: &Value) -> PortType
```

The type of a parameter from its JSON schema (draft 7, inlined).

<a id="cc_engine-graph-ports-depth"></a>

### fn `depth`

```rust
pub fn depth(value: &Value) -> usize
```

How deep `value` runs in lists (an empty list counts one level).

<a id="mod-cc_engine-i18n"></a>

## `cc_engine::i18n`

<sub>`crates/cc_engine/src/i18n.rs`</sub>

Localization: a Fluent-compatible subset (`key = value` messages with
`{ $var }` placeholders). All languages are embedded at build time and the
active one can be switched at runtime.

**Items:** [`Language`](#cc_engine-i18n-language) · [`language`](#cc_engine-i18n-language) · [`set_language`](#cc_engine-i18n-set_language) · [`parse_messages`](#cc_engine-i18n-parse_messages) · [`try_tr`](#cc_engine-i18n-try_tr) · [`tr`](#cc_engine-i18n-tr) · [`tr_args`](#cc_engine-i18n-tr_args) · [`finish_measurement_note`](#cc_engine-i18n-finish_measurement_note) · [`table_note_text`](#cc_engine-i18n-table_note_text) · [`format_date`](#cc_engine-i18n-format_date) · [`today`](#cc_engine-i18n-today) · [`civil_from_days`](#cc_engine-i18n-civil_from_days) · [`t`](#cc_engine-i18n-t)

<a id="cc_engine-i18n-language"></a>

### enum `Language`

```rust
pub enum Language
```

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `PtBr`
- `En`
- `Es`
- `Fr`
- `De`
- `It`
- `Lo`
- `Pl`
- `Uk`
- `Ru`
- `ZhTw`
- `ZhCn`
- `Ja`

**Methods**

- `pub const ALL: [Language; 13]`
- `pub fn code(self) -> &'static str`

  BCP 47 code, used for persistence.

- `pub fn native_name(self) -> &'static str`

  Name in the language itself, so it is recognizable whatever is active.

- `pub fn from_code(code: &str) -> Option<Language>`
- `pub fn from_system() -> Language`

  Language of the operating system, English when unsupported.

- `pub fn source(self) -> &'static str`

  The embedded message file of the language.

- `pub fn decimal_comma(self) -> bool`

  Whether numbers use a decimal comma.


<a id="cc_engine-i18n-language"></a>

### fn `language`

```rust
pub fn language() -> Language
```

<a id="cc_engine-i18n-set_language"></a>

### fn `set_language`

```rust
pub fn set_language(lang: Language)
```

Switch the active language (also sets decimal and unit symbols).

<a id="cc_engine-i18n-parse_messages"></a>

### fn `parse_messages`

```rust
pub fn parse_messages(source: &str) -> HashMap<String, String>
```

Parse `key = value` lines; `#` starts a comment line.

<a id="cc_engine-i18n-try_tr"></a>

### fn `try_tr`

```rust
pub fn try_tr(key: &str) -> Option<String>
```

Translate `key` if the active language defines it.

<a id="cc_engine-i18n-tr"></a>

### fn `tr`

```rust
pub fn tr(key: &str) -> String
```

Translate `key`; falls back to Portuguese, then to the key itself so gaps are visible.

<a id="cc_engine-i18n-tr_args"></a>

### fn `tr_args`

```rust
pub fn tr_args(key: &str, args: &[(&str, String)]) -> String
```

Translate `key`, substituting `{ $name }` placeholders.

<a id="cc_engine-i18n-finish_measurement_note"></a>

### fn `finish_measurement_note`

```rust
pub fn finish_measurement_note(m: &cc_core::finish::FinishMeasurement, units: &cc_core::Units, comma: bool) -> String
```

The room-finish measurement convention as a schedule note in the active
language, with its opening threshold in `units` and their decimals.

<a id="cc_engine-i18n-table_note_text"></a>

### fn `table_note_text`

```rust
pub fn table_note_text(note: &cc_views::TableNote, units: &cc_core::Units, comma: bool) -> String
```

Render a structured schedule note in the active language and project units.

<a id="cc_engine-i18n-format_date"></a>

### fn `format_date`

```rust
pub fn format_date(y: i32, m: u32, d: u32) -> String
```

A date written the way the current language writes it.

<a id="cc_engine-i18n-today"></a>

### fn `today`

```rust
pub fn today() -> (i32, u32, u32)
```

Today's date (UTC), from the system clock.

<a id="cc_engine-i18n-civil_from_days"></a>

### fn `civil_from_days`

```rust
pub fn civil_from_days(z: i64) -> (i32, u32, u32)
```

Year, month, day of a count of days since 1970-01-01 (proleptic Gregorian).

<a id="cc_engine-i18n-t"></a>

### macro `t`

```rust
macro_rules! t
```

`t!("key")` or `t!("key", "name" => value, ...)`.

<a id="mod-cc_engine-import_material"></a>

## `cc_engine::import_material`

<sub>`crates/cc_engine/src/import_material.rs`</sub>

Materials of imported models (SketchUp, OBJ, glTF): name, color,
opacity and texture. A texture's picture becomes the material's
appearance texture, repeating every so many meters: the model's own
texture coordinates cannot be kept (textures are laid on each face's
plane), so the repeat comes from them — the meters one unit of the
coordinates spans on the faces, see `UvScale`. The material's color is
its color times the picture's average, so it looks right where textures
are not drawn.

**Items:** [`ImportedMaterial`](#cc_engine-import_material-importedmaterial) · [`texture_image`](#cc_engine-import_material-texture_image) · [`to_linear`](#cc_engine-import_material-to_linear) · [`to_srgb`](#cc_engine-import_material-to_srgb) · [`average_color`](#cc_engine-import_material-average_color) · [`textured`](#cc_engine-import_material-textured) · [`UvScale`](#cc_engine-import_material-uvscale)

<a id="cc_engine-import_material-importedmaterial"></a>

### struct `ImportedMaterial`

```rust
pub struct ImportedMaterial
```

A material a model uses.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `name: String`
- `color: [u8; 3]`

  sRGB.

- `opacity: f64`

  1 opaque, 0 invisible.

- `texture: Option<MaterialTexture>`

**Methods**

- `pub fn plain(name: impl Into<String>, color: [u8; 3]) -> Self`

  A plain, opaque material.

- `pub fn to_material(&self) -> cc_core::Material`

  The project material.


<a id="cc_engine-import_material-texture_image"></a>

### fn `texture_image`

```rust
pub fn texture_image(bytes: Vec<u8>) -> Option<RasterImage>
```

An image file usable as a texture (a picture format this reads, within
the texture limits).

<a id="cc_engine-import_material-to_linear"></a>

### fn `to_linear`

```rust
pub fn to_linear(c: u8) -> f64
```

sRGB byte to linear 0..1.

<a id="cc_engine-import_material-to_srgb"></a>

### fn `to_srgb`

```rust
pub fn to_srgb(v: f64) -> u8
```

Linear 0..1 to an sRGB byte (200 when not a number).

<a id="cc_engine-import_material-average_color"></a>

### fn `average_color`

```rust
pub fn average_color(image: &RasterImage) -> Option<[f64; 3]>
```

The average color of a picture (linear, weighted by alpha), or `None`
when it cannot be decoded or is wholly clear.

<a id="cc_engine-import_material-textured"></a>

### fn `textured`

```rust
pub fn textured(name: String, factor: [f64; 3], opacity: f64, image: Option<RasterImage>, repeat: Option<(f64, f64)>) -> ImportedMaterial
```

A material with color `factor` (linear) times the average of `image`,
which becomes its texture repeating every `repeat` meters (1 m when the
model gives no texture coordinates).

<a id="cc_engine-import_material-uvscale"></a>

### struct `UvScale`

```rust
pub struct UvScale
```

The meters a unit of texture coordinates spans on the faces, along u and
v, averaged over triangles by their area.

**Traits:** `Debug`, `Clone`, `Copy`, `Default`

*Some fields are private.*

**Methods**

- `pub fn add(&mut self, p: [DVec3; 3], uv: [DVec2; 3])`

  Add a triangle with its corners' texture coordinates.

- `pub fn repeat(&self) -> Option<(f64, f64)>`

  The repeat (width, height) in meters, when any triangle had coordinates.


<a id="mod-cc_engine-live"></a>

## `cc_engine::live`

<sub>`crates/cc_engine/src/live.rs`</sub>

The live link between the running app and `ccad mcp`: the app listens on
a local TCP port and writes the port and a random token to a discovery
file in its data folder (`default_dir`); a client that can read the file
(the same user) connects and asks the app to run commands in its open
session, so the user sees the changes as they are made.
The protocol is JSON, one message per line. A request is
`{"id": n, "token": "…", "method": "…", "params": {…}}`; the reply is
`{"id": n, "result": …}` or `{"id": n, "error": {"code": "…", "message": "…"}}`.
What the methods are is up to the server's owner: the server only checks
the token and hands each request over as a `Request`.

**Items:** [`FILE_NAME`](#cc_engine-live-file_name) · [`MAX_LINE`](#cc_engine-live-max_line) · [`default_dir`](#cc_engine-live-default_dir) · [`Discovery`](#cc_engine-live-discovery) · [`Request`](#cc_engine-live-request) · [`Waker`](#cc_engine-live-waker) · [`Server`](#cc_engine-live-server) · [`Client`](#cc_engine-live-client)

<a id="cc_engine-live-file_name"></a>

### const `FILE_NAME`

```rust
pub const FILE_NAME: &str
```

Name of the discovery file in the data folder.

<a id="cc_engine-live-max_line"></a>

### const `MAX_LINE`

```rust
pub const MAX_LINE: usize
```

Longest message line read, in bytes.

<a id="cc_engine-live-default_dir"></a>

### fn `default_dir`

```rust
pub fn default_dir() -> Option<PathBuf>
```

The app's data folder, where the discovery file lives: the folder the app
keeps its preferences in (`%APPDATA%\ConstructCAD\data` on Windows,
`~/Library/Application Support/ConstructCAD` on macOS,
`$XDG_DATA_HOME/constructcad` or `~/.local/share/constructcad` elsewhere).

<a id="cc_engine-live-discovery"></a>

### struct `Discovery`

```rust
pub struct Discovery
```

What the discovery file holds.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`, `Serialize`, `Deserialize`

**Fields**

- `port: u16`
- `token: String`
- `pid: u32`

  The app's process id.

- `version: String`

**Methods**

- `pub fn read(dir: &Path) -> Option<Discovery>`

  The discovery file in `dir`, when there is a readable one.


<a id="cc_engine-live-request"></a>

### struct `Request`

```rust
pub struct Request
```

One request a client sent, to be answered with `Request::answer` (a
request dropped unanswered gets an error).

**Traits:** `Debug`

**Fields**

- `method: String`
- `params: Value`

*Some fields are private.*

**Methods**

- `pub fn is_abandoned(&self) -> bool`

  Whether the client closed the connection while it waited: nobody
  reads the answer, so a request not started yet should not run.

- `pub fn answer(self, result: Result<Value, EngineError>)`

<a id="cc_engine-live-waker"></a>

### type alias `Waker`

```rust
pub type Waker = Arc<dyn Fn() + Send + Sync>
```

Called when a request arrives (the app asks for a frame).

<a id="cc_engine-live-server"></a>

### struct `Server`

```rust
pub struct Server
```

The listening side, in the app: requests arrive on `Server::try_recv`.
Dropping it stops listening and removes the discovery file.

**Traits:** `Drop`

*Some fields are private.*

**Methods**

- `pub fn start(dir: &Path, waker: Waker) -> std::io::Result<Server>`

  Listen on a free local port and write the discovery file in `dir`
  (made if missing); `waker` is called for each request.

- `pub fn try_recv(&self) -> Option<Request>`

  The next request waiting, if any.

- `pub fn clients(&self) -> usize`

  How many clients are connected (those that sent a valid message).

- `pub fn port(&self) -> u16`

<a id="cc_engine-live-client"></a>

### struct `Client`

```rust
pub struct Client
```

The connecting side, in `ccad mcp`.

**Fields**

- `discovery: Discovery`

  The app's process id and version, from the discovery file.


*Some fields are private.*

**Methods**

- `pub fn connect(dir: &Path) -> Option<Client>`

  Connect to the app whose discovery file is in `dir`; `None` when no
  app is listening (no file, or a stale one) or it refuses the token.

- `pub fn call(&mut self, method: &str, params: Value) -> std::io::Result<Result<Value, Value>>`

  Send one request and wait for its reply: `Err` when the connection
  failed, otherwise the result or the error (`{"code", "message"}`) the
  app answered.


<a id="mod-cc_engine-obj"></a>

## `cc_engine::obj`

<sub>`crates/cc_engine/src/obj.rs`</sub>

Wavefront OBJ models as component types: each object (`o`, or `g` in a
file without objects) becomes a type of fixed mesh pieces, one per
material of its `.mtl` library, placed by an element at the center of
its footprint and the bottom of its extent. OBJ has no units nor a fixed
up axis, so the caller gives both. Materials take `Kd`, `d`/`Tr` and the
picture of `map_Kd` (by file name next to the model), its repeat from
the faces' texture coordinates (`vt`, see `crate::import_material`).
Files are hostile input: unknown statements are skipped, faces with a
bad index are dropped, and the sizes read are bounded.

**Items:** [`MAX_BYTES`](#cc_engine-obj-max_bytes) · [`Frame`](#cc_engine-obj-frame) · [`ObjError`](#cc_engine-obj-objerror) · [`Mtl`](#cc_engine-obj-mtl) · [`read_mtl`](#cc_engine-obj-read_mtl) · [`convert`](#cc_engine-obj-convert)

<a id="cc_engine-obj-max_bytes"></a>

### const `MAX_BYTES`

```rust
pub const MAX_BYTES: u64
```

Largest .obj file read, in bytes.

<a id="cc_engine-obj-frame"></a>

### struct `Frame`

```rust
pub struct Frame
```

How the file's coordinates map to the model's.

**Traits:** `Debug`, `Clone`, `Copy`

**Fields**

- `scale: f64`

  Meters per file unit.

- `y_up: bool`

  The file's Y axis points up (the usual OBJ convention); else Z does.


<a id="cc_engine-obj-objerror"></a>

### enum `ObjError`

```rust
pub enum ObjError
```

**Traits:** `Debug`

**Variants**

- `TooLarge`

  More vertices, faces or objects than an import takes.


<a id="cc_engine-obj-mtl"></a>

### struct `Mtl`

```rust
pub struct Mtl
```

A material of a library: diffuse color (`Kd`, kept linear 0 to 1), opacity
(`d`, or `Tr` = 1 - d) and diffuse picture (`map_Kd`, a file name).

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `color: [f64; 3]`
- `opacity: f64`
- `map: Option<String>`

<a id="cc_engine-obj-read_mtl"></a>

### fn `read_mtl`

```rust
pub fn read_mtl(text: &str) -> HashMap<String, Mtl>
```

The materials of a material library.

<a id="cc_engine-obj-convert"></a>

### fn `convert`

```rust
pub fn convert(text: &str, dir: Option<&Path>, frame: Frame, name: &str, merge: bool) -> Result<Converted, ObjError>
```

Convert the OBJ `text` (its material libraries looked for in `dir`) to
types and placements; `merge` makes the whole file one type at the origin
of the file, named `name`.

<a id="mod-cc_engine-osm"></a>

## `cc_engine::osm`

<sub>`crates/cc_engine/src/osm.rs`</sub>

OpenStreetMap data around the project site: the JSON an Overpass query
returns, turned into a site drawing (buildings, streets, paths,
railways, water, green areas, trees and street names, in project
coordinates) and building footprints with heights for context masses;
plus the answers of the address search (Nominatim) and of an elevation
service. Everything here is pure: the program downloads, the engine
reads. Map data is © OpenStreetMap contributors, under the ODbL.

**Items:** [`MAX_JSON`](#cc_engine-osm-max_json) · [`MAX_ELEMENTS`](#cc_engine-osm-max_elements) · [`ATTRIBUTION`](#cc_engine-osm-attribution) · [`Layer`](#cc_engine-osm-layer) · [`Building`](#cc_engine-osm-building) · [`Options`](#cc_engine-osm-options) · [`Site`](#cc_engine-osm-site) · [`read`](#cc_engine-osm-read) · [`overpass_query`](#cc_engine-osm-overpass_query) · [`Place`](#cc_engine-osm-place) · [`read_places`](#cc_engine-osm-read_places) · [`read_reverse`](#cc_engine-osm-read_reverse) · [`read_elevation`](#cc_engine-osm-read_elevation)

<a id="cc_engine-osm-max_json"></a>

### const `MAX_JSON`

```rust
pub const MAX_JSON: usize
```

Largest Overpass answer read, bytes.

<a id="cc_engine-osm-max_elements"></a>

### const `MAX_ELEMENTS`

```rust
pub const MAX_ELEMENTS: usize
```

Most OSM elements read from one answer.

<a id="cc_engine-osm-attribution"></a>

### const `ATTRIBUTION`

```rust
pub const ATTRIBUTION: &str
```

Attribution required with any use of OpenStreetMap data.

<a id="cc_engine-osm-layer"></a>

### enum `Layer`

```rust
pub enum Layer
```

The layers of a site drawing, in the order they are listed.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`, `PartialOrd`, `Ord`

**Variants**

- `Buildings`
- `Streets`
- `Paths`
- `Railways`
- `Water`
- `Green`
- `Trees`
- `Names`

**Methods**

- `pub const ALL: [Layer; 8]`
- `pub fn key(self) -> &'static str`

  The localization key of its name.

- `pub fn code(self) -> &'static str`

  Short code in command results.


<a id="cc_engine-osm-building"></a>

### struct `Building`

```rust
pub struct Building
```

A building footprint for a context mass.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `outline: Vec<DVec2>`

  Footprint in project coordinates, open (first point not repeated).

- `height: f64`

  Height above its base, meters.

- `base: f64`

  Height of its base above the ground, meters (`min_height`).

- `measured: bool`

  Its height came from the map (`height` or `building:levels`), not the default.

- `label: String`

  Name, else the street address, if the map gives one.

- `source: String`

  `way/123` or `relation/45`.


<a id="cc_engine-osm-options"></a>

### struct `Options`

```rust
pub struct Options
```

How map data becomes a site drawing and masses.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Default`

**Fields**

- `extent: Option<f64>`

  Half the side of the square kept around the site, meters (`None`: everything given).

- `level_height: f64`

  Height of a storey, for `building:levels`.

- `default_levels: f64`

  Storeys of a building whose height the map does not give.

- `text_height: f64`

  Height of street names, meters.


<a id="cc_engine-osm-site"></a>

### struct `Site`

```rust
pub struct Site
```

A site drawing and the buildings for masses.

**Traits:** `Debug`, `Clone`, `Default`

**Fields**

- `drawing: CadDrawing`
- `buildings: Vec<Building>`
- `counts: Vec<(Layer, usize)>`

  Primitives per layer.


<a id="cc_engine-osm-read"></a>

### fn `read`

```rust
pub fn read(json: &str, site: &SiteLocation, opts: &Options) -> Result<Site, String>
```

Read an Overpass answer (`[out:json]`, with `out geom` or with the
ways' nodes) into a site drawing in project coordinates around `site`.

<a id="cc_engine-osm-overpass_query"></a>

### fn `overpass_query`

```rust
pub fn overpass_query(site: &SiteLocation, extent: f64) -> String
```

The Overpass QL query for the map data of the square of half side
`extent` meters around `site` (its bounding box in latitude and
longitude, widened to hold the square under any north angle).

<a id="cc_engine-osm-place"></a>

### struct `Place`

```rust
pub struct Place
```

A place the address search found.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `name: String`

  The full name the service gives.

- `latitude: f64`
- `longitude: f64`
- `address: SiteAddress`

<a id="cc_engine-osm-read_places"></a>

### fn `read_places`

```rust
pub fn read_places(json: &str) -> Result<Vec<Place>, String>
```

The places of a Nominatim search answer (`format=jsonv2`, `addressdetails=1`).

<a id="cc_engine-osm-read_reverse"></a>

### fn `read_reverse`

```rust
pub fn read_reverse(json: &str) -> Result<Option<Place>, String>
```

The place of a Nominatim reverse answer (`format=jsonv2`), if any.

<a id="cc_engine-osm-read_elevation"></a>

### fn `read_elevation`

```rust
pub fn read_elevation(json: &str) -> Result<f64, String>
```

The first elevation of an elevation answer (`{"elevation": [12.0]}`), meters.

<a id="mod-cc_engine-reference"></a>

## `cc_engine::reference`

<sub>`crates/cc_engine/src/reference.rs`</sub>

The command reference (`docs/commands.md`), generated from the catalog
so it always matches the engine: `ccad reference > docs/commands.md`.

**Items:** [`markdown`](#cc_engine-reference-markdown)

<a id="cc_engine-reference-markdown"></a>

### fn `markdown`

```rust
pub fn markdown() -> String
```

The Markdown reference of every command.

<a id="mod-cc_engine-refs"></a>

## `cc_engine::refs`

<sub>`crates/cc_engine/src/refs.rs`</sub>

Naming model objects in commands: levels, types, views, materials and
systems by numeric id or by name; elements by id.

**Items:** [`Ref`](#cc_engine-refs-ref) · [`ScaleArg`](#cc_engine-refs-scalearg) · [`Point`](#cc_engine-refs-point) · [`point`](#cc_engine-refs-point) · [`points`](#cc_engine-refs-points) · [`finite`](#cc_engine-refs-finite) · [`positive`](#cc_engine-refs-positive) · [`level`](#cc_engine-refs-level) · [`browser_scheme`](#cc_engine-refs-browser_scheme) · [`level_or_first`](#cc_engine-refs-level_or_first) · [`element_type`](#cc_engine-refs-element_type) · [`type_of`](#cc_engine-refs-type_of) · [`view`](#cc_engine-refs-view) · [`material`](#cc_engine-refs-material) · [`system`](#cc_engine-refs-system) · [`element`](#cc_engine-refs-element) · [`elements`](#cc_engine-refs-elements) · [`category`](#cc_engine-refs-category) · [`view_category`](#cc_engine-refs-view_category) · [`category_name`](#cc_engine-refs-category_name) · [`filter`](#cc_engine-refs-filter) · [`template`](#cc_engine-refs-template) · [`phase`](#cc_engine-refs-phase) · [`option_set`](#cc_engine-refs-option_set) · [`design_option`](#cc_engine-refs-design_option) · [`line_style`](#cc_engine-refs-line_style) · [`fill_pattern`](#cc_engine-refs-fill_pattern) · [`pipe_series`](#cc_engine-refs-pipe_series) · [`profile`](#cc_engine-refs-profile) · [`phase_filter`](#cc_engine-refs-phase_filter) · [`nullable`](#cc_engine-refs-nullable) · [`detail_level`](#cc_engine-refs-detail_level) · [`visual_style`](#cc_engine-refs-visual_style)

<a id="cc_engine-refs-ref"></a>

### enum `Ref`

```rust
pub enum Ref
```

A level, type, view or material: its numeric id or its name.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Deserialize`, `Serialize`, `JsonSchema`, `Default`

**Variants**

- `Id(u64)`
- `Name(String)`

<a id="cc_engine-refs-scalearg"></a>

### enum `ScaleArg`

```rust
pub enum ScaleArg
```

A drawing scale: the denominator `N` of 1:`N` (`48`), or text read by
`cc_core::scale::parse` (`"1:48"`, `"1/4\" = 1'-0\""`).

**Traits:** `Debug`, `Clone`, `PartialEq`, `Deserialize`, `Serialize`, `JsonSchema`, `From<u32>`

**Variants**

- `Ratio(u32)`
- `Text(String)`

**Methods**

- `pub fn ratio(&self) -> Result<u32>`

  The denominator, at least 1; an unreadable text is invalid.


<a id="cc_engine-refs-point"></a>

### type alias `Point`

```rust
pub type Point = [f64; 2]
```

A point in plan, `[x, y]` in meters.

<a id="cc_engine-refs-point"></a>

### fn `point`

```rust
pub fn point(p: Point) -> Result<DVec2>
```

<a id="cc_engine-refs-points"></a>

### fn `points`

```rust
pub fn points(ps: &[Point]) -> Result<Vec<DVec2>>
```

<a id="cc_engine-refs-finite"></a>

### fn `finite`

```rust
pub fn finite(v: f64, what: &str) -> Result<f64>
```

A finite number.

<a id="cc_engine-refs-positive"></a>

### fn `positive`

```rust
pub fn positive(v: f64, what: &str) -> Result<f64>
```

A positive finite number.

<a id="cc_engine-refs-level"></a>

### fn `level`

```rust
pub fn level(p: &Project, r: &Ref) -> Result<LevelId>
```

<a id="cc_engine-refs-browser_scheme"></a>

### fn `browser_scheme`

```rust
pub fn browser_scheme(p: &Project, r: &Ref) -> Result<cc_core::BrowserSchemeId>
```

A project browser organization scheme.

<a id="cc_engine-refs-level_or_first"></a>

### fn `level_or_first`

```rust
pub fn level_or_first(p: &Project, r: Option<&Ref>) -> Result<LevelId>
```

The given level, else the lowest one.

<a id="cc_engine-refs-element_type"></a>

### fn `element_type`

```rust
pub fn element_type(p: &Project, r: &Ref) -> Result<ElementTypeId>
```

<a id="cc_engine-refs-type_of"></a>

### fn `type_of`

```rust
pub fn type_of(p: &Project, category: Category, r: Option<&Ref>) -> Result<ElementTypeId>
```

A type of `category`: the given one (checked), else the category's default.

<a id="cc_engine-refs-view"></a>

### fn `view`

```rust
pub fn view(p: &Project, r: &Ref) -> Result<ViewId>
```

<a id="cc_engine-refs-material"></a>

### fn `material`

```rust
pub fn material(p: &Project, r: &Ref) -> Result<String>
```

A material's name (materials are keyed by name; an index also works).

<a id="cc_engine-refs-system"></a>

### fn `system`

```rust
pub fn system(p: &Project, r: &Ref) -> Result<cc_core::SystemId>
```

A plumbing system or electrical circuit by id, name, code or, when it is
the only one of its kind, kind (`cold_water`, `sanitary`…).

<a id="cc_engine-refs-element"></a>

### fn `element`

```rust
pub fn element(p: &Project, id: u64) -> Result<ElementId>
```

<a id="cc_engine-refs-elements"></a>

### fn `elements`

```rust
pub fn elements(p: &Project, ids: &[u64]) -> Result<Vec<ElementId>>
```

<a id="cc_engine-refs-category"></a>

### fn `category`

```rust
pub fn category(name: &str) -> Result<Category>
```

A category by its English name (`wall`, `door`…, `titleblock`), case-insensitive.

<a id="cc_engine-refs-view_category"></a>

### fn `view_category`

```rust
pub fn view_category(name: &str) -> Result<Category>
```

A category that views draw and filter (not title blocks), by name.

<a id="cc_engine-refs-category_name"></a>

### fn `category_name`

```rust
pub fn category_name(c: Category) -> String
```

<a id="cc_engine-refs-filter"></a>

### fn `filter`

```rust
pub fn filter(p: &Project, r: &Ref) -> Result<cc_core::FilterId>
```

A view filter by id or name.

<a id="cc_engine-refs-template"></a>

### fn `template`

```rust
pub fn template(p: &Project, r: &Ref) -> Result<cc_core::TemplateId>
```

A view template by id or name.

<a id="cc_engine-refs-phase"></a>

### fn `phase`

```rust
pub fn phase(p: &Project, r: &Ref) -> Result<cc_core::PhaseId>
```

A construction phase by id or name.

<a id="cc_engine-refs-option_set"></a>

### fn `option_set`

```rust
pub fn option_set(p: &Project, r: &Ref) -> Result<cc_core::OptionSetId>
```

A design option set by id or name.

<a id="cc_engine-refs-design_option"></a>

### fn `design_option`

```rust
pub fn design_option(p: &Project, r: &Ref) -> Result<cc_core::OptionId>
```

A design option by id, by name (unique in the project), or as
`"Set: Option"`.

<a id="cc_engine-refs-line_style"></a>

### fn `line_style`

```rust
pub fn line_style(p: &Project, r: &Ref) -> Result<cc_core::LineStyleId>
```

One of the project's line styles by id or name.

<a id="cc_engine-refs-fill_pattern"></a>

### fn `fill_pattern`

```rust
pub fn fill_pattern(p: &Project, r: &Ref) -> Result<cc_core::FillPatternId>
```

A custom fill pattern by id or name.

<a id="cc_engine-refs-pipe_series"></a>

### fn `pipe_series`

```rust
pub fn pipe_series(p: &Project, r: &Ref) -> Result<cc_core::PipeSeriesId>
```

A pipe series of the project by id, code or name.

<a id="cc_engine-refs-profile"></a>

### fn `profile`

```rust
pub fn profile(p: &Project, r: &Ref) -> Result<cc_core::ProfileId>
```

A structural profile by id or name.

<a id="cc_engine-refs-phase_filter"></a>

### fn `phase_filter`

```rust
pub fn phase_filter(p: &Project, r: &Ref) -> Result<cc_core::PhaseFilterId>
```

A phase filter by id or name.

<a id="cc_engine-refs-nullable"></a>

### fn `nullable`

```rust
pub fn nullable<'de, D, T>(d: D) -> std::result::Result<Option<Option<T>>, D::Error> where D: serde::Deserializer<'de>, T: Deserialize<'de>
```

Deserialize an optional field that may also be `null`: absent gives
`None`, `null` gives `Some(None)` (use with `#[serde(default)]`).

<a id="cc_engine-refs-detail_level"></a>

### fn `detail_level`

```rust
pub fn detail_level(name: &str) -> Result<cc_core::DetailLevel>
```

A detail level by name: `coarse`, `medium` or `fine`.

<a id="cc_engine-refs-visual_style"></a>

### fn `visual_style`

```rust
pub fn visual_style(name: &str) -> Result<Option<cc_core::VisualStyle>>
```

A visual style by name (`wireframe`, `hidden_line`, `shaded`,
`consistent_colors`, `textures`), or `default` for the usual style of
the view's kind (`None`).

<a id="mod-cc_engine-registry"></a>

## `cc_engine::registry`

<sub>`crates/cc_engine/src/registry.rs`</sub>

**Items:** [`CommandKind`](#cc_engine-registry-commandkind) · [`Command`](#cc_engine-registry-command) · [`CommandInfo`](#cc_engine-registry-commandinfo) · [`describe`](#cc_engine-registry-describe)

<a id="cc_engine-registry-commandkind"></a>

### enum `CommandKind`

```rust
pub enum CommandKind
```

What a command does to the session.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Serialize`

**Variants**

- `Query`

  Reads the model; changes nothing.

- `Edit`

  Changes the model (one undo step).

- `File`

  Works with files or replaces the document.


<a id="cc_engine-registry-command"></a>

### trait `Command`

```rust
pub trait Command: DeserializeOwned + JsonSchema
```

A command: typed parameters and what running it does. The type's doc
comment is its description; its fields' doc comments describe the
parameters in the generated schema.

**Implemented by (491):** [`cc_engine::commands::analytical::AnalyticalExport`](cc_engine.md#cc_engine-commands-analytical-analyticalexport), [`cc_engine::commands::analytical::AnalyticalModelGet`](cc_engine.md#cc_engine-commands-analytical-analyticalmodelget), [`cc_engine::commands::annotate::DimensionChainCreate`](cc_engine.md#cc_engine-commands-annotate-dimensionchaincreate), [`cc_engine::commands::annotate::DimensionCreate`](cc_engine.md#cc_engine-commands-annotate-dimensioncreate), [`cc_engine::commands::annotate::DimensionLock`](cc_engine.md#cc_engine-commands-annotate-dimensionlock), [`cc_engine::commands::annotate::DimensionOrdinateCreate`](cc_engine.md#cc_engine-commands-annotate-dimensionordinatecreate), [`cc_engine::commands::annotate::DimensionSetValue`](cc_engine.md#cc_engine-commands-annotate-dimensionsetvalue), [`cc_engine::commands::annotate::TagMove`](cc_engine.md#cc_engine-commands-annotate-tagmove), [`cc_engine::commands::annotate::TextAddLeader`](cc_engine.md#cc_engine-commands-annotate-textaddleader), [`cc_engine::commands::annotate::TextCreate`](cc_engine.md#cc_engine-commands-annotate-textcreate), [`cc_engine::commands::annotate::TextRemoveLeader`](cc_engine.md#cc_engine-commands-annotate-textremoveleader), [`cc_engine::commands::areas::AreaBoundaryCreate`](cc_engine.md#cc_engine-commands-areas-areaboundarycreate), [`cc_engine::commands::areas::AreaCreate`](cc_engine.md#cc_engine-commands-areas-areacreate), [`cc_engine::commands::areas::AreaPlanCreate`](cc_engine.md#cc_engine-commands-areas-areaplancreate), [`cc_engine::commands::areas::AreaSchemeCreate`](cc_engine.md#cc_engine-commands-areas-areaschemecreate), [`cc_engine::commands::areas::AreaSchemeDelete`](cc_engine.md#cc_engine-commands-areas-areaschemedelete), [`cc_engine::commands::areas::AreaSchemeSet`](cc_engine.md#cc_engine-commands-areas-areaschemeset), [`cc_engine::commands::areas::AreaSchemesList`](cc_engine.md#cc_engine-commands-areas-areaschemeslist), [`cc_engine::commands::auto_dimension::DimensionAuto`](cc_engine.md#cc_engine-commands-auto_dimension-dimensionauto), [`cc_engine::commands::auto_dimension::DimensionLineMove`](cc_engine.md#cc_engine-commands-auto_dimension-dimensionlinemove), [`cc_engine::commands::auto_dimension::DimensionTextOnly`](cc_engine.md#cc_engine-commands-auto_dimension-dimensiontextonly), [`cc_engine::commands::bar_marks::BarLengthCheck`](cc_engine.md#cc_engine-commands-bar_marks-barlengthcheck), [`cc_engine::commands::bar_marks::BarMarkingSet`](cc_engine.md#cc_engine-commands-bar_marks-barmarkingset), [`cc_engine::commands::bar_marks::BarMarksList`](cc_engine.md#cc_engine-commands-bar_marks-barmarkslist), [`cc_engine::commands::bar_marks::BarMarksRenumber`](cc_engine.md#cc_engine-commands-bar_marks-barmarksrenumber), [`cc_engine::commands::bar_marks::BarMarksUpdate`](cc_engine.md#cc_engine-commands-bar_marks-barmarksupdate), [`cc_engine::commands::bar_marks::BarTagCreate`](cc_engine.md#cc_engine-commands-bar_marks-bartagcreate), [`cc_engine::commands::bar_marks::BendingScheduleCreate`](cc_engine.md#cc_engine-commands-bar_marks-bendingschedulecreate), [`cc_engine::commands::bracing::BracingCreate`](cc_engine.md#cc_engine-commands-bracing-bracingcreate), [`cc_engine::commands::browser::BrowserSchemeCreate`](cc_engine.md#cc_engine-commands-browser-browserschemecreate), [`cc_engine::commands::browser::BrowserSchemeDelete`](cc_engine.md#cc_engine-commands-browser-browserschemedelete), [`cc_engine::commands::browser::BrowserSchemeSet`](cc_engine.md#cc_engine-commands-browser-browserschemeset), [`cc_engine::commands::browser::BrowserSchemeUse`](cc_engine.md#cc_engine-commands-browser-browserschemeuse), [`cc_engine::commands::browser::BrowserSchemesList`](cc_engine.md#cc_engine-commands-browser-browserschemeslist), [`cc_engine::commands::browser::BrowserTree`](cc_engine.md#cc_engine-commands-browser-browsertree), [`cc_engine::commands::buried::PipeBury`](cc_engine.md#cc_engine-commands-buried-pipebury), [`cc_engine::commands::cable_tray::CableTrayCreate`](cc_engine.md#cc_engine-commands-cable_tray-cabletraycreate), [`cc_engine::commands::cable_tray::CableTrayTypeCreate`](cc_engine.md#cc_engine-commands-cable_tray-cabletraytypecreate), [`cc_engine::commands::cabling::CablingList`](cc_engine.md#cc_engine-commands-cabling-cablinglist), [`cc_engine::commands::cabling::DataOutletPlace`](cc_engine.md#cc_engine-commands-cabling-dataoutletplace), [`cc_engine::commands::cabling::RackPlace`](cc_engine.md#cc_engine-commands-cabling-rackplace), [`cc_engine::commands::cad::CadImportFile`](cc_engine.md#cc_engine-commands-cad-cadimportfile), [`cc_engine::commands::cad::CadLayersSet`](cc_engine.md#cc_engine-commands-cad-cadlayersset), [`cc_engine::commands::cad::CadLayers`](cc_engine.md#cc_engine-commands-cad-cadlayers), [`cc_engine::commands::cad::ImageImport`](cc_engine.md#cc_engine-commands-cad-imageimport), [`cc_engine::commands::cad_explode::CadExplode`](cc_engine.md#cc_engine-commands-cad_explode-cadexplode), [`cc_engine::commands::callout::CalloutCreate`](cc_engine.md#cc_engine-commands-callout-calloutcreate), [`cc_engine::commands::callout::CalloutRemove`](cc_engine.md#cc_engine-commands-callout-calloutremove), [`cc_engine::commands::callout::CalloutsList`](cc_engine.md#cc_engine-commands-callout-calloutslist), [`cc_engine::commands::clash::BcfExport`](cc_engine.md#cc_engine-commands-clash-bcfexport), [`cc_engine::commands::clash::BcfRead`](cc_engine.md#cc_engine-commands-clash-bcfread), [`cc_engine::commands::clash::ClashTestCreate`](cc_engine.md#cc_engine-commands-clash-clashtestcreate), [`cc_engine::commands::clash::ClashTestDelete`](cc_engine.md#cc_engine-commands-clash-clashtestdelete), [`cc_engine::commands::clash::ClashTestGet`](cc_engine.md#cc_engine-commands-clash-clashtestget), [`cc_engine::commands::clash::ClashTestRun`](cc_engine.md#cc_engine-commands-clash-clashtestrun), [`cc_engine::commands::clash::ClashTestSet`](cc_engine.md#cc_engine-commands-clash-clashtestset), [`cc_engine::commands::clash::ClashTestsList`](cc_engine.md#cc_engine-commands-clash-clashtestslist), [`cc_engine::commands::clash::ClashUpdate`](cc_engine.md#cc_engine-commands-clash-clashupdate), [`cc_engine::commands::component::ComponentDimensionAdd`](cc_engine.md#cc_engine-commands-component-componentdimensionadd), [`cc_engine::commands::component::ComponentDimensionDelete`](cc_engine.md#cc_engine-commands-component-componentdimensiondelete), [`cc_engine::commands::component::ComponentDimensionSet`](cc_engine.md#cc_engine-commands-component-componentdimensionset), [`cc_engine::commands::component::ComponentEqualAdd`](cc_engine.md#cc_engine-commands-component-componentequaladd), [`cc_engine::commands::component::ComponentEqualDelete`](cc_engine.md#cc_engine-commands-component-componentequaldelete), [`cc_engine::commands::component::ComponentGet`](cc_engine.md#cc_engine-commands-component-componentget), [`cc_engine::commands::component::ComponentParamAdd`](cc_engine.md#cc_engine-commands-component-componentparamadd), [`cc_engine::commands::component::ComponentParamDelete`](cc_engine.md#cc_engine-commands-component-componentparamdelete), [`cc_engine::commands::component::ComponentParamSet`](cc_engine.md#cc_engine-commands-component-componentparamset), [`cc_engine::commands::component::ComponentRefLineAdd`](cc_engine.md#cc_engine-commands-component-componentreflineadd), [`cc_engine::commands::component::ComponentRefLineDelete`](cc_engine.md#cc_engine-commands-component-componentreflinedelete), [`cc_engine::commands::component::ComponentRefPlaneAdd`](cc_engine.md#cc_engine-commands-component-componentrefplaneadd), [`cc_engine::commands::component::ComponentRefPlaneDelete`](cc_engine.md#cc_engine-commands-component-componentrefplanedelete), [`cc_engine::commands::component::ComponentRefPlaneSet`](cc_engine.md#cc_engine-commands-component-componentrefplaneset), [`cc_engine::commands::component_connector::ComponentConnectorAdd`](cc_engine.md#cc_engine-commands-component_connector-componentconnectoradd), [`cc_engine::commands::component_connector::ComponentConnectorDelete`](cc_engine.md#cc_engine-commands-component_connector-componentconnectordelete), [`cc_engine::commands::component_connector::ComponentConnectorSet`](cc_engine.md#cc_engine-commands-component_connector-componentconnectorset), [`cc_engine::commands::component_host::ComponentHostSet`](cc_engine.md#cc_engine-commands-component_host-componenthostset), [`cc_engine::commands::component_host::ComponentHostingSet`](cc_engine.md#cc_engine-commands-component_host-componenthostingset), [`cc_engine::commands::component_piece::ComponentPieceAdd`](cc_engine.md#cc_engine-commands-component_piece-componentpieceadd), [`cc_engine::commands::component_piece::ComponentPieceArray`](cc_engine.md#cc_engine-commands-component_piece-componentpiecearray), [`cc_engine::commands::component_piece::ComponentPieceDelete`](cc_engine.md#cc_engine-commands-component_piece-componentpiecedelete), [`cc_engine::commands::component_piece::ComponentPieceNest`](cc_engine.md#cc_engine-commands-component_piece-componentpiecenest), [`cc_engine::commands::component_piece::ComponentPieceSet`](cc_engine.md#cc_engine-commands-component_piece-componentpieceset), [`cc_engine::commands::component_script::ComponentActionAdd`](cc_engine.md#cc_engine-commands-component_script-componentactionadd), [`cc_engine::commands::component_script::ComponentActionDelete`](cc_engine.md#cc_engine-commands-component_script-componentactiondelete), [`cc_engine::commands::component_script::ComponentActionSet`](cc_engine.md#cc_engine-commands-component_script-componentactionset), [`cc_engine::commands::component_script::ComponentHotspotMove`](cc_engine.md#cc_engine-commands-component_script-componenthotspotmove), [`cc_engine::commands::component_script::ComponentInteract`](cc_engine.md#cc_engine-commands-component_script-componentinteract), [`cc_engine::commands::component_script::ComponentParamsGet`](cc_engine.md#cc_engine-commands-component_script-componentparamsget), [`cc_engine::commands::component_script::ComponentParamsSet`](cc_engine.md#cc_engine-commands-component_script-componentparamsset), [`cc_engine::commands::component_script::ComponentScriptSet`](cc_engine.md#cc_engine-commands-component_script-componentscriptset), [`cc_engine::commands::connection::ConnectionsCreate`](cc_engine.md#cc_engine-commands-connection-connectionscreate), [`cc_engine::commands::create::BeamCreate`](cc_engine.md#cc_engine-commands-create-beamcreate), [`cc_engine::commands::create::CeilingCreate`](cc_engine.md#cc_engine-commands-create-ceilingcreate), [`cc_engine::commands::create::ColumnCreate`](cc_engine.md#cc_engine-commands-create-columncreate), [`cc_engine::commands::create::ComponentPlace`](cc_engine.md#cc_engine-commands-create-componentplace), [`cc_engine::commands::create::DoorCreate`](cc_engine.md#cc_engine-commands-create-doorcreate), [`cc_engine::commands::create::FloorCreate`](cc_engine.md#cc_engine-commands-create-floorcreate), [`cc_engine::commands::create::FloorOpeningAdd`](cc_engine.md#cc_engine-commands-create-flooropeningadd), [`cc_engine::commands::create::FloorOpeningRemove`](cc_engine.md#cc_engine-commands-create-flooropeningremove), [`cc_engine::commands::create::GridCreate`](cc_engine.md#cc_engine-commands-create-gridcreate), [`cc_engine::commands::create::GridFromWalls`](cc_engine.md#cc_engine-commands-create-gridfromwalls), [`cc_engine::commands::create::RailingCreate`](cc_engine.md#cc_engine-commands-create-railingcreate), [`cc_engine::commands::create::RoofCreate`](cc_engine.md#cc_engine-commands-create-roofcreate), [`cc_engine::commands::create::RoofEdgeSet`](cc_engine.md#cc_engine-commands-create-roofedgeset), [`cc_engine::commands::create::RoofOpeningRemove`](cc_engine.md#cc_engine-commands-create-roofopeningremove), [`cc_engine::commands::create::RoomCreate`](cc_engine.md#cc_engine-commands-create-roomcreate), [`cc_engine::commands::create::RoomSeparatorCreate`](cc_engine.md#cc_engine-commands-create-roomseparatorcreate), [`cc_engine::commands::create::WallCreate`](cc_engine.md#cc_engine-commands-create-wallcreate), [`cc_engine::commands::create::WindowCreate`](cc_engine.md#cc_engine-commands-create-windowcreate), [`cc_engine::commands::curtain::CurtainGet`](cc_engine.md#cc_engine-commands-curtain-curtainget), [`cc_engine::commands::curtain::CurtainGridSet`](cc_engine.md#cc_engine-commands-curtain-curtaingridset), [`cc_engine::commands::curtain::CurtainPanelSet`](cc_engine.md#cc_engine-commands-curtain-curtainpanelset), [`cc_engine::commands::curtain::CurtainTypeCreate`](cc_engine.md#cc_engine-commands-curtain-curtaintypecreate), [`cc_engine::commands::design_options::ElementsOptionSet`](cc_engine.md#cc_engine-commands-design_options-elementsoptionset), [`cc_engine::commands::design_options::OptionAcceptPrimary`](cc_engine.md#cc_engine-commands-design_options-optionacceptprimary), [`cc_engine::commands::design_options::OptionActiveSet`](cc_engine.md#cc_engine-commands-design_options-optionactiveset), [`cc_engine::commands::design_options::OptionCreate`](cc_engine.md#cc_engine-commands-design_options-optioncreate), [`cc_engine::commands::design_options::OptionDelete`](cc_engine.md#cc_engine-commands-design_options-optiondelete), [`cc_engine::commands::design_options::OptionSetCreate`](cc_engine.md#cc_engine-commands-design_options-optionsetcreate), [`cc_engine::commands::design_options::OptionSetDelete`](cc_engine.md#cc_engine-commands-design_options-optionsetdelete), [`cc_engine::commands::design_options::OptionSetProps`](cc_engine.md#cc_engine-commands-design_options-optionsetprops), [`cc_engine::commands::design_options::OptionSetRename`](cc_engine.md#cc_engine-commands-design_options-optionsetrename), [`cc_engine::commands::design_options::OptionsList`](cc_engine.md#cc_engine-commands-design_options-optionslist), [`cc_engine::commands::design_options::ViewOptionsSet`](cc_engine.md#cc_engine-commands-design_options-viewoptionsset), [`cc_engine::commands::detail::DetailLineCreate`](cc_engine.md#cc_engine-commands-detail-detaillinecreate), [`cc_engine::commands::detail::DetailLineFillet`](cc_engine.md#cc_engine-commands-detail-detaillinefillet), [`cc_engine::commands::detail_component::DetailComponentCreate`](cc_engine.md#cc_engine-commands-detail_component-detailcomponentcreate), [`cc_engine::commands::detail_component::DetailComponentPlace`](cc_engine.md#cc_engine-commands-detail_component-detailcomponentplace), [`cc_engine::commands::devices::DeviceTypeCreate`](cc_engine.md#cc_engine-commands-devices-devicetypecreate), [`cc_engine::commands::doors::DoorTypeCreate`](cc_engine.md#cc_engine-commands-doors-doortypecreate), [`cc_engine::commands::edit::ElementSet`](cc_engine.md#cc_engine-commands-edit-elementset), [`cc_engine::commands::edit::ElementsSetType`](cc_engine.md#cc_engine-commands-edit-elementssettype), [`cc_engine::commands::edit::ElementsSet`](cc_engine.md#cc_engine-commands-edit-elementsset), [`cc_engine::commands::fill_patterns::FillPatternCreate`](cc_engine.md#cc_engine-commands-fill_patterns-fillpatterncreate), [`cc_engine::commands::fill_patterns::FillPatternDelete`](cc_engine.md#cc_engine-commands-fill_patterns-fillpatterndelete), [`cc_engine::commands::fill_patterns::FillPatternDuplicate`](cc_engine.md#cc_engine-commands-fill_patterns-fillpatternduplicate), [`cc_engine::commands::fill_patterns::FillPatternExport`](cc_engine.md#cc_engine-commands-fill_patterns-fillpatternexport), [`cc_engine::commands::fill_patterns::FillPatternGet`](cc_engine.md#cc_engine-commands-fill_patterns-fillpatternget), [`cc_engine::commands::fill_patterns::FillPatternImport`](cc_engine.md#cc_engine-commands-fill_patterns-fillpatternimport), [`cc_engine::commands::fill_patterns::FillPatternSet`](cc_engine.md#cc_engine-commands-fill_patterns-fillpatternset), [`cc_engine::commands::fill_patterns::FillPatternsList`](cc_engine.md#cc_engine-commands-fill_patterns-fillpatternslist), [`cc_engine::commands::finishes::FinishCreate`](cc_engine.md#cc_engine-commands-finishes-finishcreate), [`cc_engine::commands::finishes::FinishDelete`](cc_engine.md#cc_engine-commands-finishes-finishdelete), [`cc_engine::commands::finishes::FinishDuplicate`](cc_engine.md#cc_engine-commands-finishes-finishduplicate), [`cc_engine::commands::finishes::FinishGet`](cc_engine.md#cc_engine-commands-finishes-finishget), [`cc_engine::commands::finishes::FinishIndex`](cc_engine.md#cc_engine-commands-finishes-finishindex), [`cc_engine::commands::finishes::FinishList`](cc_engine.md#cc_engine-commands-finishes-finishlist), [`cc_engine::commands::finishes::FinishMeasurementGet`](cc_engine.md#cc_engine-commands-finishes-finishmeasurementget), [`cc_engine::commands::finishes::FinishMeasurementSet`](cc_engine.md#cc_engine-commands-finishes-finishmeasurementset), [`cc_engine::commands::finishes::FinishSchemeCreate`](cc_engine.md#cc_engine-commands-finishes-finishschemecreate), [`cc_engine::commands::finishes::FinishSchemeDelete`](cc_engine.md#cc_engine-commands-finishes-finishschemedelete), [`cc_engine::commands::finishes::FinishSchemeDuplicate`](cc_engine.md#cc_engine-commands-finishes-finishschemeduplicate), [`cc_engine::commands::finishes::FinishSchemeList`](cc_engine.md#cc_engine-commands-finishes-finishschemelist), [`cc_engine::commands::finishes::FinishSchemeSet`](cc_engine.md#cc_engine-commands-finishes-finishschemeset), [`cc_engine::commands::finishes::FinishSet`](cc_engine.md#cc_engine-commands-finishes-finishset), [`cc_engine::commands::finishes::RoomFinishClear`](cc_engine.md#cc_engine-commands-finishes-roomfinishclear), [`cc_engine::commands::finishes::RoomFinishSet`](cc_engine.md#cc_engine-commands-finishes-roomfinishset), [`cc_engine::commands::foundation::FootingCreate`](cc_engine.md#cc_engine-commands-foundation-footingcreate), [`cc_engine::commands::foundation::FootingsUnderColumns`](cc_engine.md#cc_engine-commands-foundation-footingsundercolumns), [`cc_engine::commands::foundation::FoundationSlabCreate`](cc_engine.md#cc_engine-commands-foundation-foundationslabcreate), [`cc_engine::commands::foundation::StripFootingCreate`](cc_engine.md#cc_engine-commands-foundation-stripfootingcreate), [`cc_engine::commands::foundation::StripFootingsUnderWalls`](cc_engine.md#cc_engine-commands-foundation-stripfootingsunderwalls), [`cc_engine::commands::framing::BraceCreate`](cc_engine.md#cc_engine-commands-framing-bracecreate), [`cc_engine::commands::framing::BracesBetweenColumns`](cc_engine.md#cc_engine-commands-framing-bracesbetweencolumns), [`cc_engine::commands::framing::TrussCreate`](cc_engine.md#cc_engine-commands-framing-trusscreate), [`cc_engine::commands::global_params::GlobalParamBind`](cc_engine.md#cc_engine-commands-global_params-globalparambind), [`cc_engine::commands::global_params::GlobalParamCreate`](cc_engine.md#cc_engine-commands-global_params-globalparamcreate), [`cc_engine::commands::global_params::GlobalParamDelete`](cc_engine.md#cc_engine-commands-global_params-globalparamdelete), [`cc_engine::commands::global_params::GlobalParamList`](cc_engine.md#cc_engine-commands-global_params-globalparamlist), [`cc_engine::commands::global_params::GlobalParamSet`](cc_engine.md#cc_engine-commands-global_params-globalparamset), [`cc_engine::commands::global_params::GlobalParamUnbind`](cc_engine.md#cc_engine-commands-global_params-globalparamunbind), [`cc_engine::commands::graph::GraphCheck`](cc_engine.md#cc_engine-commands-graph-graphcheck), [`cc_engine::commands::graph::GraphElements`](cc_engine.md#cc_engine-commands-graph-graphelements), [`cc_engine::commands::graph::GraphNodes`](cc_engine.md#cc_engine-commands-graph-graphnodes), [`cc_engine::commands::graph::GraphRelease`](cc_engine.md#cc_engine-commands-graph-graphrelease), [`cc_engine::commands::graph::GraphRun`](cc_engine.md#cc_engine-commands-graph-graphrun), [`cc_engine::commands::graphics::ElementHideInView`](cc_engine.md#cc_engine-commands-graphics-elementhideinview), [`cc_engine::commands::graphics::ElementOverrideSet`](cc_engine.md#cc_engine-commands-graphics-elementoverrideset), [`cc_engine::commands::graphics::FilterCreate`](cc_engine.md#cc_engine-commands-graphics-filtercreate), [`cc_engine::commands::graphics::FilterDelete`](cc_engine.md#cc_engine-commands-graphics-filterdelete), [`cc_engine::commands::graphics::FilterElements`](cc_engine.md#cc_engine-commands-graphics-filterelements), [`cc_engine::commands::graphics::FilterSet`](cc_engine.md#cc_engine-commands-graphics-filterset), [`cc_engine::commands::graphics::FiltersList`](cc_engine.md#cc_engine-commands-graphics-filterslist), [`cc_engine::commands::graphics::TemplateCreate`](cc_engine.md#cc_engine-commands-graphics-templatecreate), [`cc_engine::commands::graphics::TemplateDelete`](cc_engine.md#cc_engine-commands-graphics-templatedelete), [`cc_engine::commands::graphics::TemplateSet`](cc_engine.md#cc_engine-commands-graphics-templateset), [`cc_engine::commands::graphics::TemplatesList`](cc_engine.md#cc_engine-commands-graphics-templateslist), [`cc_engine::commands::graphics::ViewFilterAdd`](cc_engine.md#cc_engine-commands-graphics-viewfilteradd), [`cc_engine::commands::graphics::ViewFilterMove`](cc_engine.md#cc_engine-commands-graphics-viewfiltermove), [`cc_engine::commands::graphics::ViewFilterRemove`](cc_engine.md#cc_engine-commands-graphics-viewfilterremove), [`cc_engine::commands::graphics::ViewFilterSet`](cc_engine.md#cc_engine-commands-graphics-viewfilterset), [`cc_engine::commands::graphics::ViewGraphicsGet`](cc_engine.md#cc_engine-commands-graphics-viewgraphicsget), [`cc_engine::commands::graphics::ViewGraphicsSet`](cc_engine.md#cc_engine-commands-graphics-viewgraphicsset), [`cc_engine::commands::graphics::ViewTemplateApply`](cc_engine.md#cc_engine-commands-graphics-viewtemplateapply), [`cc_engine::commands::graphics::ViewTemplateAssign`](cc_engine.md#cc_engine-commands-graphics-viewtemplateassign), [`cc_engine::commands::graphics::ViewTemporaryApply`](cc_engine.md#cc_engine-commands-graphics-viewtemporaryapply), [`cc_engine::commands::graphics::ViewTemporary`](cc_engine.md#cc_engine-commands-graphics-viewtemporary), [`cc_engine::commands::grid_frame::GridFrameCreate`](cc_engine.md#cc_engine-commands-grid_frame-gridframecreate), [`cc_engine::commands::hydraulics::PipeHydraulics`](cc_engine.md#cc_engine-commands-hydraulics-pipehydraulics), [`cc_engine::commands::interior::InteriorElevationFacesSet`](cc_engine.md#cc_engine-commands-interior-interiorelevationfacesset), [`cc_engine::commands::interior::InteriorElevationModeSet`](cc_engine.md#cc_engine-commands-interior-interiorelevationmodeset), [`cc_engine::commands::interior::InteriorElevationsCreate`](cc_engine.md#cc_engine-commands-interior-interiorelevationscreate), [`cc_engine::commands::io::ComponentLibraryList`](cc_engine.md#cc_engine-commands-io-componentlibrarylist), [`cc_engine::commands::io::ComponentLoad`](cc_engine.md#cc_engine-commands-io-componentload), [`cc_engine::commands::io::ComponentSave`](cc_engine.md#cc_engine-commands-io-componentsave), [`cc_engine::commands::io::GltfComponentLoad`](cc_engine.md#cc_engine-commands-io-gltfcomponentload), [`cc_engine::commands::io::GltfExport`](cc_engine.md#cc_engine-commands-io-gltfexport), [`cc_engine::commands::io::GltfImport`](cc_engine.md#cc_engine-commands-io-gltfimport), [`cc_engine::commands::io::IfcExport`](cc_engine.md#cc_engine-commands-io-ifcexport), [`cc_engine::commands::io::IfcImport`](cc_engine.md#cc_engine-commands-io-ifcimport), [`cc_engine::commands::io::ObjImport`](cc_engine.md#cc_engine-commands-io-objimport), [`cc_engine::commands::io::RvtImport`](cc_engine.md#cc_engine-commands-io-rvtimport), [`cc_engine::commands::io::ScheduleExportCsv`](cc_engine.md#cc_engine-commands-io-scheduleexportcsv), [`cc_engine::commands::io::SheetExport`](cc_engine.md#cc_engine-commands-io-sheetexport), [`cc_engine::commands::io::SkpComponentLoad`](cc_engine.md#cc_engine-commands-io-skpcomponentload), [`cc_engine::commands::io::SkpImport`](cc_engine.md#cc_engine-commands-io-skpimport), [`cc_engine::commands::io::StepComponentLoad`](cc_engine.md#cc_engine-commands-io-stepcomponentload), [`cc_engine::commands::io::ViewExport`](cc_engine.md#cc_engine-commands-io-viewexport), [`cc_engine::commands::level_heads::LevelHeadSet`](cc_engine.md#cc_engine-commands-level_heads-levelheadset), [`cc_engine::commands::level_heads::LevelHeadTypeCreate`](cc_engine.md#cc_engine-commands-level_heads-levelheadtypecreate), [`cc_engine::commands::level_mark::LevelMarkCreate`](cc_engine.md#cc_engine-commands-level_mark-levelmarkcreate), [`cc_engine::commands::level_mark::LevelMarkTypeCreate`](cc_engine.md#cc_engine-commands-level_mark-levelmarktypecreate), [`cc_engine::commands::levels::LevelCreate`](cc_engine.md#cc_engine-commands-levels-levelcreate), [`cc_engine::commands::levels::LevelDelete`](cc_engine.md#cc_engine-commands-levels-leveldelete), [`cc_engine::commands::levels::LevelSet`](cc_engine.md#cc_engine-commands-levels-levelset), [`cc_engine::commands::lightning::AirTerminalPlace`](cc_engine.md#cc_engine-commands-lightning-airterminalplace), [`cc_engine::commands::lightning::EarthElectrodePlace`](cc_engine.md#cc_engine-commands-lightning-earthelectrodeplace), [`cc_engine::commands::lightning::EarthRingCreate`](cc_engine.md#cc_engine-commands-lightning-earthringcreate), [`cc_engine::commands::lightning::LpsCheck`](cc_engine.md#cc_engine-commands-lightning-lpscheck), [`cc_engine::commands::lightning::LpsConductorCreate`](cc_engine.md#cc_engine-commands-lightning-lpsconductorcreate), [`cc_engine::commands::lightning::LpsConductorTypeCreate`](cc_engine.md#cc_engine-commands-lightning-lpsconductortypecreate), [`cc_engine::commands::line_style::LineStyleCreate`](cc_engine.md#cc_engine-commands-line_style-linestylecreate), [`cc_engine::commands::line_style::LineStyleDelete`](cc_engine.md#cc_engine-commands-line_style-linestyledelete), [`cc_engine::commands::line_style::LineStyleSet`](cc_engine.md#cc_engine-commands-line_style-linestyleset), [`cc_engine::commands::line_style::LineStylesList`](cc_engine.md#cc_engine-commands-line_style-linestyleslist), [`cc_engine::commands::links::LinkAdd`](cc_engine.md#cc_engine-commands-links-linkadd), [`cc_engine::commands::links::LinkReload`](cc_engine.md#cc_engine-commands-links-linkreload), [`cc_engine::commands::links::LinkRemove`](cc_engine.md#cc_engine-commands-links-linkremove), [`cc_engine::commands::links::LinkSet`](cc_engine.md#cc_engine-commands-links-linkset), [`cc_engine::commands::links::LinksList`](cc_engine.md#cc_engine-commands-links-linkslist), [`cc_engine::commands::macros::MacroCheck`](cc_engine.md#cc_engine-commands-macros-macrocheck), [`cc_engine::commands::macros::MacroFormat`](cc_engine.md#cc_engine-commands-macros-macroformat), [`cc_engine::commands::macros::MacroRun`](cc_engine.md#cc_engine-commands-macros-macrorun), [`cc_engine::commands::mass::MassCreate`](cc_engine.md#cc_engine-commands-mass-masscreate), [`cc_engine::commands::mass::MassFaceMove`](cc_engine.md#cc_engine-commands-mass-massfacemove), [`cc_engine::commands::mass::MassFloorsSet`](cc_engine.md#cc_engine-commands-mass-massfloorsset), [`cc_engine::commands::mass::MassFloors`](cc_engine.md#cc_engine-commands-mass-massfloors), [`cc_engine::commands::mass::MassRoofCreate`](cc_engine.md#cc_engine-commands-mass-massroofcreate), [`cc_engine::commands::mass::MassSlabsCreate`](cc_engine.md#cc_engine-commands-mass-massslabscreate), [`cc_engine::commands::mass::MassTypeCreate`](cc_engine.md#cc_engine-commands-mass-masstypecreate), [`cc_engine::commands::mass::MassWallsCreate`](cc_engine.md#cc_engine-commands-mass-masswallscreate), [`cc_engine::commands::materials::MaterialCatalog`](cc_engine.md#cc_engine-commands-materials-materialcatalog), [`cc_engine::commands::materials::MaterialCreate`](cc_engine.md#cc_engine-commands-materials-materialcreate), [`cc_engine::commands::materials::MaterialDelete`](cc_engine.md#cc_engine-commands-materials-materialdelete), [`cc_engine::commands::materials::MaterialDuplicate`](cc_engine.md#cc_engine-commands-materials-materialduplicate), [`cc_engine::commands::materials::MaterialLibraryExport`](cc_engine.md#cc_engine-commands-materials-materiallibraryexport), [`cc_engine::commands::materials::MaterialLibraryImport`](cc_engine.md#cc_engine-commands-materials-materiallibraryimport), [`cc_engine::commands::materials::MaterialRename`](cc_engine.md#cc_engine-commands-materials-materialrename), [`cc_engine::commands::materials::MaterialSet`](cc_engine.md#cc_engine-commands-materials-materialset), [`cc_engine::commands::materials::MaterialTextureClear`](cc_engine.md#cc_engine-commands-materials-materialtextureclear), [`cc_engine::commands::materials::MaterialTextureSet`](cc_engine.md#cc_engine-commands-materials-materialtextureset), [`cc_engine::commands::mep::CircuitLoads`](cc_engine.md#cc_engine-commands-mep-circuitloads), [`cc_engine::commands::mep::ConduitCreate`](cc_engine.md#cc_engine-commands-mep-conduitcreate), [`cc_engine::commands::mep::MepConnect`](cc_engine.md#cc_engine-commands-mep-mepconnect), [`cc_engine::commands::mep::MepFittings`](cc_engine.md#cc_engine-commands-mep-mepfittings), [`cc_engine::commands::mep::MepSizeApply`](cc_engine.md#cc_engine-commands-mep-mepsizeapply), [`cc_engine::commands::mep::MepSizing`](cc_engine.md#cc_engine-commands-mep-mepsizing), [`cc_engine::commands::mep::PipeCreate`](cc_engine.md#cc_engine-commands-mep-pipecreate), [`cc_engine::commands::mep::SystemAssign`](cc_engine.md#cc_engine-commands-mep-systemassign), [`cc_engine::commands::mep::SystemCreate`](cc_engine.md#cc_engine-commands-mep-systemcreate), [`cc_engine::commands::mep::SystemDelete`](cc_engine.md#cc_engine-commands-mep-systemdelete), [`cc_engine::commands::mep::SystemSet`](cc_engine.md#cc_engine-commands-mep-systemset), [`cc_engine::commands::mep::SystemsList`](cc_engine.md#cc_engine-commands-mep-systemslist), [`cc_engine::commands::modify::ElementAlign`](cc_engine.md#cc_engine-commands-modify-elementalign), [`cc_engine::commands::modify::ElementFlip`](cc_engine.md#cc_engine-commands-modify-elementflip), [`cc_engine::commands::modify::ElementMoveEnd`](cc_engine.md#cc_engine-commands-modify-elementmoveend), [`cc_engine::commands::modify::ElementOffset`](cc_engine.md#cc_engine-commands-modify-elementoffset), [`cc_engine::commands::modify::ElementSplit`](cc_engine.md#cc_engine-commands-modify-elementsplit), [`cc_engine::commands::modify::ElementsCopy`](cc_engine.md#cc_engine-commands-modify-elementscopy), [`cc_engine::commands::modify::ElementsDelete`](cc_engine.md#cc_engine-commands-modify-elementsdelete), [`cc_engine::commands::modify::ElementsExport`](cc_engine.md#cc_engine-commands-modify-elementsexport), [`cc_engine::commands::modify::ElementsMirror`](cc_engine.md#cc_engine-commands-modify-elementsmirror), [`cc_engine::commands::modify::ElementsMove`](cc_engine.md#cc_engine-commands-modify-elementsmove), [`cc_engine::commands::modify::ElementsNudge`](cc_engine.md#cc_engine-commands-modify-elementsnudge), [`cc_engine::commands::modify::ElementsPaste`](cc_engine.md#cc_engine-commands-modify-elementspaste), [`cc_engine::commands::modify::ElementsPin`](cc_engine.md#cc_engine-commands-modify-elementspin), [`cc_engine::commands::modify::ElementsRotate`](cc_engine.md#cc_engine-commands-modify-elementsrotate), [`cc_engine::commands::modify::ElementsTurn`](cc_engine.md#cc_engine-commands-modify-elementsturn), [`cc_engine::commands::modify::GeometryJoin`](cc_engine.md#cc_engine-commands-modify-geometryjoin), [`cc_engine::commands::modify::GeometryUnjoin`](cc_engine.md#cc_engine-commands-modify-geometryunjoin), [`cc_engine::commands::modify::GridsAlignEnds`](cc_engine.md#cc_engine-commands-modify-gridsalignends), [`cc_engine::commands::modify::GroupAdd`](cc_engine.md#cc_engine-commands-modify-groupadd), [`cc_engine::commands::modify::GroupCreate`](cc_engine.md#cc_engine-commands-modify-groupcreate), [`cc_engine::commands::modify::GroupDelete`](cc_engine.md#cc_engine-commands-modify-groupdelete), [`cc_engine::commands::modify::GroupPlace`](cc_engine.md#cc_engine-commands-modify-groupplace), [`cc_engine::commands::modify::GroupRemove`](cc_engine.md#cc_engine-commands-modify-groupremove), [`cc_engine::commands::modify::GroupRename`](cc_engine.md#cc_engine-commands-modify-grouprename), [`cc_engine::commands::modify::GroupUngroup`](cc_engine.md#cc_engine-commands-modify-groupungroup), [`cc_engine::commands::modify::SectionAlign`](cc_engine.md#cc_engine-commands-modify-sectionalign), [`cc_engine::commands::modify::TrimCorner`](cc_engine.md#cc_engine-commands-modify-trimcorner), [`cc_engine::commands::modify::TrimExtend`](cc_engine.md#cc_engine-commands-modify-trimextend), [`cc_engine::commands::modify::WallAttach`](cc_engine.md#cc_engine-commands-modify-wallattach), [`cc_engine::commands::modify::WallFlip`](cc_engine.md#cc_engine-commands-modify-wallflip), [`cc_engine::commands::modify::WallJoin`](cc_engine.md#cc_engine-commands-modify-walljoin), [`cc_engine::commands::niche::NicheCreate`](cc_engine.md#cc_engine-commands-niche-nichecreate), [`cc_engine::commands::niche::NicheTypeCreate`](cc_engine.md#cc_engine-commands-niche-nichetypecreate), [`cc_engine::commands::pad::PadCreate`](cc_engine.md#cc_engine-commands-pad-padcreate), [`cc_engine::commands::pad::PadTypeCreate`](cc_engine.md#cc_engine-commands-pad-padtypecreate), [`cc_engine::commands::paint::PaintRemove`](cc_engine.md#cc_engine-commands-paint-paintremove), [`cc_engine::commands::paint::Paint`](cc_engine.md#cc_engine-commands-paint-paint), [`cc_engine::commands::paint::PaintsList`](cc_engine.md#cc_engine-commands-paint-paintslist), [`cc_engine::commands::parameters::ParameterCreate`](cc_engine.md#cc_engine-commands-parameters-parametercreate), [`cc_engine::commands::parameters::ParameterDelete`](cc_engine.md#cc_engine-commands-parameters-parameterdelete), [`cc_engine::commands::parameters::ParameterSet`](cc_engine.md#cc_engine-commands-parameters-parameterset), [`cc_engine::commands::parameters::ParametersExport`](cc_engine.md#cc_engine-commands-parameters-parametersexport), [`cc_engine::commands::parameters::ParametersImport`](cc_engine.md#cc_engine-commands-parameters-parametersimport), [`cc_engine::commands::parameters::ParametersList`](cc_engine.md#cc_engine-commands-parameters-parameterslist), [`cc_engine::commands::phases::ElementsDemolish`](cc_engine.md#cc_engine-commands-phases-elementsdemolish), [`cc_engine::commands::phases::ElementsPhaseSet`](cc_engine.md#cc_engine-commands-phases-elementsphaseset), [`cc_engine::commands::phases::PhaseCreate`](cc_engine.md#cc_engine-commands-phases-phasecreate), [`cc_engine::commands::phases::PhaseCreationSet`](cc_engine.md#cc_engine-commands-phases-phasecreationset), [`cc_engine::commands::phases::PhaseDelete`](cc_engine.md#cc_engine-commands-phases-phasedelete), [`cc_engine::commands::phases::PhaseFilterCreate`](cc_engine.md#cc_engine-commands-phases-phasefiltercreate), [`cc_engine::commands::phases::PhaseFilterDelete`](cc_engine.md#cc_engine-commands-phases-phasefilterdelete), [`cc_engine::commands::phases::PhaseFilterSet`](cc_engine.md#cc_engine-commands-phases-phasefilterset), [`cc_engine::commands::phases::PhaseFiltersList`](cc_engine.md#cc_engine-commands-phases-phasefilterslist), [`cc_engine::commands::phases::PhaseGraphicsGet`](cc_engine.md#cc_engine-commands-phases-phasegraphicsget), [`cc_engine::commands::phases::PhaseGraphicsSet`](cc_engine.md#cc_engine-commands-phases-phasegraphicsset), [`cc_engine::commands::phases::PhaseSet`](cc_engine.md#cc_engine-commands-phases-phaseset), [`cc_engine::commands::phases::PhasesList`](cc_engine.md#cc_engine-commands-phases-phaseslist), [`cc_engine::commands::pile_rebar::PileCapRebarCreate`](cc_engine.md#cc_engine-commands-pile_rebar-pilecaprebarcreate), [`cc_engine::commands::pile_rebar::PileRebarCreate`](cc_engine.md#cc_engine-commands-pile_rebar-pilerebarcreate), [`cc_engine::commands::piles::PileCapCreate`](cc_engine.md#cc_engine-commands-piles-pilecapcreate), [`cc_engine::commands::piles::PileCapTypeCreate`](cc_engine.md#cc_engine-commands-piles-pilecaptypecreate), [`cc_engine::commands::piles::PileCapsUnderColumns`](cc_engine.md#cc_engine-commands-piles-pilecapsundercolumns), [`cc_engine::commands::piles::PileCreate`](cc_engine.md#cc_engine-commands-piles-pilecreate), [`cc_engine::commands::piles::PileTypeCreate`](cc_engine.md#cc_engine-commands-piles-piletypecreate), [`cc_engine::commands::piles::TieBeamsCreate`](cc_engine.md#cc_engine-commands-piles-tiebeamscreate), [`cc_engine::commands::pipe_supports::PipeSeriesSupportsSet`](cc_engine.md#cc_engine-commands-pipe_supports-pipeseriessupportsset), [`cc_engine::commands::pipe_supports::PipeSupportsCreate`](cc_engine.md#cc_engine-commands-pipe_supports-pipesupportscreate), [`cc_engine::commands::pipe_takeoff::PipeSeriesSet`](cc_engine.md#cc_engine-commands-pipe_takeoff-pipeseriesset), [`cc_engine::commands::pipe_takeoff::PipeTakeoffExport`](cc_engine.md#cc_engine-commands-pipe_takeoff-pipetakeoffexport), [`cc_engine::commands::pipe_takeoff::PipeTakeoff`](cc_engine.md#cc_engine-commands-pipe_takeoff-pipetakeoff), [`cc_engine::commands::pipe_transition::PipeTransitionDelete`](cc_engine.md#cc_engine-commands-pipe_transition-pipetransitiondelete), [`cc_engine::commands::pipe_transition::PipeTransitionSet`](cc_engine.md#cc_engine-commands-pipe_transition-pipetransitionset), [`cc_engine::commands::pipes::PipeCatalog`](cc_engine.md#cc_engine-commands-pipes-pipecatalog), [`cc_engine::commands::pipes::PipeSeriesDelete`](cc_engine.md#cc_engine-commands-pipes-pipeseriesdelete), [`cc_engine::commands::pipes::PipeSeriesExport`](cc_engine.md#cc_engine-commands-pipes-pipeseriesexport), [`cc_engine::commands::pipes::PipeSeriesGet`](cc_engine.md#cc_engine-commands-pipes-pipeseriesget), [`cc_engine::commands::pipes::PipeSeriesImport`](cc_engine.md#cc_engine-commands-pipes-pipeseriesimport), [`cc_engine::commands::pipes::PipeSeriesList`](cc_engine.md#cc_engine-commands-pipes-pipeserieslist), [`cc_engine::commands::pipes::PipeTypeCreate`](cc_engine.md#cc_engine-commands-pipes-pipetypecreate), [`cc_engine::commands::plugin_data::PluginDataGet`](cc_engine.md#cc_engine-commands-plugin_data-plugindataget), [`cc_engine::commands::plugin_data::PluginDataList`](cc_engine.md#cc_engine-commands-plugin_data-plugindatalist), [`cc_engine::commands::plugin_data::PluginDataSet`](cc_engine.md#cc_engine-commands-plugin_data-plugindataset), [`cc_engine::commands::profiles::ProfileCatalog`](cc_engine.md#cc_engine-commands-profiles-profilecatalog), [`cc_engine::commands::profiles::ProfileCreate`](cc_engine.md#cc_engine-commands-profiles-profilecreate), [`cc_engine::commands::profiles::ProfileDelete`](cc_engine.md#cc_engine-commands-profiles-profiledelete), [`cc_engine::commands::profiles::ProfileDuplicate`](cc_engine.md#cc_engine-commands-profiles-profileduplicate), [`cc_engine::commands::profiles::ProfileGet`](cc_engine.md#cc_engine-commands-profiles-profileget), [`cc_engine::commands::profiles::ProfileImport`](cc_engine.md#cc_engine-commands-profiles-profileimport), [`cc_engine::commands::profiles::ProfileSet`](cc_engine.md#cc_engine-commands-profiles-profileset), [`cc_engine::commands::profiles::ProfileTypeCreate`](cc_engine.md#cc_engine-commands-profiles-profiletypecreate), [`cc_engine::commands::profiles::ProfilesList`](cc_engine.md#cc_engine-commands-profiles-profileslist), [`cc_engine::commands::project::LanguageSet`](cc_engine.md#cc_engine-commands-project-languageset), [`cc_engine::commands::project::ProjectInfoGet`](cc_engine.md#cc_engine-commands-project-projectinfoget), [`cc_engine::commands::project::ProjectInfoSet`](cc_engine.md#cc_engine-commands-project-projectinfoset), [`cc_engine::commands::project::ProjectNew`](cc_engine.md#cc_engine-commands-project-projectnew), [`cc_engine::commands::project::ProjectOpen`](cc_engine.md#cc_engine-commands-project-projectopen), [`cc_engine::commands::project::ProjectSave`](cc_engine.md#cc_engine-commands-project-projectsave), [`cc_engine::commands::project::Redo`](cc_engine.md#cc_engine-commands-project-redo), [`cc_engine::commands::project::Undo`](cc_engine.md#cc_engine-commands-project-undo), [`cc_engine::commands::project::UnitsGet`](cc_engine.md#cc_engine-commands-project-unitsget), [`cc_engine::commands::project::UnitsSet`](cc_engine.md#cc_engine-commands-project-unitsset), [`cc_engine::commands::project_template::ProjectTemplateSave`](cc_engine.md#cc_engine-commands-project_template-projecttemplatesave), [`cc_engine::commands::property_line::PropertyLineCreate`](cc_engine.md#cc_engine-commands-property_line-propertylinecreate), [`cc_engine::commands::property_line::PropertyLineGet`](cc_engine.md#cc_engine-commands-property_line-propertylineget), [`cc_engine::commands::property_line::PropertyLineSet`](cc_engine.md#cc_engine-commands-property_line-propertylineset), [`cc_engine::commands::property_line::PropertyLineTypeCreate`](cc_engine.md#cc_engine-commands-property_line-propertylinetypecreate), [`cc_engine::commands::query::CategoriesList`](cc_engine.md#cc_engine-commands-query-categorieslist), [`cc_engine::commands::query::ElementGet`](cc_engine.md#cc_engine-commands-query-elementget), [`cc_engine::commands::query::ElementsList`](cc_engine.md#cc_engine-commands-query-elementslist), [`cc_engine::commands::query::GroupsList`](cc_engine.md#cc_engine-commands-query-groupslist), [`cc_engine::commands::query::LevelsList`](cc_engine.md#cc_engine-commands-query-levelslist), [`cc_engine::commands::query::MaterialGet`](cc_engine.md#cc_engine-commands-query-materialget), [`cc_engine::commands::query::MaterialsList`](cc_engine.md#cc_engine-commands-query-materialslist), [`cc_engine::commands::query::Measure`](cc_engine.md#cc_engine-commands-query-measure), [`cc_engine::commands::query::ScheduleTable`](cc_engine.md#cc_engine-commands-query-scheduletable), [`cc_engine::commands::query::TypeGet`](cc_engine.md#cc_engine-commands-query-typeget), [`cc_engine::commands::query::TypesList`](cc_engine.md#cc_engine-commands-query-typeslist), [`cc_engine::commands::query::ViewGet`](cc_engine.md#cc_engine-commands-query-viewget), [`cc_engine::commands::query::ViewsList`](cc_engine.md#cc_engine-commands-query-viewslist), [`cc_engine::commands::ramp::RampCheck`](cc_engine.md#cc_engine-commands-ramp-rampcheck), [`cc_engine::commands::ramp::RampCreate`](cc_engine.md#cc_engine-commands-ramp-rampcreate), [`cc_engine::commands::ramp::RampTypeCreate`](cc_engine.md#cc_engine-commands-ramp-ramptypecreate), [`cc_engine::commands::rebar::RebarCopy`](cc_engine.md#cc_engine-commands-rebar-rebarcopy), [`cc_engine::commands::rebar::RebarCreate`](cc_engine.md#cc_engine-commands-rebar-rebarcreate), [`cc_engine::commands::rebar::RebarTypical`](cc_engine.md#cc_engine-commands-rebar-rebartypical), [`cc_engine::commands::region::FilledRegionCreate`](cc_engine.md#cc_engine-commands-region-filledregioncreate), [`cc_engine::commands::region::FilledRegionTypeCreate`](cc_engine.md#cc_engine-commands-region-filledregiontypecreate), [`cc_engine::commands::region::MaskingRegionCreate`](cc_engine.md#cc_engine-commands-region-maskingregioncreate), [`cc_engine::commands::render::ViewRender`](cc_engine.md#cc_engine-commands-render-viewrender), [`cc_engine::commands::revisions::RevisionCloudCreate`](cc_engine.md#cc_engine-commands-revisions-revisioncloudcreate), [`cc_engine::commands::revisions::RevisionCreate`](cc_engine.md#cc_engine-commands-revisions-revisioncreate), [`cc_engine::commands::revisions::RevisionDelete`](cc_engine.md#cc_engine-commands-revisions-revisiondelete), [`cc_engine::commands::revisions::RevisionSet`](cc_engine.md#cc_engine-commands-revisions-revisionset), [`cc_engine::commands::revisions::RevisionsList`](cc_engine.md#cc_engine-commands-revisions-revisionslist), [`cc_engine::commands::roof_join::RoofJoin`](cc_engine.md#cc_engine-commands-roof_join-roofjoin), [`cc_engine::commands::roof_join::RoofUnjoin`](cc_engine.md#cc_engine-commands-roof_join-roofunjoin), [`cc_engine::commands::roofing::RoofCheck`](cc_engine.md#cc_engine-commands-roofing-roofcheck), [`cc_engine::commands::room_colors::RoomColorsGet`](cc_engine.md#cc_engine-commands-room_colors-roomcolorsget), [`cc_engine::commands::room_colors::RoomColorsSet`](cc_engine.md#cc_engine-commands-room_colors-roomcolorsset), [`cc_engine::commands::schedule::RoomFinishingScheduleCreate`](cc_engine.md#cc_engine-commands-schedule-roomfinishingschedulecreate), [`cc_engine::commands::schedule::ScheduleGet`](cc_engine.md#cc_engine-commands-schedule-scheduleget), [`cc_engine::commands::schedule::ScheduleSet`](cc_engine.md#cc_engine-commands-schedule-scheduleset), [`cc_engine::commands::section_box::SectionBoxSet`](cc_engine.md#cc_engine-commands-section_box-sectionboxset), [`cc_engine::commands::shaft::ShaftCreate`](cc_engine.md#cc_engine-commands-shaft-shaftcreate), [`cc_engine::commands::shaft::ShaftTypeCreate`](cc_engine.md#cc_engine-commands-shaft-shafttypecreate), [`cc_engine::commands::sheets::ComponentSheetPieceAdd`](cc_engine.md#cc_engine-commands-sheets-componentsheetpieceadd), [`cc_engine::commands::sheets::ComponentSheetPieceDelete`](cc_engine.md#cc_engine-commands-sheets-componentsheetpiecedelete), [`cc_engine::commands::sheets::ComponentSheetPieceSet`](cc_engine.md#cc_engine-commands-sheets-componentsheetpieceset), [`cc_engine::commands::sheets::SheetFields`](cc_engine.md#cc_engine-commands-sheets-sheetfields), [`cc_engine::commands::sheets::SheetSet`](cc_engine.md#cc_engine-commands-sheets-sheetset), [`cc_engine::commands::sheets::TitleBlockCreate`](cc_engine.md#cc_engine-commands-sheets-titleblockcreate), [`cc_engine::commands::site::SiteContextImport`](cc_engine.md#cc_engine-commands-site-sitecontextimport), [`cc_engine::commands::site::SiteGet`](cc_engine.md#cc_engine-commands-site-siteget), [`cc_engine::commands::site::SiteSet`](cc_engine.md#cc_engine-commands-site-siteset), [`cc_engine::commands::sketch::SketchGet`](cc_engine.md#cc_engine-commands-sketch-sketchget), [`cc_engine::commands::sketch::SketchSet`](cc_engine.md#cc_engine-commands-sketch-sketchset), [`cc_engine::commands::slab_rebar::SlabRebarCreate`](cc_engine.md#cc_engine-commands-slab_rebar-slabrebarcreate), [`cc_engine::commands::stair::RailingHostSet`](cc_engine.md#cc_engine-commands-stair-railinghostset), [`cc_engine::commands::stair::StairCheck`](cc_engine.md#cc_engine-commands-stair-staircheck), [`cc_engine::commands::stair::StairCreate`](cc_engine.md#cc_engine-commands-stair-staircreate), [`cc_engine::commands::stair::StairRailingsAdd`](cc_engine.md#cc_engine-commands-stair-stairrailingsadd), [`cc_engine::commands::steel_building::SteelBuildingCreate`](cc_engine.md#cc_engine-commands-steel_building-steelbuildingcreate), [`cc_engine::commands::strip_rebar::StripRebarCreate`](cc_engine.md#cc_engine-commands-strip_rebar-striprebarcreate), [`cc_engine::commands::structure::BeamsBetweenColumns`](cc_engine.md#cc_engine-commands-structure-beamsbetweencolumns), [`cc_engine::commands::structure::BeamsOnGrids`](cc_engine.md#cc_engine-commands-structure-beamsongrids), [`cc_engine::commands::structure::ColumnsAtGrids`](cc_engine.md#cc_engine-commands-structure-columnsatgrids), [`cc_engine::commands::structure::SlabJoinSupports`](cc_engine.md#cc_engine-commands-structure-slabjoinsupports), [`cc_engine::commands::structure::StructureNumber`](cc_engine.md#cc_engine-commands-structure-structurenumber), [`cc_engine::commands::structure_material::StructuralTypeFor`](cc_engine.md#cc_engine-commands-structure_material-structuraltypefor), [`cc_engine::commands::sun::SunFrames`](cc_engine.md#cc_engine-commands-sun-sunframes), [`cc_engine::commands::sun::SunPosition`](cc_engine.md#cc_engine-commands-sun-sunposition), [`cc_engine::commands::sun::SunPresetDelete`](cc_engine.md#cc_engine-commands-sun-sunpresetdelete), [`cc_engine::commands::sun::SunPresetRename`](cc_engine.md#cc_engine-commands-sun-sunpresetrename), [`cc_engine::commands::sun::SunPresetSave`](cc_engine.md#cc_engine-commands-sun-sunpresetsave), [`cc_engine::commands::sun::SunPresetsList`](cc_engine.md#cc_engine-commands-sun-sunpresetslist), [`cc_engine::commands::sweep::SweepCreate`](cc_engine.md#cc_engine-commands-sweep-sweepcreate), [`cc_engine::commands::sweep::SweepProfileSet`](cc_engine.md#cc_engine-commands-sweep-sweepprofileset), [`cc_engine::commands::sweep::SweepTypeCreate`](cc_engine.md#cc_engine-commands-sweep-sweeptypecreate), [`cc_engine::commands::tags::FittingTagSet`](cc_engine.md#cc_engine-commands-tags-fittingtagset), [`cc_engine::commands::tags::FittingTags`](cc_engine.md#cc_engine-commands-tags-fittingtags), [`cc_engine::commands::tags::TagGet`](cc_engine.md#cc_engine-commands-tags-tagget), [`cc_engine::commands::tags::TagSet`](cc_engine.md#cc_engine-commands-tags-tagset), [`cc_engine::commands::tags::TagTypeCreate`](cc_engine.md#cc_engine-commands-tags-tagtypecreate), [`cc_engine::commands::topography::TopographyCreate`](cc_engine.md#cc_engine-commands-topography-topographycreate), [`cc_engine::commands::topography::TopographyPointsSet`](cc_engine.md#cc_engine-commands-topography-topographypointsset), [`cc_engine::commands::topography::TopographyTypeCreate`](cc_engine.md#cc_engine-commands-topography-topographytypecreate), [`cc_engine::commands::trench::TrenchCreate`](cc_engine.md#cc_engine-commands-trench-trenchcreate), [`cc_engine::commands::trench::TrenchTakeoff`](cc_engine.md#cc_engine-commands-trench-trenchtakeoff), [`cc_engine::commands::trench::TrenchTypeCreate`](cc_engine.md#cc_engine-commands-trench-trenchtypecreate), [`cc_engine::commands::types::ComponentCreate`](cc_engine.md#cc_engine-commands-types-componentcreate), [`cc_engine::commands::types::TypeDelete`](cc_engine.md#cc_engine-commands-types-typedelete), [`cc_engine::commands::types::TypeDuplicate`](cc_engine.md#cc_engine-commands-types-typeduplicate), [`cc_engine::commands::types::TypeSet`](cc_engine.md#cc_engine-commands-types-typeset), [`cc_engine::commands::valve::ValvePlace`](cc_engine.md#cc_engine-commands-valve-valveplace), [`cc_engine::commands::valve::ValveTypeCreate`](cc_engine.md#cc_engine-commands-valve-valvetypecreate), [`cc_engine::commands::view_marks::MarkMove`](cc_engine.md#cc_engine-commands-view_marks-markmove), [`cc_engine::commands::view_marks::ViewMarkTypeCreate`](cc_engine.md#cc_engine-commands-view_marks-viewmarktypecreate), [`cc_engine::commands::views::SheetPlaceView`](cc_engine.md#cc_engine-commands-views-sheetplaceview), [`cc_engine::commands::views::SheetRemoveViewport`](cc_engine.md#cc_engine-commands-views-sheetremoveviewport), [`cc_engine::commands::views::SheetViewportSet`](cc_engine.md#cc_engine-commands-views-sheetviewportset), [`cc_engine::commands::views::ViewCreate`](cc_engine.md#cc_engine-commands-views-viewcreate), [`cc_engine::commands::views::ViewDelete`](cc_engine.md#cc_engine-commands-views-viewdelete), [`cc_engine::commands::views::ViewDuplicate`](cc_engine.md#cc_engine-commands-views-viewduplicate), [`cc_engine::commands::views::ViewSet`](cc_engine.md#cc_engine-commands-views-viewset), [`cc_engine::commands::wall_draw::WallFillet`](cc_engine.md#cc_engine-commands-wall_draw-wallfillet), [`cc_engine::commands::wall_draw::WallsCreate`](cc_engine.md#cc_engine-commands-wall_draw-wallscreate), [`cc_engine::commands::wall_framing::WallFramingCreate`](cc_engine.md#cc_engine-commands-wall_framing-wallframingcreate), [`cc_engine::commands::wall_opening::WallOpeningCreate`](cc_engine.md#cc_engine-commands-wall_opening-wallopeningcreate), [`cc_engine::commands::wall_opening::WallOpeningSet`](cc_engine.md#cc_engine-commands-wall_opening-wallopeningset), [`cc_engine::commands::wall_opening::WallOpeningTypeCreate`](cc_engine.md#cc_engine-commands-wall_opening-wallopeningtypecreate), [`cc_engine::commands::wall_profile::WallProfileRemove`](cc_engine.md#cc_engine-commands-wall_profile-wallprofileremove), [`cc_engine::commands::wall_profile::WallProfileSet`](cc_engine.md#cc_engine-commands-wall_profile-wallprofileset), [`cc_engine::commands::wall_profile::WallProfileSlope`](cc_engine.md#cc_engine-commands-wall_profile-wallprofileslope), [`cc_engine::commands::wall_rebar::WallRebarCreate`](cc_engine.md#cc_engine-commands-wall_rebar-wallrebarcreate), [`cc_engine::commands::zones::ZoneCreate`](cc_engine.md#cc_engine-commands-zones-zonecreate), [`cc_engine::commands::zones::ZoneDelete`](cc_engine.md#cc_engine-commands-zones-zonedelete), [`cc_engine::commands::zones::ZoneSet`](cc_engine.md#cc_engine-commands-zones-zoneset), [`cc_engine::commands::zones::ZonesList`](cc_engine.md#cc_engine-commands-zones-zoneslist)

**Required and provided items**

- `const NAME: &'static str`
- `const KIND: CommandKind`
- `const READS_FILES: bool`

  Whether it may read a file named by one of its parameters (an import
  of an edit or query command); it then refuses the path when the run
  may not read it (`Session::require_read`).

- `const CHECKS_PATHS: bool`

  Whether every file it reads or writes is named by a parameter that it
  checks with `Session::require_read` or `Session::require_write`:
  then a run limited to granted paths (a plugin command without the
  `files` permission) may call it, though it is a `File` command.

- `fn run(self, session: &mut Session) -> Result<Value>`

<a id="cc_engine-registry-commandinfo"></a>

### struct `CommandInfo`

```rust
pub struct CommandInfo
```

A command as listed by the catalog.

**Traits:** `Debug`, `Clone`, `Serialize`

**Fields**

- `name: String`
- `kind: CommandKind`
- `group: String`

  Area of the catalog (project, queries, elements…).

- `description: String`
- `input_schema: Value`

  JSON Schema of the parameters object: no references, valid under draft 7 and 2020-12.

- `reads_files: bool`

  May read a file named by a parameter (besides `File` commands, which
  all work with files).


<a id="cc_engine-registry-describe"></a>

### fn `describe`

```rust
pub fn describe(name: &str) -> Option<CommandInfo>
```

The catalog entry of one command.

<a id="mod-cc_engine-rvt"></a>

## `cc_engine::rvt`

<sub>`crates/cc_engine/src/rvt.rs`</sub>

The Revit converter that `rvt_import` runs in a child process (feature
`rvt`). By default it is this program started again with `SUBCOMMAND`,
so a program that runs `rvt_import` calls `child_main` when its first
argument is `SUBCOMMAND` (`ccad` and the app do).

**Re-exports**

- `pub use cc_rvt::{Converter, SUBCOMMAND, child_main}`

**Items:** [`set_converter`](#cc_engine-rvt-set_converter) · [`converter`](#cc_engine-rvt-converter)

<a id="cc_engine-rvt-set_converter"></a>

### fn `set_converter`

```rust
pub fn set_converter(converter: Option<Converter>)
```

Set the program `rvt_import` runs to convert a file; `None` (the default)
runs this program again with `SUBCOMMAND`.

<a id="cc_engine-rvt-converter"></a>

### fn `converter`

```rust
pub(crate) fn converter() -> Result<Converter, cc_rvt::RvtError>
```

The converter `rvt_import` runs.

<a id="mod-cc_engine-script"></a>

## `cc_engine::script`

<sub>`crates/cc_engine/src/script.rs`</sub>

Scripts (macros): a list of commands with their arguments, as a JSON
array of `{"command": ..., "args": {...}}` objects or one such object per
line (`//` lines are comments). `ccad script` runs them, the app records
and plays them as macros.
Arguments may hold two kinds of placeholders, resolved just before their
step runs: `{"$step": n}` (or `{"$step": n, "path": "/created/0"}`) is a
value of the result of the earlier step `n` (counted from 1; `path` is a
JSON pointer, `/id` by default), so a step can use what an earlier one
created; `{"$level": "active"}` is the active level (see
`Session::set_active_level`; without one, the lowest level). Recording
writes both (see `link` and `mark_level`).

**Items:** [`STEP_KEY`](#cc_engine-script-step_key) · [`LEVEL_KEY`](#cc_engine-script-level_key) · [`Step`](#cc_engine-script-step) · [`parse`](#cc_engine-script-parse) · [`to_text`](#cc_engine-script-to_text) · [`StepError`](#cc_engine-script-steperror) · [`run`](#cc_engine-script-run) · [`MAX_LINES`](#cc_engine-script-max_lines) · [`LineItem`](#cc_engine-script-lineitem) · [`LineError`](#cc_engine-script-lineerror) · [`ScriptLine`](#cc_engine-script-scriptline) · [`parse_lines`](#cc_engine-script-parse_lines) · [`Severity`](#cc_engine-script-severity) · [`Diagnostic`](#cc_engine-script-diagnostic) · [`check`](#cc_engine-script-check) · [`format`](#cc_engine-script-format) · [`Stepper`](#cc_engine-script-stepper) · [`Made`](#cc_engine-script-made) · [`link`](#cc_engine-script-link) · [`mark_level`](#cc_engine-script-mark_level)

<a id="cc_engine-script-step_key"></a>

### const `STEP_KEY`

```rust
pub const STEP_KEY: &str
```

Key of a reference to an earlier step's result.

<a id="cc_engine-script-level_key"></a>

### const `LEVEL_KEY`

```rust
pub const LEVEL_KEY: &str
```

Key of the active level placeholder (its value is `"active"`).

<a id="cc_engine-script-step"></a>

### struct `Step`

```rust
pub struct Step
```

One step of a script.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `command: String`
- `args: Value`

**Methods**

- `pub fn to_json(&self) -> Value`

<a id="cc_engine-script-parse"></a>

### fn `parse`

```rust
pub fn parse(text: &str) -> Result<Vec<Step>>
```

Read a script.

<a id="cc_engine-script-to_text"></a>

### fn `to_text`

```rust
pub fn to_text(steps: &[Step]) -> String
```

A script with one step per line (the format macros are saved in).

<a id="cc_engine-script-steperror"></a>

### struct `StepError`

```rust
pub struct StepError
```

A failed step: its index (from 0) and the error.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `index: usize`
- `command: String`
- `error: EngineError`

<a id="cc_engine-script-run"></a>

### fn `run`

```rust
pub fn run(session: &mut Session, steps: &[Step]) -> std::result::Result<Vec<Value>, (Vec<Value>, StepError)>
```

Run the steps in order, each one undo step, stopping at the first error;
returns each completed step's result. Placeholders in the arguments are
resolved first (see the module documentation).

<a id="cc_engine-script-max_lines"></a>

### const `MAX_LINES`

```rust
pub const MAX_LINES: usize
```

Most lines (or array items) of a script read line by line or checked.

<a id="cc_engine-script-lineitem"></a>

### enum `LineItem`

```rust
pub enum LineItem
```

What one line of a script is (see `parse_lines`).

**Traits:** `Debug`, `Clone`, `PartialEq`

**Variants**

- `Blank`
- `Comment`

  A `//` line.

- `Step { number: usize, step: Step, ignored: Vec<String>, }`

  A step: its number (from 1, counting only the lines that are steps),
  the step, and the keys of its object other than `command` and `args`,
  which running it ignores.

- `Error(LineError)`

<a id="cc_engine-script-lineerror"></a>

### enum `LineError`

```rust
pub enum LineError
```

Why a line is not a step.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Variants**

- `Json(String)`

  Not JSON (the parser's message).

- `NotObject`

  JSON, but not an object.

- `NoCommand`

  An object with no `"command"` text.

- `TooLong`

  Past `MAX_LINES`: the rest of the script was not read.


**Methods**

- `pub fn message(&self) -> String`

  The message for the user, in the active language.


<a id="cc_engine-script-scriptline"></a>

### struct `ScriptLine`

```rust
pub struct ScriptLine
```

One line of a script (see `parse_lines`).

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `line: Option<usize>`

  Its line number, from 1; `None` for the items of the array format.

- `item: LineItem`

<a id="cc_engine-script-parse_lines"></a>

### fn `parse_lines`

```rust
pub fn parse_lines(text: &str) -> Vec<ScriptLine>
```

Read a script line by line without stopping at a bad line: in the line
format, an entry per source line (blank, comment, step or error), so an
editor can show what each line is; lines that are not steps get no step
number, so the numbers are those `parse` gives when every line is good.
The array format is one JSON value, not lines: its steps (and items that
are not steps) come with no line number, and JSON that does not parse is
one error at the line the parser stopped at. At most `MAX_LINES` lines
or items are read; a `LineError::TooLong` entry stands for the rest.
`parse` keeps its own behaviour (all or nothing).

<a id="cc_engine-script-severity"></a>

### enum `Severity`

```rust
pub enum Severity
```

How bad a `Diagnostic` is.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Serialize`

**Variants**

- `Error`

  The step cannot run as written (or the script cannot be read).

- `Warning`

  It runs, but probably not as meant.


<a id="cc_engine-script-diagnostic"></a>

### struct `Diagnostic`

```rust
pub struct Diagnostic
```

A problem `check` found.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Serialize`

**Fields**

- `line: Option<usize>`

  The line, from 1 (`None` for a step of the array format).

- `step: Option<usize>`

  The step, from 1, when the problem is in one.

- `severity: Severity`
- `message: String`

  In the active language.


<a id="cc_engine-script-check"></a>

### fn `check`

```rust
pub fn check(session: &Session, text: &str) -> Vec<Diagnostic>
```

Check a script without running it, in the order of its lines: lines
that are not steps (see `parse_lines`), commands the session does not
have (plugin commands count), `args` that is not an object, keys of a
step that running it ignores (warnings), argument names the command's
schema refuses (when it allows no others) and required arguments left
out, and placeholders that cannot resolve (`$step` that is not an
earlier step of the script or whose `path` is not a JSON pointer,
`$level` other than `"active"`). Values are not checked against the
schema, nor `$step` paths against what the steps will return. Nothing
runs and the document is not touched.

<a id="cc_engine-script-format"></a>

### fn `format`

```rust
pub fn format(text: &str) -> Result<String>
```

A script rewritten with one step per line in the form `to_text`
writes, keeping comments and blank lines where they are and lines that
are not steps as they are. A script in the array format becomes the line
format; one that does not read is refused. The text ends with a newline
when it has any line.

<a id="cc_engine-script-stepper"></a>

### struct `Stepper`

```rust
pub struct Stepper
```

Runs a script step by step (the macro editor's stepping): each step's
placeholders are resolved against the results so far, and each step run
is one undo step that `Stepper::back` undoes again, as long as nothing
else changed the model since.

**Traits:** `Debug`, `Clone`, `Default`

*Some fields are private.*

**Methods**

- `pub fn new(steps: Vec<Step>) -> Self`
- `pub fn steps(&self) -> &[Step]`
- `pub fn position(&self) -> usize`

  How many steps have run (the index of the next one).

- `pub fn results(&self) -> &[Value]`

  The results of the steps run, in order.

- `pub fn into_results(self) -> Vec<Value>`
- `pub fn set_steps(&mut self, steps: Vec<Step>) -> bool`

  Replace the steps, keeping what ran, when the steps that ran are the
  first of `steps` unchanged (an editor's text edited after the
  position); returns whether they were replaced. When they differ,
  nothing changes: the run no longer matches the steps.

- `pub fn is_done(&self) -> bool`

  Whether every step has run.

- `pub fn next(&mut self, session: &mut Session) -> std::result::Result<Value, StepError>`

  Run the next step as one undo step; returns its result. A step that
  fails leaves the position where it is (it may be tried again).

- `pub fn run_to(&mut self, session: &mut Session, count: usize) -> std::result::Result<(), StepError>`

  Run the steps up to `count` steps from the start (at most all of
  them), one at a time, stopping at the first error.

- `pub fn run_squashed(&mut self, session: &mut Session, name: &str) -> std::result::Result<(), StepError>`

  Run the remaining steps as a single undo step named `name`, which
  `Stepper::back` steps back whole. At an error it stops, and the
  steps that ran before it are that one undo step. If one of them
  changed the undo history otherwise (an `undo` command), they stay one
  step each.

- `pub fn back(&mut self, session: &mut Session) -> Result<()>`

  Step back over the last step run (or squashed run): undo its undo
  step, which must still be the top of the undo history, unchanged. A
  step that left nothing to undo (a query) steps back without undoing
  anything. When something else changed the model since (or the step
  changed the undo history otherwise), it refuses and changes nothing.

- `pub fn restart(&mut self, session: &mut Session) -> std::result::Result<usize, (usize, EngineError)>`

  Step back to the start while that is possible: `Ok` with how many
  steps were stepped back, or `Err` with that count and why it stopped
  (`Stepper::position` tells where).


<a id="cc_engine-script-made"></a>

### struct `Made`

```rust
pub(crate) struct Made
```

What a recorded step made: the ids allocated while it ran (ids are shared
by every kind of object, so none of them names an older object) and its
result.

**Traits:** `Debug`, `Clone`

**Fields**

- `ids: std::ops::Range<u64>`
- `result: Value`

<a id="cc_engine-script-link"></a>

### fn `link`

```rust
pub(crate) fn link(steps: &mut [Step], made: &[Option<Made>])
```

Replace the ids that earlier steps created by references to their results
(`made[i]` is what `steps[i]` made). Integers at keys of counts and
indices, and ids no earlier result holds, stay as they are.

<a id="cc_engine-script-mark_level"></a>

### fn `mark_level`

```rust
pub(crate) fn mark_level(v: &mut Value, level: LevelId, name: &str, depth: usize)
```

Replace the references to `level` (by id or name) at `level` keys by the
active level placeholder, so the step plays on the level active then.

<a id="mod-cc_engine-session"></a>

## `cc_engine::session`

<sub>`crates/cc_engine/src/session.rs`</sub>

**Items:** [`Session`](#cc_engine-session-session) · [`REDRAW_DELAY`](#cc_engine-session-redraw_delay) · [`Job`](#cc_engine-session-job) · [`new_project`](#cc_engine-session-new_project) · [`new_project_with`](#cc_engine-session-new_project_with) · [`guard`](#cc_engine-session-guard)

<a id="cc_engine-session-session"></a>

### struct `Session`

```rust
pub struct Session
```

An open project with its derived geometry and drawings, rebuilt lazily
when the document changes.

**Traits:** `Default`

**Fields**

- `doc: Document`
- `driving_globals: bool`

  Whether global parameters are setting what they drive (edits may
  then leave driven values off their parameters for a moment).


*Some fields are private.*

**Methods**

- `pub fn new(doc: Document) -> Self`
- `pub fn open(path: &std::path::Path) -> Result<(Self, usize)>`

  Open a `.ccad` file; returns the session and the number of repairs made.

- `pub fn replace(&mut self, doc: Document)`

  Replace the document (new, open, import), dropping derived data.

- `pub fn project(&self) -> &Project`
- `pub fn replacements(&self) -> u64`

  How many times a command replaced the document (new, open, import):
  a holder of the session that keeps state about the document (the app)
  compares it before and after a command it did not choose.

- `pub fn sync(&mut self) -> bool`

  Rebuild derived geometry if the document changed; returns whether it did.

- `pub fn view_geometry(&mut self, view: ViewId) -> &ModelGeometry`

  Geometry of the model as `view` shows it, in its phase: only the
  elements of that phase join, open walls and bound rooms. The whole
  model's geometry when the phase leaves nothing out.

- `pub fn geom_for(&self, view: ViewId) -> &ModelGeometry`

  `Session::view_geometry` as of the last sync (the GUI calls
  `Session::view_geometry` once a frame per open view first); falls
  back to the whole model's geometry when the phase's is not built.

- `pub fn element_geometry(&mut self, id: cc_core::ElementId) -> &ModelGeometry`

  Geometry of the model in which element `id` stands: the whole
  model's, or, for an element of a design option views do not show by
  default, the main model with that option (cached like a view's).

- `pub fn link_path(&self, l: &cc_core::link::ModelLink) -> std::path::PathBuf`

  The file of link `l`: its path, or, when relative, the path from the
  folder of the document's file (the working folder while unsaved).

- `pub(crate) fn read_link(&mut self, path: &std::path::Path) -> Result<(Arc<Project>, Arc<ModelGeometry>)>`

  Read the model of the file at `path` (a `.ccad` project or an IFC
  file), or take it from what was read while the file is unchanged.

- `pub fn link_error(&self, id: cc_core::LinkId) -> Option<&str>`

  Why link `id` could not be read at the last sync, if it could not.

- `pub fn links_revision(&self) -> u64`

  Counts the reloads of the linked models.

- `pub fn reload_links(&mut self)`

  Read every linked model again from its file, and draw again what shows them.

- `pub fn geom(&self) -> &ModelGeometry`

  Derived geometry as of the last `Session::sync` (callers that keep
  it current, like the GUI once a frame, read it without `&mut`).

- `pub fn geometry(&mut self) -> &ModelGeometry`

  Derived geometry of the current revision.

- `pub fn project_and_geometry(&mut self) -> (&Project, &ModelGeometry)`

  The project with its current geometry.

- `pub fn drawing(&mut self, view: ViewId) -> Option<Rc<Drawing2D>>`

  Drawing of a graphical view, with what is temporarily hidden or
  isolated in it left out (cached per revision).

- `pub fn printed_drawing(&mut self, view: ViewId) -> Option<Rc<Drawing2D>>`

  Drawing of a view as printed: without temporary hiding or isolation,
  and without its underlay unless the view prints it; a turned view
  turned (see `cc_views::view_turn`).

- `pub fn temporary(&self, view: ViewId) -> Option<&cc_core::TemporaryVisibility>`

  What is temporarily hidden or isolated in `view`.

- `pub fn set_temporary(&mut self, view: ViewId, temporary: Option<cc_core::TemporaryVisibility>)`

  Set (or, with `None` or an empty set, reset) what is temporarily
  hidden or isolated in `view`. Not an edit: nothing to undo or save.

- `pub fn set_view_camera(&mut self, view: ViewId, camera: cc_core::CameraState)`

  Keep the camera of 3D view `view` (not undoable). The model's geometry
  stays: only the view's drawing and the sheets showing it are redrawn.

- `pub fn set_view_camera_later(&mut self, view: ViewId, camera: cc_core::CameraState)`

  Keep the camera of 3D view `view` (not undoable), like
  `Session::set_view_camera`, but leave its drawing, and the sheets
  showing it, as they are until the camera has rested for
  `REDRAW_DELAY`: then `Session::poll_redraws` redraws it on
  another thread, and swaps it in when done. Moving the camera again
  (or `Session::hold_redraw`) stops that and waits again. A view not
  drawn yet is drawn when asked for, as usual.

- `pub fn hold_redraw(&mut self, view: ViewId)`

  The camera of 3D view `view` is moving: a redraw waiting for it waits
  `REDRAW_DELAY` again, and one running stops, to start over then.

- `pub fn redrawing(&self, view: ViewId) -> bool`

  Whether 3D view `view`'s drawing waits to be, or is being, redrawn.

- `pub fn poll_redraws(&mut self) -> Option<Duration>`

  Start the redraws whose camera has rested, and take in those done
  (the sheets showing them are composed again). Returns how soon to
  call again and paint (at once when a redraw came in), or `None` when
  no redraw is left.

- `pub fn finish_redraws(&mut self)`

  Redraw at once, when next asked for, what waits to be or is being
  redrawn on another thread (a command that exports or prints needs the
  drawings as they are).

- `pub fn temporary_revision(&self) -> u64`

  Changes whenever any view's temporary visibility changes.

- `pub fn invalidate_drawings(&mut self)`

  Drop cached drawings (after a language change alters their text).

- `pub fn sheet(&mut self, view: ViewId) -> Option<Rc<cc_views::Sheet>>`

  Composition of a sheet in paper millimeters (cached per revision).

- `pub fn schedule(&mut self, view: ViewId) -> Option<Rc<cc_views::Table>>`

  A schedule table of a schedule view, with the project's units: the
  elements its phase and phase filter show (cached per revision).

- `pub fn run<C: crate::Command + serde::Serialize>(&mut self, command: C) -> Result<Value>`

  Run a typed command (the way the GUI calls the engine): it goes
  through `Session::execute` like a command from the CLI or MCP.

- `pub fn run_merged<C: crate::Command + serde::Serialize>(&mut self, key: u64, command: C) -> Result<Value>`

  Run a typed command whose edit merges with the previous one of the
  same `key` into one undo step (a value being dragged); a different
  key, an unmerged edit or `Document::break_merge` starts a new step.

- `pub(crate) fn take_merge_key(&mut self) -> Option<u64>`

  The merge key for the edit being run.

- `pub fn start_recording(&mut self)`

  Start recording the commands that change the model (a macro).

- `pub fn is_recording(&self) -> bool`
- `pub fn stop_recording(&mut self) -> Vec<crate::script::Step>`

  Stop recording; returns the recorded steps (a dragged value counts once,
  with its final value). Ids of objects an earlier step created become
  `{"$step": n}` references and the active level `{"$level": "active"}`
  (see `crate::script`), so the macro plays on any level and project.

- `pub fn set_active_level(&mut self, level: Option<cc_core::LevelId>)`

  Set the level of the view the user works in (`None` outside plans);
  see `Session::active_level`.

- `pub fn level(&self, r: &crate::Ref) -> Result<cc_core::LevelId>`

  A level by id or name (`ccad script level=…`).

- `pub fn active_level(&self) -> Option<cc_core::LevelId>`

  The level of the view the user works in, if it exists: recording
  writes it as the active level placeholder, and scripts play that
  placeholder on it.

- `pub fn undo_to(&mut self, depth: usize)`

  Undo back to undo depth `depth` (cancelling a dialog), dropping what
  was recorded since.

- `pub(crate) fn whole<R>(&mut self, name: &str, f: impl FnOnce(&mut Session) -> Result<R>) -> Result<R>`

  Run `f`, the commands of one job, as one undo step named `name`: all
  of it or nothing. When it fails, what it changed is taken back and
  cannot be redone, with the settings that edit commands change outside
  the undo history (the active design option, the phase new elements go
  into, the elements hidden for a while).

- `pub fn set_extension(&mut self, extension: Option<Box<dyn crate::Extension>>) -> Option<Box<dyn crate::Extension>>`

  Set the source of commands beyond the built-in catalog (plugins), or
  remove it with `None`; returns the one it replaces. A new extension
  hears `project_opened` for the project the session holds (so plugins
  set on an open project can start), unless a command is running.

- `pub fn with_event_scope<R>(&mut self, event: &crate::Event, plugin: &str, name: &str, f: impl FnOnce(&mut Session) -> R) -> R`

  Run `f`, the handlers of the plugin `plugin` (named `name` for the
  user) for `event`, in its scope: queries, plus `plugin_data_set` for
  its own id (only queries after `undo` and `redo`, whose edits would
  clear the redo history and come back on every undo), and no files.
  What they change after an edit command (`model_changed`) joins that
  command's undo step, so one undo takes back both and a dragged value
  stays one merged step; after other events (or a command that left no
  step of its own) it becomes one undo step of its own, named after the
  plugin (`tx-plugin-event`). Nothing when they change nothing.

- `pub fn set_extension_quietly(&mut self, extension: Option<Box<dyn crate::Extension>>) -> Option<Box<dyn crate::Extension>>`

  `Session::set_extension` without `project_opened`: moving the loaded
  plugins to a session whose project the user did not open (the app's
  blank document after closing a project).

- `pub fn extension(&self) -> Option<&dyn crate::Extension>`
- `pub fn take_extension_messages(&mut self) -> Vec<String>`

  The extension's messages for the user since the last call.

- `pub fn called_by_command(&self) -> bool`

  Whether the command running was called by another command (a plugin
  command), not by the user.

- `pub fn is_nested(&self) -> bool`

  Whether a command is running (a plugin command running others).

- `pub fn files_allowed(&self) -> bool`

  Whether the commands running may read and write any file: true unless
  a caller with less access (a plugin without the `files` permission, a
  graph run without `allow_files`) runs them.

- `pub fn file_access(&self) -> &crate::FileAccess`

  The files the commands running may read and write.

- `pub fn with_files<R>(&mut self, access: crate::FileAccess, f: impl FnOnce(&mut Session) -> R) -> R`

  Run `f` with file access narrowed to `access` (it is never widened: a
  caller without files cannot give them to what it runs). The access is
  restored however `f` ends.

- `pub fn with_plugin_scope<R>(&mut self, scope: crate::PluginScope, f: impl FnOnce(&mut Session) -> R) -> R`

  Run `f` (a plugin command) in `scope`: every command executed during
  it, also by graphs, scripts or macros it starts, may touch only the
  plugin's own data, may not replace the document, move in its history
  or change the language, may edit only when `scope.edits`, and works
  with the files `scope.files` allows. Scopes nest (each one holds) and
  are restored however `f` ends.

- `pub fn plugin_scope(&self) -> Option<&crate::PluginScope>`

  The scope of the plugin command running (the innermost), if any.

- `pub fn require_read(&self, param: &str, path: &std::path::Path) -> Result<()>`

  Refuse reading the file `path` given to a command (in its parameter
  `param`) when the commands running may not read it.

- `pub fn require_write(&self, param: &str, path: &std::path::Path) -> Result<()>`

  Refuse writing the file `path` given to a command (in its parameter
  `param`) when the commands running may not write it.

- `pub fn commands(&self) -> Vec<crate::CommandInfo>`

  Every command this session runs: the built-in catalog, then the
  extension's commands.

- `pub fn describe(&self, name: &str) -> Option<crate::CommandInfo>`

  The catalog entry of one command, built-in or from the extension.

- `pub fn kind_of(&self, name: &str) -> Option<crate::CommandKind>`

  The kind of a command, built-in or from the extension.

- `pub fn execute(&mut self, name: &str, args: Value) -> Result<Value>`

  Run the command `name` with JSON `args`. A panic inside the command
  becomes an internal error and the document is kept. Commands of the
  extension (names with `__`) are one undo step however many commands
  they run, and leave nothing behind when they fail. A top-level
  command fires the extension's events (see `crate::extension`).
  A plugin command that waits for an external program is waited for
  when the session is blocking (the default) or the command was run by
  another command; otherwise it is left pending and this returns
  `ErrorCode::Pending`: `Session::poll_job` goes on with it, and
  meanwhile only queries run.

- `pub fn set_blocking(&mut self, blocking: bool)`

  Wait for plugin commands that wait for an external program (`true`,
  the default: the command line, scripts, MCP), or leave them pending
  (`false`: the app, which calls `Session::poll_job` every frame).
  Commands run by other commands (graphs, scripts) and the steps of
  `crate::script` are always waited for.

- `pub fn is_blocking(&self) -> bool`

  Whether `Session::execute` waits for plugin commands that wait.

- `pub fn with_blocking<R>(&mut self, blocking: bool, f: impl FnOnce(&mut Session) -> R) -> R`

  Run `f` with `Session::set_blocking` set to `blocking`, then put the
  previous mode back (also when `f` panics).

- `pub fn set_stop_flag(&mut self, flag: Arc<AtomicBool>)`

  Let another thread ask the commands of this session to stop: a long
  command that can stop (`rvt_import`) checks the flag while it runs and
  fails as `ErrorCode::Cancelled` once it is set. The app sets it when
  the user cancels a job running on a worker thread.

- `pub fn stop_requested(&self) -> bool`

  Whether the running command was asked to stop (`Session::set_stop_flag`).

- `pub fn has_job(&self) -> bool`

  Whether a plugin command is waiting (see `Session::poll_job`).

- `pub fn job(&self) -> Option<Job>`

  The plugin command waiting, if any: its name, what the plugin says it
  waits for, and the time since it started.

- `pub fn poll_job(&mut self) -> Option<Result<Value>>`

  Go on with the plugin command waiting, without waiting: `None` while
  it still waits (or when none does); its result once it ended, finished
  like any command (one undo step, undone when it failed, its events
  fired).

- `pub fn wait_job(&mut self) -> Option<Result<Value>>`

  Wait for the plugin command waiting to end; its result (`None` when
  none waits).

- `pub fn cancel_job(&mut self) -> Option<Result<Value>>`

  Cancel the plugin command waiting: what it waits for is stopped and
  the command fails (`ErrorCode::Cancelled`), leaving nothing behind.
  `None` when none waits.


<a id="cc_engine-session-redraw_delay"></a>

### const `REDRAW_DELAY`

```rust
pub const REDRAW_DELAY: Duration
```

How long a 3D view's camera rests before its drawing is redrawn (see
`Session::set_view_camera_later`).

<a id="cc_engine-session-job"></a>

### struct `Job`

```rust
pub struct Job
```

A plugin command left waiting (see `Session::job`).

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`

**Fields**

- `command: String`

  The command's full name (`<plugin>__<name>`).

- `info: crate::JobInfo`

  What the plugin says it waits for.

- `elapsed: Duration`

  Time since the command started.


<a id="cc_engine-session-new_project"></a>

### fn `new_project`

```rust
pub fn new_project() -> Project
```

<a id="cc_engine-session-new_project_with"></a>

### fn `new_project_with`

```rust
pub fn new_project_with(system: cc_core::MeasurementSystem) -> Project
```

A new project from the template of `system`, named in the active language.

<a id="cc_engine-session-guard"></a>

### fn `guard`

```rust
pub(crate) fn guard<T>(f: impl FnOnce() -> T) -> Result<T>
```

Last-resort guard: a panic becomes an internal error.

<a id="mod-cc_engine-skp"></a>

## `cc_engine::skp`

<sub>`crates/cc_engine/src/skp.rs`</sub>

SketchUp (.skp) models as component types: the geometry of each placed
component or group becomes a type of fixed mesh pieces (one per
material), placed by an element at the instance's position and plan
rotation. Whatever else the instance's transform holds (tilt, scale,
mirror) is baked into the type, so placements that differ only by a
move or a plan rotation share one type.

**Items:** [`MAX_FACES`](#cc_engine-skp-max_faces) · [`SkpType`](#cc_engine-skp-skptype) · [`SkpPlacement`](#cc_engine-skp-skpplacement) · [`Converted`](#cc_engine-skp-converted) · [`SkpError`](#cc_engine-skp-skperror) · [`MeshBuild`](#cc_engine-skp-meshbuild) · [`mesh_definition`](#cc_engine-skp-mesh_definition) · [`convert`](#cc_engine-skp-convert) · [`convert_single`](#cc_engine-skp-convert_single)

<a id="cc_engine-skp-max_faces"></a>

### const `MAX_FACES`

```rust
pub const MAX_FACES: usize
```

Faces written over the whole import.

<a id="cc_engine-skp-skptype"></a>

### struct `SkpType`

```rust
pub struct SkpType
```

A component type to add: its name and definition.

**Traits:** `Debug`, `Clone`

**Fields**

- `name: String`
- `def: ComponentDef`

<a id="cc_engine-skp-skpplacement"></a>

### struct `SkpPlacement`

```rust
pub struct SkpPlacement
```

An element placing `types[ty]`, in meters and degrees, before the
import's own move and rotation.

**Traits:** `Debug`, `Clone`, `Copy`

**Fields**

- `ty: usize`
- `position: DVec2`
- `z: f64`
- `rotation_deg: f64`

<a id="cc_engine-skp-converted"></a>

### struct `Converted`

```rust
pub struct Converted
```

What a file becomes: types, placements and the materials they use.

**Traits:** `Debug`, `Clone`, `Default`

**Fields**

- `types: Vec<SkpType>`
- `placements: Vec<SkpPlacement>`
- `materials: Vec<crate::import_material::ImportedMaterial>`

  Materials the pieces use (keyed by index).

- `hidden: usize`

  Hidden instances and faces (or on hidden layers) left out.

- `faces: usize`

<a id="cc_engine-skp-skperror"></a>

### enum `SkpError`

```rust
pub enum SkpError
```

**Traits:** `Debug`

**Variants**

- `TooLarge`

  More faces than `MAX_FACES`, or more types than the import makes.


<a id="cc_engine-skp-meshbuild"></a>

### struct `MeshBuild`

```rust
pub(crate) struct MeshBuild
```

Faces of one piece, with vertices shared by position.

**Traits:** `Default`

*Some fields are private.*

**Methods**

- `pub(crate) fn add(&mut self, face: &[DVec3])`

<a id="cc_engine-skp-mesh_definition"></a>

### fn `mesh_definition`

```rust
pub(crate) fn mesh_definition(name: &str, pieces: BTreeMap<Option<usize>, MeshBuild>, materials: &[crate::import_material::ImportedMaterial]) -> Option<ComponentDef>
```

A component definition of fixed mesh pieces, one per entry of `pieces`
(keyed by the index in `materials`; `None` takes no material and is
named `name`); none when nothing was drawn.

<a id="cc_engine-skp-convert"></a>

### fn `convert`

```rust
pub fn convert(model: &SkpModel, loose_name: &str) -> Result<Converted, SkpError>
```

Every placed component and group of `model` as an element of a
component type; the root's loose faces make one more type, `loose_name`.

<a id="cc_engine-skp-convert_single"></a>

### fn `convert_single`

```rust
pub fn convert_single(model: &SkpModel, name: &str) -> Result<Converted, SkpError>
```

The whole of `model` as one component type named `name`.

<a id="mod-cc_engine-step"></a>

## `cc_engine::step`

<sub>`crates/cc_engine/src/step/mod.rs`</sub>

STEP files (ISO 10303-21, the AP203, AP214 and AP242 shapes of
mechanical CAD) as one component type: the solids and surface models of
the file's shape representations, placed as its assembly structure says,
are tessellated within a chord tolerance and scaled from the file's
length unit to meters, one mesh piece per surface color. Pipe ports are
found on the way: the circular holes in flat faces that open into a
cylindrical bore (see `Port`).

**Items:** [`MAX_BYTES`](#cc_engine-step-max_bytes) · [`Port`](#cc_engine-step-port) · [`StepModel`](#cc_engine-step-stepmodel) · [`StepError`](#cc_engine-step-steperror) · [`convert`](#cc_engine-step-convert)

<a id="cc_engine-step-max_bytes"></a>

### const `MAX_BYTES`

```rust
pub const MAX_BYTES: u64
```

Largest file read.

<a id="cc_engine-step-port"></a>

### struct `Port`

```rust
pub struct Port
```

A pipe port of the part: the center of a circular hole in a flat face
that opens into a cylindrical bore of the same diameter, the face's
outward normal, and the bore's diameter, in meters.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `center: DVec3`
- `normal: DVec3`
- `diameter: f64`

<a id="cc_engine-step-stepmodel"></a>

### struct `StepModel`

```rust
pub struct StepModel
```

What a STEP file becomes: one component type (in `converted`) and the
ports found on it.

**Traits:** `Debug`

**Fields**

- `converted: Converted`
- `ports: Vec<Port>`
- `solids: usize`

  Solids and surface models tessellated (each placement counts).

- `skipped: usize`

  Faces left out: surfaces not read (offsets) or loops that could not be laid out.

- `unit: f64`

  Meters per unit of length of the file.


<a id="cc_engine-step-steperror"></a>

### enum `StepError`

```rust
pub enum StepError
```

**Traits:** `Debug`, `Clone`, `PartialEq`

**Variants**

- `Invalid(String)`

  Not a STEP file, or one that does not parse: the reason.

- `TooLarge`

  More triangles or placements than an import makes.


<a id="cc_engine-step-convert"></a>

### fn `convert`

```rust
pub fn convert(text: &str, name: &str, tolerance: f64) -> Result<StepModel, StepError>
```

Convert STEP text to one component type named `name`, its triangles
within `tolerance` meters of the surfaces, its origin the file's.

<a id="mod-cc_engine-step-geom"></a>

## `cc_engine::step::geom`

<sub>`crates/cc_engine/src/step/geom.rs`</sub>

The curves and surfaces of STEP boundary representations, in the file's
length unit: evaluation, the parameter of a point on them and how finely
to sample them for a chord tolerance.

**Items:** [`MAX_CONTROL`](#cc_engine-step-geom-max_control) · [`Frame`](#cc_engine-step-geom-frame) · [`angle_step`](#cc_engine-step-geom-angle_step) · [`Spline`](#cc_engine-step-geom-spline) · [`Curve`](#cc_engine-step-geom-curve) · [`SplineSurface`](#cc_engine-step-geom-splinesurface) · [`Surface`](#cc_engine-step-geom-surface) · [`Projected`](#cc_engine-step-geom-projected)

<a id="cc_engine-step-geom-max_control"></a>

### const `MAX_CONTROL`

```rust
pub const MAX_CONTROL: usize
```

Most control points of a curve, and rows or columns of a surface.

<a id="cc_engine-step-geom-frame"></a>

### struct `Frame`

```rust
pub struct Frame
```

A right-handed frame: origin and unit axes.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `o: DVec3`
- `x: DVec3`
- `y: DVec3`
- `z: DVec3`

**Methods**

- `pub const IDENTITY: Frame`
- `pub fn new(o: DVec3, axis: DVec3, reference: DVec3) -> Frame`

  The frame at `o` with `z` along `axis` and `x` towards `reference` (made perpendicular).

- `pub fn point(&self, l: DVec3) -> DVec3`
- `pub fn local(&self, p: DVec3) -> DVec3`

<a id="cc_engine-step-geom-angle_step"></a>

### fn `angle_step`

```rust
pub fn angle_step(radius: f64, tol: f64) -> f64
```

The angle step that keeps a circle of `radius` within `tol` of its chords.

<a id="cc_engine-step-geom-spline"></a>

### struct `Spline`

```rust
pub struct Spline
```

A non-uniform rational B-spline: control points, their weights (none
when all are 1) and the full knot vector.

**Traits:** `Debug`, `Clone`

**Fields**

- `degree: usize`
- `points: Vec<DVec3>`
- `weights: Option<Vec<f64>>`
- `knots: Vec<f64>`
- `closed: bool`

**Methods**

- `pub fn new(degree: usize, points: Vec<DVec3>, weights: Option<Vec<f64>>, mults: &[usize], knots: &[f64], closed: bool) -> Option<Spline>`

  The spline, if its sizes agree and its numbers are finite.

- `pub fn domain(&self) -> (f64, f64)`
- `pub fn eval(&self, t: f64) -> DVec3`
- `pub fn breaks(&self) -> Vec<f64>`

  The knots inside the domain, the ends included, without repeats.


<a id="cc_engine-step-geom-curve"></a>

### enum `Curve`

```rust
pub enum Curve
```

A curve of an edge or of a swept surface.

**Traits:** `Debug`, `Clone`

**Variants**

- `Line { o: DVec3, d: DVec3, }`

  Through `o` along the unit `d`; the parameter is the distance.

- `Circle { f: Frame, r: f64, }`
- `Ellipse { f: Frame, a: f64, b: f64, }`
- `Spline(Spline)`
- `Polyline(Vec<DVec3>)`

  The parameter runs from 0 at the first point to `len - 1` at the last.


**Methods**

- `pub fn eval(&self, t: f64) -> DVec3`
- `pub fn period(&self) -> Option<f64>`

  The period of a closed curve.

- `pub fn domain(&self) -> Option<(f64, f64)>`

  The parameter range (lines: none).

- `pub fn param(&self, p: DVec3) -> f64`

  The parameter of the point of the curve closest to `p`.

- `pub fn closest(&self, cost: impl Fn(DVec3) -> f64) -> f64`

  The parameter where `cost` of the curve's point is least: the best
  of samples, then refined around it.

- `pub fn sample_params(&self, t0: f64, t1: f64, tol: f64) -> Vec<f64>`

  Parameters from `t0` to `t1` (both included) close enough together
  for chords within `tol` (0: a fixed fine sampling).


<a id="cc_engine-step-geom-splinesurface"></a>

### struct `SplineSurface`

```rust
pub struct SplineSurface
```

A B-spline surface: rows of control points along u, each along v.

**Traits:** `Debug`, `Clone`

**Fields**

- `du: usize`
- `dv: usize`
- `points: Vec<Vec<DVec3>>`
- `weights: Option<Vec<Vec<f64>>>`
- `ku: Vec<f64>`
- `kv: Vec<f64>`
- `closed_u: bool`
- `closed_v: bool`

**Methods**

- `pub fn new((du, dv): (usize, usize), points: Vec<Vec<DVec3>>, weights: Option<Vec<Vec<f64>>>, (mu, mv): (&[usize], &[usize]), (ku, kv): (&[f64], &[f64]), (closed_u, closed_v): (bool, bool)) -> Option<SplineSurface>`
- `pub fn domain(&self) -> ((f64, f64), (f64, f64))`
- `pub fn eval(&self, u: f64, v: f64) -> DVec3`
- `pub fn breaks_u(&self) -> Vec<f64>`
- `pub fn breaks_v(&self) -> Vec<f64>`

<a id="cc_engine-step-geom-surface"></a>

### enum `Surface`

```rust
pub enum Surface
```

The surface of a face.

**Traits:** `Debug`, `Clone`

**Variants**

- `Plane(Frame)`
- `Cylinder(Frame, f64)`

  Radius about the frame's z; u the angle, v the height.

- `Cone(Frame, f64, f64)`

  Radius at v = 0 and the tangent of the half angle.

- `Sphere(Frame, f64)`

  u the longitude, v the latitude.

- `Torus(Frame, f64, f64)`

  Major and minor radius; u about z, v about the tube.

- `Revolution(Frame, Curve)`

  `curve` turned about the frame's z by u; v the curve's parameter.

- `Extrusion(Curve, DVec3)`

  `curve` (parameter u) moved along the unit `dir` by v.

- `Spline(Box<SplineSurface>)`

**Methods**

- `pub fn eval(&self, u: f64, v: f64) -> DVec3`
- `pub fn project(&self, p: DVec3) -> Projected`

  The parameters of the point of the surface closest to `p` (for
  points on it; analytic surfaces read them off directly).

- `pub fn periods(&self) -> (Option<f64>, Option<f64>)`

  The periods of the parameters (u, v) that wrap around.

- `pub fn v_ends(&self) -> Option<(f64, f64)>`

  The range of v up to where the surface closes in a point (a
  cone's apex, a sphere's poles), for faces bounded by one loop around it.

- `pub fn normal(&self, u: f64, v: f64) -> DVec3`

  The surface's unit normal at (u, v), by its parametrization (zero where it has none).

- `pub fn steps(&self, tol: f64, reach: f64, size: (f64, f64), at: (f64, f64)) -> (f64, f64)`

  Parameter steps between the points inside a face that keep its
  triangles within `tol`, for a face whose parameters span `size` and
  whose points lie at most `reach` from the axis.


<a id="cc_engine-step-geom-projected"></a>

### struct `Projected`

```rust
pub struct Projected
```

Where a point projects on a surface: its parameters, and whether the
surface's first parameter is undefined there (a cone's apex, a pole).

**Traits:** `Debug`, `Clone`, `Copy`

**Fields**

- `u: f64`
- `v: f64`
- `singular: bool`

<a id="mod-cc_engine-step-tess"></a>

## `cc_engine::step::tess`

<sub>`crates/cc_engine/src/step/tess.rs`</sub>

Triangles of one face of a boundary representation: its bounding loops
are found in the parameters of its surface, closed where they wrap
around a periodic surface, and triangulated there (constrained
Delaunay) with points inside on a grid fine enough for the tolerance;
each triangle then faces the way the face does.

**Items:** [`Loop`](#cc_engine-step-tess-loop) · [`fitted_plane`](#cc_engine-step-tess-fitted_plane) · [`face`](#cc_engine-step-tess-face)

<a id="cc_engine-step-tess-loop"></a>

### struct `Loop`

```rust
pub struct Loop
```

A bounding loop of a face: its points in order (the last joins the first).

**Fields**

- `points: Vec<DVec3>`
- `forward: bool`

  The bound runs the way its edges do (FACE_BOUND's orientation).


<a id="cc_engine-step-tess-fitted_plane"></a>

### fn `fitted_plane`

```rust
pub fn fitted_plane(points: &[DVec3]) -> Option<Surface>
```

A plane through a loop (Newell's method), for faces without a surface.

<a id="cc_engine-step-tess-face"></a>

### fn `face`

```rust
pub fn face(surface: &Surface, loops: &[Loop], sense: bool, tol: f64) -> Option<Vec<[DVec3; 3]>>
```

The triangles of a face on `surface`, bounded by `loops`, facing along
the surface's normal (against it when `sense` is false), within `tol`
of the surface; none when the loops cannot be laid out on it.

{% endraw %}
