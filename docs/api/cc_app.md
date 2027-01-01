# `cc_app` API

{% raw %}
[← API reference](index.md) · Generated from the source by `cargo run -p api_doc`; edit the doc comments, not this page.

ConstructCraft — open source BIM authoring.

## Modules

| Module | Items | Summary |
|---|---|---|
| [`cc_app`](#mod-cc_app) | 0 | ConstructCraft — open source BIM authoring. |
| [`cc_app::actions`](#mod-cc_app-actions) | 93 | Document-level commands shared by the ribbon, browser and shortcuts. |
| [`cc_app::app`](#mod-cc_app-app) | 7 | Top-level eframe application: layout, dock and keyboard shortcuts. |
| [`cc_app::area_ui`](#mod-cc_app-area_ui) | 9 | Area plans in the application: the Area Plan command, the Area Boundary and Area tools (they work in the scheme of the active area plan), and the properties of areas and their lines. |
| [`cc_app::backstage`](#mod-cc_app-backstage) | 3 | The File tab as a page over the window (a backstage): the project commands down the left, and the recent projects or the export formats on the right. |
| [`cc_app::bracing_ui`](#mod-cc_app-bracing_ui) | 5 | Bracing in the app: the Bracing command (the bay between two selected columns, else the two-click tool), the tool's options bar and the properties of a selected bracing (every parameter through `element_set`, which regenerates its braces in the same undo step). |
| [`cc_app::browser`](#mod-cc_app-browser) | 5 | Project Browser: the tree of views, schedules and sheets, grouped as the project's browser organization says (`cc_core::browser`): by view type alone, or by the criteria of the scheme in use; then the project's groups of elements, by name (see `crate::group_ui`). |
| [`cc_app::browser_org_dialog`](#mod-cc_app-browser_org_dialog) | 3 | The Browser Organization dialog (*View → Browser Organization*, also in the menu of the project browser's groups): the schemes that group the browser's views. |
| [`cc_app::cad_ui`](#mod-cc_app-cad_ui) | 10 | Imported CAD drawings in the app: the Import CAD and Import Image commands (file dialog or files dropped on the window), and their properties and layers, and Explode. |
| [`cc_app::callout_ui`](#mod-cc_app-callout_ui) | 6 | Callouts in the app: the Callout tool draws a rectangle in a plan, ceiling plan, section or elevation and makes a detail view of that region (`callout_create`); the Select tool picks a callout's mark, moves it and resizes it by its corners (the detail view's crop, `view_set`) and opens its view on a double-click; the view's properties show the callout's parent and open the view. |
| [`cc_app::canvas`](#mod-cc_app-canvas) | 8 | 2D view canvas: plans, ceilings, elevations, sections, legends and drafting views. |
| [`cc_app::clash_ui`](#mod-cc_app-clash_ui) | 4 | Clash detection in the application: the Clash Detection dialog (*Insert → Coordination*). |
| [`cc_app::clipboard`](#mod-cc_app-clipboard) | 9 | Clipboard: cut, copy and paste of elements within the open project, and match type (pick an element, then click others to give them its type). |
| [`cc_app::commands`](#mod-cc_app-commands) | 8 | Interface commands: every ribbon, quick access and palette entry is a `UiCommand`, so its label, shortcut, description, the engine command it runs and whether it is available now (and why not) are defined once and read by every place that shows it. |
| [`cc_app::component_env`](#mod-cc_app-component_env) | 34 | The component modeling environment: a workspace of its own where one component is shaped. |
| [`cc_app::component_sketch`](#mod-cc_app-component_sketch) | 14 | Sketching pieces in the component modeling environment. |
| [`cc_app::connection_ui`](#mod-cc_app-connection_ui) | 3 | Connections in the app: the Structure tab's *Connections* buttons, which run `connections_create` on the selected members (else the active level's), and the rows of a selected connection, whose sizes change through `element_set`. |
| [`cc_app::context_menu`](#mod-cc_app-context_menu) | 4 | The right-click menu over a 2D or 3D view (Select tool): the commands for the selection, its category's commands (the same list as the Modify tab's highlighted groups, `commands::contextual`), or, with nothing selected, the view's. |
| [`cc_app::crafthouse`](#mod-cc_app-crafthouse) | 5 | 3D CraftHouse in the Component Library: the open library of components published at <https://3dcrafthouse.constructcraft.net>, browsed from its catalog and downloaded one component at a time into the app's data folder, from where the engine loads it like any component file. |
| [`cc_app::crop3d`](#mod-cc_app-crop3d) | 3 | The crop region of a 3D view on screen: the crop goes with the camera (see `cc_core::View::drawn_crop`), so it is a rectangle about the screen's center, as large as it is on the model at the camera's target. |
| [`cc_app::crop_ui`](#mod-cc_app-crop_ui) | 10 | The crop region in the app: the Graphics rows of a view's properties switch Clip to Crop (the crop clips the model), Show Crop Outline (its boundary shows in the view) and Annotation Margin (with its offsets on paper), and whether the boundary is printed; the view bar has the first two as toggles. |
| [`cc_app::curtain_ui`](#mod-cc_app-curtain_ui) | 10 | Curtain walls in the app: the Curtain Grid tool (add and remove grid lines, merge cells across a segment, swap panels by clicking a curtain wall in a plan, elevation or section), its options bar, the grid rows of the properties palette and the curtain sections of the Type Properties dialog. |
| [`cc_app::design_options_ui`](#mod-cc_app-design_options_ui) | 8 | Design options in the application: the Design Options dialog (sets, their options and primary option, accepting the primary), the menu of the option being edited, and the option rows of view, template and element properties. |
| [`cc_app::detail_component_ui`](#mod-cc_app-detail_component_ui) | 6 | Detail components in the app: the Detail Component tool (Annotate tab), which places a type in the active 2D view with the rotation, scale and mirror of its options (`detail_component_place`); *Create Detail Component*, which makes a type from the selected detail lines, regions, texts and detail components of the view and puts it in their place (`detail_component_create`); and the rows of a placed one in the properties palette. |
| [`cc_app::detail_ui`](#mod-cc_app-detail_ui) | 19 | Detail lines in the app: the *Detail Line* tool (Annotate tab), whose *Modify \| Place Detail Line* tab picks the shape (lines, rectangles, polygons, circles, ellipses, arcs, splines) and the line style, with chaining and polygon sides in the options bar; the grips of selected detail lines (ends, centers, an arc's middle, axis points), their properties, and their previews in the Split and Offset tools. |
| [`cc_app::dialog`](#mod-cc_app-dialog) | 9 | Standard dialog frame shared by every modal window: a header with the title and a close button, a padded body (with an icon for alerts) and a footer with the buttons. |
| [`cc_app::dialog::session`](#mod-cc_app-dialog-session) | 3 | Edits made while a data dialog is open can be cancelled as a whole: the dialog remembers the undo depth when it opens and undoes back to it. |
| [`cc_app::dialogs`](#mod-cc_app-dialogs) | 6 | Application dialogs, all built on `crate::dialog::Dialog`. |
| [`cc_app::dim_edit`](#mod-cc_app-dim_edit) | 15 | Editing measured values in place. |
| [`cc_app::dim_type_ui`](#mod-cc_app-dim_type_ui) | 6 | The Type Properties rows of a dimension type (the marks, witness and dimension lines and pens, and the text) and of a text type (its size, leader symbol and color). |
| [`cc_app::drawing_fonts`](#mod-cc_app-drawing_fonts) | 5 | The fonts the types of the project choose for drawing text: loaded into egui the first time one is painted, and the rows that choose them. |
| [`cc_app::engine_edit`](#mod-cc_app-engine_edit) | 12 | Property edits through the engine. |
| [`cc_app::fill_patterns_dialog`](#mod-cc_app-fill_patterns_dialog) | 9 | The Fill Patterns dialog (*Manage → Fill Patterns*, also opened from the material browser and a filled region type's fill): the built-in patterns, read only, and the project's own with a drawn swatch each; the selected one's name, description, kind (drafting or model), scale and line families, edited in place over a live preview. |
| [`cc_app::finish_manager`](#mod-cc_app-finish_manager) | 4 | The Finish Manager (*Manage → Project → Room Finishes*): the project's finish definitions and schemes. |
| [`cc_app::finish_palette`](#mod-cc_app-finish_palette) | 1 | The room properties palette's Finishes section: a Scheme row and the four built-in surface rows (Floor, Wall, Ceiling, Base). |
| [`cc_app::finish_picker`](#mod-cc_app-finish_picker) | 9 | The searchable finish picker shared by the room properties palette and the finish cells of room schedules: a combo box with a search field over a scrolled list, and entries that clear the assignment above its options. |
| [`cc_app::gestures`](#mod-cc_app-gestures) | 3 | Scroll and pinch gestures over the views (issue #174). |
| [`cc_app::global_params_ui`](#mod-cc_app-global_params_ui) | 3 | The Global Parameters dialog (*Manage → Project → Global Parameters*): the project's named values, their formulas, and what each drives (a numeric field of the selected elements, a level's elevation, the value of selected dimensions). |
| [`cc_app::gltf_export_ui`](#mod-cc_app-gltf_export_ui) | 2 | Export glTF (*File → Export → glTF…*): after the file is picked, a dialog asks whether to compress the meshes with Draco, then `gltf_export` writes the active 3D view (or the first). |
| [`cc_app::gpu`](#mod-cc_app-gpu) | 11 | Graphics start-up: which wgpu backends the window tries, in what order, and what its device asks of the adapter. |
| [`cc_app::graph_ui`](#mod-cc_app-graph_ui) | 6 | Visual programming: the graph editor, a panel under the views. |
| [`cc_app::graphics_dialog`](#mod-cc_app-graphics_dialog) | 19 | View graphics dialogs: Visibility/Graphics of a view or view template (categories and filters), graphic overrides of selected elements, the view filter editor and the view template manager. |
| [`cc_app::grid_frame_ui`](#mod-cc_app-grid_frame_ui) | 4 | *Structure → Grid Frame*: the levels, the types (of the tab's material) and optional secondary beams for `grid_frame_create`. |
| [`cc_app::group_ui`](#mod-cc_app-group_ui) | 27 | Groups in the app (issue #568): the group commands act on the group being edited, else on the one group the selection touches (`target`). |
| [`cc_app::home`](#mod-cc_app-home) | 4 | Home screen: open or create a project, recent projects, components and samples. |
| [`cc_app::i18n`](#mod-cc_app-i18n) | 1 | Localization lives in the engine (`cc_engine::i18n`), so the GUI, the command line and the MCP server name things alike; this module re-exports it and defines the app's `t!` macro. |
| [`cc_app::icons`](#mod-cc_app-icons) | 6 | Interface icons: SVG drawings in `assets/icons/ui` (24 x 24 grid, white strokes and fills), rasterized with resvg at the exact pixel size they are shown at and tinted with theme colors: strokes in one tone, soft fills in a second (see `Tones`), and an optional `Badge` marks what kind of action a command is. |
| [`cc_app::interact`](#mod-cc_app-interact) | 4 | The Interact tool: a click on a placed component runs its default action (the engine's `component_interact`), so a door swings, a drawer slides or a light turns on where it stands, in a 2D view or a 3D view, without its properties being edited. |
| [`cc_app::interior_ui`](#mod-cc_app-interior_ui) | 9 | Interior elevations in the app (see `cc_core::interior`): the *Interior Elevation* tool (View tab), which places a marker with its views in the space clicked in a floor plan, four directions or a view per wall as the options bar says; *Interior Elevations* for the selected rooms (their Modify tab and right-click menu); the marker's properties (its mode, a checkbox per side or wall, its turn or distances, its labels and arrows, its room); a view's *Automatic extents* and *Cut surroundings*, and its crop region resized by its sides in the view (which turns the automatic extents off); and a double click on a marker's arrow, which opens its view. |
| [`cc_app::jobs`](#mod-cc_app-jobs) | 11 | Long commands (opening a project, importing IFC, DWG/DXF, SketchUp, pictures, component files) run on a worker thread over a copy of the document, while a modal dialog shows what is being read and for how long. |
| [`cc_app::key_sequence`](#mod-cc_app-key_sequence) | 7 | The keys typed in a view for a command (issue #715): one to three letters or digits in a row, or Shift with one of them. |
| [`cc_app::level_head_ui`](#mod-cc_app-level_head_ui) | 6 | Levels in elevations and sections on the canvas (issue #453): a level's head is dragged up or down off its line with an elbow, so the heads of levels close together do not overlap (dropped near the line it goes back onto it); the elbow's kink is dragged along the line; dragged sideways, the head stretches the line's end, and the ends of the levels aligned with it above and below go along (Shift drags the one end alone). |
| [`cc_app::level_mark_ui`](#mod-cc_app-level_mark_ui) | 4 | Level marks in the app: the tool that places them in plans, elevations and sections (through `level_mark_create`), their rows in the properties palette and the rows of their type. |
| [`cc_app::library`](#mod-cc_app-library) | 6 | Component library: browse the component files (`.ccomp`) of the folders the user adds (such as a copy of the ConstructCraft Components library), search them, see a component's types, parameters, connectors and plan, load it into the project, and save the project's components into a library folder. |
| [`cc_app::line_styles_dialog`](#mod-cc_app-line_styles_dialog) | 3 | The Line Styles dialog (*Annotate → Line Styles*): the built-in line styles, read only, and the project's own, whose name, weight, color and dash pattern are edited in place; *New* adds one and *Delete* removes the selected one (what uses it moves to the thin style). |
| [`cc_app::links_ui`](#mod-cc_app-links_ui) | 4 | Linked models in the application: the Linked Models dialog (*Insert → Coordination*): the project's links with their file and whether it was read, where each is placed (offset and rotation), and whether it is shown and halftone; links added from a file, removed, and read again. |
| [`cc_app::live_link`](#mod-cc_app-live_link) | 3 | The app's end of the live link (`cc_engine::live`): while the preference is on, the app listens for `ccad mcp` (an AI agent's MCP server) and runs the commands it sends in the open project, between frames, so the user sees each change as it is made. |
| [`cc_app::lps_cabling_ui`](#mod-cc_app-lps_cabling_ui) | 4 | Lightning protection and structured cabling in the app: the tools that place air terminals, earth electrodes, racks and data outlets (their built-in types made on first use by `device_type_create`), the earth ring around the walls, the coverage check (`lps_check`) and the cabling per rack (`cabling_list`). |
| [`cc_app::macro_ui`](#mod-cc_app-macro_ui) | 10 | The macro editor: a panel under the views (like the graph editor, and never at the same time) where a macro is written, checked and run step by step, so each step's change is seen in the views above. |
| [`cc_app::material_browser`](#mod-cc_app-material_browser) | 4 | Material browser: the project's materials in a searchable list and the selected one's identity, graphics, appearance and physical properties in tabs. |
| [`cc_app::material_library_dialog`](#mod-cc_app-material_library_dialog) | 3 | Material Libraries (*Libraries…* in the Material Browser): the built-in libraries of materials by region or standard, filtered by region, and the selected one's materials with their main values. |
| [`cc_app::mcp_bridge`](#mod-cc_app-mcp_bridge) | 2 | `constructcraft mcp` (or `--mcp`): MCP clients pointed at the app instead of `ccad` get the MCP server of the `ccad` next to it, on the same standard input and output, instead of a window that never answers (issue #265). |
| [`cc_app::measurements_dialog`](#mod-cc_app-measurements_dialog) | 3 | The project's Measurements & Quantities dialog (*Manage → Project → Measurements & Quantities*): how quantities are derived across the project, starting with a Room Finishes page. |
| [`cc_app::member_host_ui`](#mod-cc_app-member_host_ui) | 3 | Rows shared by the properties of member hosts (steel buildings, trusses): the member counts and *Reset Members*, and length rows that report when an edit ends. |
| [`cc_app::modify`](#mod-cc_app-modify) | 31 | Transform tools on the selection: move, copy, rotate, mirror (picking a line or drawing the axis) and linear array. |
| [`cc_app::modify3d`](#mod-cc_app-modify3d) | 12 | The modify tools in the 3D view: move, copy, array, rotate and mirror the selection, align and join geometry. |
| [`cc_app::new_component_dialog`](#mod-cc_app-new_component_dialog) | 6 | The New Component dialog: a name and the kind the component is, picked from a list that shows the parameters each kind starts with (a generic component starts with none: they are the user's to add). |
| [`cc_app::new_project_dialog`](#mod-cc_app-new_project_dialog) | 2 | The New Project dialog: the template a new project starts from, metric or imperial, picked on one of two cards, or one of the user's template files, listed under them (see `crate::project_template_ui`). |
| [`cc_app::nudge`](#mod-cc_app-nudge) | 2 | The arrow keys in 2D views: each press moves what is selected a little way along the screen, ten times as far with Shift. |
| [`cc_app::obj_ui`](#mod-cc_app-obj_ui) | 4 | Import OBJ and glTF (*Insert → Import OBJ…*, *Import glTF…*): after the file is picked, a dialog asks what the format does not say (for OBJ the units and which axis is up; for both one element or one per object), then `obj_import` or `gltf_import` runs as a background job. |
| [`cc_app::opening_handles`](#mod-cc_app-opening_handles) | 8 | The handles of a selected wall opening (issue #627). |
| [`cc_app::opening_place`](#mod-cc_app-opening_place) | 8 | Placing a door or window on a wall in a plan or a 3D view (see `crate::place3d`): where its center goes along the wall, from the cursor, a snap of its center or one of its edges to an imported drawing or the underlay (issue #251), or a distance typed from either end of the wall (issue #250), and the temporary dimensions from its edges to both ends (issue #713). |
| [`cc_app::paint`](#mod-cc_app-paint) | 18 | Painting `Drawing2D`s with egui. |
| [`cc_app::paint_cache`](#mod-cc_app-paint_cache) | 1 | Painted drawings kept between frames. |
| [`cc_app::paint_ui`](#mod-cc_app-paint_ui) | 3 | The Paint and Remove Paint tools: click a face of an element in a 3D view to paint it with the material chosen in the options bar (`paint`), or to take its paint off (`paint_remove`). |
| [`cc_app::palette`](#mod-cc_app-palette) | 6 | Command palette (Ctrl+Shift+P): search every interface command, the project's views and the engine's command catalog by name, description or shortcut, and run the chosen one. |
| [`cc_app::parameters_dialog`](#mod-cc_app-parameters_dialog) | 6 | The Project Parameters dialog: the fields the project adds to the elements of some categories (or to their types), shared with other projects through a file. |
| [`cc_app::phases_dialog`](#mod-cc_app-phases_dialog) | 9 | Construction phases in the application: the Phases dialog (phases, phase filters and the graphics of each status), the phase rows of view and element properties, and the Demolish tool. |
| [`cc_app::pipe_catalog_dialog`](#mod-cc_app-pipe_catalog_dialog) | 8 | The Pipe Catalog (*Systems → Plumbing → Pipe Catalog*, also *Manage → Pipe Catalog*): the project's pipe series and the built-in ones, filtered by region and use; the selected series' sizes (outside diameter, wall, inside diameter) and the fittings sold for it. |
| [`cc_app::place3d`](#mod-cc_app-place3d) | 13 | Placing and drawing in the 3D view (issue #544): the ghost of a door, window or niche follows the pointer and snaps into the wall under it, with the temporary dimensions from its center to the wall's ends and the typed distances of the plan tool, its center or edges lining up with those of the wall's other openings (a dashed guide shows which); off any wall that takes it, the ghost stands greyed where the pointer is, and a click places nothing. |
| [`cc_app::plugin_catalog`](#mod-cc_app-plugin_catalog) | 8 | Background worker and state for Plugin API 3 Component Library catalogs (`[[catalogs]]` in `plugin.toml`, `ccad.catalog { load, search, thumbnail, prepare }`). |
| [`cc_app::plugin_console`](#mod-cc_app-plugin_console) | 8 | The Plugin console: a window (not modal) listing what plugins printed, their load errors, the errors of their event handlers (and the handlers turned off), and when the plugins loaded again, each entry with its time and plugin. |
| [`cc_app::plugin_dev`](#mod-cc_app-plugin_dev) | 10 | Plugin developer mode (Preferences): every second the plugins folder and the development folder are listed (the size and modification time of their `*.lua`, `*.py`, `*.toml` and `*.svg` files, at most `MAX_FILES` files `MAX_DEPTH` folders deep, hidden folders left out), and the plugins load again when the listing changed, unless a plugin command is running (then as soon as it ended). |
| [`cc_app::plugin_form`](#mod-cc_app-plugin_form) | 25 | The form of a plugin command: a dialog built from the JSON Schema of its parameters (`input_schema`), in place of the palette's JSON arguments. |
| [`cc_app::plugin_job`](#mod-cc_app-plugin_job) | 3 | A plugin command waiting for an external program (`ccad.process.run`). |
| [`cc_app::plugins_ui`](#mod-cc_app-plugins_ui) | 17 | Plugins in the app: loading the plugins of the plugins folder into the session (their commands join the engine's catalog, the palette and the ribbon's *Plugin Commands* menu, their buttons make the ribbon's Plugins tab, see `unavailable` for their `when`, and their exporters and importers join the ribbon's Export and Import groups, see `run_file_entry`) and the Plugins window, which turns them on and off, grants the `files` and `tools` permissions, chooses the external programs their tools run (`tools_section`), edits their settings, removes them, and installs and updates them from the community index. |
| [`cc_app::preferences`](#mod-cc_app-preferences) | 16 | App preferences (not model data): what they hold, how they are kept in eframe's storage (every key lives here), how the interface follows them, and the Preferences window (File tab, Ctrl+,, home screen). |
| [`cc_app::preselect`](#mod-cc_app-preselect) | 9 | Tab cycles the pre-selection in 2D views (issue #406). |
| [`cc_app::profile_sketch`](#mod-cc_app-profile_sketch) | 10 | *Edit Profile*: the profile of a sweep type drawn in a sketch, in the profile's own plane (x across the path, to its left; y up from the path's height), which takes the place of the views while it is open. |
| [`cc_app::profiles_dialog`](#mod-cc_app-profiles_dialog) | 9 | The Profile Manager (*Structure → Profiles*, also *Manage → Profiles*): the project's structural profiles grouped by material, with a search; the selected one's outline drawn to fit, its name, material and dimensions (millimeters on screen, meters to the engine) and its section properties. |
| [`cc_app::project_template_ui`](#mod-cc_app-project_template_ui) | 3 | Save as Template (*File → Save as Template…*, issue #633): asks whether the model's elements go along, then where to write the template (`project_template_save`). |
| [`cc_app::properties`](#mod-cc_app-properties) | 19 | Properties palette: instance parameters of the selection, or of the active view. |
| [`cc_app::property_line_ui`](#mod-cc_app-property_line_ui) | 5 | *Massing & Site → Site → Property Line by Table*: a property line entered as a table of courses (distance and bearing from true north, optionally a curve), with its misclosure and area shown live; the same dialog edits the table of a line already made (*Edit Table…* in its properties). |
| [`cc_app::recovery`](#mod-cc_app-recovery) | 7 | Autosave and crash recovery of the open project (the files are written by `cc_core::recovery`): a copy of a project with unsaved changes is written in the background an interval (a preference: a minute by default, or off) after its last copy; a clean save, close or exit removes it; a panic writes a final copy and appends to a crash log; at start-up, copies left by earlier sessions are offered for restoring. |
| [`cc_app::region_ui`](#mod-cc_app-region_ui) | 5 | Filled and masking regions in the app: *Annotate → Filled Region* and *Masking Region* open the sketch mode in the active view (a plan, ceiling plan, elevation, section, legend or drafting view; curves in the view's drawing coordinates), and *Finish* runs `filled_region_create` or `masking_region_create` with the curves. |
| [`cc_app::render_ui`](#mod-cc_app-render_ui) | 5 | The render window (*View → Render*): the active 3D view path traced progressively (`cc_raytracing`), the picture on the left (fitted; the wheel zooms about the pointer, a drag pans, a double click fits again) and the view's render settings on the right (quality, output, environment), with *Save Image…*, *Region*, *Render*, *Stop* and *Close*. |
| [`cc_app::revisions_ui`](#mod-cc_app-revisions_ui) | 4 | Revisions in the application: the Revisions dialog (*View → Revisions*: the project's sequence of revisions with their dates, descriptions, who they are issued to and by, and whether they are issued; how they are numbered), the Revision Cloud tool (a sketch in the active view, `revision_cloud_create`) and the revision row of a selected cloud. |
| [`cc_app::ribbon`](#mod-cc_app-ribbon) | 16 | Ribbon, options bar and status bar. |
| [`cc_app::room_colors_ui`](#mod-cc_app-room_colors_ui) | 5 | Room colors in the application: the *Room Colors* row of a floor plan's properties (by which value, or none) and the Room Colors dialog (the color of each value, the legend's title, place and ranges). |
| [`cc_app::run_section_ui`](#mod-cc_app-run_section_ui) | 3 | Drawing pipes, conduits and cable trays in sections and elevations. |
| [`cc_app::scale_picker`](#mod-cc_app-scale_picker) | 1 | The scale of a view or view template: "Custom…", then the usual scales and the current one when it is not among them. |
| [`cc_app::schedule_ui`](#mod-cc_app-schedule_ui) | 5 | Schedule (table) view, its definition dialog (fields, filter, sorting and grouping, formatting, appearance) and CSV export. |
| [`cc_app::section_box_ui`](#mod-cc_app-section_box_ui) | 4 | The section box of a 3D view on screen: its edges drawn over the image and, with the Select tool, a grip in the middle of each side that a drag moves along the side's normal (see `cc_core::section_box`). |
| [`cc_app::section_mark`](#mod-cc_app-section_mark) | 5 | Section marks in plans: picked with the Select tool, moved by dragging, their ends and the pieces of a split line dragged by their handles, flipped with Space. |
| [`cc_app::settings`](#mod-cc_app-settings) | 43 | Building blocks of settings pages: a dialog body with a sidebar of pages beside the page shown (the Preferences window), a page title with what the page holds, groups of setting rows (the setting's name and what it does on the left, its control on the right, a divider between rows), switches, segmented choices, framed combo boxes and buttons, folder fields and the picture cards of the theme. |
| [`cc_app::sheet`](#mod-cc_app-sheet) | 3 | Sheet composer: paper, title block and placed viewports. |
| [`cc_app::sheet_props`](#mod-cc_app-sheet_props) | 4 | A sheet's rows in the properties palette: its number, title block, paper and issue date, and the title block's per-sheet fields. |
| [`cc_app::side_panels`](#mod-cc_app-side_panels) | 7 | The side panels, Project Browser and Properties: docked on either side of the window, stacked in one column or each in a column of its own. |
| [`cc_app::site_ui`](#mod-cc_app-site_ui) | 3 | Site Location (Manage → Project): a window with an OpenStreetMap map, an address search, a marker fixed at the center and the square of map data to bring in. |
| [`cc_app::sketch_mode`](#mod-cc_app-sketch_mode) | 29 | Sketch mode: the outline of a floor, ceiling, roof, foundation slab or mass drawn with lines, rectangles, polygons, circles, arcs and ellipses (see `cc_core::sketch`), in the active plan. |
| [`cc_app::snap_geom`](#mod-cc_app-snap_geom) | 3 | Snap points that come from two pieces of geometry, or from the point a segment is drawn from (issue #159): where lines and arcs cross, the foot of the perpendicular from the anchor, and the points where a line from the anchor touches an arc or circle. |
| [`cc_app::snaps`](#mod-cc_app-snaps) | 3 | Object snaps (issue #317): which points the tools snap to (a preference), and the snap points of the elements a view draws, so that every element shown has them, not only those the tools know by their geometry. |
| [`cc_app::stair_ui`](#mod-cc_app-stair_ui) | 13 | Stair and ramp controls: the plan layout (options bar and properties), the construction and step rules of stair types, the rules of ramp types, and their checks. |
| [`cc_app::state`](#mod-cc_app-state) | 5 | Application state shared by all panels and views. |
| [`cc_app::steel_building_ui`](#mod-cc_app-steel_building_ui) | 5 | *Structure → Steel Building*: the dialog that runs `steel_building_create` on the active level, and the properties of a selected building (every parameter, through `element_set`, which regenerates its members in the same undo step). |
| [`cc_app::sun_overlay`](#mod-cc_app-sun_overlay) | 1 | A 3D view's sun: the light the renderer draws it with (`cc_render::Light`) and its sun path diagram painted over the image (`cc_views::sun_path::diagram`, projected through the live camera). |
| [`cc_app::sun_ui`](#mod-cc_app-sun_ui) | 5 | The Sun Settings dialog (*View → Sun Settings*, and the *Sun* row of a view's properties): how a view places its sun (one moment, a study over one or several days, or a light from a direction given by hand), the project's sun presets, the site's time zone and what is drawn (the sun path, shadows, a ground plane). |
| [`cc_app::systems_dialog`](#mod-cc_app-systems_dialog) | 5 | Plumbing systems, electrical circuits, the structured cabling of racks and lightning protection systems: names, codes, colors, the board (or rack) feeding each circuit (or cabling) and its voltage, with the circuits' loads. |
| [`cc_app::tab_list`](#mod-cc_app-tab_list) | 3 | The open views list at the right end of each view tab bar (#371). |
| [`cc_app::table`](#mod-cc_app-table) | 18 | Property table primitives shared by the properties palette and dialogs: collapsible sections of two-column rows, header blocks and padded content. |
| [`cc_app::tag_type_ui`](#mod-cc_app-tag_type_ui) | 13 | Tags, grid bubbles and view marks in the interface: the Type Properties sections of tag types (text lines with `{Field}`s, symbol, sizes, pens, colors, leader, orientation), of grid types (bubbles, text, pen, color, line pattern) and of view mark types (head, texts, arrow, heads, line); the Tag Types dialog (*Annotate → Tag Types*), which lists the tag types per target and the view mark types and creates, duplicates and opens them; the *Tag* section of a selected element's properties and the tag type rows of a view's properties. |
| [`cc_app::text_tool`](#mod-cc_app-text_tool) | 10 | Text notes in 2D views: the Text tool (single-line or multiline text, optionally with a leader of one or two segments), the Add Leader tool and the text editor shown over the view. |
| [`cc_app::theme`](#mod-cc_app-theme) | 23 | Visual theme: color tokens, typography and spacing applied to egui. |
| [`cc_app::thumbnails`](#mod-cc_app-thumbnails) | 7 | Thumbnails: a small render of a project's model, shown on the home screen, and of a component file, shown in the component library; stored in the application data folder. |
| [`cc_app::title_bar`](#mod-cc_app-title_bar) | 6 | The window's own title bar (#564): the app has no system title bar, so the first row of the ribbon (or of the home screen) carries the app icon, the name of the open file, centered, and the window buttons at the right (minimize, maximize or restore, close). |
| [`cc_app::title_block_env`](#mod-cc_app-title_block_env) | 38 | The title block editor: the component environment for a title block (`ComponentKind::TitleBlock`). |
| [`cc_app::tools`](#mod-cc_app-tools) | 76 | Modeling tools: selection, walls, hosted openings, sketches, sections, rooms, grids and dimensions. |
| [`cc_app::trench_ui`](#mod-cc_app-trench_ui) | 2 | Trenches in the properties panel and in their type's dialog: pipes and quantities of one, width, layers and sides of a type. |
| [`cc_app::truss_ui`](#mod-cc_app-truss_ui) | 4 | Trusses in the app: the Truss tool's options bar and the properties of a selected truss (every parameter through `element_set`, which regenerates its members in the same undo step). |
| [`cc_app::type_dialog`](#mod-cc_app-type_dialog) | 2 | Type Properties dialog: switch, duplicate and rename types, edit the compound structure (layers) and the type parameters in sections. |
| [`cc_app::units_dialog`](#mod-cc_app-units_dialog) | 1 | Project Units dialog: unit, decimals and symbol of each quantity, the currency and the number style, with a live sample of each format. |
| [`cc_app::update`](#mod-cc_app-update) | 17 | Update notice: at startup (at most once a day) and on request, the app asks GitHub for the latest release of ConstructCraft in a background thread and, when it is newer than this build, shows a notice with a link to the release page. |
| [`cc_app::update_install`](#mod-cc_app-update_install) | 19 | One-click updates: download the package of a newer release that fits how this copy was installed, verify it, and put it in place. |
| [`cc_app::view3d`](#mod-cc_app-view3d) | 11 | Interactive 3D view backed by `cc_render::Renderer3D`. |
| [`cc_app::view_cube`](#mod-cc_app-view_cube) | 4 | Navigation cube for 3D views: a cube aligned with the world axes and a compass ring, drawn in the view's corner. |
| [`cc_app::wall_draw_ui`](#mod-cc_app-wall_draw_ui) | 9 | The wall tool's shapes (issue #497): rectangles, inscribed and circumscribed polygons, circles, arcs by their center or tangent to a wall's free end, and ellipses are drawn with the sketch mode's curve tools (see `crate::sketch_mode::draw`) and become walls through `walls_create` as soon as each shape is done, with the options bar's offset, corner radius and join setting; *Fillet* rounds the corner of two straight walls (`wall_fillet`) and *Pick Lines* puts walls along detail lines and grids (with *Chain*, along the detail lines joined to the one picked). |
| [`cc_app::wall_framing_ui`](#mod-cc_app-wall_framing_ui) | 8 | *Structure → Light Steel Frame / Wood Frame*: the dialog that runs `wall_framing_create` on the selected walls (or the active level's), the properties of a selected framing (through `element_set`, which regenerates its members in the same undo step), and the *Framing* row of its members. |
| [`cc_app::wall_profile_ui`](#mod-cc_app-wall_profile_ui) | 16 | *Edit Profile* of a wall (issue #306): the outline of a straight wall's face in its own elevation frame (`u` meters along the wall from its start, at the left; `z` meters above its base), drawn in the profile sketch's canvas (see `crate::profile_sketch`) with the sketch's own tools, lines and arcs. |
| [`cc_app::zones_ui`](#mod-cc_app-zones_ui) | 4 | Zones in the application: the Zones dialog (*Manage → Zones*: the project's zones with their color, name, number, description, rooms and area; the selected rooms put in a zone) and the zone row of a room's properties. |

<a id="mod-cc_app"></a>

## `cc_app`

<sub>`crates/cc_app/src/main.rs`</sub>

<a id="mod-cc_app-actions"></a>

## `cc_app::actions`

<sub>`crates/cc_app/src/actions.rs`</sub>

Document-level commands shared by the ribbon, browser and shortcuts.

**Items:** [`material_type_ref`](#cc_app-actions-material_type_ref) · [`structure_place`](#cc_app-actions-structure_place) · [`run_command`](#cc_app-actions-run_command) · [`new_plan`](#cc_app-actions-new_plan) · [`new_roof_plan`](#cc_app-actions-new_roof_plan) · [`new_3d`](#cc_app-actions-new_3d) · [`new_legend`](#cc_app-actions-new_legend) · [`new_drafting_view`](#cc_app-actions-new_drafting_view) · [`new_schedule`](#cc_app-actions-new_schedule) · [`new_room_finishing_schedule`](#cc_app-actions-new_room_finishing_schedule) · [`schedule_menu`](#cc_app-actions-schedule_menu) · [`new_sheet`](#cc_app-actions-new_sheet) · [`t_category`](#cc_app-actions-t_category) · [`duplicate_view`](#cc_app-actions-duplicate_view) · [`delete_view`](#cc_app-actions-delete_view) · [`rename_view`](#cc_app-actions-rename_view) · [`sheet_of`](#cc_app-actions-sheet_of) · [`place_on_sheet`](#cc_app-actions-place_on_sheet) · [`place_on_sheet_at`](#cc_app-actions-place_on_sheet_at) · [`remove_viewport`](#cc_app-actions-remove_viewport) · [`add_level_beside`](#cc_app-actions-add_level_beside) · [`delete_level`](#cc_app-actions-delete_level) · [`open_default_3d`](#cc_app-actions-open_default_3d) · [`activate_category_tool`](#cc_app-actions-activate_category_tool) · [`new_project`](#cc_app-actions-new_project) · [`set_language`](#cc_app-actions-set_language) · [`guarded`](#cc_app-actions-guarded) · [`run_pending`](#cc_app-actions-run_pending) · [`open`](#cc_app-actions-open) · [`opens`](#cc_app-actions-opens) · [`open_path`](#cc_app-actions-open_path) · [`save_component`](#cc_app-actions-save_component) · [`load_component`](#cc_app-actions-load_component) · [`load_component_path`](#cc_app-actions-load_component_path) · [`open_component_file`](#cc_app-actions-open_component_file) · [`edit_component_file`](#cc_app-actions-edit_component_file) · [`new_component_from_home`](#cc_app-actions-new_component_from_home) · [`load_catalog_component`](#cc_app-actions-load_catalog_component) · [`import_skp`](#cc_app-actions-import_skp) · [`export_ifc`](#cc_app-actions-export_ifc) · [`gltf_view`](#cc_app-actions-gltf_view) · [`SheetFormat`](#cc_app-actions-sheetformat) · [`active_sheet`](#cc_app-actions-active_sheet) · [`export_sheet`](#cc_app-actions-export_sheet) · [`IMAGE_DPI`](#cc_app-actions-image_dpi) · [`image_view`](#cc_app-actions-image_view) · [`export_image`](#cc_app-actions-export_image) · [`export_dxf`](#cc_app-actions-export_dxf) · [`macro_dialog`](#cc_app-actions-macro_dialog) · [`toggle_macro_recording`](#cc_app-actions-toggle_macro_recording) · [`run_macro`](#cc_app-actions-run_macro) · [`MAX_MACRO_BYTES`](#cc_app-actions-max_macro_bytes) · [`run_macro_file`](#cc_app-actions-run_macro_file) · [`save`](#cc_app-actions-save) · [`select_instances`](#cc_app-actions-select_instances) · [`group_selection`](#cc_app-actions-group_selection) · [`ungroup_selection`](#cc_app-actions-ungroup_selection) · [`grids_for`](#cc_app-actions-grids_for) · [`reference_grid`](#cc_app-actions-reference_grid) · [`align_grid_ends`](#cc_app-actions-align_grid_ends) · [`selected_columns`](#cc_app-actions-selected_columns) · [`columns_at_grids`](#cc_app-actions-columns_at_grids) · [`beams_on_grids`](#cc_app-actions-beams_on_grids) · [`selected_of`](#cc_app-actions-selected_of) · [`trench`](#cc_app-actions-trench) · [`pipe_supports`](#cc_app-actions-pipe_supports) · [`footings_under_columns`](#cc_app-actions-footings_under_columns) · [`strip_footings_under_walls`](#cc_app-actions-strip_footings_under_walls) · [`slab_join_supports`](#cc_app-actions-slab_join_supports) · [`open_analytical_view`](#cc_app-actions-open_analytical_view) · [`export_analytical`](#cc_app-actions-export_analytical) · [`typical_rebar`](#cc_app-actions-typical_rebar) · [`pile_cap_rebar`](#cc_app-actions-pile_cap_rebar) · [`pile_rebar`](#cc_app-actions-pile_rebar) · [`open_rebar_view`](#cc_app-actions-open_rebar_view) · [`open_structural_plan`](#cc_app-actions-open_structural_plan) · [`mep_connect`](#cc_app-actions-mep_connect) · [`open_panel_diagram`](#cc_app-actions-open_panel_diagram) · [`open_mep_plan`](#cc_app-actions-open_mep_plan) · [`number_structure`](#cc_app-actions-number_structure) · [`active_floor_plan`](#cc_app-actions-active_floor_plan) · [`toggle_structure_tags`](#cc_app-actions-toggle_structure_tags) · [`beams_between_columns`](#cc_app-actions-beams_between_columns) · [`hide_in_view`](#cc_app-actions-hide_in_view) · [`hidden_selected`](#cc_app-actions-hidden_selected) · [`unhide_in_view`](#cc_app-actions-unhide_in_view) · [`revealing`](#cc_app-actions-revealing) · [`reveal_hidden`](#cc_app-actions-reveal_hidden) · [`temporary`](#cc_app-actions-temporary) · [`temporary_permanent`](#cc_app-actions-temporary_permanent) · [`selected_masses`](#cc_app-actions-selected_masses) · [`from_masses`](#cc_app-actions-from_masses) · [`terrain_on_level`](#cc_app-actions-terrain_on_level)

<a id="cc_app-actions-material_type_ref"></a>

### fn `material_type_ref`

```rust
pub fn material_type_ref(state: &mut AppState, category: Category) -> Option<cc_engine::Ref>
```

The type of `category` in the Structure tab's material (made when the
project has none, as an undo step).

<a id="cc_app-actions-structure_place"></a>

### fn `structure_place`

```rust
pub fn structure_place(state: &mut AppState, category: Category, material: cc_core::StructuralMaterial)
```

Start the column or beam tool of the Structure tab on a type of `material`.

<a id="cc_app-actions-run_command"></a>

### fn `run_command`

```rust
pub fn run_command<C: cc_engine::Command + serde::Serialize>(state: &mut AppState, command: C) -> Option<serde_json::Value>
```

Run an engine command; failures go to the status bar.

<a id="cc_app-actions-new_plan"></a>

### fn `new_plan`

```rust
pub fn new_plan(state: &mut AppState, level: LevelId, ceiling: bool) -> Option<ViewId>
```

<a id="cc_app-actions-new_roof_plan"></a>

### fn `new_roof_plan`

```rust
pub fn new_roof_plan(state: &mut AppState, level: LevelId) -> Option<ViewId>
```

A plan of `level` showing the model from above, roofs hiding what is under them.

<a id="cc_app-actions-new_3d"></a>

### fn `new_3d`

```rust
pub fn new_3d(state: &mut AppState) -> Option<ViewId>
```

<a id="cc_app-actions-new_legend"></a>

### fn `new_legend`

```rust
pub fn new_legend(state: &mut AppState) -> Option<ViewId>
```

<a id="cc_app-actions-new_drafting_view"></a>

### fn `new_drafting_view`

```rust
pub fn new_drafting_view(state: &mut AppState) -> Option<ViewId>
```

<a id="cc_app-actions-new_schedule"></a>

### fn `new_schedule`

```rust
pub fn new_schedule(state: &mut AppState, category: Category) -> Option<ViewId>
```

<a id="cc_app-actions-new_room_finishing_schedule"></a>

### fn `new_room_finishing_schedule`

```rust
pub fn new_room_finishing_schedule(state: &mut AppState) -> Option<ViewId>
```

Create the ready-made Room Finishing Schedule and open it.

<a id="cc_app-actions-schedule_menu"></a>

### fn `schedule_menu`

```rust
pub fn schedule_menu(ui: &mut egui::Ui, state: &mut AppState) -> bool
```

The menu that creates a schedule: one entry per schedulable category, then
the ready-made Room Finishes schedule template. Used by the ribbon's
Schedule button and the Schedules row's "+" in the project browser.
Returns whether a schedule was created.

<a id="cc_app-actions-new_sheet"></a>

### fn `new_sheet`

```rust
pub fn new_sheet(state: &mut AppState) -> Option<ViewId>
```

<a id="cc_app-actions-t_category"></a>

### fn `t_category`

```rust
pub fn t_category(category: Category) -> String
```

<a id="cc_app-actions-duplicate_view"></a>

### fn `duplicate_view`

```rust
pub fn duplicate_view(state: &mut AppState, id: ViewId, detailing: bool)
```

Copy a view and open the copy; with `detailing`, what is drawn in it too.

<a id="cc_app-actions-delete_view"></a>

### fn `delete_view`

```rust
pub fn delete_view(state: &mut AppState, id: ViewId)
```

<a id="cc_app-actions-rename_view"></a>

### fn `rename_view`

```rust
pub fn rename_view(state: &mut AppState, id: ViewId, name: String)
```

<a id="cc_app-actions-sheet_of"></a>

### fn `sheet_of`

```rust
pub fn sheet_of(project: &Project, view: ViewId) -> Option<ViewId>
```

Sheet that already shows `view`, if any.

<a id="cc_app-actions-place_on_sheet"></a>

### fn `place_on_sheet`

```rust
pub fn place_on_sheet(state: &mut AppState, sheet: ViewId, view: ViewId, move_from_sheet: bool)
```

Place `view` on `sheet`; with `move_from_sheet`, take it off the sheet it
is on first (one undo step).

<a id="cc_app-actions-place_on_sheet_at"></a>

### fn `place_on_sheet_at`

```rust
pub fn place_on_sheet_at(state: &mut AppState, sheet: ViewId, view: ViewId, center: glam::DVec2)
```

Place `view` on `sheet` centered at `center` (paper millimeters) and
select the new viewport; errors (already on a sheet…) go to the status bar.

<a id="cc_app-actions-remove_viewport"></a>

### fn `remove_viewport`

```rust
pub fn remove_viewport(state: &mut AppState, sheet: ViewId, index: usize)
```

<a id="cc_app-actions-add_level_beside"></a>

### fn `add_level_beside`

```rust
pub fn add_level_beside(state: &mut AppState, level: LevelId, above: bool) -> Option<LevelId>
```

Add a level as a new storey above (or below) `level`, with its plans; the
levels beyond it move away, so the order of the levels stays.

<a id="cc_app-actions-delete_level"></a>

### fn `delete_level`

```rust
pub fn delete_level(state: &mut AppState, level: LevelId)
```

Delete a level and its plan views; refused while elements use it.

<a id="cc_app-actions-open_default_3d"></a>

### fn `open_default_3d`

```rust
pub fn open_default_3d(state: &mut AppState)
```

Open the project's first 3D view, creating one when there is none.

<a id="cc_app-actions-activate_category_tool"></a>

### fn `activate_category_tool`

```rust
pub fn activate_category_tool(state: &mut AppState, category: Category)
```

<a id="cc_app-actions-new_project"></a>

### fn `new_project`

```rust
pub fn new_project() -> Project
```

A new project from the template, named in the active UI language.

<a id="cc_app-actions-set_language"></a>

### fn `set_language`

```rust
pub fn set_language(state: &mut AppState, lang: crate::i18n::Language)
```

Switch the UI language and refresh text baked into cached drawings.

<a id="cc_app-actions-guarded"></a>

### fn `guarded`

```rust
pub fn guarded(state: &mut AppState, action: PendingAction)
```

Run `action` now, or ask for confirmation first if there are unsaved changes.

<a id="cc_app-actions-run_pending"></a>

### fn `run_pending`

```rust
pub fn run_pending(state: &mut AppState, action: PendingAction)
```

<a id="cc_app-actions-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

<a id="cc_app-actions-opens"></a>

### fn `opens`

```rust
pub fn opens(path: &std::path::Path) -> bool
```

Whether Open takes `path`: a project, or a file it imports as a new project (`OPENABLE`).

<a id="cc_app-actions-open_path"></a>

### fn `open_path`

```rust
pub fn open_path(state: &mut AppState, path: std::path::PathBuf)
```

Open the project at `path`, read on a worker thread behind the progress dialog.
An IFC or Revit file is imported as a new project instead.

<a id="cc_app-actions-save_component"></a>

### fn `save_component`

```rust
pub fn save_component(state: &mut AppState, name: &str)
```

Save the component `name` (all its types) to a `.ccomp` file.

<a id="cc_app-actions-load_component"></a>

### fn `load_component`

```rust
pub fn load_component(state: &mut AppState)
```

Load a `.ccomp` file (or a SketchUp or STEP model): its types (and
missing materials) join the project in one undo step, and the component
tool picks the first type.

<a id="cc_app-actions-load_component_path"></a>

### fn `load_component_path`

```rust
pub fn load_component_path(state: &mut AppState, path: std::path::PathBuf)
```

Load the component file at `path` (see `load_component`).

<a id="cc_app-actions-open_component_file"></a>

### fn `open_component_file`

```rust
pub fn open_component_file(state: &mut AppState)
```

The home screen's *Open Component*: pick a `.ccomp` file and edit it (see `edit_component_file`).

<a id="cc_app-actions-edit_component_file"></a>

### fn `edit_component_file`

```rust
pub fn edit_component_file(state: &mut AppState, path: std::path::PathBuf)
```

Edit the component file at `path` from the home screen: it joins the open project (a new one
when none is open) and opens in the component environment, where *Save Component* writes it.

<a id="cc_app-actions-new_component_from_home"></a>

### fn `new_component_from_home`

```rust
pub fn new_component_from_home(state: &mut AppState)
```

The home screen's *New Component*: the New Component dialog over the open project (a new one
when none is open).

<a id="cc_app-actions-load_catalog_component"></a>

### fn `load_catalog_component`

```rust
pub fn load_catalog_component(state: &mut AppState, load: crate::plugin_catalog::PreparedLoad)
```

Load a component prepared by a Plugin API 3 catalog provider (e.g. `gltf_component_load`).

<a id="cc_app-actions-import_skp"></a>

### fn `import_skp`

```rust
pub fn import_skp(state: &mut AppState)
```

Insert a SketchUp model into the project, on the active view's level.

<a id="cc_app-actions-export_ifc"></a>

### fn `export_ifc`

```rust
pub fn export_ifc(state: &mut AppState)
```

<a id="cc_app-actions-gltf_view"></a>

### fn `gltf_view`

```rust
pub fn gltf_view(state: &AppState) -> Option<ViewId>
```

The 3D view a glTF export writes: the active view when it is one, else
the project's first; `None` when it has no 3D view.

<a id="cc_app-actions-sheetformat"></a>

### enum `SheetFormat`

```rust
pub enum SheetFormat
```

Vector formats a sheet can be exported to.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Pdf`
- `Svg`

<a id="cc_app-actions-active_sheet"></a>

### fn `active_sheet`

```rust
pub fn active_sheet(state: &AppState) -> Option<ViewId>
```

The active view when it is a sheet.

<a id="cc_app-actions-export_sheet"></a>

### fn `export_sheet`

```rust
pub fn export_sheet(state: &mut AppState, format: SheetFormat)
```

Export the active sheet as PDF or SVG.

<a id="cc_app-actions-image_dpi"></a>

### const `IMAGE_DPI`

```rust
pub const IMAGE_DPI: f64
```

Resolution of exported images, dots per inch.

<a id="cc_app-actions-image_view"></a>

### fn `image_view`

```rust
pub fn image_view(state: &AppState) -> Option<ViewId>
```

The active view, to export as an image or DXF: every view has a drawing
(a schedule draws as its table).

<a id="cc_app-actions-export_image"></a>

### fn `export_image`

```rust
pub fn export_image(state: &mut AppState)
```

Export the active view as a PNG image, as printed (no temporary hiding).

<a id="cc_app-actions-export_dxf"></a>

### fn `export_dxf`

```rust
pub fn export_dxf(state: &mut AppState)
```

Export the active view as DXF, for other CAD programs: at full size in
millimeters (a sheet in paper millimeters), as printed.

<a id="cc_app-actions-macro_dialog"></a>

### fn `macro_dialog`

```rust
pub(crate) fn macro_dialog(state: &AppState) -> rfd::FileDialog
```

The macro file dialog, starting in the macros folder when one is set.

<a id="cc_app-actions-toggle_macro_recording"></a>

### fn `toggle_macro_recording`

```rust
pub fn toggle_macro_recording(state: &mut AppState)
```

Start recording a macro, or stop and save it as a script of commands
(the format `ccad script` runs).

<a id="cc_app-actions-run_macro"></a>

### fn `run_macro`

```rust
pub fn run_macro(state: &mut AppState)
```

Run a macro (a script of commands) on the open project; each step is one undo step.

<a id="cc_app-actions-max_macro_bytes"></a>

### const `MAX_MACRO_BYTES`

```rust
pub(crate) const MAX_MACRO_BYTES: u64
```

Largest macro file read (macros are lists of commands).

<a id="cc_app-actions-run_macro_file"></a>

### fn `run_macro_file`

```rust
pub fn run_macro_file(state: &mut AppState, path: &std::path::Path)
```

Run the macro at `path` (see `run_macro`).

<a id="cc_app-actions-save"></a>

### fn `save`

```rust
pub fn save(state: &mut AppState, save_as: bool) -> bool
```

<a id="cc_app-actions-select_instances"></a>

### fn `select_instances`

```rust
pub fn select_instances(state: &mut AppState)
```

Select every instance of the selected elements' types shown in the
active view (the engine's `elements_list` by type and view).

<a id="cc_app-actions-group_selection"></a>

### fn `group_selection`

```rust
pub fn group_selection(state: &mut AppState)
```

Group the selection (the engine's `group_create`).

<a id="cc_app-actions-ungroup_selection"></a>

### fn `ungroup_selection`

```rust
pub fn ungroup_selection(state: &mut AppState)
```

Ungroup every group the selection touches (the engine's `group_ungroup`).

<a id="cc_app-actions-grids_for"></a>

### fn `grids_for`

```rust
pub fn grids_for(state: &AppState) -> Vec<u64>
```

Ids of the selected grids, or of every grid when none is selected.

<a id="cc_app-actions-reference_grid"></a>

### fn `reference_grid`

```rust
pub fn reference_grid(state: &AppState) -> Option<u64>
```

The single selected grid, the reference of `align_grid_ends`.

<a id="cc_app-actions-align_grid_ends"></a>

### fn `align_grid_ends`

```rust
pub fn align_grid_ends(state: &mut AppState)
```

Give every grid parallel to the selected one its extents, so their
bubbles line up (the engine's `grids_align_ends`).

<a id="cc_app-actions-selected_columns"></a>

### fn `selected_columns`

```rust
pub fn selected_columns(state: &AppState) -> Vec<u64>
```

The selected columns as a chain: from the lowest-left one, each followed by the nearest left.

<a id="cc_app-actions-columns_at_grids"></a>

### fn `columns_at_grids`

```rust
pub fn columns_at_grids(state: &mut AppState)
```

Columns at the intersections of the selected grids (the engine's `columns_at_grids`).

<a id="cc_app-actions-beams_on_grids"></a>

### fn `beams_on_grids`

```rust
pub fn beams_on_grids(state: &mut AppState)
```

Beams between the columns along the selected grids (the engine's `beams_on_grids`).

<a id="cc_app-actions-selected_of"></a>

### fn `selected_of`

```rust
pub(crate) fn selected_of(state: &AppState, category: Category) -> Vec<u64>
```

Ids of the selected elements of `category`.

<a id="cc_app-actions-trench"></a>

### fn `trench`

```rust
pub fn trench(state: &mut AppState)
```

A trench along the selected pipes.

<a id="cc_app-actions-pipe_supports"></a>

### fn `pipe_supports`

```rust
pub fn pipe_supports(state: &mut AppState)
```

Supports along the selected pipes, in place of those they have.

<a id="cc_app-actions-footings_under_columns"></a>

### fn `footings_under_columns`

```rust
pub fn footings_under_columns(state: &mut AppState)
```

Pad footings under the selected columns, or every column of the active level.

<a id="cc_app-actions-strip_footings_under_walls"></a>

### fn `strip_footings_under_walls`

```rust
pub fn strip_footings_under_walls(state: &mut AppState)
```

Strip footings under the selected walls, or every wall of the active level.

<a id="cc_app-actions-slab_join_supports"></a>

### fn `slab_join_supports`

```rust
pub fn slab_join_supports(state: &mut AppState)
```

Join the selected floors (or those of the active level) with the beams, columns and walls carrying them.

<a id="cc_app-actions-open_analytical_view"></a>

### fn `open_analytical_view`

```rust
pub fn open_analytical_view(state: &mut AppState)
```

Open the analytical model view, creating it the first time.

<a id="cc_app-actions-export_analytical"></a>

### fn `export_analytical`

```rust
pub fn export_analytical(state: &mut AppState)
```

Export the analytical model as JSON.

<a id="cc_app-actions-typical_rebar"></a>

### fn `typical_rebar`

```rust
pub fn typical_rebar(state: &mut AppState)
```

X bracing between the two selected columns.
Typical reinforcement for the selected beams and columns, or all of the active level.

<a id="cc_app-actions-pile_cap_rebar"></a>

### fn `pile_cap_rebar`

```rust
pub fn pile_cap_rebar(state: &mut AppState)
```

Reinforce the selected pile caps, or the active level's caps that have no reinforcement.

<a id="cc_app-actions-pile_rebar"></a>

### fn `pile_rebar`

```rust
pub fn pile_rebar(state: &mut AppState)
```

Reinforce the selected piles and the piles of the selected caps, or the
active level's piles that have no reinforcement.

<a id="cc_app-actions-open_rebar_view"></a>

### fn `open_rebar_view`

```rust
pub fn open_rebar_view(state: &mut AppState)
```

Open the first 3D view showing reinforcement, creating one the first time.

<a id="cc_app-actions-open_structural_plan"></a>

### fn `open_structural_plan`

```rust
pub fn open_structural_plan(state: &mut AppState)
```

Open the structural plan of the active level (or the lowest), creating it the first time.

<a id="cc_app-actions-mep_connect"></a>

### fn `mep_connect`

```rust
pub fn mep_connect(state: &mut AppState)
```

Connect the selected fixtures and devices to the nearest pipes and conduits (`mep_connect`).

<a id="cc_app-actions-open_panel_diagram"></a>

### fn `open_panel_diagram`

```rust
pub fn open_panel_diagram(state: &mut AppState)
```

Open the diagram of the selected distribution board (or the first), creating it the first time.

<a id="cc_app-actions-open_mep_plan"></a>

### fn `open_mep_plan`

```rust
pub fn open_mep_plan(state: &mut AppState, discipline: cc_core::MepDiscipline)
```

Open the plumbing, electrical, communications or lightning protection plan of the active level (or the lowest), creating it the first time.

<a id="cc_app-actions-number_structure"></a>

### fn `number_structure`

```rust
pub fn number_structure(state: &mut AppState)
```

Number the beams, columns and footings of the active level (or the whole project).

<a id="cc_app-actions-active_floor_plan"></a>

### fn `active_floor_plan`

```rust
pub fn active_floor_plan(state: &AppState) -> Option<(ViewId, bool)>
```

The active view when it is a floor plan, with whether it shows structure tags.

<a id="cc_app-actions-toggle_structure_tags"></a>

### fn `toggle_structure_tags`

```rust
pub fn toggle_structure_tags(state: &mut AppState)
```

Show or hide the beam and column tags of the active floor plan.

<a id="cc_app-actions-beams_between_columns"></a>

### fn `beams_between_columns`

```rust
pub fn beams_between_columns(state: &mut AppState)
```

Beams through the selected columns (the engine's `beams_between_columns`).

<a id="cc_app-actions-hide_in_view"></a>

### fn `hide_in_view`

```rust
pub fn hide_in_view(state: &mut AppState)
```

Hide the selection in the active view (permanently; Visibility/Graphics shows it again).

<a id="cc_app-actions-hidden_selected"></a>

### fn `hidden_selected`

```rust
pub fn hidden_selected(state: &AppState) -> bool
```

Whether the selection holds anything hidden in the active view (an
element, or the mark of a view), which only Reveal Hidden lets one pick.

<a id="cc_app-actions-unhide_in_view"></a>

### fn `unhide_in_view`

```rust
pub fn unhide_in_view(state: &mut AppState)
```

Show what of the selection is hidden in the active view again; it
stays selected.

<a id="cc_app-actions-revealing"></a>

### fn `revealing`

```rust
pub fn revealing(state: &AppState) -> bool
```

Whether Reveal Hidden is on in the active view.

<a id="cc_app-actions-reveal_hidden"></a>

### fn `reveal_hidden`

```rust
pub fn reveal_hidden(state: &mut AppState, on: Option<bool>)
```

Turn Reveal Hidden on or off in the active view (`None` toggles it).
Turning it off drops from the selection what is hidden again.

<a id="cc_app-actions-temporary"></a>

### fn `temporary`

```rust
pub fn temporary(state: &mut AppState, action: &str)
```

Temporarily hide or isolate the selection (or its categories) in the active view, or reset.

<a id="cc_app-actions-temporary_permanent"></a>

### fn `temporary_permanent`

```rust
pub fn temporary_permanent(state: &mut AppState)
```

Make the active view's temporary hide/isolate permanent.

<a id="cc_app-actions-selected_masses"></a>

### fn `selected_masses`

```rust
pub fn selected_masses(state: &AppState) -> Vec<ElementId>
```

The masses in the selection.

<a id="cc_app-actions-from_masses"></a>

### fn `from_masses`

```rust
pub fn from_masses(state: &mut AppState, what: &str)
```

Walls (`walls`), floors (`slabs`) or roofs (`roof`) from each selected
mass; what they make is selected.

<a id="cc_app-actions-terrain_on_level"></a>

### fn `terrain_on_level`

```rust
pub fn terrain_on_level(state: &AppState) -> bool
```

Whether the active plan's level has a terrain (for building pads to grade).

<a id="mod-cc_app-app"></a>

## `cc_app::app`

<sub>`crates/cc_app/src/app.rs`</sub>

Top-level eframe application: layout, dock and keyboard shortcuts.

**Items:** [`Args`](#cc_app-app-args) · [`ConstructApp`](#cc_app-app-constructapp) · [`zoom_fit`](#cc_app-app-zoom_fit) · [`shortcuts`](#cc_app-app-shortcuts) · [`show_views`](#cc_app-app-show_views) · [`sync_tabs`](#cc_app-app-sync_tabs) · [`escape_step`](#cc_app-app-escape_step)

<a id="cc_app-app-args"></a>

### struct `Args`

```rust
pub struct Args
```

Command-line options.

**Traits:** `Debug`, `Default`, `Clone`

**Fields**

- `path: Option<std::path::PathBuf>`
- `views: Vec<String>`

  Views (by name or tab title) to open at startup.

- `language: Option<Language>`
- `graph: Option<std::path::PathBuf>`

  A visual programming graph to open in the graph editor.


<a id="cc_app-app-constructapp"></a>

### struct `ConstructApp`

```rust
pub struct ConstructApp
```

**Traits:** `eframe::App`

*Some fields are private.*

**Methods**

- `pub fn new(cc: &eframe::CreationContext<'_>, args: Args) -> Self`

  Create the app; see `Args` for the startup options.


<a id="cc_app-app-zoom_fit"></a>

### fn `zoom_fit`

```rust
pub fn zoom_fit(state: &mut AppState)
```

Zoom the active view to fit its contents.

<a id="cc_app-app-shortcuts"></a>

### fn `shortcuts`

```rust
pub(crate) fn shortcuts(ctx: &egui::Context, state: &mut AppState)
```

The keyboard shortcuts of the app: Ctrl ones, plain keys and the tools' typed keys.

<a id="cc_app-app-show_views"></a>

### fn `show_views`

```rust
pub(crate) fn show_views(ui: &mut Ui, dock: &mut DockState<ViewId>, state: &mut AppState, render_state: Option<&egui_wgpu::RenderState>)
```

The view tabs, with the open views list at the right end of each tab bar
(`tab_list`), which the bar's right margin keeps free.

<a id="cc_app-app-sync_tabs"></a>

### fn `sync_tabs`

```rust
pub(crate) fn sync_tabs(dock: &mut DockState<ViewId>, state: &mut AppState)
```

Bring the view tabs in step with the app: drop tabs of deleted views
(and, after Close Inactive Views, all but one, or those closed from a
tab bar's list), open requested views, and record the active view and
how many tabs are open.

<a id="cc_app-app-escape_step"></a>

### fn `escape_step`

```rust
pub(crate) fn escape_step(state: &mut AppState)
```

What one press of Esc does outside sketches and the component
environment: drop a typed value, then what the tool is drawing, then the
tool (back to Select), then the selection.

<a id="mod-cc_app-area_ui"></a>

## `cc_app::area_ui`

<sub>`crates/cc_app/src/area_ui.rs`</sub>

Area plans in the application: the Area Plan command, the Area Boundary
and Area tools (they work in the scheme of the active area plan), and the
properties of areas and their lines. Every change goes through the
engine's commands (see `cc_engine::commands::areas`).

**Items:** [`active_scheme`](#cc_app-area_ui-active_scheme) · [`create_plan`](#cc_app-area_ui-create_plan) · [`boundary_tool`](#cc_app-area_ui-boundary_tool) · [`area_tool`](#cc_app-area_ui-area_tool) · [`boundary_props`](#cc_app-area_ui-boundary_props) · [`area_props`](#cc_app-area_ui-area_props) · [`SchemesDialog`](#cc_app-area_ui-schemesdialog) · [`open_schemes`](#cc_app-area_ui-open_schemes) · [`show_schemes`](#cc_app-area_ui-show_schemes)

<a id="cc_app-area_ui-active_scheme"></a>

### fn `active_scheme`

```rust
pub fn active_scheme(state: &AppState) -> Option<AreaSchemeId>
```

The scheme of the active view, when it is an area plan.

<a id="cc_app-area_ui-create_plan"></a>

### fn `create_plan`

```rust
pub fn create_plan(state: &mut AppState)
```

Make an area plan of the active plan's level (or the lowest level) in
the first scheme (the default ones when the project has none) and open it.

<a id="cc_app-area_ui-boundary_tool"></a>

### fn `boundary_tool`

```rust
pub fn boundary_tool(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, level: LevelId, xf: &Xf)
```

Two clicks per line, chained: area boundary lines of the active area plan's scheme.

<a id="cc_app-area_ui-area_tool"></a>

### fn `area_tool`

```rust
pub fn area_tool(resp: &Response, painter: &Painter, state: &mut AppState, level: LevelId, xf: &Xf)
```

A click inside the lines of the active area plan's scheme places an area.

<a id="cc_app-area_ui-boundary_props"></a>

### fn `boundary_props`

```rust
pub fn boundary_props(ui: &mut Ui, state: &mut AppState, l: &AreaBoundary)
```

An area boundary line: its scheme and length.

<a id="cc_app-area_ui-area_props"></a>

### fn `area_props`

```rust
pub fn area_props(ui: &mut Ui, state: &mut AppState, id: ElementId, a: &Area)
```

An area: its number and name (edited), scheme, area and perimeter.

<a id="cc_app-area_ui-schemesdialog"></a>

### struct `SchemesDialog`

```rust
pub struct SchemesDialog
```

The open Area Schemes dialog: its schemes, the one picked and the
texts being typed. OK keeps its changes, Cancel undoes them.

*Some fields are private.*

<a id="cc_app-area_ui-open_schemes"></a>

### fn `open_schemes`

```rust
pub fn open_schemes(state: &mut AppState)
```

<a id="cc_app-area_ui-show_schemes"></a>

### fn `show_schemes`

```rust
pub fn show_schemes(ctx: &egui::Context, state: &mut AppState)
```

<a id="mod-cc_app-backstage"></a>

## `cc_app::backstage`

<sub>`crates/cc_app/src/backstage.rs`</sub>

The File tab as a page over the window (a backstage): the project
commands down the left, and the recent projects or the export formats on
the right. It closes with Esc, its back arrow, another tab or a command run.

**Items:** [`Page`](#cc_app-backstage-page) · [`opened`](#cc_app-backstage-opened) · [`show`](#cc_app-backstage-show)

<a id="cc_app-backstage-page"></a>

### enum `Page`

```rust
pub enum Page
```

The page shown on the right.

**Traits:** `Clone`, `Copy`, `Debug`, `Default`, `PartialEq`, `Eq`

**Variants**

- `Recent`
- `Export`

<a id="cc_app-backstage-opened"></a>

### fn `opened`

```rust
pub fn opened(ctx: &egui::Context, before: RibbonTab)
```

File was picked while `before` was the tab: remember it, and start on the recent projects.

<a id="cc_app-backstage-show"></a>

### fn `show`

```rust
pub fn show(ctx: &egui::Context, state: &mut AppState, top: f32)
```

The page, from `top` (under the tab titles) to the bottom of the window.

<a id="mod-cc_app-bracing_ui"></a>

## `cc_app::bracing_ui`

<sub>`crates/cc_app/src/bracing_ui.rs`</sub>

Bracing in the app: the Bracing command (the bay between two selected
columns, else the two-click tool), the tool's options bar and the
properties of a selected bracing (every parameter through `element_set`,
which regenerates its braces in the same undo step).

**Items:** [`between_columns`](#cc_app-bracing_ui-between_columns) · [`start`](#cc_app-bracing_ui-start) · [`tool_options`](#cc_app-bracing_ui-tool_options) · [`edit`](#cc_app-bracing_ui-edit) · [`props`](#cc_app-bracing_ui-props)

<a id="cc_app-bracing_ui-between_columns"></a>

### fn `between_columns`

```rust
pub fn between_columns(state: &AppState, columns: Vec<u64>, material: StructuralMaterial) -> BracingCreate
```

The command for the bay between two columns, with the tool's options
(the storey height comes from the columns).

<a id="cc_app-bracing_ui-start"></a>

### fn `start`

```rust
pub fn start(state: &mut AppState)
```

The Bracing command: with two columns selected it braces their bay,
otherwise it starts the tool (two clicks: the bay's column axes).

<a id="cc_app-bracing_ui-tool_options"></a>

### fn `tool_options`

```rust
pub fn tool_options(ui: &mut Ui, state: &mut AppState)
```

The options bar of the Bracing tool.

<a id="cc_app-bracing_ui-edit"></a>

### fn `edit`

```rust
pub fn edit(state: &mut AppState, id: ElementId, field: &str, f: impl FnOnce(&mut Bracing))
```

Change bracing `id` as `f` changes a copy of it (`element_set`, which
regenerates its braces); edits under one `field` merge while dragging.

<a id="cc_app-bracing_ui-props"></a>

### fn `props`

```rust
pub fn props(ui: &mut Ui, state: &mut AppState, id: ElementId, bracing: &Bracing)
```

The rows of a selected bracing.

<a id="mod-cc_app-browser"></a>

## `cc_app::browser`

<sub>`crates/cc_app/src/browser.rs`</sub>

Project Browser: the tree of views, schedules and sheets, grouped as the
project's browser organization says (`cc_core::browser`): by view type
alone, or by the criteria of the scheme in use; then the project's
groups of elements, by name (see `crate::group_ui`). A search field on
top keeps the rows whose names contain what is typed, and a group can be
dragged from its row onto a plan to place a copy.

**Items:** [`ViewDrag`](#cc_app-browser-viewdrag) · [`GroupDrag`](#cc_app-browser-groupdrag) · [`category_icon`](#cc_app-browser-category_icon) · [`body`](#cc_app-browser-body) · [`organization_button`](#cc_app-browser-organization_button)

<a id="cc_app-browser-viewdrag"></a>

### struct `ViewDrag`

```rust
pub struct ViewDrag(pub ViewId)
```

A view dragged from the browser (dropped on a sheet, it is placed there).

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

<a id="cc_app-browser-groupdrag"></a>

### struct `GroupDrag`

```rust
pub struct GroupDrag(pub cc_core::GroupId)
```

A group of elements dragged from the browser (dropped on a plan, a copy is placed there).

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

<a id="cc_app-browser-category_icon"></a>

### fn `category_icon`

```rust
pub fn category_icon(category: ViewCategory) -> Icon
```

<a id="cc_app-browser-body"></a>

### fn `body`

```rust
pub fn body(ui: &mut Ui, state: &mut AppState)
```

The browser's tree, under a header drawn by the caller.

<a id="cc_app-browser-organization_button"></a>

### fn `organization_button`

```rust
pub fn organization_button(ui: &mut Ui, state: &mut AppState)
```

The menu entry that opens the Browser Organization dialog.

<a id="mod-cc_app-browser_org_dialog"></a>

## `cc_app::browser_org_dialog`

<sub>`crates/cc_app/src/browser_org_dialog.rs`</sub>

The Browser Organization dialog (*View → Browser Organization*, also in
the menu of the project browser's groups): the schemes that group the
browser's views. The marked scheme is the one in use, and the browser
follows it at once; *Default* lists the views by type alone. A project
scheme has a name and the criteria it nests, outermost first. Every
change runs a `browser_scheme_*` command; OK keeps them, Cancel undoes
them all (`dialog::session`, through `crate::graphics_dialog::Edits`).

**Items:** [`BrowserOrgDialog`](#cc_app-browser_org_dialog-browserorgdialog) · [`open`](#cc_app-browser_org_dialog-open) · [`show`](#cc_app-browser_org_dialog-show)

<a id="cc_app-browser_org_dialog-browserorgdialog"></a>

### struct `BrowserOrgDialog`

```rust
pub struct BrowserOrgDialog
```

The open Browser Organization dialog.

*Some fields are private.*

**Methods**

- `pub fn edits_finish(self, state: &mut AppState, keep: bool)`

  Close the dialog's edits: keep them (OK) or undo them (Cancel).


<a id="cc_app-browser_org_dialog-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

<a id="cc_app-browser_org_dialog-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="mod-cc_app-cad_ui"></a>

## `cc_app::cad_ui`

<sub>`crates/cc_app/src/cad_ui.rs`</sub>

Imported CAD drawings in the app: the Import CAD and Import Image
commands (file dialog or files dropped on the window), and their
properties and layers, and Explode. Every change runs an engine command
(`cad_import`, `image_import`, `element_set`, `cad_layers_set`,
`cad_explode`).

**Items:** [`EXTENSIONS`](#cc_app-cad_ui-extensions) · [`cad_view`](#cc_app-cad_ui-cad_view) · [`selected_import`](#cc_app-cad_ui-selected_import) · [`explode_selected`](#cc_app-cad_ui-explode_selected) · [`import_cad`](#cc_app-cad_ui-import_cad) · [`import_cad_path`](#cc_app-cad_ui-import_cad_path) · [`import_image`](#cc_app-cad_ui-import_image) · [`import_image_path`](#cc_app-cad_ui-import_image_path) · [`dropped_files`](#cc_app-cad_ui-dropped_files) · [`props`](#cc_app-cad_ui-props)

<a id="cc_app-cad_ui-extensions"></a>

### const `EXTENSIONS`

```rust
pub const EXTENSIONS: [&str; 2]
```

File extensions read as CAD drawings.

<a id="cc_app-cad_ui-cad_view"></a>

### fn `cad_view`

```rust
pub fn cad_view(state: &AppState) -> Option<ViewId>
```

The active view when it can hold an imported drawing.

<a id="cc_app-cad_ui-selected_import"></a>

### fn `selected_import`

```rust
pub fn selected_import(state: &AppState) -> Option<ElementId>
```

The imported drawing selected alone, if any.

<a id="cc_app-cad_ui-explode_selected"></a>

### fn `explode_selected`

```rust
pub fn explode_selected(state: &mut AppState)
```

Explode the selected imported drawing into detail lines, filled regions
and text notes of its view (`cad_explode`), selecting what it made.

<a id="cc_app-cad_ui-import_cad"></a>

### fn `import_cad`

```rust
pub fn import_cad(state: &mut AppState)
```

Pick a DWG or DXF file and import it into the active view.

<a id="cc_app-cad_ui-import_cad_path"></a>

### fn `import_cad_path`

```rust
pub fn import_cad_path(state: &mut AppState, path: PathBuf)
```

Import the drawing at `path` into the active view, select it and report
what was read.

<a id="cc_app-cad_ui-import_image"></a>

### fn `import_image`

```rust
pub fn import_image(state: &mut AppState)
```

Pick a picture or an SVG file and import it into the active view.

<a id="cc_app-cad_ui-import_image_path"></a>

### fn `import_image_path`

```rust
pub fn import_image_path(state: &mut AppState, path: PathBuf)
```

Import the picture or SVG at `path` into the active view, centered on
what it shows, and select it.

<a id="cc_app-cad_ui-dropped_files"></a>

### fn `dropped_files`

```rust
pub fn dropped_files(ctx: &egui::Context, state: &mut AppState)
```

A file Open takes (`crate::actions::opens`) dropped on the window opens, also on the home
screen; DWG and DXF drawings, pictures and SVG files go into the active view.

<a id="cc_app-cad_ui-props"></a>

### fn `props`

```rust
pub fn props(ui: &mut Ui, state: &mut AppState, id: ElementId, c: &CadImport)
```

Properties of an imported drawing: file, placement, colors and layers.

<a id="mod-cc_app-callout_ui"></a>

## `cc_app::callout_ui`

<sub>`crates/cc_app/src/callout_ui.rs`</sub>

Callouts in the app: the Callout tool draws a rectangle in a plan,
ceiling plan, section or elevation and makes a detail view of that
region (`callout_create`); the Select tool picks a callout's mark, moves
it and resizes it by its corners (the detail view's crop, `view_set`)
and opens its view on a double-click; the view's properties show the
callout's parent and open the view.

**Items:** [`CalloutOptions`](#cc_app-callout_ui-calloutoptions) · [`Part`](#cc_app-callout_ui-part) · [`tool`](#cc_app-callout_ui-tool) · [`options`](#cc_app-callout_ui-options) · [`select`](#cc_app-callout_ui-select) · [`view_rows`](#cc_app-callout_ui-view_rows)

<a id="cc_app-callout_ui-calloutoptions"></a>

### struct `CalloutOptions`

```rust
pub struct CalloutOptions
```

Options of the Callout tool.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Default`

**Fields**

- `scale: u32`

  Scale denominator of the new detail view (`0`: about five times the parent's).

- `drafting: Option<ViewId>`

  A drafting view the callout points to instead of a new detail view.


<a id="cc_app-callout_ui-part"></a>

### enum `Part`

```rust
pub enum Part
```

What a drag of a callout mark holds.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Variants**

- `Body`

  The whole mark, moved.

- `Corner(usize)`

  A corner of the rectangle (as `CropBox::corners` counts them).


<a id="cc_app-callout_ui-tool"></a>

### fn `tool`

```rust
pub fn tool(_ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, view: &View, xf: &Xf)
```

The Callout tool: two clicks give opposite corners of the rectangle.

<a id="cc_app-callout_ui-options"></a>

### fn `options`

```rust
pub fn options(ui: &mut Ui, state: &mut AppState)
```

The Callout tool's options: the detail view's scale, or a drafting view to point to.

<a id="cc_app-callout_ui-select"></a>

### fn `select`

```rust
pub fn select(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, xf: &Xf, drawing: &Drawing2D) -> bool
```

Callout marks under the Select tool. Returns `true` when they took the
pointer this frame (the element selection is left alone).

<a id="cc_app-callout_ui-view_rows"></a>

### fn `view_rows`

```rust
pub fn view_rows(ui: &mut Ui, state: &mut AppState, id: ViewId)
```

The callout and crop rows of a view's properties: the view its callout
is drawn in, opening the view, removing the callout or the crop.

<a id="mod-cc_app-canvas"></a>

## `cc_app::canvas`

<sub>`crates/cc_app/src/canvas.rs`</sub>

2D view canvas: plans, ceilings, elevations, sections, legends and drafting views.

**Items:** [`ZoomCommand`](#cc_app-canvas-zoomcommand) · [`ZoomNav`](#cc_app-canvas-zoomnav) · [`View2DState`](#cc_app-canvas-view2dstate) · [`zoom`](#cc_app-canvas-zoom) · [`show`](#cc_app-canvas-show) · [`temporary_frame`](#cc_app-canvas-temporary_frame) · [`ViewBar`](#cc_app-canvas-viewbar) · [`view_toolbar`](#cc_app-canvas-view_toolbar)

<a id="cc_app-canvas-zoomcommand"></a>

### enum `ZoomCommand`

```rust
pub enum ZoomCommand
```

Zoom commands of the view toolbar menu.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`

**Variants**

- `Region`

  Drag a window to zoom into.

- `OutTwo`

  Zoom out by half around the view center.

- `Fit`
- `FitAll`

  Zoom every open view to fit.

- `SheetSize`

  One paper millimeter shows as one screen millimeter.

- `Previous`
- `Next`

**Methods**

- `pub const ALL: [ZoomCommand; 7]`
- `pub fn key(self) -> &'static str`

<a id="cc_app-canvas-zoomnav"></a>

### struct `ZoomNav`

```rust
pub struct ZoomNav
```

What the zoom menu can offer in a view.

**Traits:** `Debug`, `Clone`, `Copy`, `Default`

**Fields**

- `back: bool`
- `forward: bool`
- `sheet_size: bool`

  The view has a paper scale ("zoom sheet size").


<a id="cc_app-canvas-view2dstate"></a>

### struct `View2DState`

```rust
pub struct View2DState
```

Pan/zoom state of a 2D view.

**Traits:** `Debug`, `Clone`, `Default`

**Fields**

- `center: DVec2`

  Drawing coordinates shown at the canvas center.

- `ppm: f64`

  Screen points per drawing unit.

- `fitted: bool`

  Whether the view has been zoomed to fit at least once (or after "zoom extents").

- `zoom_region: bool`

  "Zoom in region" waits for a window; the drag's start once it began.

- `turn: DVec2`

  How the view is turned on screen (see `cc_views::view_turn`).


*Some fields are private.*

**Methods**

- `pub fn xf(&self, rect: Rect) -> Xf`
- `pub fn framed(&self, p: DVec2) -> DVec2`

  A drawing point as the turned view shows it (upright on screen).

- `pub fn nav(&self) -> ZoomNav`
- `pub fn apply(&mut self, cmd: ZoomCommand, mm_scale: f64)`

  Run a zoom command; `mm_scale` is the drawing's paper millimeters
  per drawing unit (sheets: 1; plans at 1:100: 10).

- `pub fn request_fit(&mut self)`

  Zoom to fit on the next frame (fitting needs the drawing's bounds),
  remembering the current pan/zoom.

- `pub fn start_empty(&mut self, scale: u32, drafting: bool)`

  Where a view with nothing to fit starts. A view of the model shows
  the first meters of a building; a drafting view, drawn at its own
  scale, shows as much paper as a 1:100 plan does at that zoom, so what
  is annotated in it can be read (issue #318: at the zoom of a building
  the text of a 1:10 detail is a pixel tall).

- `pub fn fit(&mut self, (lo, hi): (DVec2, DVec2), rect: Rect)`

  Zoom to the rectangle from `lo` to `hi` as the view shows it (in a
  turned view, turned with it: see `Self::framed`).

- `pub fn needs_fit(&self, rect: Rect) -> bool`

  Whether to zoom to fit now: the view was never fitted, or it was left
  as fitted and its canvas changed size.

- `pub fn navigate(&mut self, ui: &Ui, resp: &Response, rect: Rect)`

  Wheel or pinch zoom around the cursor, two-finger (trackpad) and
  middle-button pan (see `crate::gestures`).

- `pub fn region(&mut self, ui: &Ui, resp: &Response, painter: &egui::Painter, rect: Rect) -> bool`

  "Zoom in region": drag a window and zoom to it; a click or Esc cancels.
  Returns true while it takes the pointer (tools wait meanwhile).


<a id="cc_app-canvas-zoom"></a>

### fn `zoom`

```rust
pub fn zoom(state: &mut AppState, view: ViewId, cmd: ZoomCommand, mm_scale: f64)
```

Run a toolbar zoom command on `view` (or, for "fit all", on every view).

<a id="cc_app-canvas-show"></a>

### fn `show`

```rust
pub fn show(ui: &mut Ui, state: &mut AppState, view_id: ViewId)
```

Show a graphical 2D view and run the active tool on it.

<a id="cc_app-canvas-temporary_frame"></a>

### fn `temporary_frame`

```rust
pub fn temporary_frame(ui: &mut Ui, state: &mut AppState, rect: Rect, view_id: ViewId)
```

While something is temporarily hidden or isolated in the view: a colored
border and a chip naming the state, with Reset and Make Permanent. While
Reveal Hidden is on: its own border and chip, with Unhide (of what is
selected) and Close.

<a id="cc_app-canvas-viewbar"></a>

### struct `ViewBar`

```rust
pub struct ViewBar
```

What the view bar of a view offers besides zooming: its scale, detail level and visual style,
each when the view has it (see `ViewBar::of`).

**Traits:** `Clone`, `Copy`, `Default`

**Fields**

- `scale: Option<u32>`
- `detail: Option<cc_core::DetailLevel>`
- `style: Option<cc_core::VisualStyle>`
- `crop: Option<(bool, bool)>`

  Clip to Crop and Show Crop Outline, for views that can be cropped.


**Methods**

- `pub fn of(state: &AppState, id: ViewId) -> ViewBar`

  The view bar of view `id`: views of the model have all three, drafting views a scale and
  a detail level, 3D views no scale, sheets none.


<a id="cc_app-canvas-view_toolbar"></a>

### fn `view_toolbar`

```rust
pub fn view_toolbar(ui: &mut Ui, state: &mut AppState, rect: Rect, view_id: ViewId, nav: ZoomNav) -> Option<ZoomCommand>
```

Floating chip in the view corner: the scale, detail level and visual style
of the view (those `ViewBar::of` gives; each opens a menu that sets it,
unless the view's template controls it) and the zoom button: a click runs
the default zoom command, the arrow opens the menu of all of them. Returns
the zoom command to run.

<a id="mod-cc_app-clash_ui"></a>

## `cc_app::clash_ui`

<sub>`crates/cc_app/src/clash_ui.rs`</sub>

Clash detection in the application: the Clash Detection dialog
(*Insert → Coordination*). Its tests set categories of
set A against set B with a tolerance; a run lists the clashes, each
reviewed with a status and a note and shown in a 3D view. Its BCF tab
writes the open clashes to a BCF file and reads one to show its issues.
Every change goes through the engine's commands; OK keeps the dialog's
changes, Cancel undoes them.

**Items:** [`ClashDialog`](#cc_app-clash_ui-clashdialog) · [`open`](#cc_app-clash_ui-open) · [`status_label`](#cc_app-clash_ui-status_label) · [`show`](#cc_app-clash_ui-show)

<a id="cc_app-clash_ui-clashdialog"></a>

### struct `ClashDialog`

```rust
pub struct ClashDialog
```

The open Clash Detection dialog.

*Some fields are private.*

<a id="cc_app-clash_ui-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

<a id="cc_app-clash_ui-status_label"></a>

### fn `status_label`

```rust
pub fn status_label(s: ClashStatus) -> String
```

The name of a status, translated.

<a id="cc_app-clash_ui-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="mod-cc_app-clipboard"></a>

## `cc_app::clipboard`

<sub>`crates/cc_app/src/clipboard.rs`</sub>

Clipboard: cut, copy and paste of elements within the open project, and
match type (pick an element, then click others to give them its type).
The clipboard holds a snapshot of the copied elements (with the doors and
windows of copied walls), so a cut can be pasted after its originals are
gone. It lives in the app state and is dropped with the document, since
its type and level ids only mean something in that project.

**Items:** [`Clipboard`](#cc_app-clipboard-clipboard) · [`copy`](#cc_app-clipboard-copy) · [`cut`](#cc_app-clipboard-cut) · [`paste`](#cc_app-clipboard-paste) · [`paste_aligned`](#cc_app-clipboard-paste_aligned) · [`ghost`](#cc_app-clipboard-ghost) · [`paste_tool`](#cc_app-clipboard-paste_tool) · [`start_match_type`](#cc_app-clipboard-start_match_type) · [`match_type_tool`](#cc_app-clipboard-match_type_tool)

<a id="cc_app-clipboard-clipboard"></a>

### struct `Clipboard`

```rust
pub struct Clipboard
```

Copied elements and, while pasting, their preview in the active view.

**Traits:** `Default`

*Some fields are private.*

**Methods**

- `pub fn is_empty(&self) -> bool`

<a id="cc_app-clipboard-copy"></a>

### fn `copy`

```rust
pub fn copy(ctx: &egui::Context, state: &mut AppState) -> bool
```

Copy the selection to the clipboard. The system clipboard gets a short
note, which also makes Ctrl+V reach the app (egui only reports a paste
when the system clipboard holds text).

<a id="cc_app-clipboard-cut"></a>

### fn `cut`

```rust
pub fn cut(ctx: &egui::Context, state: &mut AppState)
```

Copy the selection to the clipboard and delete it (pinned elements stay).

<a id="cc_app-clipboard-paste"></a>

### fn `paste`

```rust
pub fn paste(state: &mut AppState)
```

Ctrl+V: place the clipboard with a click in a plan view; elsewhere paste
it where it was copied. What was drawn in a view (detail lines, regions,
notes, dimensions…) goes into the active view when it is a 2D view that
holds such elements, else back into its own view.

<a id="cc_app-clipboard-paste_aligned"></a>

### fn `paste_aligned`

```rust
pub fn paste_aligned(state: &mut AppState, current_level: bool)
```

Paste where the elements were copied, on their own levels or (with
`current_level`) on the active plan's level.

<a id="cc_app-clipboard-ghost"></a>

### fn `ghost`

```rust
pub(crate) fn ghost(project: &cc_core::Project, elements: &[Element], view: ViewId, level: LevelId, target: Option<ViewId>) -> Option<(Rc<Drawing2D>, BTreeSet<ElementId>, DVec2)>
```

`elements` (a copy set, see `cc_core::Project::copy_set`) as drawn in
`view` on `level`: a scratch copy of the project holding only them (plus
the walls of lone doors and windows, which are not drawn), with the
center of their linework, the point that follows the cursor. Detailing
shows in `target` when given.

<a id="cc_app-clipboard-paste_tool"></a>

### fn `paste_tool`

```rust
pub fn paste_tool(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, view: ViewId, level: LevelId, xf: &Xf)
```

Paste tool: the clipboard follows the cursor (its center on the snapped
point) and a click places it on the view's level.

<a id="cc_app-clipboard-start_match_type"></a>

### fn `start_match_type`

```rust
pub fn start_match_type(state: &mut AppState)
```

Start match type: with one element selected it is the source, otherwise
the first click picks it.

<a id="cc_app-clipboard-match_type_tool"></a>

### fn `match_type_tool`

```rust
pub fn match_type_tool(resp: &Response, painter: &Painter, state: &mut AppState, xf: &Xf, drawing: &Drawing2D)
```

Match type tool: the first click picks the source, later clicks give its
type to elements of the same category (a click on empty space picks again).

<a id="mod-cc_app-commands"></a>

## `cc_app::commands`

<sub>`crates/cc_app/src/commands.rs`</sub>

Interface commands: every ribbon, quick access and palette entry is a
`UiCommand`, so its label, shortcut, description, the engine command it
runs and whether it is available now (and why not) are defined once and
read by every place that shows it.

**Items:** [`set_key_overrides`](#cc_app-commands-set_key_overrides) · [`UiCommand`](#cc_app-commands-uicommand) · [`DEVICE_TOOLS`](#cc_app-commands-device_tools) · [`phase_view`](#cc_app-commands-phase_view) · [`graphics_view`](#cc_app-commands-graphics_view) · [`invoke`](#cc_app-commands-invoke) · [`contextual`](#cc_app-commands-contextual) · [`run`](#cc_app-commands-run)

<a id="cc_app-commands-set_key_overrides"></a>

### fn `set_key_overrides`

```rust
pub fn set_key_overrides(keys: &std::collections::BTreeMap<String, String>)
```

Use `keys` (command id → typed keys, or empty) as the custom shortcuts.

<a id="cc_app-commands-uicommand"></a>

### enum `UiCommand`

```rust
pub enum UiCommand
```

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`

**Variants**

- `Home`
- `New`
- `Open`
- `Save`
- `SaveAs`
- `SaveTemplate`
- `CloseProject`
- `ImportIfc`
- `ImportRvt`

  Open a Revit project (.rvt) as a new project, converted to IFC first.

- `ImportCad`

  Import a DWG or DXF drawing into the active view.

- `ImportImage`

  Import a picture or an SVG drawing into the active view.

- `ImportSkp`

  Insert a SketchUp model into the open project.

- `ImportObj`

  Insert a Wavefront OBJ model into the open project.

- `ImportGltf`

  Insert a glTF model (.glb, .gltf) into the open project.

- `ExportIfc`
- `ExportGltf`
- `ExportPdf`
- `ExportSvg`
- `ExportImage`
- `ExportDxf`
- `About`
- `CheckUpdates`
- `Preferences`
- `KeyboardShortcuts`

  Preferences at its Keyboard shortcuts page.

- `Undo`
- `Redo`
- `Default3D`
- `Place(Category)`

  The placement tool of a model category.

- `StructurePlace(Category, cc_core::StructuralMaterial)`

  Start the column or beam tool on a type of the given structural material.

- `NewComponent`
- `LoadComponent`
- `ComponentLibrary`
- `EditComponent`

  Open the component modeling environment on the selected component.

- `CompExtrusion`

  Environment tools and actions.

- `CompRevolution`
- `CompSweep`
- `CompBlend`
- `CompRefPlane`
- `CompDimension`
- `CompEqual`
- `CompConnector`
- `CompSaveFile`
- `CompFinish`
- `CompCancel`
- `SketchLine`

  Sketch mode: drawing tools, picking the walls, finish and cancel.

- `SketchRect`
- `SketchPolygon`
- `SketchPolygonOut`
- `SketchCircle`
- `SketchEllipse`
- `SketchSpline`
- `SketchArc3`
- `SketchArcCenter`
- `SketchArcTangent`
- `SketchPoint`

  A measured point of a terrain (its elevation from the options bar).

- `SketchPickWalls`
- `SketchFinish`
- `SketchCancel`
- `WallFillet`

  The wall tool's *Fillet* mode: an arc wall rounding the corner of two walls.

- `WallPickLines`

  The wall tool's *Pick Lines* mode: walls along detail lines and grids.

- `DetailFillet`

  The Detail Line tool's *Fillet Arc*: an arc rounding the corner of two straight detail lines.

- `EditBoundary`

  Open the sketch of the selected floor, ceiling, roof or mass.

- `EditProfile`

  Open the profile of the selected sweep's type in a sketch.

- `EditWallProfile`

  Open the elevation profile of the selected wall in a sketch.

- `ResetWallProfile`

  Remove the selected wall's elevation profile.

- `EditTitleBlock`

  Open the active sheet's title block in the editor.

- `NewTitleBlock`

  Create a title block from the standard layout and open it.

- `TbLines`

  Sketch lines and arcs of a title block.

- `TbText`

  Place a text on a title block.

- `TbImage`

  Place a picture on a title block.

- `Select`
- `SelectInstances`
- `ColumnsAtGrids`
- `GridFrame`

  Opens the Grid Frame dialog.

- `SteelBuilding`
- `LightSteelFrame`

  Opens the Wall Framing dialog for light steel.

- `WoodFrame`

  Opens the Wall Framing dialog for wood.

- `AlignGridEnds`
- `BeamsOnGrids`
- `BeamsBetweenColumns`
- `StructuralSchedules`
- `FootingsUnderColumns`
- `StripFootingsUnderWalls`
- `FoundationSlab`
- `SlabJoinSupports`
- `AnalyticalView`
- `AnalyticalExport`
- `Truss`
- `Bracing`

  Brace the bay between two selected columns, else start the Bracing tool.

- `TypicalRebar`
- `PileCapRebar`

  Reinforce the selected pile caps, else the active level's caps without reinforcement.

- `PileRebar`

  Reinforce the selected piles and the selected caps' piles, else the active level's.

- `Connection(cc_core::connection::ConnectionKind)`

  Place connections of a kind on the selected members, else the active level's.

- `RebarView`
- `SteelSchedule`
- `StructuralPlan`
- `NumberStructure`
- `StructureTags`
- `PlaceFixture`
- `PlaceDevice`
- `Systems`
- `PlumbingPlan`
- `ElectricalPlan`
- `MepSchedules`
- `MepConnect`
- `Trench`

  A trench along the selected pipes.

- `PipeSupports`

  Supports along the selected pipes.

- `MepSizing`
- `PanelDiagram`
- `PlaceDeviceOf(cc_core::DeviceKind)`

  Place a communications or lightning protection device (its built-in type made on first use).

- `EarthRing`
- `LpsCheck`
- `Cabling`
- `CommunicationsPlan`
- `LightningPlan`
- `Dimension(DimensionMode)`
- `Text`
- `LevelMarkPlan`
- `LevelMarkSection`
- `SpotCoordinates`

  Spot coordinates in plans (*Annotate → Levels*).

- `SpotSlope`

  Spot slopes in plans (*Annotate → Levels*).

- `AddLeader`
- `DimensionLength`

  The whole length of the selected walls and detail lines.

- `DimensionSegments`

  Their segments: between openings, or between crossings.

- `DimensionTextOnly`

  Only the text of the selected dimensions.

- `DetailLine`
- `FilledRegion`
- `MaskingRegion`
- `RevisionCloud`
- `LineStyles`
- `TagTypes`

  Opens the Tag Types dialog: tag and view mark types.

- `BrowserOrganization`
- `DetailComponent`
- `CreateDetailComponent`
- `Move`
- `CopyElements`
- `Rotate`
- `MirrorPick`
- `MirrorDraw`
- `FlipWalls`

  Swap the exterior and interior sides of the selected walls (Space).

- `Array`
- `Align`
- `PushPull`
- `MassWalls`

  Walls, floors and a roof from the selected masses.

- `MassSlabs`
- `MassRoof`
- `Offset`
- `TrimCorner`
- `TrimExtend`
- `Split`
- `ToggleJoin`
- `Measure`
- `JoinGeometry`
- `UnjoinGeometry`
- `JoinRoof`

  Pick a roof (a wing or bay), then the roof it meets.

- `UnjoinRoof`

  Unjoin the selected roofs from the roofs they were joined to.

- `AttachTop`
- `DetachTop`
- `Paint`

  Paint faces with a material in a 3D view.

- `RemovePaint`
- `Group`
- `Ungroup`
- `EditGroup`

  Edit the selected group: its members can be picked one by one.

- `FinishGroup`

  End Edit Group.

- `AddToGroup`

  Put the selected elements into the group (the one being edited, or
  the one the selection touches).

- `RemoveFromGroup`

  Take the selected members out of the group being edited.

- `RenameGroup`
- `PlaceGroup`

  Place copies of the selected group with clicks.

- `Explode`

  Explode the selected imported drawing into native 2D elements.

- `Pin`
- `Unpin`
- `Delete`
- `Paste`
- `Cut`
- `ClipboardCopy`
- `MatchType`
- `CreateSimilar`

  Start the tool that draws an element like the selected one (#405).

- `FloorPlan`
- `CeilingPlan`
- `New3D`
- `Section`
- `Callout`

  Draw a callout: a detail view of a region of the active view.

- `InteriorElevation`

  Place an interior elevation marker in a space of the active plan.

- `RoomInteriorElevations`

  Interior elevations of the selected rooms, a marker at each room's point.

- `Elevations`
- `Legend`
- `DraftingView`
- `Schedule`
- `Sheet`
- `ZoomFit`
- `CloseInactiveViews`

  Close every view tab but the active one.

- `VisibilityGraphics`
- `ViewFilters`
- `ViewTemplates`
- `SunSettings`
- `ToggleProjection`

  Switch the active 3D view between perspective and orthographic projection.

- `SectionBox`

  The active 3D view's section box: around the selection, else on or off.

- `Render`

  Path trace the active 3D view in the render window.

- `OverrideGraphics`
- `HideInView`
- `UnhideInView`

  Show the elements hidden in the active view again.

- `RevealHidden`

  Reveal Hidden: draw what is hidden in the active view, to pick and unhide it.

- `TempHide`
- `TempIsolate`
- `TempHideCategory`
- `TempIsolateCategory`
- `TempReset`
- `TempPermanent`
- `Phases`
- `Revisions`
- `AreaPlan`

  Make an area plan of the active level and open it.

- `AreaSchemes`

  The project's area schemes.

- `ProjectParameters`

  The Project Parameters dialog.

- `ClashDetection`

  The Clash Detection dialog.

- `LinkedModels`

  The Linked Models dialog.

- `Zones`
- `DesignOptions`
- `ActiveOption`
- `Demolish`
- `Interact`

  Click placed components to run their actions.

- `CurtainGrid`
- `ProjectInfo`
- `SiteLocation`
- `PropertyLineTable`

  Opens the Property Line by Table dialog (distances and bearings).

- `Units`
- `Measurements`

  The project's measurement conventions (*Manage → Project → Measurements & Quantities*).

- `GlobalParams`

  The project's global parameters (*Manage → Project → Global Parameters*).

- `Levels`
- `Materials`
- `FillPatterns`
- `Profiles`
- `PipeCatalog`

  The Pipe Catalog: pipe series, their sizes and fittings, and types made from them.

- `Finishes`

  The Finish Manager: finish definitions, packages and the measurement convention.

- `MacroRecord`
- `MacroRun`
- `MacroEditor`

  Open or close the macro editor.

- `VisualProgramming`

  Open or close the visual programming editor.

- `Plugins`
- `PluginDevTools`

  The plugin developer tools menu (console, reload, every plugin
  command); run from the palette, it opens or closes the console.

- `PluginConsole`

  Open or close the Plugin console.

- `ToggleRibbon`
- `CommandPalette`

**Methods**

- `pub fn all() -> Vec<UiCommand>`

  Every command, in ribbon order.

- `pub fn from_keys(keys: &str) -> Option<UiCommand>`

  The command the typed `keys` run (`WA`, `1`, `Shift+W`).

- `pub fn typed_keys() -> Vec<(String, UiCommand)>`

  The commands with keys typed in a view, and the keys.

- `pub fn from_id(id: &str) -> Option<UiCommand>`

  The command named `id` (see `UiCommand::id`).

- `pub fn icon(self) -> Icon`
- `pub fn badge(self) -> Option<Badge>`

  The mark of the kind of action: creating, importing, exporting.

- `pub fn label(self, state: &AppState) -> String`

  Button label.

- `pub fn title(self, state: &AppState) -> String`

  Tooltip title: the label, plus what undo and redo would change.

- `pub fn description(self) -> String`

  What the command does, one or two sentences.

- `pub fn shortcut(self) -> Option<String>`

  Keyboard shortcut: a Ctrl chord or keys typed in a view (see
  `crate::key_sequence`); typed keys follow the user's choices (Preferences →
  Shortcuts).

- `pub fn keys_with(self, custom: Option<&str>) -> Option<String>`

  The keys the command has when the user chose `custom` for it (typed
  keys, or empty for none).

- `pub fn fixed_key(self) -> Option<&'static str>`

  The key that always runs the command, whatever keys the user
  gives it as well: Delete deletes.

- `pub fn id(self) -> String`

  A stable name of the command, under which its custom keys are kept.

- `pub fn customizable(self) -> bool`

  Whether the user may change the keys: typed ones and commands
  without keys, and Delete, which takes typed keys beside its own
  (Ctrl chords and Esc are fixed).

- `pub fn default_shortcut(self) -> Option<&'static str>`

  The keys the command has before any change by the user.

- `pub fn engine(self) -> Option<&'static str>`

  The engine command that makes the change, as scripts and the MCP server call it.

- `pub fn unavailable(self, state: &AppState) -> Option<String>`

  Why the command cannot run now, or `None` when it can.

- `pub fn selected(self, state: &AppState) -> bool`

  Whether the command's tool or mode is the active one.


<a id="cc_app-commands-device_tools"></a>

### const `DEVICE_TOOLS`

```rust
pub const DEVICE_TOOLS: [cc_core::DeviceKind; 4]
```

Communications and lightning protection devices placed by a tool of their own.

<a id="cc_app-commands-phase_view"></a>

### fn `phase_view`

```rust
pub fn phase_view(state: &AppState) -> Option<cc_core::ViewId>
```

The active view when it is a 2D view with a phase (plans, elevations, sections).

<a id="cc_app-commands-graphics_view"></a>

### fn `graphics_view`

```rust
pub fn graphics_view(state: &AppState) -> Option<cc_core::ViewId>
```

The active view when it has visibility/graphics (plans, elevations, sections, 3D, drafting views).

<a id="cc_app-commands-invoke"></a>

### fn `invoke`

```rust
pub fn invoke(state: &mut AppState, ctx: &egui::Context, command: UiCommand)
```

Run `command` if it is available; otherwise say why in the status bar.

<a id="cc_app-commands-contextual"></a>

### fn `contextual`

```rust
pub fn contextual(state: &AppState) -> Vec<(String, Vec<UiCommand>)>
```

The commands that edit only some categories, for what is selected: one
group per selected category that has any, with the category's name, and
the active sheet's title block. These are the Modify tab's highlighted
groups and part of the right-click menu over a view, their only places in
the ribbon.

<a id="cc_app-commands-run"></a>

### fn `run`

```rust
pub fn run(state: &mut AppState, ctx: &egui::Context, command: UiCommand)
```

<a id="mod-cc_app-component_env"></a>

## `cc_app::component_env`

<sub>`crates/cc_app/src/component_env.rs`</sub>

The component modeling environment: a workspace of its own where one
component is shaped. It replaces the project's views with the
component's plan, front, side and 3D views, the ribbon with the *Create*
tab and the left panel with the component's parameters, types and the
selected reference plane or dimension.
Every change is an engine command on the component (`component_*`), so
it applies to every type of the component and undoes like any edit.
*Finish* keeps the changes; *Cancel* undoes everything done since the
environment opened.

**Items:** [`VIEW_SCALE`](#cc_app-component_env-view_scale) · [`Pick`](#cc_app-component_env-pick) · [`EnvTool`](#cc_app-component_env-envtool) · [`Env`](#cc_app-component_env-env) · [`open`](#cc_app-component_env-open) · [`open_on`](#cc_app-component_env-open_on) · [`open_new`](#cc_app-component_env-open_new) · [`target_type`](#cc_app-component_env-target_type) · [`save_file`](#cc_app-component_env-save_file) · [`finish`](#cc_app-component_env-finish) · [`cancel`](#cc_app-component_env-cancel) · [`component`](#cc_app-component_env-component) · [`type_ref`](#cc_app-component_env-type_ref) · [`view_scale`](#cc_app-component_env-view_scale) · [`plane_from_line`](#cc_app-component_env-plane_from_line) · [`plane_at`](#cc_app-component_env-plane_at) · [`piece_at`](#cc_app-component_env-piece_at) · [`connector_at`](#cc_app-component_env-connector_at) · [`connector_from_click`](#cc_app-component_env-connector_from_click) · [`dimension_at`](#cc_app-component_env-dimension_at) · [`equal_at`](#cc_app-component_env-equal_at) · [`equal_order`](#cc_app-component_env-equal_order) · [`ribbon`](#cc_app-component_env-ribbon) · [`options`](#cc_app-component_env-options) · [`central`](#cc_app-component_env-central) · [`set_tool`](#cc_app-component_env-set_tool) · [`escape`](#cc_app-component_env-escape) · [`delete_pick`](#cc_app-component_env-delete_pick) · [`draft_field`](#cc_app-component_env-draft_field) · [`panel`](#cc_app-component_env-panel) · [`ref_problems`](#cc_app-component_env-ref_problems) · [`types_row`](#cc_app-component_env-types_row) · [`params`](#cc_app-component_env-params) · [`piece_props`](#cc_app-component_env-piece_props)

<a id="cc_app-component_env-view_scale"></a>

### const `VIEW_SCALE`

```rust
pub(crate) const VIEW_SCALE: u32
```

Scale the views open at (text and dimension sizes): 1:10.

<a id="cc_app-component_env-pick"></a>

### enum `Pick`

```rust
pub enum Pick
```

What is selected in the environment.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Variants**

- `Plane(String)`
- `Dimension(usize)`
- `Piece(usize)`

  A piece, by its index in the definition.

- `Equal(usize)`

  An equality (EQ), by its index.

- `Connector(usize)`

  A connector, by its index.

- `Sheet(Vec<usize>)`

  2D pieces of a title block, by their indices in `def.sheet`.


<a id="cc_app-component_env-envtool"></a>

### enum `EnvTool`

```rust
pub enum EnvTool
```

The tool of the environment.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Variants**

- `Select`
- `RefPlane { first: Option<(ComponentViewKind, DVec2)> }`

  Two clicks along the plane's line in a view.

- `Dimension { first: Option<(ComponentViewKind, String)> }`

  Two parallel planes, then the line's place.

- `Equal { picked: Vec<String>, view: Option<ComponentViewKind> }`

  Three parallel planes: an outer one, the one kept halfway, the other.

- `Connector`

  A click in the plan, front or side view places a connector.

- `SheetText`

  A click on a title block's Sheet view places a text.

- `SheetImage { picture: std::sync::Arc<crate::title_block_env::Picture>, start: Option<DVec2> }`

  A drag on a title block's Sheet view places a picture.


<a id="cc_app-component_env-env"></a>

### struct `Env`

```rust
pub struct Env
```

**Fields**

- `type_id: ElementTypeId`

  The type the environment shows (its parameter values).

- `dock: DockState<ComponentViewKind>`
- `pick: Option<Pick>`
- `tool: EnvTool`
- `start_depth: usize`

  Undo depth when the environment opened (Cancel goes back to it).

- `created: bool`

  The component was made as the environment opened (*New Component*):
  *Finish* picks the tool that places it.

- `scale: u32`

  Scale the views are drawn at (1:`scale`): the size of their texts and dimensions.

- `sheet: Option<crate::title_block_env::SheetEditor>`

  A title block shows on one Sheet view instead (`crate::title_block_env`).


*Some fields are private.*

<a id="cc_app-component_env-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState, type_id: ElementTypeId)
```

Open the environment on the component of type `type_id` (a title block
previews the active sheet).

<a id="cc_app-component_env-open_on"></a>

### fn `open_on`

```rust
pub fn open_on(state: &mut AppState, type_id: ElementTypeId, sheet: Option<cc_core::ViewId>)
```

Open the environment on component type `type_id`; a title block
previews `sheet` (its paper and fields), or sample values on A3 paper
when there is none.

<a id="cc_app-component_env-open_new"></a>

### fn `open_new`

```rust
pub fn open_new(state: &mut AppState, type_id: ElementTypeId, start_depth: usize)
```

Open the environment on the component type `type_id` just made, at
undo depth `start_depth` before it was: *Cancel Editing* removes it.

<a id="cc_app-component_env-target_type"></a>

### fn `target_type`

```rust
pub fn target_type(state: &AppState) -> Option<ElementTypeId>
```

The type of the selected component element, or the one the component tool places.

<a id="cc_app-component_env-save_file"></a>

### fn `save_file`

```rust
pub fn save_file(state: &mut AppState)
```

Save the component as a `.ccomp` file.

<a id="cc_app-component_env-finish"></a>

### fn `finish`

```rust
pub fn finish(state: &mut AppState)
```

Leave the environment keeping the changes.

<a id="cc_app-component_env-cancel"></a>

### fn `cancel`

```rust
pub fn cancel(state: &mut AppState)
```

Leave the environment undoing every change made in it.

<a id="cc_app-component_env-component"></a>

### fn `component`

```rust
pub(crate) fn component(state: &AppState) -> Option<(String, cc_core::ComponentDef)>
```

The component's definition, name and parameter values of the shown type.

<a id="cc_app-component_env-type_ref"></a>

### fn `type_ref`

```rust
pub(crate) fn type_ref(state: &AppState) -> Ref
```

<a id="cc_app-component_env-view_scale"></a>

### fn `view_scale`

```rust
pub(crate) fn view_scale(state: &AppState) -> u32
```

The view of the environment's component in `kind`.
The scale the views are drawn at (1:10 with no environment open).

<a id="cc_app-component_env-plane_from_line"></a>

### fn `plane_from_line`

```rust
pub fn plane_from_line(kind: ComponentViewKind, a: DVec2, b: DVec2) -> Option<(PlaneAxis, f64)>
```

The plane a two-click line in view `kind` makes: the axis it is square
to and its position. Mostly vertical lines make planes of constant u.

<a id="cc_app-component_env-plane_at"></a>

### fn `plane_at`

```rust
pub fn plane_at(view: &ComponentView, p: DVec2, tol: f64) -> Option<String>
```

The plane of `view` whose line passes within `tol` (model units) of `p`.

<a id="cc_app-component_env-piece_at"></a>

### fn `piece_at`

```rust
pub fn piece_at(view: &ComponentView, p: DVec2, tol: f64) -> Option<usize>
```

The piece with an edge within `tol` of `p`.

<a id="cc_app-component_env-connector_at"></a>

### fn `connector_at`

```rust
pub fn connector_at(view: &ComponentView, p: DVec2, tol: f64) -> Option<usize>
```

The connector whose marker is within `tol` of `p`.

<a id="cc_app-component_env-connector_from_click"></a>

### fn `connector_from_click`

```rust
pub fn connector_from_click(view: &ComponentView, kind: ComponentViewKind, p: DVec2, tol: f64) -> Option<([String; 3], cc_core::component::ConnectorDirection)>
```

Where a click at `p` in view `kind` places a connector: `x`, `y` and `z`
as expressions, each coordinate of the view locked to a plane seen
edge-on within `tol` (else to the millimeter), the depth at 0; and the
way runs leave it (down in plan, back elsewhere).

<a id="cc_app-component_env-dimension_at"></a>

### fn `dimension_at`

```rust
pub fn dimension_at(view: &ComponentView, p: DVec2, tol: f64) -> Option<usize>
```

The dimension whose line or text is within `tol` of `p`.

<a id="cc_app-component_env-equal_at"></a>

### fn `equal_at`

```rust
pub fn equal_at(view: &ComponentView, p: DVec2, tol: f64) -> Option<usize>
```

The equality (EQ) one of whose dimensions is within `tol` of `p`.

<a id="cc_app-component_env-equal_order"></a>

### fn `equal_order`

```rust
pub fn equal_order(view: &ComponentView, picked: &[String]) -> Option<[String; 3]>
```

Three planes picked for an equality, in any order, as outer, middle
(the one between the others where the view shows them) and outer; `None`
unless they are three parallel planes of the view.

<a id="cc_app-component_env-ribbon"></a>

### fn `ribbon`

```rust
pub fn ribbon(ui: &mut Ui, state: &mut AppState)
```

The *Create* tab of the ribbon.

<a id="cc_app-component_env-options"></a>

### fn `options`

```rust
pub fn options(ui: &mut Ui, state: &mut AppState)
```

The hint of the active tool, for the options bar.

<a id="cc_app-component_env-central"></a>

### fn `central`

```rust
pub fn central(ui: &mut Ui, state: &mut AppState)
```

The central area: the component's views in tabs.

<a id="cc_app-component_env-set_tool"></a>

### fn `set_tool`

```rust
pub fn set_tool(state: &mut AppState, tool: EnvTool)
```

<a id="cc_app-component_env-escape"></a>

### fn `escape`

```rust
pub fn escape(state: &mut AppState)
```

Esc steps back: the tool's first pick, the tool, the selection.

<a id="cc_app-component_env-delete_pick"></a>

### fn `delete_pick`

```rust
pub fn delete_pick(state: &mut AppState)
```

Delete removes the selected plane or dimension.

<a id="cc_app-component_env-draft_field"></a>

### fn `draft_field`

```rust
pub(crate) fn draft_field(ui: &mut Ui, state: &mut AppState, key: &str, current: &str, width: f32) -> Option<String>
```

Text field that commits on Enter or when it loses focus; `None` until then.

<a id="cc_app-component_env-panel"></a>

### fn `panel`

```rust
pub fn panel(ui: &mut Ui, state: &mut AppState)
```

The component's types, parameters and the selection's properties.

<a id="cc_app-component_env-ref_problems"></a>

### fn `ref_problems`

```rust
pub(crate) fn ref_problems(ui: &mut Ui, def: &cc_core::ComponentDef)
```

The planes and dimensions that do not resolve, in the danger color.

<a id="cc_app-component_env-types_row"></a>

### fn `types_row`

```rust
pub(crate) fn types_row(ui: &mut Ui, state: &mut AppState)
```

The type whose values the views show.

<a id="cc_app-component_env-params"></a>

### fn `params`

```rust
pub(crate) fn params(ui: &mut Ui, state: &mut AppState, def: &cc_core::ComponentDef, title_block: bool)
```

The parameters: name, value, instance and delete per row, then *Add*.
A title block's (`title_block`) numbers are plain millimeters, its texts
are typed in, and a new parameter is a number starting at 0.

<a id="cc_app-component_env-piece_props"></a>

### fn `piece_props`

```rust
pub fn piece_props(ui: &mut Ui, state: &mut AppState, def: &cc_core::ComponentDef, index: usize)
```

A piece: name, solid or void, material, shown in plans, and where a
sketched one starts and ends (or its axis and angle).

<a id="mod-cc_app-component_sketch"></a>

## `cc_app::component_sketch`

<sub>`crates/cc_app/src/component_sketch.rs`</sub>

Sketching pieces in the component modeling environment. *Extrusion*,
*Revolution*, *Sweep* and *Blend* open the same sketch as outlines in
plans (`crate::sketch_mode`), in the plan, front or side view: its
drawing and modify tools, picked curves and their grips, its own undo.
*Finish* turns the curves into the piece's profile points: an extrusion
is made at once, a revolution then asks for its axis, a sweep's curves
are its open path (the section comes from the options bar), and a blend
takes a bottom outline, then a top one. *Edit Sketch* opens a piece's
profile again.
A coordinate that lies on a reference plane seen edge-on is written as
the plane's name, so the piece follows the plane when a parameter moves
it; a point on a circle or an ellipse is written from its center. Other
numbers are rounded to the micrometer. Editing keeps the expressions of
the points that did not move.

**Items:** [`PieceKind`](#cc_app-component_sketch-piecekind) · [`PieceSketch`](#cc_app-component_sketch-piecesketch) · [`section_points`](#cc_app-component_sketch-section_points) · [`um`](#cc_app-component_sketch-um) · [`offset`](#cc_app-component_sketch-offset) · [`snap`](#cc_app-component_sketch-snap) · [`same`](#cc_app-component_sketch-same) · [`written`](#cc_app-component_sketch-written) · [`piece`](#cc_app-component_sketch-piece) · [`start`](#cc_app-component_sketch-start) · [`edit`](#cc_app-component_sketch-edit) · [`finish`](#cc_app-component_sketch-finish) · [`canvas`](#cc_app-component_sketch-canvas) · [`options`](#cc_app-component_sketch-options)

<a id="cc_app-component_sketch-piecekind"></a>

### enum `PieceKind`

```rust
pub enum PieceKind
```

What the sketch becomes.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`

**Variants**

- `Extrusion`
- `Revolution`

  Turned about an axis picked after the outline is finished.

- `Sweep`

  A section carried along an open path (the path is what is drawn).

- `Blend`

  A bottom outline, then a top one.


<a id="cc_app-component_sketch-piecesketch"></a>

### struct `PieceSketch`

```rust
pub struct PieceSketch
```

A piece being sketched: what it becomes and where it stands.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `kind: PieceKind`
- `void: bool`
- `view: Option<ComponentViewKind>`

  The view the sketch is drawn in (set by its first curve, or the
  edited piece's plane).

- `edit: Option<usize>`

  The piece whose sketch is edited.

- `old: Vec<ProfilePoint>`

  The edited outline's (or path's) points as they were, and a blend's top.

- `old_top: Vec<ProfilePoint>`
- `bottom: Option<Vec<SketchCurve>>`

  A blend's bottom outline, once finished.

- `axis: bool`

  The outline of a revolution is finished and waits for its axis.

- `section: (f64, f64)`

  A sweep's section: width (or diameter) and height, round or not.

- `round: bool`

**Methods**

- `pub fn new(kind: PieceKind) -> Self`

<a id="cc_app-component_sketch-section_points"></a>

### fn `section_points`

```rust
pub fn section_points(w: f64, h: f64, round: bool) -> Vec<SketchPointArg>
```

A sweep's section about the path: a `w` by `h` rectangle, or a circle of
diameter `w`, centered on it (u to the left of the path, v along the normal).

<a id="cc_app-component_sketch-um"></a>

### fn `um`

```rust
pub(crate) fn um(v: f64) -> String
```

A number rounded to the micrometer, as an expression.

<a id="cc_app-component_sketch-offset"></a>

### fn `offset`

```rust
pub fn offset(e: &str, d: f64) -> String
```

`e + d`, folded into a number when `e` is one.

<a id="cc_app-component_sketch-snap"></a>

### fn `snap`

```rust
pub fn snap(view: &ComponentView, p: DVec2, tol: f64) -> (DVec2, bool)
```

The point at `p` in `view`: on the planes whose lines pass within `tol`
(a vertical line fixes u, a horizontal one v), elsewhere rounded to the
millimeter; and whether it lies on a plane.

<a id="cc_app-component_sketch-same"></a>

### fn `same`

```rust
pub(crate) fn same(a: Segment, b: Segment) -> bool
```

Whether two segments are the same (an arc of the same radius, the same ellipse).

<a id="cc_app-component_sketch-written"></a>

### fn `written`

```rust
pub(crate) fn written(def: &cc_core::ComponentDef, view: &ComponentView, curves: &[SketchCurve], closed: bool, old: &[ProfilePoint], extra: &[(&str, f64)]) -> Result<Vec<SketchPointArg>, String>
```

The profile points that draw `curves` (closed, or an open path), or why
not; `extra` are names the old points' expressions may read (a title
block's paper).

<a id="cc_app-component_sketch-piece"></a>

### fn `piece`

```rust
pub fn piece(state: &AppState) -> Option<&PieceSketch>
```

The open sketch's piece, if it is one.

<a id="cc_app-component_sketch-start"></a>

### fn `start`

```rust
pub fn start(state: &mut AppState, kind: PieceKind)
```

Start sketching a new piece of `kind`.

<a id="cc_app-component_sketch-edit"></a>

### fn `edit`

```rust
pub fn edit(state: &mut AppState, index: usize)
```

Open the sketch of piece `index` (*Edit Sketch*).

<a id="cc_app-component_sketch-finish"></a>

### fn `finish`

```rust
pub fn finish(state: &mut AppState)
```

*Finish*: the piece from the curves, or the next step (a revolution's
axis, a blend's top); a sketch that does not make a profile stays open.

<a id="cc_app-component_sketch-canvas"></a>

### fn `canvas`

```rust
pub fn canvas(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, view: &ComponentView, kind: ComponentViewKind, xf: &Xf, tol: f64)
```

The piece sketch in one of the environment's views: drawn in the view
it started in, snapping to the sketch's points and the reference planes.

<a id="cc_app-component_sketch-options"></a>

### fn `options`

```rust
pub fn options(ui: &mut Ui, state: &mut AppState)
```

The piece's options in the options bar: solid or void, a sweep's
section, and what the sketch is waiting for.

<a id="mod-cc_app-connection_ui"></a>

## `cc_app::connection_ui`

<sub>`crates/cc_app/src/connection_ui.rs`</sub>

Connections in the app: the Structure tab's *Connections* buttons, which
run `connections_create` on the selected members (else the active
level's), and the rows of a selected connection, whose sizes change
through `element_set`.

**Items:** [`place`](#cc_app-connection_ui-place) · [`edit`](#cc_app-connection_ui-edit) · [`props`](#cc_app-connection_ui-props)

<a id="cc_app-connection_ui-place"></a>

### fn `place`

```rust
pub fn place(state: &mut AppState, kind: ConnectionKind)
```

Place connections of `kind` with their default sizes: on the selected
columns (base plates) or beams, else on the active level's; the result
goes to the status bar.

<a id="cc_app-connection_ui-edit"></a>

### fn `edit`

```rust
pub fn edit(state: &mut AppState, id: ElementId, field: &str, f: impl FnOnce(&mut Connection))
```

Change connection `id` as `f` changes a copy of it (`element_set`);
edits under one `field` merge while dragging.

<a id="cc_app-connection_ui-props"></a>

### fn `props`

```rust
pub fn props(ui: &mut Ui, state: &mut AppState, id: ElementId, connection: &Connection)
```

The rows of a selected connection.

<a id="mod-cc_app-context_menu"></a>

## `cc_app::context_menu`

<sub>`crates/cc_app/src/context_menu.rs`</sub>

The right-click menu over a 2D or 3D view (Select tool): the commands
for the selection, its category's commands (the same list as the Modify
tab's highlighted groups, `commands::contextual`), or, with nothing
selected, the view's. With another tool active, the menu cancels it
(`tool`).

**Items:** [`picked`](#cc_app-context_menu-picked) · [`show`](#cc_app-context_menu-show) · [`tool`](#cc_app-context_menu-tool) · [`cancel_tool`](#cc_app-context_menu-cancel_tool)

<a id="cc_app-context_menu-picked"></a>

### fn `picked`

```rust
pub fn picked(state: &mut AppState, view: ViewId, hit: &[ElementId])
```

A right click in `view` on `hit` (the elements under the pointer, or
none). Elements not selected become the selection; then the menu opens.

<a id="cc_app-context_menu-show"></a>

### fn `show`

```rust
pub fn show(resp: &Response, state: &mut AppState, view: ViewId)
```

The menu `picked` opened in `view`, under `resp`, while it stays open.

<a id="cc_app-context_menu-tool"></a>

### fn `tool`

```rust
pub fn tool(resp: &Response, state: &mut AppState, view: ViewId)
```

A right click in `view` while a tool other than Select is active opens a
menu to cancel the tool (as Esc does, pressed until the Select tool is
back: what is being drawn is dropped, or ended as Esc ends it) or to fit
the view. Sketches and the component environment keep their own clicks.

<a id="cc_app-context_menu-cancel_tool"></a>

### fn `cancel_tool`

```rust
pub fn cancel_tool(state: &mut AppState)
```

Press Esc until the Select tool is back (a few presses at most: a typed
value, what is being drawn, the tool).

<a id="mod-cc_app-crafthouse"></a>

## `cc_app::crafthouse`

<sub>`crates/cc_app/src/crafthouse.rs`</sub>

3D CraftHouse in the Component Library: the open library of components
published at <https://3dcrafthouse.constructcraft.net>, browsed from its
catalog and downloaded one component at a time into the app's data
folder, from where the engine loads it like any component file.
The network is used only here and only once the user picks this source:
the catalog, the pictures the catalog gives for the components the list
shows (a few at a time), and the file of the component picked, over HTTPS
in background threads with bounded sizes (see `crate::plugins_ui::get`).
A component's file is downloaded only when it is picked.
The catalog is hostile input: only files under `components/<folder>/`
and pictures under `thumbnails/<folder>/` with plain names are taken, so
a download never leaves the cache folder, and a picture is kept only
when it is a PNG of a bounded size.

**Items:** [`SITE`](#cc_app-crafthouse-site) · [`Status`](#cc_app-crafthouse-status) · [`FileStatus`](#cc_app-crafthouse-filestatus) · [`CraftHouse`](#cc_app-crafthouse-crafthouse) · [`parse_catalog`](#cc_app-crafthouse-parse_catalog)

<a id="cc_app-crafthouse-site"></a>

### const `SITE`

```rust
pub const SITE: &str
```

The site, opened in the browser from the library window.

<a id="cc_app-crafthouse-status"></a>

### enum `Status`

```rust
pub enum Status
```

What the window shows of the catalog.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`

**Variants**

- `Reading`
- `Failed(String)`
- `Ready(usize)`

  Read, with this many components.


<a id="cc_app-crafthouse-filestatus"></a>

### enum `FileStatus`

```rust
pub enum FileStatus
```

What the window shows of the component picked.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`

**Variants**

- `Downloading`

  Not there yet: being downloaded, or not asked for.

- `Failed(String)`
- `Ready(PathBuf)`

  Downloaded, to this file.


<a id="cc_app-crafthouse-crafthouse"></a>

### struct `CraftHouse`

```rust
pub struct CraftHouse
```

3D CraftHouse state of the app (kept while the app runs, so the catalog
is read once and a component or a picture is downloaded once).

**Traits:** `Debug`, `Default`

*Some fields are private.*

**Methods**

- `pub fn status(&self) -> Status`
- `pub fn entries(&self) -> Vec<Entry>`

  The catalog's components (none until it is read).

- `pub fn local(&self, file: &Path) -> Option<&PathBuf>`

  The local file of the catalog's `file`, once downloaded.

- `pub fn local_or_kept(&mut self, file: &Path) -> Option<PathBuf>`

  The local file of the catalog's `file`: downloaded, or a copy kept
  from an earlier run (looked for once). Nothing is downloaded for it.

- `pub fn file_status(&self, file: &Path) -> FileStatus`

  How the download of the catalog's `file` stands.

- `pub fn picture(&self, picture: &Path) -> Option<&PathBuf>`

  The local file of the catalog's `picture` (an entry's
  `Entry::thumbnail`), once it is there.

- `pub fn want_picture(&mut self, picture: &Path)`

  Ask for the catalog's `picture`, to show it on a card in sight: a
  copy kept from an earlier run is taken as it is; else the picture is
  downloaded by the next `CraftHouse::sync`, a few at a time. Asked
  again each frame while it is wanted.

- `pub fn reset(&mut self)`

  Forget the catalog and the downloads, to read them again from the site.

- `pub fn sync(&mut self, ctx: &Context, selected: Option<&Path>) -> (Option<Vec<Entry>>, Option<PathBuf>)`

  Check the background work and start what is missing: the catalog,
  the file of `selected`, and the pictures asked for since the last
  call. Returns the catalog's components when it has just been read,
  and the local file of `selected` when it has just arrived.

- `pub fn set_catalog(&mut self, entries: Vec<Entry>)`

  The catalog as if it had been read.

- `pub fn set_downloaded(&mut self, file: &Path, path: PathBuf)`

  The catalog's `file` as if it had been downloaded to `path`.

- `pub fn set_picture(&mut self, picture: &Path, path: PathBuf)`

  The catalog's `picture` as if it had been downloaded to `path`.


<a id="cc_app-crafthouse-parse_catalog"></a>

### fn `parse_catalog`

```rust
pub fn parse_catalog(bytes: &[u8]) -> Result<Vec<Entry>, String>
```

The components of a `catalog.json`: those with a name and a file the
library publishes (see `plain_parts`); the others are left out. A
`thumbnail` that is not a picture the library publishes is dropped.

<a id="mod-cc_app-crop3d"></a>

## `cc_app::crop3d`

<sub>`crates/cc_app/src/crop3d.rs`</sub>

The crop region of a 3D view on screen: the crop goes
with the camera (see `cc_core::View::drawn_crop`), so it is a rectangle
about the screen's center, as large as it is on the model at the
camera's target. With Clip to Crop on, what lies outside it is hidden; with
Show Crop Outline, its boundary shows (the annotation crop dashed
outside it), a click on it picks it, and with the Select tool the grips
on the sides of both resize the crop or set the annotation crop's offsets.

**Items:** [`Input`](#cc_app-crop3d-input) · [`input`](#cc_app-crop3d-input) · [`paint`](#cc_app-crop3d-paint)

<a id="cc_app-crop3d-input"></a>

### struct `Input`

```rust
pub struct Input
```

What the pointer did with the crop this frame.

**Traits:** `Default`

**Fields**

- `taking: bool`

  The crop has the pointer (a grip is dragged): no orbit, pick or box.

- `took_click: bool`

  The click went to the boundary: no element is picked.

- `pick: Option<bool>`

  Pick the crop (`Some(true)`) or let go of it (`Some(false)`).

- `set: Option<CropBox>`

  The crop resized, to write to the view.

- `offset: Option<(CropEdge, f64)>`

  An annotation crop's side moved: its new offset, paper millimeters.

- `preview: Option<CropBox>`

  What is being dragged, to draw: the crop, or the annotation crop with
  one side's offset.

- `preview_offset: Option<(CropEdge, f64)>`

<a id="cc_app-crop3d-input"></a>

### fn `input`

```rust
pub fn input(ui: &Ui, resp: &Response, view: &View, camera: &CameraState, rect: Rect, picked: bool, select: bool) -> Input
```

The pointer on the crop of 3D `view` seen by `camera` in `rect`;
`picked` when the crop is picked, `select` with the Select tool.

<a id="cc_app-crop3d-paint"></a>

### fn `paint`

```rust
pub fn paint(painter: &Painter, view: &View, camera: &CameraState, rect: Rect, picked: bool, input: &Input)
```

Draw the crop of 3D `view` over its image: what Clip to Crop hides, the
boundary and the annotation crop when visible (with their grips when
`picked`), and what is being dragged (see `Input`).

<a id="mod-cc_app-crop_ui"></a>

## `cc_app::crop_ui`

<sub>`crates/cc_app/src/crop_ui.rs`</sub>

The crop region in the app: the Graphics rows of a view's
properties switch Clip to Crop (the crop clips the model), Show Crop
Outline (its boundary shows in the view) and Annotation Margin (with its
offsets on paper), and whether the boundary is printed; the view bar has
the first two as toggles. The boundary is drawn over the view here, so
it never reaches sheets or exports unless it is printed (then the view's
drawing carries it, see `cc_views::callout::boundary`). With the Select
tool, a click on the boundary picks it and its four edge grips move one
side each, square to itself (`view_set`). None of it moves the view's
marks in other views: a section's line, an elevation's marker or a
callout follow the view's own definition.
The crop can also be turned (Crop Rotation) or edited into any simple
polygon (Edit Crop Shape: its corners are dragged, a double click on a side
adds one, on a corner takes it away; Reset Crop Shape goes back to the
rectangle). View breaks leave strips of the view out where it is placed
on sheets: they show here as shaded strips whose sides are dragged.
An elevation's Depth Limit sits with its extents.

**Items:** [`INK`](#cc_app-crop_ui-ink) · [`crop_view_on`](#cc_app-crop_ui-crop_view_on) · [`region_visible`](#cc_app-crop_ui-region_visible) · [`set`](#cc_app-crop_ui-set) · [`rows`](#cc_app-crop_ui-rows) · [`far_clip_rows`](#cc_app-crop_ui-far_clip_rows) · [`grip`](#cc_app-crop_ui-grip) · [`annotation_offset`](#cc_app-crop_ui-annotation_offset) · [`handle`](#cc_app-crop_ui-handle) · [`bar_state`](#cc_app-crop_ui-bar_state)

<a id="cc_app-crop_ui-ink"></a>

### const `INK`

```rust
pub(crate) const INK: Color32
```

The boundary's ink on screen.

<a id="cc_app-crop_ui-crop_view_on"></a>

### fn `crop_view_on`

```rust
pub fn crop_view_on(view: &View) -> bool
```

Whether Clip to Crop is on: the view has a crop and it clips.

<a id="cc_app-crop_ui-region_visible"></a>

### fn `region_visible`

```rust
pub fn region_visible(view: &View) -> bool
```

Whether Show Crop Outline is on: the view has a crop and shows it.

<a id="cc_app-crop_ui-set"></a>

### fn `set`

```rust
pub fn set(state: &mut AppState, id: ViewId, key: Option<u64>, f: impl FnOnce(&mut CropSettings)) -> bool
```

Set the view's crop settings as `f` changes them; a view without a crop
gets one around its extents first, clipping only when `f` switches Crop
View on (so showing the region alone crops nothing).

<a id="cc_app-crop_ui-rows"></a>

### fn `rows`

```rust
pub fn rows(ui: &mut Ui, state: &mut AppState, id: ViewId)
```

The Graphics rows of a croppable view's properties.

<a id="cc_app-crop_ui-far_clip_rows"></a>

### fn `far_clip_rows`

```rust
pub fn far_clip_rows(ui: &mut Ui, state: &mut AppState, id: ViewId)
```

An elevation's Depth Limit (nothing farther than the offset from the
elevation's marker in plan is drawn) for its Extents section.

<a id="cc_app-crop_ui-grip"></a>

### fn `grip`

```rust
pub(crate) fn grip(painter: &Painter, at: Pos2, edge: CropEdge)
```

An edge grip: a small square on the side's midpoint, with a notch
pointing outward (the way it moves).

<a id="cc_app-crop_ui-annotation_offset"></a>

### fn `annotation_offset`

```rust
pub(crate) fn annotation_offset(s: &CropSettings, crop: CropBox, edge: CropEdge, p: DVec2, scale: u32) -> f64
```

The annotation crop's offset on `edge` through `p` (in the turned view),
paper millimeters to the half millimeter.

<a id="cc_app-crop_ui-handle"></a>

### fn `handle`

```rust
pub fn handle(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, view: &View, xf: &Xf, select: bool) -> bool
```

The crop region of the active 2D view: drawn when visible (with any
tool), and picked and resized with the Select tool (`select`). Returns
`true` when it took the pointer this frame.

<a id="cc_app-crop_ui-bar_state"></a>

### fn `bar_state`

```rust
pub fn bar_state(view: &View) -> Option<(bool, bool)>
```

The view bar's crop toggles of view `id`: (Clip to Crop, Show Crop
Outline), for views that can be cropped.

<a id="mod-cc_app-curtain_ui"></a>

## `cc_app::curtain_ui`

<sub>`crates/cc_app/src/curtain_ui.rs`</sub>

Curtain walls in the app: the Curtain Grid tool (add and remove grid
lines, merge cells across a segment, swap panels by clicking a curtain
wall in a plan, elevation or section), its options bar, the grid rows of
the properties palette and the curtain sections of the Type Properties
dialog. Every change runs an engine command (`curtain_grid_set`,
`curtain_panel_set`, `type_set`).

**Items:** [`GridMode`](#cc_app-curtain_ui-gridmode) · [`PanelChoice`](#cc_app-curtain_ui-panelchoice) · [`CurtainOptions`](#cc_app-curtain_ui-curtainoptions) · [`grid_tool`](#cc_app-curtain_ui-grid_tool) · [`has_curtain_type`](#cc_app-curtain_ui-has_curtain_type) · [`new_type_label`](#cc_app-curtain_ui-new_type_label) · [`new_curtain_type`](#cc_app-curtain_ui-new_curtain_type) · [`options_bar`](#cc_app-curtain_ui-options_bar) · [`palette_rows`](#cc_app-curtain_ui-palette_rows) · [`type_sections`](#cc_app-curtain_ui-type_sections)

<a id="cc_app-curtain_ui-gridmode"></a>

### enum `GridMode`

```rust
pub enum GridMode
```

What a click of the Curtain Grid tool does.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`

**Variants**

- `AddLine`

  Put in a grid line (vertical or horizontal, see `CurtainOptions::axis`).

- `RemoveLine`

  Take out the line nearest the click.

- `Segment`

  Merge the cells on both sides of the clicked segment, or split them again.

- `Panel`

  Give the clicked panel `CurtainOptions::panel`.


**Methods**

- `pub const ALL: [GridMode; 4]`
- `pub fn key(self) -> &'static str`

<a id="cc_app-curtain_ui-panelchoice"></a>

### enum `PanelChoice`

```rust
pub enum PanelChoice
```

The panel the tool puts in.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`

**Variants**

- `Type`

  The type's panel again.

- `Glass`
- `Solid`
- `Empty`
- `Component(ElementTypeId)`

<a id="cc_app-curtain_ui-curtainoptions"></a>

### struct `CurtainOptions`

```rust
pub struct CurtainOptions
```

Options of the Curtain Grid tool.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Default`

**Fields**

- `mode: GridMode`
- `axis: GridAxis`

  Direction of new lines (plans only add vertical ones).

- `panel: PanelChoice`

<a id="cc_app-curtain_ui-grid_tool"></a>

### fn `grid_tool`

```rust
pub fn grid_tool(resp: &egui::Response, painter: &egui::Painter, state: &mut AppState, view: &View, xf: &Xf)
```

The Curtain Grid tool: hovering a curtain wall shows what a click does
(the line to add or remove, the segment, the panel); clicking does it.

<a id="cc_app-curtain_ui-has_curtain_type"></a>

### fn `has_curtain_type`

```rust
pub fn has_curtain_type(state: &AppState) -> bool
```

Whether the project has a curtain wall type.

<a id="cc_app-curtain_ui-new_type_label"></a>

### fn `new_type_label`

```rust
pub fn new_type_label() -> String
```

The wall tool's list entry that makes a curtain type.

<a id="cc_app-curtain_ui-new_curtain_type"></a>

### fn `new_curtain_type`

```rust
pub fn new_curtain_type(state: &mut AppState) -> Option<ElementTypeId>
```

The project's first curtain wall type, made (glass between steel
mullions) when it has none.

<a id="cc_app-curtain_ui-options_bar"></a>

### fn `options_bar`

```rust
pub fn options_bar(ui: &mut Ui, state: &mut AppState)
```

The options bar of the Curtain Grid tool.

<a id="cc_app-curtain_ui-palette_rows"></a>

### fn `palette_rows`

```rust
pub fn palette_rows(ui: &mut Ui, state: &mut AppState, el: &Element, w: &cc_core::Wall)
```

The grid of a selected curtain wall: its columns and rows, panel count,
glazed area and mullion length, and resetting a direction to the type's lines.

<a id="cc_app-curtain_ui-type_sections"></a>

### fn `type_sections`

```rust
pub fn type_sections(ui: &mut Ui, state: &mut AppState, ty: &ElementType)
```

The curtain sections of the Type Properties dialog: both grids, the
panel and the three kinds of mullions.

<a id="mod-cc_app-design_options_ui"></a>

## `cc_app::design_options_ui`

<sub>`crates/cc_app/src/design_options_ui.rs`</sub>

Design options in the application: the Design Options dialog (sets,
their options and primary option, accepting the primary), the menu of
the option being edited, and the option rows of view, template and
element properties. Every change goes through the engine's commands; OK
keeps the dialog's changes, Cancel undoes them.

**Items:** [`OptionsDialog`](#cc_app-design_options_ui-optionsdialog) · [`open`](#cc_app-design_options_ui-open) · [`show`](#cc_app-design_options_ui-show) · [`active_label`](#cc_app-design_options_ui-active_label) · [`active_menu`](#cc_app-design_options_ui-active_menu) · [`view_section`](#cc_app-design_options_ui-view_section) · [`template_rows`](#cc_app-design_options_ui-template_rows) · [`element_rows`](#cc_app-design_options_ui-element_rows)

<a id="cc_app-design_options_ui-optionsdialog"></a>

### struct `OptionsDialog`

```rust
pub struct OptionsDialog
```

The open Design Options dialog.

*Some fields are private.*

<a id="cc_app-design_options_ui-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

<a id="cc_app-design_options_ui-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="cc_app-design_options_ui-active_label"></a>

### fn `active_label`

```rust
pub fn active_label(state: &AppState) -> String
```

The name of the option being edited, or of the main model.

<a id="cc_app-design_options_ui-active_menu"></a>

### fn `active_menu`

```rust
pub fn active_menu(ui: &mut Ui, state: &mut AppState)
```

The menu of the option being edited: the main model, then every option.

<a id="cc_app-design_options_ui-view_section"></a>

### fn `view_section`

```rust
pub fn view_section(ui: &mut Ui, state: &mut AppState, view: ViewId)
```

The Design Options section of a view's properties (plans, elevations,
sections, 3D views and schedules): the option shown of each set,
read-only when the view's template controls it.

<a id="cc_app-design_options_ui-template_rows"></a>

### fn `template_rows`

```rust
pub fn template_rows(ui: &mut Ui, state: &mut AppState, template: cc_core::TemplateId)
```

A view template's choices (in the template manager's grid).

<a id="cc_app-design_options_ui-element_rows"></a>

### fn `element_rows`

```rust
pub fn element_rows(ui: &mut Ui, state: &mut AppState, el: &Element)
```

The design option an element belongs to (hosted elements show their
host's, read-only).

<a id="mod-cc_app-detail_component_ui"></a>

## `cc_app::detail_component_ui`

<sub>`crates/cc_app/src/detail_component_ui.rs`</sub>

Detail components in the app: the Detail Component tool (Annotate tab),
which places a type in the active 2D view with the rotation, scale and
mirror of its options (`detail_component_place`); *Create Detail
Component*, which makes a type from the selected detail lines, regions,
texts and detail components of the view and puts it in their place
(`detail_component_create`); and the rows of a placed one in the
properties palette. Pieces are edited with the `component_sheet_piece_*`
commands (the command palette).

**Items:** [`PlaceOptions`](#cc_app-detail_component_ui-placeoptions) · [`options`](#cc_app-detail_component_ui-options) · [`tool`](#cc_app-detail_component_ui-tool) · [`selection`](#cc_app-detail_component_ui-selection) · [`create_from_selection`](#cc_app-detail_component_ui-create_from_selection) · [`props`](#cc_app-detail_component_ui-props)

<a id="cc_app-detail_component_ui-placeoptions"></a>

### struct `PlaceOptions`

```rust
pub struct PlaceOptions
```

Options of the Detail Component tool.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Default`

**Fields**

- `rotation: f64`

  Degrees counter-clockwise.

- `scale: f64`
- `mirrored: bool`

<a id="cc_app-detail_component_ui-options"></a>

### fn `options`

```rust
pub fn options(ui: &mut Ui, state: &mut AppState)
```

The options bar of the tool: rotation, scale and mirror.

<a id="cc_app-detail_component_ui-tool"></a>

### fn `tool`

```rust
pub fn tool(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, view: &View, type_id: ElementTypeId, xf: &Xf)
```

The Detail Component tool: the type follows the cursor; a click places it.

<a id="cc_app-detail_component_ui-selection"></a>

### fn `selection`

```rust
pub fn selection(state: &AppState) -> Option<(cc_core::ViewId, Vec<ElementId>)>
```

The view and the selected elements a detail component can be made of:
detail lines, regions, text notes and detail components, all of the
active view (one that holds drawings).

<a id="cc_app-detail_component_ui-create_from_selection"></a>

### fn `create_from_selection`

```rust
pub fn create_from_selection(state: &mut AppState)
```

*Create Detail Component*: the selection becomes a new detail component
type (named `Detail 1`, `Detail 2`…, renamed in its type's properties),
placed where the elements were; the new element is selected.

<a id="cc_app-detail_component_ui-props"></a>

### fn `props`

```rust
pub fn props(ui: &mut Ui, state: &mut AppState, id: ElementId, c: &DetailComponent)
```

A placed detail component in the properties palette: its component and
view, and its rotation, scale and mirror.

<a id="mod-cc_app-detail_ui"></a>

## `cc_app::detail_ui`

<sub>`crates/cc_app/src/detail_ui.rs`</sub>

Detail lines in the app: the *Detail Line* tool (Annotate tab), whose
*Modify | Place Detail Line* tab picks the shape (lines, rectangles,
polygons, circles, ellipses, arcs, splines) and the line style, with
chaining and polygon sides in the options bar; the grips of selected
detail lines (ends, centers, an arc's middle, axis points), their
properties, and their previews in the Split and Offset tools. The tool
draws with the sketch mode's curve tools (see
`crate::sketch_mode::draw`) and makes each curve an element through
`detail_line_create` as soon as it is drawn; with *Chain*, lines and
tangent arcs go on from the last end until the chain closes or Esc.

**Items:** [`DRAWS`](#cc_app-detail_ui-draws) · [`DetailOptions`](#cc_app-detail_ui-detailoptions) · [`DetailDraw`](#cc_app-detail_ui-detaildraw) · [`tool`](#cc_app-detail_ui-tool) · [`create`](#cc_app-detail_ui-create) · [`typing`](#cc_app-detail_ui-typing) · [`typed_target`](#cc_app-detail_ui-typed_target) · [`escape`](#cc_app-detail_ui-escape) · [`view_owned`](#cc_app-detail_ui-view_owned) · [`near`](#cc_app-detail_ui-near) · [`grips`](#cc_app-detail_ui-grips) · [`split_pick`](#cc_app-detail_ui-split_pick) · [`offset_pick`](#cc_app-detail_ui-offset_pick) · [`options`](#cc_app-detail_ui-options) · [`style_combo`](#cc_app-detail_ui-style_combo) · [`style_label`](#cc_app-detail_ui-style_label) · [`style_picker`](#cc_app-detail_ui-style_picker) · [`multi_style`](#cc_app-detail_ui-multi_style) · [`props`](#cc_app-detail_ui-props)

<a id="cc_app-detail_ui-draws"></a>

### const `DRAWS`

```rust
pub const DRAWS: [Draw; 10]
```

The shapes the Detail Line tool draws, picked in the *Draw* group of its
*Modify | Place Detail Line* tab.

<a id="cc_app-detail_ui-detailoptions"></a>

### struct `DetailOptions`

```rust
pub struct DetailOptions
```

Options of the Detail Line tool (kept between uses): the shape and line
style from its ribbon tab, the rest from the options bar.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Default`

**Fields**

- `draw: Draw`

  One of `DRAWS`.

- `fillet: bool`

  *Fillet Arc* instead of `draw`: two straight detail lines picked get
  their corner rounded.

- `chain: bool`

  Lines and tangent arcs go on from the last end, until the chain closes or Esc.

- `sides: usize`

  Sides of the next polygon.

- `offset: f64`

  How far the lines lie from the shape drawn (see `OFFSET_DRAWS`):
  outside a closed one, to the left of an arc, negative the other way;
  meters.

- `radius: f64`

  The radius that rounds the corners of rectangles and polygons (0:
  sharp); with it a circle takes one click. Meters.

- `fillet_radius: f64`

  The radius of *Fillet Arc*, meters.

- `style: LineStyleRef`

  A built-in style or one of the project's.


<a id="cc_app-detail_ui-detaildraw"></a>

### struct `DetailDraw`

```rust
pub struct DetailDraw
```

The curve being drawn in a view.

**Traits:** `Debug`, `Clone`

*Some fields are private.*

<a id="cc_app-detail_ui-tool"></a>

### fn `tool`

```rust
pub fn tool(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, view: &cc_core::View, xf: &Xf)
```

The Detail Line tool in a 2D view: snaps, previews the curve and makes
each finished curve a detail line of the view.

<a id="cc_app-detail_ui-create"></a>

### fn `create`

```rust
pub(crate) fn create(state: &mut AppState, view: ViewId, style: LineStyleRef, curves: &[SketchCurve])
```

Make `curves` detail lines of `view` (one undo step); they are selected.

<a id="cc_app-detail_ui-typing"></a>

### fn `typing`

```rust
pub fn typing(state: &AppState) -> bool
```

The Detail Line tool takes typed values now: it has the first point of
a line, arc, circle, ellipse or rectangle (or a wall shape is drawn, see
`crate::wall_draw_ui::typing`).

<a id="cc_app-detail_ui-typed_target"></a>

### fn `typed_target`

```rust
pub fn typed_target(state: &mut AppState) -> &mut TypedInput
```

Where typed values go: the detail line or wall shape being drawn (see
`typing`), else the other tools' lengths.

<a id="cc_app-detail_ui-escape"></a>

### fn `escape`

```rust
pub fn escape(state: &mut AppState) -> bool
```

Esc while a curve is being drawn: drop the typed value, else its picks.
Returns whether it did.

<a id="cc_app-detail_ui-view_owned"></a>

### fn `view_owned`

```rust
pub fn view_owned(state: &AppState, tool: &Tool) -> bool
```

Whether a modify tool may run outside a plan: the elements it moves
are all owned by a view (detail lines, texts, dimensions), whose
coordinates are the view's own. Tools that pick their element take only
detail lines there (see `crate::modify`).

<a id="cc_app-detail_ui-near"></a>

### fn `near`

```rust
pub fn near(line: &DetailLine, p: DVec2, r: f64) -> bool
```

Whether a detail line passes within `r` of `p` (a quick bounds check for snapping).

<a id="cc_app-detail_ui-grips"></a>

### fn `grips`

```rust
pub fn grips(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, xf: &Xf) -> bool
```

The grips of the selected detail lines of the active view: dragging one
reshapes the line (`element_set`); Shift holds the end of a straight line
on the line itself, as a wall's. Returns whether it took the pointer.

<a id="cc_app-detail_ui-split_pick"></a>

### fn `split_pick`

```rust
pub fn split_pick(painter: &Painter, xf: &Xf, state: &mut AppState, id: ElementId, raw: DVec2, click: bool) -> bool
```

The Split tool over a detail line: a tick where it splits; a click
splits it. Returns whether `id` is a detail line.

<a id="cc_app-detail_ui-offset_pick"></a>

### fn `offset_pick`

```rust
pub fn offset_pick(painter: &Painter, xf: &Xf, state: &mut AppState, id: ElementId, raw: DVec2, distance: f64, click: bool) -> bool
```

The Offset tool over a detail line: the copy on the cursor's side at the
distance of the options bar; a click makes it. Returns whether `id` is a
detail line.

<a id="cc_app-detail_ui-options"></a>

### fn `options`

```rust
pub fn options(ui: &mut Ui, state: &mut AppState)
```

The options bar of the Detail Line tool: offset, radius, chaining or
polygon sides as the shape takes them, and the hint of what to click
next (the shape and the line style are in its ribbon tab, see
`style_combo`).

<a id="cc_app-detail_ui-style_combo"></a>

### fn `style_combo`

```rust
pub fn style_combo(ui: &mut Ui, state: &mut AppState)
```

The *Line Style* group of the *Modify | Place Detail Line* tab: the
style the next lines take.

<a id="cc_app-detail_ui-style_label"></a>

### fn `style_label`

```rust
pub fn style_label(style: Option<LineStyleRef>, styles: &LineStyles) -> String
```

The name of a line style as shown: a built-in style's translated name,
a project style's own name; `None` (no line) when allowed.

<a id="cc_app-detail_ui-style_picker"></a>

### fn `style_picker`

```rust
pub fn style_picker(ui: &mut Ui, id: impl std::hash::Hash + std::fmt::Debug, styles: &LineStyles, style: &mut Option<LineStyleRef>, allow_none: bool) -> bool
```

A combo box of the built-in line styles and the project's (and "none"
with `allow_none`); returns whether it changed.

<a id="cc_app-detail_ui-multi_style"></a>

### fn `multi_style`

```rust
pub fn multi_style(ui: &mut Ui, state: &mut AppState, ids: &[ElementId], elements: &[cc_core::Element])
```

The line style of several detail lines, marked when they differ; the one
picked goes to every line in one undo step.

<a id="cc_app-detail_ui-props"></a>

### fn `props`

```rust
pub fn props(ui: &mut Ui, state: &mut AppState, id: ElementId, line: &DetailLine)
```

The properties of a selected detail line: its style, view and size.

<a id="mod-cc_app-dialog"></a>

## `cc_app::dialog`

<sub>`crates/cc_app/src/dialog.rs`</sub>

Standard dialog frame shared by every modal window: a header with the
title and a close button, a padded body (with an icon for alerts) and a
footer with the buttons.
Footer conventions: action buttons are right-aligned in the usual desktop
order (main action first, Cancel last), auxiliary buttons sit on the left,
the main action is highlighted and destructive actions are red. Esc and the
close button dismiss the dialog, like Cancel; clicks outside are ignored.

**Items:** [`BUTTON_SIZE`](#cc_app-dialog-button_size) · [`Kind`](#cc_app-dialog-kind) · [`Style`](#cc_app-dialog-style) · [`styled_button`](#cc_app-dialog-styled_button) · [`Footer`](#cc_app-dialog-footer) · [`DIALOG_RADIUS`](#cc_app-dialog-dialog_radius) · [`DialogResponse`](#cc_app-dialog-dialogresponse) · [`Dialog`](#cc_app-dialog-dialog) · [`two_columns`](#cc_app-dialog-two_columns)

<a id="cc_app-dialog-button_size"></a>

### const `BUTTON_SIZE`

```rust
pub const BUTTON_SIZE: egui::Vec2
```

Minimum size of footer buttons.

<a id="cc_app-dialog-kind"></a>

### enum `Kind`

```rust
pub enum Kind
```

Icon shown next to the message of an alert.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Warning`
- `Error`

<a id="cc_app-dialog-style"></a>

### enum `Style`

```rust
pub enum Style
```

Visual weight of a footer button.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Primary`
- `Secondary`
- `Danger`

<a id="cc_app-dialog-styled_button"></a>

### fn `styled_button`

```rust
pub fn styled_button(ui: &mut Ui, label: &str, style: Style) -> egui::Response
```

A highlighted button with the standard footer size.

<a id="cc_app-dialog-footer"></a>

### struct `Footer`

```rust
pub struct Footer
```

Footer buttons, declared in display order; `Dialog::show` reports which was clicked.

**Traits:** `Default`

*Some fields are private.*

**Methods**

- `pub fn primary(&mut self, label: impl Into<String>) -> usize`

  The main action (Enter triggers it when no text field has focus).

- `pub fn secondary(&mut self, label: impl Into<String>) -> usize`
- `pub fn danger(&mut self, label: impl Into<String>) -> usize`
- `pub fn disable(&mut self, index: usize)`

  Grey out the button `index` (as returned by `Footer::primary` and
  the others, auxiliary buttons too): it cannot be clicked and Enter
  does not press it.

- `pub fn tip(&mut self, index: usize, text: impl Into<String>)`

  Show `text` when the button `index` is hovered, also while disabled
  (why it cannot be pressed).

- `pub fn extra(&mut self, label: impl Into<String>) -> usize`

  An auxiliary button on the left side. Its index follows the actions'.

- `pub fn toggle(&mut self, label: impl Into<String>, on: bool) -> usize`

  An auxiliary button that stays pressed while `on` (a mode of the
  dialog the button turns on and off). Its index follows the actions'.


<a id="cc_app-dialog-dialog_radius"></a>

### const `DIALOG_RADIUS`

```rust
pub const DIALOG_RADIUS: u8
```

Corner radius of the dialog frame.

<a id="cc_app-dialog-dialogresponse"></a>

### struct `DialogResponse`

```rust
pub struct DialogResponse
```

**Fields**

- `clicked: Option<usize>`

  Index returned by the `Footer` method of the clicked button.

- `dismissed: bool`

  Closed with Esc or the close button.


<a id="cc_app-dialog-dialog"></a>

### struct `Dialog`

```rust
pub struct Dialog
```

*Some fields are private.*

**Methods**

- `pub fn new(id: impl std::hash::Hash + std::fmt::Debug, title: impl Into<String>) -> Self`
- `pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self`

  A muted text after the title (what the dialog belongs to), cut to fit the header.

- `pub fn width(mut self, width: f32) -> Self`

  Width of the body content.

- `pub fn flush(mut self) -> Self`

  No header row and no padding around the body: the body draws the
  whole area above the footer, its title included (a settings window
  laid out by `settings::sidebar_layout`). The close button sits in
  the top right corner, and the top strip moves the dialog.

- `pub fn kind(mut self, kind: Kind) -> Self`

  Show an alert icon next to the body.

- `pub fn show(self, ctx: &Context, body: impl FnOnce(&mut Ui), footer: impl FnOnce(&mut Footer)) -> DialogResponse`

<a id="cc_app-dialog-two_columns"></a>

### fn `two_columns`

```rust
pub fn two_columns(ui: &mut Ui, widths: [f32; 2], mut column: impl FnMut(&mut Ui, usize))
```

Two top-down columns side by side (a list and its details), with a divider
as tall as the taller column; `column` draws column 0 (left) and 1 (right).
`ui.separator()` in a row takes the available height instead, and in a
modal that grows with the modal every frame until the dialog runs off the
window.

<a id="mod-cc_app-dialog-session"></a>

## `cc_app::dialog::session`

<sub>`crates/cc_app/src/dialog.rs`</sub>

Edits made while a data dialog is open can be cancelled as a whole: the
dialog remembers the undo depth when it opens and undoes back to it.

**Items:** [`begin`](#cc_app-dialog-session-begin) · [`commit`](#cc_app-dialog-session-commit) · [`cancel`](#cc_app-dialog-session-cancel)

<a id="cc_app-dialog-session-begin"></a>

### fn `begin`

```rust
pub fn begin(state: &mut AppState)
```

Mark the start of the dialog's edits (no-op if already marked).

<a id="cc_app-dialog-session-commit"></a>

### fn `commit`

```rust
pub fn commit(state: &mut AppState)
```

Keep the edits.

<a id="cc_app-dialog-session-cancel"></a>

### fn `cancel`

```rust
pub fn cancel(state: &mut AppState)
```

Undo every edit made since `begin`.

<a id="mod-cc_app-dialogs"></a>

## `cc_app::dialogs`

<sub>`crates/cc_app/src/dialogs.rs`</sub>

Application dialogs, all built on `crate::dialog::Dialog`.

**Items:** [`show`](#cc_app-dialogs-show) · [`ok_cancel`](#cc_app-dialogs-ok_cancel) · [`add_project_field`](#cc_app-dialogs-add_project_field) · [`rename_project_field`](#cc_app-dialogs-rename_project_field) · [`remove_project_field`](#cc_app-dialogs-remove_project_field) · [`material_combo`](#cc_app-dialogs-material_combo)

<a id="cc_app-dialogs-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="cc_app-dialogs-ok_cancel"></a>

### fn `ok_cancel`

```rust
pub(crate) fn ok_cancel(state: &mut AppState, response: &crate::dialog::DialogResponse, ok: usize) -> bool
```

Footer of a data dialog: OK keeps the edits, Cancel (or Esc / close) undoes them.
Returns true when the dialog closes.

<a id="cc_app-dialogs-add_project_field"></a>

### fn `add_project_field`

```rust
pub(crate) fn add_project_field(state: &mut AppState) -> bool
```

Add a project field with an unused name (`Field 1`, `Field 2`…) and no value.

<a id="cc_app-dialogs-rename_project_field"></a>

### fn `rename_project_field`

```rust
pub(crate) fn rename_project_field(state: &mut AppState, old: &str, new: &str) -> bool
```

Rename project field `old` (refused when the new name is empty or taken).

<a id="cc_app-dialogs-remove_project_field"></a>

### fn `remove_project_field`

```rust
pub(crate) fn remove_project_field(state: &mut AppState, name: &str) -> bool
```

Remove project field `name`.

<a id="cc_app-dialogs-material_combo"></a>

### fn `material_combo`

```rust
pub(crate) fn material_combo(ui: &mut Ui, state: &AppState, id: impl Hash + std::fmt::Debug, current: &mut String) -> bool
```

<a id="mod-cc_app-dim_edit"></a>

## `cc_app::dim_edit`

<sub>`crates/cc_app/src/dim_edit.rs`</sub>

Editing measured values in place. Clicking the text of a selected
dimension (or double-clicking a dimension) opens a small field over the
view; Enter applies the value, Esc or a click elsewhere cancels.
Dimensions store points, not references, so a new value moves what the
dimension touches: the elements whose linework passes through its moving
end (`b`, or `a` when only that end touches something). Elements crossing
the move direction translate; walls, beams and grids along it stretch
their nearest end. This works in plans, where drawing coordinates are
model coordinates; elsewhere only free dimensions change.
Dragging a dimension's line (or the text of a selected one) moves the
line away from or toward what it measures (issue #706).

**Items:** [`Target`](#cc_app-dim_edit-target) · [`ValueEdit`](#cc_app-dim_edit-valueedit) · [`open`](#cc_app-dim_edit-open) · [`canvas`](#cc_app-dim_edit-canvas) · [`auto_dimension`](#cc_app-dim_edit-auto_dimension) · [`measurable`](#cc_app-dim_edit-measurable) · [`selected_text_only`](#cc_app-dim_edit-selected_text_only) · [`set_text_only`](#cc_app-dim_edit-set_text_only) · [`set_locked`](#cc_app-dim_edit-set_locked) · [`paint_padlock`](#cc_app-dim_edit-paint_padlock) · [`show`](#cc_app-dim_edit-show) · [`apply_text`](#cc_app-dim_edit-apply_text) · [`set_dimension_value`](#cc_app-dim_edit-set_dimension_value) · [`Temp`](#cc_app-dim_edit-temp) · [`temps`](#cc_app-dim_edit-temps)

<a id="cc_app-dim_edit-target"></a>

### enum `Target`

```rust
pub enum Target
```

What an edited value drives.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Variants**

- `Dimension(ElementId)`

  The value of a dimension element.

- `Offset { ids: Vec<ElementId>, dir: DVec2, current: f64 }`

  A temporary dimension of the selection: `ids` move along `dir` so
  that the measured `current` distance becomes the typed one.


<a id="cc_app-dim_edit-valueedit"></a>

### struct `ValueEdit`

```rust
pub struct ValueEdit
```

The open value field.

**Traits:** `Debug`, `Clone`

*Some fields are private.*

<a id="cc_app-dim_edit-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState, view: ViewId, target: Target, at: Pos2)
```

Open the value field for `target` at the screen point `at`.

<a id="cc_app-dim_edit-canvas"></a>

### fn `canvas`

```rust
pub fn canvas(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, view: ViewId, xf: &Xf, px_per_mm: f64, drawing: &Drawing2D) -> bool
```

Clicks on dimension text with the Select tool open the value field.
Returns true when the pointer was used (the tools skip the frame).

<a id="cc_app-dim_edit-auto_dimension"></a>

### fn `auto_dimension`

```rust
pub fn auto_dimension(state: &mut AppState, segments: bool)
```

Dimension the selected walls and detail lines, whole or in segments
(`dimension_auto`); the new dimensions are selected, so that their line
can be dragged at once.

<a id="cc_app-dim_edit-measurable"></a>

### fn `measurable`

```rust
pub fn measurable(state: &AppState) -> Vec<ElementId>
```

The selected walls and detail lines.

<a id="cc_app-dim_edit-selected_text_only"></a>

### fn `selected_text_only`

```rust
pub fn selected_text_only(state: &AppState) -> (Vec<ElementId>, bool)
```

The selected dimensions, and whether all of them show only their text.

<a id="cc_app-dim_edit-set_text_only"></a>

### fn `set_text_only`

```rust
pub fn set_text_only(state: &mut AppState, ids: &[ElementId], text_only: bool)
```

Show only the text of dimensions, or all of them (`dimension_text_only`).

<a id="cc_app-dim_edit-set_locked"></a>

### fn `set_locked`

```rust
pub fn set_locked(state: &mut AppState, id: ElementId, locked: bool)
```

Lock or unlock a dimension with `dimension_lock`; errors go to the status bar.

<a id="cc_app-dim_edit-paint_padlock"></a>

### fn `paint_padlock`

```rust
pub(crate) fn paint_padlock(painter: &Painter, rect: egui::Rect, locked: bool, color: egui::Color32)
```

A padlock in `rect` (about 14 points square): closed when `locked`, its
shackle lifted to one side when not.

<a id="cc_app-dim_edit-show"></a>

### fn `show`

```rust
pub fn show(ui: &Ui, state: &mut AppState, view: ViewId)
```

The value field over `view`, when open there.

<a id="cc_app-dim_edit-apply_text"></a>

### fn `apply_text`

```rust
pub fn apply_text(state: &mut AppState, target: &Target, text: &str) -> Result<(), String>
```

Parse `text` for `target` and apply it.

<a id="cc_app-dim_edit-set_dimension_value"></a>

### fn `set_dimension_value`

```rust
pub fn set_dimension_value(state: &mut AppState, id: ElementId, value: f64) -> Result<(), String>
```

Give dimension `id` the measured `value` (meters, or radians for angles)
through the engine's `dimension_set_value`.

<a id="cc_app-dim_edit-temp"></a>

### struct `Temp`

```rust
pub struct Temp
```

A temporary dimension of the selected element: from a point of it to
the nearest reference linework, editable to move the element.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `from: DVec2`
- `to: DVec2`
- `away: DVec2`

  Unit direction the element moves for a larger value (away from `to`).


<a id="cc_app-dim_edit-temps"></a>

### fn `temps`

```rust
pub fn temps(state: &AppState, drawing: &Drawing2D) -> Vec<Temp>
```

Temporary dimensions of the single selected element in a plan: walls,
beams and grids to the nearest parallel linework on each side; columns
and components along X and Y; doors and windows along their wall, from
their edges.

<a id="mod-cc_app-dim_type_ui"></a>

## `cc_app::dim_type_ui`

<sub>`crates/cc_app/src/dim_type_ui.rs`</sub>

The Type Properties rows of a dimension type (the marks, witness and
dimension lines and pens, and the text) and of a text type (its size,
leader symbol and color).

**Items:** [`Edits`](#cc_app-dim_type_ui-edits) · [`optional_row`](#cc_app-dim_type_ui-optional_row) · [`weight_row`](#cc_app-dim_type_ui-weight_row) · [`type_sections`](#cc_app-dim_type_ui-type_sections) · [`text_type_sections`](#cc_app-dim_type_ui-text_type_sections) · [`bar_tag_type_sections`](#cc_app-dim_type_ui-bar_tag_type_sections)

<a id="cc_app-dim_type_ui-edits"></a>

### struct `Edits`

```rust
pub(crate) struct Edits
```

What one frame's rows did: a value changed, and an edit ended (merged
edits stop merging).

**Traits:** `Default`

**Fields**

- `changed: bool`
- `done: bool`

**Methods**

- `pub(crate) fn add(&mut self, r: &Response)`

<a id="cc_app-dim_type_ui-optional_row"></a>

### fn `optional_row`

```rust
pub(crate) fn optional_row<T: Copy>(ui: &mut Ui, edits: &mut Edits, label: &str, value: &mut Option<T>, default: T, editor: impl FnOnce(&mut Ui, &mut T) -> Response)
```

An optional value: a checkbox, and the value's editor when checked.

<a id="cc_app-dim_type_ui-weight_row"></a>

### fn `weight_row`

```rust
pub(crate) fn weight_row(ui: &mut Ui, edits: &mut Edits, label: &str, value: &mut Option<f64>)
```

<a id="cc_app-dim_type_ui-type_sections"></a>

### fn `type_sections`

```rust
pub fn type_sections(ui: &mut Ui, state: &mut AppState, ty: &ElementType)
```

The dimension type's sections; nothing for other types.

<a id="cc_app-dim_type_ui-text_type_sections"></a>

### fn `text_type_sections`

```rust
pub fn text_type_sections(ui: &mut Ui, state: &mut AppState, ty: &ElementType)
```

The text type's section (#450): the size of its text on paper, its font, the
symbol new leaders get and the color of its text (unticked: the annotation
ink); nothing for other types. A larger text (a title of 5, 7 or 10 mm) is
a duplicated type with another size.

<a id="cc_app-dim_type_ui-bar_tag_type_sections"></a>

### fn `bar_tag_type_sections`

```rust
pub fn bar_tag_type_sections(ui: &mut Ui, state: &mut AppState, ty: &ElementType)
```

The bar tag type's section: the size and font of its text; nothing for
other types.

<a id="mod-cc_app-drawing_fonts"></a>

## `cc_app::drawing_fonts`

<sub>`crates/cc_app/src/drawing_fonts.rs`</sub>

The fonts the types of the project choose for drawing text: loaded into
egui the first time one is painted, and the rows that choose them.

**Items:** [`font_id`](#cc_app-drawing_fonts-font_id) · [`font_combo`](#cc_app-drawing_fonts-font_combo) · [`font_rows`](#cc_app-drawing_fonts-font_rows) · [`font_grid_rows`](#cc_app-drawing_fonts-font_grid_rows) · [`missing_message`](#cc_app-drawing_fonts-missing_message)

<a id="cc_app-drawing_fonts-font_id"></a>

### fn `font_id`

```rust
pub fn font_id(ctx: &egui::Context, font: &TextFont, px: f32) -> FontId
```

The font that draws `font` at `px` points. One not loaded yet is loaded
for the next frame, and this one draws with the interface's.

<a id="cc_app-drawing_fonts-font_combo"></a>

### fn `font_combo`

```rust
pub fn font_combo(ui: &mut Ui, id: impl std::hash::Hash + std::fmt::Debug, font: &mut TextFont) -> Response
```

The list of fonts, showing `font`'s; whether another was chosen.

<a id="cc_app-drawing_fonts-font_rows"></a>

### fn `font_rows`

```rust
pub fn font_rows(ui: &mut Ui, edits: &mut Edits, id: impl std::hash::Hash + std::fmt::Debug, font: &mut TextFont)
```

The rows of a font in a table of properties: its family, bold and italic.

<a id="cc_app-drawing_fonts-font_grid_rows"></a>

### fn `font_grid_rows`

```rust
pub fn font_grid_rows(ui: &mut Ui, id: impl std::hash::Hash + std::fmt::Debug, font: &mut TextFont) -> bool
```

The same, as rows of a two column grid (the schedule's dialog); whether
it changed.

<a id="cc_app-drawing_fonts-missing_message"></a>

### fn `missing_message`

```rust
pub fn missing_message(project: &cc_core::Project) -> Option<String>
```

The message about the fonts of the project this computer lacks, if any.

<a id="mod-cc_app-engine_edit"></a>

## `cc_app::engine_edit`

<sub>`crates/cc_app/src/engine_edit.rs`</sub>

Property edits through the engine. Panels and dialogs describe a change
as a function on a copy of the object; these helpers send the result to
the engine's `*_set` command, merged into one undo step per `key` while a
value is dragged. Refusals (invalid values) go to the status bar.

**Items:** [`elements`](#cc_app-engine_edit-elements) · [`elements_identity`](#cc_app-engine_edit-elements_identity) · [`element`](#cc_app-engine_edit-element) · [`element_type`](#cc_app-engine_edit-element_type) · [`view`](#cc_app-engine_edit-view) · [`sheet`](#cc_app-engine_edit-sheet) · [`material`](#cc_app-engine_edit-material) · [`units`](#cc_app-engine_edit-units) · [`info`](#cc_app-engine_edit-info) · [`system`](#cc_app-engine_edit-system) · [`level`](#cc_app-engine_edit-level) · [`level_height`](#cc_app-engine_edit-level_height)

<a id="cc_app-engine_edit-elements"></a>

### fn `elements`

```rust
pub fn elements(state: &mut AppState, ids: &[ElementId], key: Option<u64>, level: Option<LevelId>, params: Option<serde_json::Value>) -> bool
```

Change elements `ids` at once (`elements_set`): a new `level` and the
same `params` merged into each, in one undo step per `key`.

<a id="cc_app-engine_edit-elements_identity"></a>

### fn `elements_identity`

```rust
pub fn elements_identity(state: &mut AppState, ids: &[ElementId], key: Option<u64>, mark: Option<String>, comments: Option<String>) -> bool
```

Give elements `ids` the same mark or comments (`elements_set`), in one
undo step per `key`.

<a id="cc_app-engine_edit-element"></a>

### fn `element`

```rust
pub fn element(state: &mut AppState, id: ElementId, key: Option<u64>, f: impl FnOnce(&mut Element)) -> bool
```

Change element `id` as `f` changes a copy of it (`element_set`).

<a id="cc_app-engine_edit-element_type"></a>

### fn `element_type`

```rust
pub fn element_type(state: &mut AppState, id: ElementTypeId, key: Option<u64>, f: impl FnOnce(&mut ElementType)) -> bool
```

Change type `id` as `f` changes a copy of it (`type_set`).

<a id="cc_app-engine_edit-view"></a>

### fn `view`

```rust
pub fn view(state: &mut AppState, id: ViewId, key: Option<u64>, f: impl FnOnce(&mut View)) -> bool
```

Change view `id` as `f` changes a copy of it (`view_set`).

<a id="cc_app-engine_edit-sheet"></a>

### fn `sheet`

```rust
pub fn sheet(state: &mut AppState, id: ViewId, key: Option<u64>, f: impl FnOnce(&mut View)) -> bool
```

Change sheet `id` as `f` changes a copy of it (`sheet_set`): its
number, paper, title block, per-sheet field values and issue date, in
one undo step per `key`.

<a id="cc_app-engine_edit-material"></a>

### fn `material`

```rust
pub fn material(state: &mut AppState, name: &str, key: Option<u64>, f: impl FnOnce(&mut Material)) -> bool
```

Change material `name` as `f` changes a copy of it (`material_set`; renaming has its own command).

<a id="cc_app-engine_edit-units"></a>

### fn `units`

```rust
pub fn units(state: &mut AppState, key: Option<u64>, f: impl FnOnce(&mut cc_core::Units)) -> bool
```

Change the project units as `f` changes a copy of them (`units_set`).

<a id="cc_app-engine_edit-info"></a>

### fn `info`

```rust
pub fn info(state: &mut AppState, key: Option<u64>, f: impl FnOnce(&mut cc_core::ProjectInfo)) -> bool
```

Change the project information as `f` changes a copy of it (`project_info_set`).

<a id="cc_app-engine_edit-system"></a>

### fn `system`

```rust
pub fn system(state: &mut AppState, id: cc_core::SystemId, key: Option<u64>, f: impl FnOnce(&mut cc_core::MepSystem)) -> bool
```

Change plumbing system or circuit `id` as `f` changes a copy (`system_set`).

<a id="cc_app-engine_edit-level"></a>

### fn `level`

```rust
pub fn level(state: &mut AppState, id: LevelId, key: Option<u64>, f: impl FnOnce(&mut Level)) -> bool
```

Rename a level or change its elevation as `f` changes a copy (`level_set`).

<a id="cc_app-engine_edit-level_height"></a>

### fn `level_height`

```rust
pub fn level_height(state: &mut AppState, id: LevelId, key: Option<u64>, height: f64) -> bool
```

Set the height from a level up to the next one; the levels above move along (`level_set`).

<a id="mod-cc_app-fill_patterns_dialog"></a>

## `cc_app::fill_patterns_dialog`

<sub>`crates/cc_app/src/fill_patterns_dialog.rs`</sub>

The Fill Patterns dialog (*Manage → Fill Patterns*, also opened from the
material browser and a filled region type's fill): the built-in
patterns, read only, and the project's own with a drawn swatch each;
the selected one's name, description, kind (drafting or model), scale
and line families, edited in place over a live preview. *Import .pat…*
reads a file and lets the user pick which of its patterns come in;
*New*, *Duplicate* and *Delete* (with the pattern that takes its place
where it is used) complete it. Every change runs a `fill_pattern_*`
command; OK keeps them, Cancel undoes them all (`dialog::session`,
through `crate::graphics_dialog::Edits`).
The module also holds what the pattern pickers share: labels, swatches
and the picker itself, listing custom patterns after the built-ins.

**Items:** [`label`](#cc_app-fill_patterns_dialog-label) · [`choices`](#cc_app-fill_patterns_dialog-choices) · [`paint`](#cc_app-fill_patterns_dialog-paint) · [`swatch`](#cc_app-fill_patterns_dialog-swatch) · [`picker`](#cc_app-fill_patterns_dialog-picker) · [`FillPatternsDialog`](#cc_app-fill_patterns_dialog-fillpatternsdialog) · [`open`](#cc_app-fill_patterns_dialog-open) · [`show`](#cc_app-fill_patterns_dialog-show) · [`open_import`](#cc_app-fill_patterns_dialog-open_import)

<a id="cc_app-fill_patterns_dialog-label"></a>

### fn `label`

```rust
pub fn label(project: &Project, p: Pattern) -> String
```

A pattern's name: the built-in's, translated, or the project pattern's.

<a id="cc_app-fill_patterns_dialog-choices"></a>

### fn `choices`

```rust
pub fn choices(project: &Project) -> Vec<(Pattern, String)>
```

The patterns a picker offers: the built-in ones, then the project's.

<a id="cc_app-fill_patterns_dialog-paint"></a>

### fn `paint`

```rust
pub fn paint(painter: &egui::Painter, rect: Rect, project: &Project, pattern: Pattern, color: [u8; 3], spacing: f64)
```

Paint `pattern` in `color` over `rect` (built-ins with lines `spacing`
points apart); `Solid` fills it.

<a id="cc_app-fill_patterns_dialog-swatch"></a>

### fn `swatch`

```rust
pub fn swatch(ui: &mut Ui, project: &Project, pattern: Pattern, size: egui::Vec2) -> egui::Response
```

A small framed swatch of `pattern` in black on white.

<a id="cc_app-fill_patterns_dialog-picker"></a>

### fn `picker`

```rust
pub fn picker(ui: &mut Ui, id: impl std::hash::Hash + std::fmt::Debug, project: &Project, value: &mut Pattern, width: f32) -> bool
```

A drop-down of every pattern (custom ones after the built-ins, each
with its swatch); returns whether the choice changed.

<a id="cc_app-fill_patterns_dialog-fillpatternsdialog"></a>

### struct `FillPatternsDialog`

```rust
pub struct FillPatternsDialog
```

The open Fill Patterns dialog.

*Some fields are private.*

<a id="cc_app-fill_patterns_dialog-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

<a id="cc_app-fill_patterns_dialog-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="cc_app-fill_patterns_dialog-open_import"></a>

### fn `open_import`

```rust
pub fn open_import(state: &mut AppState, path: PathBuf)
```

Read the patterns of the `.pat` file at `path` and offer them.

<a id="mod-cc_app-finish_manager"></a>

## `cc_app::finish_manager`

<sub>`crates/cc_app/src/finish_manager.rs`</sub>

The Finish Manager (*Manage → Project → Room Finishes*): the project's
finish definitions and schemes. Every change runs a `finish_*` engine
command inside one undoable dialog session; OK keeps the edits and Cancel
undoes them all; a number being dragged is one undo step. The measurement convention lives in the Measurements &
Quantities dialog, which the footer links to.

**Items:** [`FinishManagerDialog`](#cc_app-finish_manager-finishmanagerdialog) · [`open`](#cc_app-finish_manager-open) · [`show`](#cc_app-finish_manager-show) · [`surface_label`](#cc_app-finish_manager-surface_label)

<a id="cc_app-finish_manager-finishmanagerdialog"></a>

### struct `FinishManagerDialog`

```rust
pub struct FinishManagerDialog
```

The open Finish Manager.

*Some fields are private.*

<a id="cc_app-finish_manager-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

Open the Finish Manager (as a new, undoable dialog session).

<a id="cc_app-finish_manager-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

Show the Finish Manager if it is open.

<a id="cc_app-finish_manager-surface_label"></a>

### fn `surface_label`

```rust
pub(crate) fn surface_label(surface: &SurfaceKind) -> String
```

<a id="mod-cc_app-finish_palette"></a>

## `cc_app::finish_palette`

<sub>`crates/cc_app/src/finish_palette.rs`</sub>

The room properties palette's Finishes section: a Scheme row and the four
built-in surface rows (Floor, Wall, Ceiling, Base). Each row opens a
searchable picker filtered to finishes of that surface; a surface pick
creates an override (marked in its row) while a scheme is followed, and
"Use scheme" clears it again. Picking the value a room already has leaves
that room as it is. Every change runs one `room_finish_set` or
`room_finish_clear` command, one undo step.

**Items:** [`show`](#cc_app-finish_palette-show)

<a id="cc_app-finish_palette-show"></a>

### fn `show`

```rust
pub(crate) fn show(ui: &mut egui::Ui, state: &mut AppState, selection: &[ElementId])
```

The Finishes section for one selected room or a multi-room selection.

<a id="mod-cc_app-finish_picker"></a>

## `cc_app::finish_picker`

<sub>`crates/cc_app/src/finish_picker.rs`</sub>

The searchable finish picker shared by the room properties palette and the
finish cells of room schedules: a combo box with a search field over a
scrolled list, and entries that clear the assignment above its options.

**Items:** [`Pick`](#cc_app-finish_picker-pick) · [`OptionRow`](#cc_app-finish_picker-optionrow) · [`Picker`](#cc_app-finish_picker-picker) · [`Outcome`](#cc_app-finish_picker-outcome) · [`room`](#cc_app-finish_picker-room) · [`rooms`](#cc_app-finish_picker-rooms) · [`shared`](#cc_app-finish_picker-shared) · [`SurfacePicker`](#cc_app-finish_picker-surfacepicker) · [`surface_picker`](#cc_app-finish_picker-surface_picker)

<a id="cc_app-finish_picker-pick"></a>

### enum `Pick`

```rust
pub(crate) enum Pick<T>
```

What was clicked in a picker.

**Traits:** `Clone`, `Copy`, `PartialEq`

**Variants**

- `Clear`

  The entry that clears the assignment.

- `ClearOverrides`

  The entry that drops the overrides of the followed scheme.

- `Value(T)`

<a id="cc_app-finish_picker-optionrow"></a>

### struct `OptionRow`

```rust
pub(crate) struct OptionRow<T>
```

One choice in a picker: its value, displayed label and a tooltip shown on
hover, which the search also reads.

**Fields**

- `value: T`
- `label: String`
- `tip: String`

<a id="cc_app-finish_picker-picker"></a>

### struct `Picker`

```rust
pub(crate) struct Picker<'a, T>
```

A picker's texts and the entries above its options (label, selected).

**Fields**

- `id: egui::Id`

  Tells the pickers of a window apart.

- `label: &'a str`
- `shown: &'a str`
- `hover: &'a str`
- `empty: String`

  Shown when there is nothing to pick.

- `entries: Vec<(Pick<T>, String, bool)>`
- `current: Option<T>`

**Methods**

- `pub(crate) fn show(self, ui: &mut egui::Ui, options: impl FnOnce() -> Vec<OptionRow<T>>) -> Outcome<T>`

  The searchable combo box of a row, and what was clicked in it. `options`
  is only called while the picker is open.


<a id="cc_app-finish_picker-outcome"></a>

### struct `Outcome`

```rust
pub(crate) struct Outcome<T>
```

What happened to a picker in a frame.

**Fields**

- `pick: Option<Pick<T>>`
- `clicked: bool`

  The box itself was clicked, which opens or closes its list.


<a id="cc_app-finish_picker-room"></a>

### fn `room`

```rust
pub(crate) fn room(project: &Project, id: u64) -> Option<&cc_core::Room>
```

<a id="cc_app-finish_picker-rooms"></a>

### fn `rooms`

```rust
pub(crate) fn rooms<'a>(project: &'a Project, ids: &[u64]) -> Vec<&'a cc_core::Room>
```

<a id="cc_app-finish_picker-shared"></a>

### fn `shared`

```rust
pub(crate) fn shared<T: Copy + PartialEq>(values: &[T]) -> Option<T>
```

The value every item shares, or `None` when they differ.

<a id="cc_app-finish_picker-surfacepicker"></a>

### struct `SurfacePicker`

```rust
pub(crate) struct SurfacePicker<'a>
```

Where a surface's picker is.

**Traits:** `Clone`, `Copy`

**Fields**

- `id: egui::Id`
- `label: &'a str`
- `mark: bool`

  Whether the box marks an override; its tooltip always does.


<a id="cc_app-finish_picker-surface_picker"></a>

### fn `surface_picker`

```rust
pub(crate) fn surface_picker(ui: &mut egui::Ui, state: &mut AppState, ids: &[u64], surface: &SurfaceKind, at: SurfacePicker<'_>) -> bool
```

The picker of the finish `ids` have on `surface`. A pick sets it (an
override where the room follows a scheme), the entry above the finishes
clears it; one undo step for all the rooms. Returns whether it was clicked.

<a id="mod-cc_app-gestures"></a>

## `cc_app::gestures`

<sub>`crates/cc_app/src/gestures.rs`</sub>

Scroll and pinch gestures over the views (issue #174).
egui adds the mouse wheel and a trackpad's two-finger scroll into one
scroll delta. The views tell them apart by the wheel events of the frame:
a wheel reports lines (or pages), a trackpad reports points. A wheel
zooms, as in CAD programs; with the *Trackpad scrolling pans* preference
(on by default) two fingers move the view and a pinch zooms. The kind of
the last wheel event is remembered, since egui spreads a wheel notch over
a few frames that have no events of their own.

**Items:** [`set_trackpad_pans`](#cc_app-gestures-set_trackpad_pans) · [`Gesture`](#cc_app-gestures-gesture) · [`read`](#cc_app-gestures-read)

<a id="cc_app-gestures-set_trackpad_pans"></a>

### fn `set_trackpad_pans`

```rust
pub fn set_trackpad_pans(on: bool)
```

Follow the *Trackpad scrolling pans* preference.

<a id="cc_app-gestures-gesture"></a>

### struct `Gesture`

```rust
pub struct Gesture
```

What the scroll and pinch of this frame ask a view to do.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `zoom_scroll: f32`

  Scroll that zooms, in points (a wheel; positive: in).

- `pinch: f32`

  Pinch (or Ctrl+scroll) zoom factor (1: none).

- `pan: Vec2`

  How far the content moves on screen, in points (two fingers on a trackpad).


**Methods**

- `pub fn zoom(&self, rate: f64) -> f64`

  The zoom factor, with `rate` per point of wheel scroll.


<a id="cc_app-gestures-read"></a>

### fn `read`

```rust
pub fn read(ui: &Ui) -> Gesture
```

The gesture of this frame (call it only while the view is hovered).

<a id="mod-cc_app-global_params_ui"></a>

## `cc_app::global_params_ui`

<sub>`crates/cc_app/src/global_params_ui.rs`</sub>

The Global Parameters dialog (*Manage → Project → Global Parameters*):
the project's named values, their formulas, and what each drives (a
numeric field of the selected elements, a level's elevation, the value
of selected dimensions). Every change runs a `global_param_*` command
inside one undoable dialog session: OK keeps them, Cancel undoes them.

**Items:** [`GlobalParamsDialog`](#cc_app-global_params_ui-globalparamsdialog) · [`open`](#cc_app-global_params_ui-open) · [`show`](#cc_app-global_params_ui-show)

<a id="cc_app-global_params_ui-globalparamsdialog"></a>

### struct `GlobalParamsDialog`

```rust
pub struct GlobalParamsDialog
```

The open Global Parameters dialog.

**Traits:** `Default`

*Some fields are private.*

<a id="cc_app-global_params_ui-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

Open the Global Parameters dialog (as a new, undoable dialog session).

<a id="cc_app-global_params_ui-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

Show the Global Parameters dialog if it is open.

<a id="mod-cc_app-gltf_export_ui"></a>

## `cc_app::gltf_export_ui`

<sub>`crates/cc_app/src/gltf_export_ui.rs`</sub>

Export glTF (*File → Export → glTF…*): after the file is picked, a
dialog asks whether to compress the meshes with Draco, then
`gltf_export` writes the active 3D view (or the first).

**Items:** [`open`](#cc_app-gltf_export_ui-open) · [`show`](#cc_app-gltf_export_ui-show)

<a id="cc_app-gltf_export_ui-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

Pick the .glb to write and open the options dialog for it.

<a id="cc_app-gltf_export_ui-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

The options dialog of a picked file; OK writes it.

<a id="mod-cc_app-gpu"></a>

## `cc_app::gpu`

<sub>`crates/cc_app/src/gpu.rs`</sub>

Graphics start-up: which wgpu backends the window tries, in what order,
and what its device asks of the adapter.
The native APIs (Vulkan, DirectX 12, Metal) are tried first and OpenGL
after them, unless `WGPU_BACKEND` names the backends to use. A start-up
that fails with an error moves on to the next API in the same process; one
that panics before the first frame restarts the app once; one that kills
the process (a driver crash) leaves a marker file behind, so the next start
tries the other API first. Once OpenGL has been needed it stays first
(`gpu-backend` in the data folder; delete it to try the native APIs again).
Every failure is written to the crash log.

**Items:** [`Api`](#cc_app-gpu-api) · [`plan`](#cc_app-gpu-plan) · [`required_limits`](#cc_app-gpu-required_limits) · [`wgpu_options`](#cc_app-gpu-wgpu_options) · [`startup_plan`](#cc_app-gpu-startup_plan) · [`begin`](#cc_app-gpu-begin) · [`started`](#cc_app-gpu-started) · [`note_frame`](#cc_app-gpu-note_frame) · [`failed`](#cc_app-gpu-failed) · [`restart`](#cc_app-gpu-restart) · [`report_failure`](#cc_app-gpu-report_failure)

<a id="cc_app-gpu-api"></a>

### enum `Api`

```rust
pub enum Api
```

A family of graphics backends to start the window with.

**Traits:** `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`

**Variants**

- `Native`

  The platform's native APIs (Vulkan, DirectX 12, Metal).

- `Gl`

  OpenGL.

- `Env(wgpu::Backends)`

  The backends named by the `WGPU_BACKEND` environment variable.


**Methods**

- `pub fn backends(self) -> wgpu::Backends`

<a id="cc_app-gpu-plan"></a>

### fn `plan`

```rust
pub fn plan(env: Option<wgpu::Backends>, saved: Option<Api>, interrupted: Option<Api>) -> Vec<Api>
```

The APIs to try, in order: only those of `WGPU_BACKEND` when it names any
(`env`); otherwise the native APIs and OpenGL, the other API first when the
last start-up died with one (`interrupted`), else OpenGL first once it was
needed (`saved`).

<a id="cc_app-gpu-required_limits"></a>

### fn `required_limits`

```rust
pub fn required_limits(backend: wgpu::Backend, adapter: &wgpu::Limits) -> wgpu::Limits
```

The limits the device asks for: wgpu's defaults (WebGL 2's on OpenGL) with
textures up to 8192 px (a depth buffer as large as a 4K+ window), lowered to
what the adapter supports, since asking for more than it has fails the start.

<a id="cc_app-gpu-wgpu_options"></a>

### fn `wgpu_options`

```rust
pub fn wgpu_options(api: Api) -> egui_wgpu::WgpuConfiguration
```

eframe's wgpu options for a start-up with `api`.

<a id="cc_app-gpu-startup_plan"></a>

### fn `startup_plan`

```rust
pub fn startup_plan() -> Vec<Api>
```

The APIs to try at this start, from `WGPU_BACKEND` and the files of earlier
start-ups (a marker left behind by one that died is logged).

<a id="cc_app-gpu-begin"></a>

### fn `begin`

```rust
pub fn begin(api: Api)
```

A start-up with `api` begins: write its marker.

<a id="cc_app-gpu-started"></a>

### fn `started`

```rust
pub fn started() -> bool
```

Whether the start-up under way has shown its first frame.

<a id="cc_app-gpu-note_frame"></a>

### fn `note_frame`

```rust
pub fn note_frame()
```

Called at the start of every frame: at the second, the first has been
shown, so the start-up worked; remove its marker and keep OpenGL first if
it took OpenGL.

<a id="cc_app-gpu-failed"></a>

### fn `failed`

```rust
pub fn failed(api: Api, error: &str)
```

A start-up with `api` failed with an error: log it and remove its marker.

<a id="cc_app-gpu-restart"></a>

### fn `restart`

```rust
pub fn restart(api: Api) -> bool
```

After a panic before the first frame: start the app again (once), which
then tries the other API first (the marker is still there). Returns whether
it was started.

<a id="cc_app-gpu-report_failure"></a>

### fn `report_failure`

```rust
pub fn report_failure(error: &str)
```

Every API failed: log it and tell the user (the app has no window).

<a id="mod-cc_app-graph_ui"></a>

## `cc_app::graph_ui`

<sub>`crates/cc_app/src/graph_ui.rs`</sub>

Visual programming: the graph editor, a panel under the views.
The graph (`cc_engine::graph::Graph`) is edited here and run through the
engine's `graph_run` command, like every model change of the app; the
nodes come from `graph_nodes` (built-in nodes, the Lua node and a node per
engine command). The canvas is drawn with egui's painter: nodes, ports
colored by type, wires as curves, the value or error of each node under
it; an inspector on the right edits the selected node's inputs, Lua code
and lacing.

**Items:** [`GraphEditor`](#cc_app-graph_ui-grapheditor) · [`toggle`](#cc_app-graph_ui-toggle) · [`run`](#cc_app-graph_ui-run) · [`open_path`](#cc_app-graph_ui-open_path) · [`keys`](#cc_app-graph_ui-keys) · [`show`](#cc_app-graph_ui-show)

<a id="cc_app-graph_ui-grapheditor"></a>

### struct `GraphEditor`

```rust
pub struct GraphEditor
```

The graph editor's state (`AppState::graph`).

**Traits:** `Default`

**Fields**

- `open: bool`
- `graph: Graph`
- `path: Option<PathBuf>`
- `dirty: bool`
- `report: Option<Result<Value, String>>`

  The last run's result (`graph_run`), or why it could not run.

- `selected: BTreeSet<u64>`
- `hovered: bool`

  Whether the pointer is over the panel: its keys go to the graph.

- `allow_files: bool`

  The user let this graph's commands work with files: a grant of this
  session, never saved with the graph and reset when another opens.


*Some fields are private.*

<a id="cc_app-graph_ui-toggle"></a>

### fn `toggle`

```rust
pub fn toggle(state: &mut AppState)
```

Open or close the panel.

<a id="cc_app-graph_ui-run"></a>

### fn `run`

```rust
pub fn run(state: &mut AppState)
```

Run the graph through the engine (one undo step).

<a id="cc_app-graph_ui-open_path"></a>

### fn `open_path`

```rust
pub fn open_path(state: &mut AppState, path: PathBuf)
```

Open the graph file at `path` in the editor.

<a id="cc_app-graph_ui-keys"></a>

### fn `keys`

```rust
pub fn keys(ctx: &egui::Context, state: &mut AppState, undo: bool, redo: bool, save: bool, save_as: bool) -> bool
```

Keys while the pointer is over the panel; returns whether the graph took them.

<a id="cc_app-graph_ui-show"></a>

### fn `show`

```rust
pub fn show(ui: &mut Ui, state: &mut AppState)
```

The panel: toolbar, canvas and inspector.

<a id="mod-cc_app-graphics_dialog"></a>

## `cc_app::graphics_dialog`

<sub>`crates/cc_app/src/graphics_dialog.rs`</sub>

View graphics dialogs: Visibility/Graphics of a view or view template
(categories and filters), graphic overrides of selected elements, the
view filter editor and the view template manager. Every change goes
through the engine's commands; OK keeps the changes, Cancel undoes them.

**Items:** [`Target`](#cc_app-graphics_dialog-target) · [`Edits`](#cc_app-graphics_dialog-edits) · [`GraphicsDialog`](#cc_app-graphics_dialog-graphicsdialog) · [`OverrideDialog`](#cc_app-graphics_dialog-overridedialog) · [`FilterEditor`](#cc_app-graphics_dialog-filtereditor) · [`TemplateManager`](#cc_app-graphics_dialog-templatemanager) · [`key`](#cc_app-graphics_dialog-key) · [`run`](#cc_app-graphics_dialog-run) · [`overrides_json`](#cc_app-graphics_dialog-overrides_json) · [`open`](#cc_app-graphics_dialog-open) · [`open_overrides`](#cc_app-graphics_dialog-open_overrides) · [`open_filters`](#cc_app-graphics_dialog-open_filters) · [`open_templates`](#cc_app-graphics_dialog-open_templates) · [`show`](#cc_app-graphics_dialog-show) · [`override_cells`](#cc_app-graphics_dialog-override_cells) · [`header`](#cc_app-graphics_dialog-header) · [`override_headers`](#cc_app-graphics_dialog-override_headers) · [`view_rows`](#cc_app-graphics_dialog-view_rows) · [`controlled`](#cc_app-graphics_dialog-controlled)

<a id="cc_app-graphics_dialog-target"></a>

### enum `Target`

```rust
pub enum Target
```

Whose graphics are edited.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`

**Variants**

- `View(ViewId)`
- `Template(TemplateId)`

<a id="cc_app-graphics_dialog-edits"></a>

### struct `Edits`

```rust
pub struct Edits
```

Edits made while a dialog is open, cancelled as a whole. A dialog opened
over another one undoes back to its own start (the outer one owns the
shared `session`).

**Traits:** `Debug`, `Clone`, `Copy`

*Some fields are private.*

**Methods**

- `pub(crate) fn begin(state: &mut AppState) -> Self`
- `pub(crate) fn owns(&self) -> bool`

  Whether these edits own the shared session (no other data dialog
  was open when they began).

- `pub(crate) fn finish(self, state: &mut AppState, ok: bool)`

<a id="cc_app-graphics_dialog-graphicsdialog"></a>

### struct `GraphicsDialog`

```rust
pub struct GraphicsDialog
```

The open Visibility/Graphics dialog.

**Fields**

- `target: Target`

*Some fields are private.*

<a id="cc_app-graphics_dialog-overridedialog"></a>

### struct `OverrideDialog`

```rust
pub struct OverrideDialog
```

The open element override dialog.

*Some fields are private.*

<a id="cc_app-graphics_dialog-filtereditor"></a>

### struct `FilterEditor`

```rust
pub struct FilterEditor
```

The open filter editor.

*Some fields are private.*

<a id="cc_app-graphics_dialog-templatemanager"></a>

### struct `TemplateManager`

```rust
pub struct TemplateManager
```

The open view template manager.

*Some fields are private.*

<a id="cc_app-graphics_dialog-key"></a>

### fn `key`

```rust
pub(crate) fn key(v: impl Hash) -> u64
```

<a id="cc_app-graphics_dialog-run"></a>

### fn `run`

```rust
pub(crate) fn run<C: cc_engine::Command + serde::Serialize>(state: &mut AppState, merge: Option<u64>, command: C) -> bool
```

<a id="cc_app-graphics_dialog-overrides_json"></a>

### fn `overrides_json`

```rust
pub(crate) fn overrides_json(o: &GraphicOverride) -> serde_json::Value
```

<a id="cc_app-graphics_dialog-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState, target: Target)
```

Open Visibility/Graphics for a view or template.

<a id="cc_app-graphics_dialog-open_overrides"></a>

### fn `open_overrides`

```rust
pub fn open_overrides(state: &mut AppState)
```

Open the override dialog for the selected elements in the active view.

<a id="cc_app-graphics_dialog-open_filters"></a>

### fn `open_filters`

```rust
pub fn open_filters(state: &mut AppState)
```

<a id="cc_app-graphics_dialog-open_templates"></a>

### fn `open_templates`

```rust
pub fn open_templates(state: &mut AppState)
```

<a id="cc_app-graphics_dialog-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="cc_app-graphics_dialog-override_cells"></a>

### fn `override_cells`

```rust
pub(crate) fn override_cells(ui: &mut Ui, ov: &mut GraphicOverride, enabled: bool, choices: &[(Pattern, String)]) -> bool
```

The override cells of one row, in the column order of `override_headers`.

<a id="cc_app-graphics_dialog-header"></a>

### fn `header`

```rust
pub(crate) fn header(ui: &mut Ui, text: String)
```

<a id="cc_app-graphics_dialog-override_headers"></a>

### fn `override_headers`

```rust
pub(crate) fn override_headers(ui: &mut Ui)
```

<a id="cc_app-graphics_dialog-view_rows"></a>

### fn `view_rows`

```rust
pub fn view_rows(ui: &mut Ui, state: &mut AppState, view: ViewId)
```

The view's template and Visibility/Graphics in its properties.

<a id="cc_app-graphics_dialog-controlled"></a>

### fn `controlled`

```rust
pub fn controlled(state: &AppState, view: ViewId, what: &str) -> bool
```

Whether the view's template controls `what` (`scale`, `detail`,
`visual_style`, `cut_height`, `discipline`, `structural`), for read-only rows.

<a id="mod-cc_app-grid_frame_ui"></a>

## `cc_app::grid_frame_ui`

<sub>`crates/cc_app/src/grid_frame_ui.rs`</sub>

*Structure → Grid Frame*: the levels, the types (of the tab's material)
and optional secondary beams for `grid_frame_create`.

**Items:** [`GridFrameDialog`](#cc_app-grid_frame_ui-gridframedialog) · [`open`](#cc_app-grid_frame_ui-open) · [`combo`](#cc_app-grid_frame_ui-combo) · [`show`](#cc_app-grid_frame_ui-show)

<a id="cc_app-grid_frame_ui-gridframedialog"></a>

### struct `GridFrameDialog`

```rust
pub struct GridFrameDialog
```

**Traits:** `Debug`, `Clone`

**Fields**

- `base: LevelId`
- `top: LevelId`
- `column_type: Option<ElementTypeId>`
- `beam_type: Option<ElementTypeId>`
- `secondary: bool`
- `parallel_to: Option<ElementId>`
- `spacing: f64`
- `error: Option<String>`

<a id="cc_app-grid_frame_ui-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

Open the dialog: from the active level (else the lowest) to the next one.

<a id="cc_app-grid_frame_ui-combo"></a>

### fn `combo`

```rust
pub(crate) fn combo<T: PartialEq + Copy>(ui: &mut egui::Ui, id: &str, value: &mut T, items: &[(T, String)])
```

<a id="cc_app-grid_frame_ui-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="mod-cc_app-group_ui"></a>

## `cc_app::group_ui`

<sub>`crates/cc_app/src/group_ui.rs`</sub>

Groups in the app (issue #568): the group commands act on the group
being edited, else on the one group the selection touches
(`target`). *Edit Group* lets single members be picked (picking one
member no longer picks the whole group) so *Add to Group* and *Remove
from Group* can act on the selection; *Finish* ends it. *Rename Group*
opens a small dialog, and *Place Group* starts a tool that shows a copy
of the group under the cursor and places one per click (the engine's
`group_place`). The project browser lists the groups (see
`crate::browser`) and the properties palette names the selected one.

**Items:** [`Groups`](#cc_app-group_ui-groups) · [`RenameDialog`](#cc_app-group_ui-renamedialog) · [`editing`](#cc_app-group_ui-editing) · [`target`](#cc_app-group_ui-target) · [`selected`](#cc_app-group_ui-selected) · [`to_add`](#cc_app-group_ui-to_add) · [`to_remove`](#cc_app-group_ui-to_remove) · [`add_refusal`](#cc_app-group_ui-add_refusal) · [`remove_refusal`](#cc_app-group_ui-remove_refusal) · [`select`](#cc_app-group_ui-select) · [`edit_target`](#cc_app-group_ui-edit_target) · [`edit`](#cc_app-group_ui-edit) · [`finish`](#cc_app-group_ui-finish) · [`add_selection`](#cc_app-group_ui-add_selection) · [`remove_selection`](#cc_app-group_ui-remove_selection) · [`rename_target`](#cc_app-group_ui-rename_target) · [`open_rename`](#cc_app-group_ui-open_rename) · [`rename`](#cc_app-group_ui-rename) · [`ungroup`](#cc_app-group_ui-ungroup) · [`delete`](#cc_app-group_ui-delete) · [`show_rename`](#cc_app-group_ui-show_rename) · [`property_rows`](#cc_app-group_ui-property_rows) · [`start_place`](#cc_app-group_ui-start_place) · [`place_target`](#cc_app-group_ui-place_target) · [`place_tool`](#cc_app-group_ui-place_tool) · [`browser_drop`](#cc_app-group_ui-browser_drop) · [`place`](#cc_app-group_ui-place)

<a id="cc_app-group_ui-groups"></a>

### struct `Groups`

```rust
pub struct Groups
```

The app's group state: the group being edited and the preview of the
group being placed.

**Traits:** `Default`

**Fields**

- `editing: Option<GroupId>`

  While some, picking a member picks it alone (not its whole group).


*Some fields are private.*

<a id="cc_app-group_ui-renamedialog"></a>

### struct `RenameDialog`

```rust
pub struct RenameDialog
```

The Rename Group dialog.

**Traits:** `Debug`, `Clone`

**Fields**

- `group: GroupId`
- `name: String`
- `error: Option<String>`

<a id="cc_app-group_ui-editing"></a>

### fn `editing`

```rust
pub fn editing(state: &AppState) -> Option<GroupId>
```

The group being edited, while it exists.

<a id="cc_app-group_ui-target"></a>

### fn `target`

```rust
pub fn target(state: &AppState) -> Option<GroupId>
```

The group the group commands act on: the one being edited, else the one
group the selection touches.

<a id="cc_app-group_ui-selected"></a>

### fn `selected`

```rust
pub fn selected(state: &AppState) -> Option<GroupId>
```

The group whose members are exactly the selection (or the group being
edited): the one the properties palette names.

<a id="cc_app-group_ui-to_add"></a>

### fn `to_add`

```rust
pub fn to_add(state: &AppState) -> Vec<ElementId>
```

The selected elements *Add to Group* puts into `target`.

<a id="cc_app-group_ui-to_remove"></a>

### fn `to_remove`

```rust
pub fn to_remove(state: &AppState) -> Vec<ElementId>
```

The selected members *Remove from Group* takes out of the group being
edited (outside Edit Group a pick takes the whole group).

<a id="cc_app-group_ui-add_refusal"></a>

### fn `add_refusal`

```rust
pub fn add_refusal(state: &AppState) -> Option<String>
```

Why *Add to Group* cannot run now.

<a id="cc_app-group_ui-remove_refusal"></a>

### fn `remove_refusal`

```rust
pub fn remove_refusal(state: &AppState) -> Option<String>
```

Why *Remove from Group* cannot run now.

<a id="cc_app-group_ui-select"></a>

### fn `select`

```rust
pub fn select(state: &mut AppState, g: GroupId)
```

Select a group's members.

<a id="cc_app-group_ui-edit_target"></a>

### fn `edit_target`

```rust
pub fn edit_target(state: &mut AppState)
```

Start editing `target`: members can be picked alone.

<a id="cc_app-group_ui-edit"></a>

### fn `edit`

```rust
pub fn edit(state: &mut AppState, g: GroupId)
```

Start editing group `g`.

<a id="cc_app-group_ui-finish"></a>

### fn `finish`

```rust
pub fn finish(state: &mut AppState)
```

End Edit Group; the group is selected again.

<a id="cc_app-group_ui-add_selection"></a>

### fn `add_selection`

```rust
pub fn add_selection(state: &mut AppState)
```

Add the selected elements to `target` (the engine's `group_add`).

<a id="cc_app-group_ui-remove_selection"></a>

### fn `remove_selection`

```rust
pub fn remove_selection(state: &mut AppState)
```

Take the selected members out of the group being edited (the engine's
`group_remove`); emptying it ends Edit Group.

<a id="cc_app-group_ui-rename_target"></a>

### fn `rename_target`

```rust
pub fn rename_target(state: &mut AppState)
```

Open the Rename Group dialog for `target`.

<a id="cc_app-group_ui-open_rename"></a>

### fn `open_rename`

```rust
pub fn open_rename(state: &mut AppState, g: GroupId)
```

Open the Rename Group dialog for `g`.

<a id="cc_app-group_ui-rename"></a>

### fn `rename`

```rust
pub fn rename(state: &mut AppState, g: GroupId, name: &str) -> Option<String>
```

Rename `g` (the engine's `group_rename`): the engine's refusal, if any.

<a id="cc_app-group_ui-ungroup"></a>

### fn `ungroup`

```rust
pub fn ungroup(state: &mut AppState, g: GroupId)
```

Dissolve `g`, its elements staying.

<a id="cc_app-group_ui-delete"></a>

### fn `delete`

```rust
pub fn delete(state: &mut AppState, g: GroupId)
```

Delete `g` and its elements.

<a id="cc_app-group_ui-show_rename"></a>

### fn `show_rename`

```rust
pub fn show_rename(ctx: &Context, state: &mut AppState)
```

The dialog, while open.

<a id="cc_app-group_ui-property_rows"></a>

### fn `property_rows`

```rust
pub fn property_rows(ui: &mut Ui, state: &mut AppState)
```

The rows of the properties palette for the selected group: its name
(renamed when the field is left) and its member count.

<a id="cc_app-group_ui-start_place"></a>

### fn `start_place`

```rust
pub fn start_place(state: &mut AppState, g: GroupId)
```

Start placing copies of `g` in the active plan.

<a id="cc_app-group_ui-place_target"></a>

### fn `place_target`

```rust
pub fn place_target(state: &mut AppState)
```

Start placing copies of `target`.

<a id="cc_app-group_ui-place_tool"></a>

### fn `place_tool`

```rust
pub fn place_tool(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, g: GroupId, view: ViewId, level: LevelId, xf: &Xf)
```

The Place Group tool: a copy of the group follows the cursor (its
center on the snapped point) and each click places one on the view's
level, as a new group; Esc ends it.

<a id="cc_app-group_ui-browser_drop"></a>

### fn `browser_drop`

```rust
pub fn browser_drop(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, view: ViewId, level: LevelId, xf: &Xf) -> bool
```

A group dragged from the project browser over the plan `view` of
`level`: its ghost follows the pointer (snapped, like the Place Group
tool's) and, dropped, a copy is placed there. `true` while a group is
over the view, so the tool in use leaves the pointer alone.

<a id="cc_app-group_ui-place"></a>

### fn `place`

```rust
pub fn place(state: &mut AppState, g: GroupId, delta: DVec2, level: Option<LevelId>)
```

Place a copy of `g` moved by `delta` (the engine's `group_place`); the
copy's group is selected.

<a id="mod-cc_app-home"></a>

## `cc_app::home`

<sub>`crates/cc_app/src/home.rs`</sub>

Home screen: open or create a project, recent projects, components and samples.

**Items:** [`sample_project`](#cc_app-home-sample_project) · [`show`](#cc_app-home-show) · [`load_thumbnail`](#cc_app-home-load_thumbnail) · [`push_recent`](#cc_app-home-push_recent)

<a id="cc_app-home-sample_project"></a>

### fn `sample_project`

```rust
pub fn sample_project(name: &str) -> Option<Project>
```

<a id="cc_app-home-show"></a>

### fn `show`

```rust
pub fn show(ui: &mut Ui, state: &mut AppState)
```

<a id="cc_app-home-load_thumbnail"></a>

### fn `load_thumbnail`

```rust
pub(crate) fn load_thumbnail(ctx: &egui::Context, file: &Path) -> Option<egui::TextureHandle>
```

Load a thumbnail PNG as a texture, cached per file and modification time.

<a id="cc_app-home-push_recent"></a>

### fn `push_recent`

```rust
pub fn push_recent(recent: &mut Vec<PathBuf>, path: &Path, max: usize)
```

Remember `path` at the top of the recent projects list, which keeps at most `max` (at least one).

<a id="mod-cc_app-i18n"></a>

## `cc_app::i18n`

<sub>`crates/cc_app/src/i18n.rs`</sub>

Localization lives in the engine (`cc_engine::i18n`), so the GUI, the
command line and the MCP server name things alike; this module re-exports
it and defines the app's `t!` macro.

**Re-exports**

- `pub use cc_engine::i18n::*`

**Items:** [`t`](#cc_app-i18n-t)

<a id="cc_app-i18n-t"></a>

### macro `t`

```rust
macro_rules! t
```

`t!("key")` or `t!("key", "name" => value, ...)`.

<a id="mod-cc_app-icons"></a>

## `cc_app::icons`

<sub>`crates/cc_app/src/icons.rs`</sub>

Interface icons: SVG drawings in `assets/icons/ui` (24 x 24 grid, white
strokes and fills), rasterized with resvg at the exact pixel size they
are shown at and tinted with theme colors: strokes in one tone, soft
fills in a second (see `Tones`), and an optional `Badge` marks what
kind of action a command is. Textures are cached per icon, layer and
size, so each one is rasterized once.

**Items:** [`Icon`](#cc_app-icons-icon) · [`Badge`](#cc_app-icons-badge) · [`Tones`](#cc_app-icons-tones) · [`paint`](#cc_app-icons-paint) · [`paint_toned`](#cc_app-icons-paint_toned) · [`paint_file_toned`](#cc_app-icons-paint_file_toned)

<a id="cc_app-icons-icon"></a>

### enum `Icon`

```rust
pub enum Icon
```

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`

**Variants**

- `New`
- `Open`
- `Save`
- `SaveAs`
- `Export`
- `About`
- `Update`
- `Wall`
- `Door`
- `Window`
- `Niche`
- `WallOpening`
- `Floor`
- `Ceiling`
- `Roof`
- `Select`
- `Measure`
- `Group`
- `Ungroup`
- `GroupEdit`
- `GroupAdd`
- `GroupRemove`
- `Rename`
- `Explode`
- `SelectInstances`
- `Copy`
- `Delete`
- `Undo`
- `Redo`
- `FloorPlan`
- `CeilingPlan`
- `View3D`
- `Projection`
- `SectionBox`
- `Section`
- `Callout`
- `Elevation`
- `Legend`
- `DraftingView`
- `Schedule`
- `Sheet`
- `TitleBlock`
- `ZoomFit`
- `DetailLevel`
- `VisualStyle`
- `Snap`

  Object snaps (a magnet).

- `CropView`

  The view bar's Clip to Crop toggle.

- `CropRegion`

  The view bar's Show Crop Outline toggle.

- `ProjectInfo`
- `SiteLocation`
- `Levels`
- `Materials`
- `FillPatterns`
- `Profiles`
- `PipeCatalog`
- `Finishes`
- `FinishScheme`
- `Trench`
- `PipeSupports`
- `MacroRecord`
- `MacroRun`
- `MacroEdit`
- `MacroStep`
- `MacroStepBack`
- `MacroRunCursor`
- `MacroRunEnd`
- `MacroRestart`
- `MacroCheck`
- `MacroFormat`
- `Text`
- `DetailLine`
- `DetailComponent`
- `FilledRegion`
- `MaskingRegion`
- `RevisionCloud`
- `Revisions`
- `LineStyles`
- `TagTypes`
- `BrowserOrganization`
- `LevelMarkPlan`
- `LevelMarkSection`
- `SpotCoordinates`
- `SpotSlope`
- `Leader`
- `ChevronDown`
- `ChevronUp`
- `Search`
- `ChevronRight`
- `Plus`
- `Home`
- `ArrowLeft`
- `CloseProject`
- `Close`
- `Room`
- `RoomSeparator`
- `AreaBoundary`
- `Area`
- `AreaPlan`
- `PropertyLine`
- `PropertyLineTable`
- `Grid`
- `Dimension`
- `Column`
- `Beam`
- `ColumnsAtGrids`
- `GridFrame`
- `SteelBuilding`
- `WallFraming`
- `WallProfile`
- `AlignGridEnds`
- `BeamsOnGrids`
- `BeamsBetweenColumns`
- `Footing`
- `FootingsUnderColumns`
- `StripFooting`
- `FoundationSlab`
- `SlabSupports`
- `Analytical`
- `Truss`
- `Brace`
- `Connection`
- `Rebar`
- `RebarPileCap`
- `RebarPile`
- `RebarView`
- `StructuralPlan`
- `NumberMarks`
- `StructureTags`
- `Stair`
- `Ramp`
- `Railing`
- `Component`
- `Move`
- `Rotate`
- `MirrorPick`
- `MirrorDraw`
- `Array`
- `TrimCorner`
- `TrimExtend`
- `Split`
- `Offset`
- `Align`
- `Pin`
- `Unpin`
- `Join`
- `JoinGeometry`
- `UnjoinGeometry`
- `RoofJoin`
- `Cut`
- `Paste`
- `MatchType`
- `CreateSimilar`
- `DimLinear`
- `RefPlane`
- `Connector`
- `Shaft`
- `Topography`
- `Pad`
- `AttachTop`
- `Finish`
- `Extrusion`
- `DrawLine`
- `DrawRect`
- `DrawPolygon`
- `DrawPolygonOut`
- `DrawCircle`
- `DrawEllipse`
- `DrawSpline`
- `DrawArc3`
- `DrawArcCenter`
- `DrawArcTangent`
- `DrawFillet`
- `PickLines`
- `DrawPoint`
- `EditBoundary`
- `EditProfile`
- `Revolution`
- `Sweep`
- `Blend`
- `Equal`
- `DimOrdinate`
- `DimSegments`
- `DimTextOnly`
- `DimAngular`
- `DimRadial`
- `DimDiameter`
- `Pipe`
- `Conduit`
- `CableTray`
- `Valve`
- `LightningConductor`
- `AirTerminal`
- `EarthElectrode`
- `EarthRing`
- `LpsCheck`
- `DataOutlet`
- `Rack`
- `Cabling`
- `LightningPlan`
- `CommunicationsPlan`
- `PlumbingFixture`
- `Outlet`
- `PlumbingPlan`
- `ElectricalPlan`
- `Systems`
- `Connect`
- `Sizing`
- `Visibility`
- `Filter`
- `ViewTemplate`
- `Sun`
- `Render`
- `Hide`
- `Isolate`
- `OverrideGraphics`
- `ResetTemporary`
- `RevealHidden`
- `Unhide`
- `Phases`
- `ProjectParameters`
- `ClashDetection`
- `LinkedModels`
- `Zones`
- `DesignOptions`
- `ActiveOption`
- `Demolish`
- `Interact`
- `Paint`
- `CurtainGrid`
- `Image`
- `Library`
- `Settings`
- `Keyboard`
- `Interface`
- `CloseViews`
- `Mass`
- `PushPull`
- `CadImport`
- `Plugin`
- `Graph`
- `GlobalParams`

**Methods**

- `pub const ALL: [Icon; 241]`

<a id="cc_app-icons-badge"></a>

### enum `Badge`

```rust
pub enum Badge
```

A small mark in the bottom-right corner of an icon telling what kind
of action it is.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`

**Variants**

- `New`

  Creates something new.

- `Import`

  Brings data in from a file.

- `Export`

  Writes data out to a file.

- `Remove`

  Removes something.


<a id="cc_app-icons-tones"></a>

### struct `Tones`

```rust
pub struct Tones
```

Colors of a two-tone icon and its badge.

**Traits:** `Debug`, `Clone`, `Copy`

**Fields**

- `ink: Color32`
- `tint: Color32`
- `badge: Color32`

  Badge background; the badge glyph uses `badge_glyph`.

- `badge_glyph: Color32`

**Methods**

- `pub fn of(palette: &crate::theme::Palette, badge: Option<Badge>, enabled: bool, selected: bool) -> Tones`

  Theme tones of an icon in a given state; badges take their semantic color.


<a id="cc_app-icons-paint"></a>

### fn `paint`

```rust
pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32)
```

Paint `icon` centered in `rect` (the largest square that fits), in one color.

<a id="cc_app-icons-paint_toned"></a>

### fn `paint_toned`

```rust
pub fn paint_toned(painter: &Painter, rect: Rect, icon: Icon, tones: Tones, badge: Option<Badge>)
```

Paint `icon` in two tones, with an optional badge.

<a id="cc_app-icons-paint_file_toned"></a>

### fn `paint_file_toned`

```rust
pub fn paint_file_toned(painter: &Painter, rect: Rect, path: &Path, tones: Tones) -> bool
```

Paint the SVG file `path` (a plugin's icon) in two tones, as built-in
icons are painted, so one drawn in their style (white strokes, soft
fills at 20%) follows the theme. False when the file cannot be read or
drawn, so the caller paints a fallback.

<a id="mod-cc_app-interact"></a>

## `cc_app::interact`

<sub>`crates/cc_app/src/interact.rs`</sub>

The Interact tool: a click on a placed component runs its default action
(the engine's `component_interact`), so a door swings, a drawer slides or
a light turns on where it stands, in a 2D view or a 3D view, without its
properties being edited. A component's actions are made in its editor
(see `crate::component_env`) and are also buttons in its properties.

**Items:** [`start`](#cc_app-interact-start) · [`actions_of`](#cc_app-interact-actions_of) · [`click`](#cc_app-interact-click) · [`tool`](#cc_app-interact-tool)

<a id="cc_app-interact-start"></a>

### fn `start`

```rust
pub fn start(state: &mut AppState)
```

Start the tool.

<a id="cc_app-interact-actions_of"></a>

### fn `actions_of`

```rust
pub fn actions_of(state: &AppState, id: ElementId) -> Option<usize>
```

How many actions the placed component `id` has (`None`: not a component).

<a id="cc_app-interact-click"></a>

### fn `click`

```rust
pub fn click(state: &mut AppState, picked: Option<ElementId>)
```

A click on `picked` (what was under the pointer): a component with an
action runs its first one; anything else says why nothing happened.

<a id="cc_app-interact-tool"></a>

### fn `tool`

```rust
pub fn tool(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, xf: &Xf, drawing: &Drawing2D)
```

The tool in a 2D view: the component under the pointer that has an
action is lit and takes a hand cursor; a click runs its action.

<a id="mod-cc_app-interior_ui"></a>

## `cc_app::interior_ui`

<sub>`crates/cc_app/src/interior_ui.rs`</sub>

Interior elevations in the app (see `cc_core::interior`): the *Interior
Elevation* tool (View tab), which places a marker with its views in the
space clicked in a floor plan, four directions or a view per wall as the
options bar says; *Interior Elevations* for the selected rooms (their
Modify tab and right-click menu); the marker's properties (its mode, a
checkbox per side or wall, its turn or distances, its labels and arrows,
its room); a view's *Automatic extents* and *Cut surroundings*, and its
crop region resized by its sides in the view (which turns the automatic
extents off); and a double click on a marker's arrow, which opens its view.

**Items:** [`tool`](#cc_app-interior_ui-tool) · [`options`](#cc_app-interior_ui-options) · [`selected_rooms`](#cc_app-interior_ui-selected_rooms) · [`for_selected_rooms`](#cc_app-interior_ui-for_selected_rooms) · [`open_arrow`](#cc_app-interior_ui-open_arrow) · [`props`](#cc_app-interior_ui-props) · [`view_rows`](#cc_app-interior_ui-view_rows) · [`crop_moved`](#cc_app-interior_ui-crop_moved) · [`crop_handles`](#cc_app-interior_ui-crop_handles)

<a id="cc_app-interior_ui-tool"></a>

### fn `tool`

```rust
pub fn tool(resp: &Response, painter: &Painter, state: &mut AppState, level: LevelId, xf: &Xf)
```

The tool in a floor plan: the space under the pointer is shaded with the
marker (and its four arrows in the directions mode); a click places the
marker and its views, and selects it.

<a id="cc_app-interior_ui-options"></a>

### fn `options`

```rust
pub fn options(ui: &mut Ui, state: &mut AppState)
```

The options bar of the tool: four directions or a view per wall, and what to click.

<a id="cc_app-interior_ui-selected_rooms"></a>

### fn `selected_rooms`

```rust
pub fn selected_rooms(state: &AppState) -> Vec<ElementId>
```

The rooms among the selection.

<a id="cc_app-interior_ui-for_selected_rooms"></a>

### fn `for_selected_rooms`

```rust
pub fn for_selected_rooms(state: &mut AppState)
```

Interior elevations of each selected room: a marker at its point with
its four views. The markers made are selected.

<a id="cc_app-interior_ui-open_arrow"></a>

### fn `open_arrow`

```rust
pub fn open_arrow(resp: &Response, state: &mut AppState, xf: &Xf, drawing: &Drawing2D) -> bool
```

A double click on an arrow of a marker opens its view. Returns whether it did.

<a id="cc_app-interior_ui-props"></a>

### fn `props`

```rust
pub fn props(ui: &mut Ui, state: &mut AppState, id: ElementId, m: &InteriorMarker)
```

The properties of a marker: its mode, a checkbox per side or per wall of
its space (at least one stays) with an *Open* button per view, its turn
(directions) or its distance and minimum length (walls), and its room.

<a id="cc_app-interior_ui-view_rows"></a>

### fn `view_rows`

```rust
pub fn view_rows(ui: &mut Ui, state: &mut AppState, id: ViewId)
```

An interior elevation's own rows: *Automatic extents* (off, the view
keeps the crop it has now, which can then be dragged) and, with them,
*Cut surroundings* (the walls, floor and ceiling cut around the space).

<a id="cc_app-interior_ui-crop_moved"></a>

### fn `crop_moved`

```rust
pub fn crop_moved(rect: CropBox, side: usize, to: DVec2) -> CropBox
```

`rect` with side `side` (as `crop_grips` counts them) moved to `to`,
stopping short of the opposite side (a side dragged past it does not
turn the crop inside out).

<a id="cc_app-interior_ui-crop_handles"></a>

### fn `crop_handles`

```rust
pub fn crop_handles(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, xf: &Xf, drawing: &Drawing2D) -> bool
```

The crop region of the active interior elevation under the Select tool:
its outline and a handle on each side, even while its extents are
automatic. Dragging a handle gives the view that crop as its own and
turns the automatic extents off, in one `view_set` (one undo step).
Returns `true` when it took the pointer this frame.

<a id="mod-cc_app-jobs"></a>

## `cc_app::jobs`

<sub>`crates/cc_app/src/jobs.rs`</sub>

Long commands (opening a project, importing IFC, DWG/DXF, SketchUp,
pictures, component files) run on a worker thread over a copy of the
document, while a modal dialog shows what is being read and for how long.
The app keeps drawing the document as it was; when the command ends, its
document comes back to the UI thread, which installs it and reports.
Only one job runs at a time, and while it runs the dialog blocks the
interface and `busy` keeps keyboard shortcuts and dropped files out, so
nothing edits the document the job's copy will replace.

**Items:** [`Base`](#cc_app-jobs-base) · [`Finish`](#cc_app-jobs-finish) · [`Job`](#cc_app-jobs-job) · [`busy`](#cc_app-jobs-busy) · [`start`](#cc_app-jobs-start) · [`poll`](#cc_app-jobs-poll) · [`wait`](#cc_app-jobs-wait) · [`cancel`](#cc_app-jobs-cancel) · [`size_text`](#cc_app-jobs-size_text) · [`elapsed_text`](#cc_app-jobs-elapsed_text) · [`show`](#cc_app-jobs-show)

<a id="cc_app-jobs-base"></a>

### enum `Base`

```rust
pub enum Base
```

What the command runs on.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Fresh`

  A new document (opening a project, importing an IFC model): the
  result replaces the open one, as the finish step decides.

- `Current`

  A copy of the open document, which the result replaces (with its
  undo history and the command's undo step) when the command succeeds.


<a id="cc_app-jobs-finish"></a>

### type alias `Finish`

```rust
pub type Finish = Box<dyn FnOnce(&mut AppState, Result<Value, EngineError>, Option<Document>)>
```

The step that runs on the UI thread when the command ends: the answer,
and for a `Base::Fresh` job that succeeded, the new document.

<a id="cc_app-jobs-job"></a>

### struct `Job`

```rust
pub struct Job
```

A running job.

*Some fields are private.*

<a id="cc_app-jobs-busy"></a>

### fn `busy`

```rust
pub fn busy(state: &AppState) -> bool
```

A job is running, or a plugin command waits for an external program
(see `crate::plugin_job`): shortcuts, dropped files and new jobs wait.

<a id="cc_app-jobs-start"></a>

### fn `start`

```rust
pub fn start(state: &mut AppState, title: String, path: PathBuf, base: Base, run: impl FnOnce(&mut Session) -> Result<Value, EngineError> + Send + 'static, finish: Finish)
```

Run `run` on a worker thread over the document `base` names, showing the
progress dialog titled `title` for `path`; `finish` reports the result.

<a id="cc_app-jobs-poll"></a>

### fn `poll`

```rust
pub fn poll(state: &mut AppState)
```

Install the result of a job that ended; call it once per frame.

<a id="cc_app-jobs-wait"></a>

### fn `wait`

```rust
pub fn wait(state: &mut AppState)
```

Wait for the running job and install its result (at startup, before the
window shows, and in tests).

<a id="cc_app-jobs-cancel"></a>

### fn `cancel`

```rust
pub fn cancel(state: &mut AppState)
```

Stop waiting for the running job: its result is dropped and the document
stays as it was. A command that can stop (`rvt_import`, which kills its
converter) is asked to; the others run to their end on the worker thread.

<a id="cc_app-jobs-size_text"></a>

### fn `size_text`

```rust
pub(crate) fn size_text(bytes: u64) -> String
```

A size in bytes for people (KB, MB, GB with one decimal).

<a id="cc_app-jobs-elapsed_text"></a>

### fn `elapsed_text`

```rust
pub(crate) fn elapsed_text(elapsed: Duration) -> String
```

Elapsed time as minutes and seconds.

<a id="cc_app-jobs-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

The progress dialog of the running job.

<a id="mod-cc_app-key_sequence"></a>

## `cc_app::key_sequence`

<sub>`crates/cc_app/src/key_sequence.rs`</sub>

The keys typed in a view for a command (issue #715): one to three
letters or digits in a row, or Shift with one of them. When the keys of a
command start those of another (`RM` and `RMT`), the shorter one waits
`WAIT` for the next key before it runs.

**Items:** [`MAX_KEYS`](#cc_app-key_sequence-max_keys) · [`WAIT`](#cc_app-key_sequence-wait) · [`SHIFT`](#cc_app-key_sequence-shift) · [`is_typed_keys`](#cc_app-key_sequence-is_typed_keys) · [`normalize`](#cc_app-key_sequence-normalize) · [`shift_key`](#cc_app-key_sequence-shift_key) · [`KeySequence`](#cc_app-key_sequence-keysequence)

<a id="cc_app-key_sequence-max_keys"></a>

### const `MAX_KEYS`

```rust
pub const MAX_KEYS: usize
```

Most keys in a row.

<a id="cc_app-key_sequence-wait"></a>

### const `WAIT`

```rust
pub const WAIT: f64
```

How long, in seconds, keys that start longer ones wait for the next key.

<a id="cc_app-key_sequence-shift"></a>

### const `SHIFT`

```rust
pub const SHIFT: &str
```

Before the key of a shortcut held with Shift.

<a id="cc_app-key_sequence-is_typed_keys"></a>

### fn `is_typed_keys`

```rust
pub fn is_typed_keys(keys: &str) -> bool
```

Whether `keys` is one to three capital letters or digits, or `Shift+`
and one: the shortcuts the user may give.

<a id="cc_app-key_sequence-normalize"></a>

### fn `normalize`

```rust
pub fn normalize(text: &str) -> String
```

Typed text as keys: capital letters and digits, at most three, or
`Shift+` and one; a key typed after `Shift+W` replaces it.

<a id="cc_app-key_sequence-shift_key"></a>

### fn `shift_key`

```rust
pub fn shift_key(event: &egui::Event) -> Option<char>
```

The letter or digit pressed with Shift alone in `event`.

<a id="cc_app-key_sequence-keysequence"></a>

### struct `KeySequence`

```rust
pub struct KeySequence
```

The keys typed so far that may still become a shortcut.

**Traits:** `Debug`, `Clone`, `Default`, `PartialEq`

*Some fields are private.*

**Methods**

- `pub fn clear(&mut self)`
- `pub fn waits(&self, now: f64) -> Option<f64>`

  Seconds until the waiting command runs.

- `pub fn due(&mut self, now: f64) -> Option<UiCommand>`

  The command whose keys waited long enough. One that could not run in
  its time (a text field took the keyboard) is dropped.

- `pub fn push(&mut self, key: char, now: f64, table: &[(String, UiCommand)]) -> Vec<UiCommand>`

  Type `key` at `now` (seconds), with the shortcuts in `table`: the
  commands to run, the waiting one first when `key` does not go on
  from its keys.


<a id="mod-cc_app-level_head_ui"></a>

## `cc_app::level_head_ui`

<sub>`crates/cc_app/src/level_head_ui.rs`</sub>

Levels in elevations and sections on the canvas (issue #453): a level's
head is dragged up or down off its line with an
elbow, so the heads of levels close together do not overlap (dropped
near the line it goes back onto it); the elbow's kink is dragged along
the line; dragged sideways, the head stretches the line's end, and the
ends of the levels aligned with it above and below go along (Shift
drags the one end alone). A right click on a level's line or head opens
its menu: hide it in the view, choose the ends that carry a head and the
level head type, edit the type, or put it back as by default. Every
change is one `level_head_set` (or `level_set` for the type).

**Items:** [`head_at`](#cc_app-level_head_ui-head_at) · [`drag`](#cc_app-level_head_ui-drag) · [`picked`](#cc_app-level_head_ui-picked) · [`menu`](#cc_app-level_head_ui-menu) · [`hidden_levels`](#cc_app-level_head_ui-hidden_levels) · [`show_hidden`](#cc_app-level_head_ui-show_hidden)

<a id="cc_app-level_head_ui-head_at"></a>

### fn `head_at`

```rust
pub fn head_at(drawing: &Drawing2D, w: DVec2, xf: &Xf) -> Option<(LevelId, LevelHeadHandle, bool)>
```

The level head under `w` (the last drawn on top), with its level and
whether `w` is on the kink of its elbow (dragged along the line).

<a id="cc_app-level_head_ui-drag"></a>

### fn `drag`

```rust
pub fn drag(painter: &Painter, xf: &Xf, state: &mut AppState, drawing: &Drawing2D, (view, level, head, kink): (ViewId, LevelId, LevelHeadHandle, bool), start: DVec2, (raw, end): (Option<DVec2>, Option<DVec2>), (stopped, alone): (bool, bool))
```

A head being dragged: its preview while `raw` is under the pointer, and
its new elbow, kink or line end once the drag `stopped` at `end`
(`alone`: Shift, the line's end moves without the aligned ones).

<a id="cc_app-level_head_ui-picked"></a>

### fn `picked`

```rust
pub fn picked(drawing: &Drawing2D, w: DVec2, xf: &Xf) -> Option<LevelId>
```

The level a right click at `w` falls on: on its head or near its line.

<a id="cc_app-level_head_ui-menu"></a>

### fn `menu`

```rust
pub fn menu(resp: &Response, state: &mut AppState)
```

The context menu of the level a right click picked
(`Interaction::level_menu`), on the canvas's response.

<a id="cc_app-level_head_ui-hidden_levels"></a>

### fn `hidden_levels`

```rust
pub fn hidden_levels(state: &AppState, view: ViewId) -> Vec<LevelId>
```

The levels hidden in `view`, for the view's graphics dialog to show again.

<a id="cc_app-level_head_ui-show_hidden"></a>

### fn `show_hidden`

```rust
pub fn show_hidden(state: &mut AppState, view: ViewId)
```

Show the levels hidden in `view` again.

<a id="mod-cc_app-level_mark_ui"></a>

## `cc_app::level_mark_ui`

<sub>`crates/cc_app/src/level_mark_ui.rs`</sub>

Level marks in the app: the tool that places them in plans, elevations
and sections (through `level_mark_create`), their rows in the properties
palette and the rows of their type.

**Items:** [`hosts`](#cc_app-level_mark_ui-hosts) · [`tool`](#cc_app-level_mark_ui-tool) · [`props`](#cc_app-level_mark_ui-props) · [`type_rows`](#cc_app-level_mark_ui-type_rows)

<a id="cc_app-level_mark_ui-hosts"></a>

### fn `hosts`

```rust
pub fn hosts(view: &View) -> bool
```

Whether level marks go in `view`: plans, elevations and sections.

<a id="cc_app-level_mark_ui-tool"></a>

### fn `tool`

```rust
pub fn tool(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, view: &View, type_id: ElementTypeId, xf: &Xf, drawing: &Drawing2D)
```

The Level Mark tool: the levels a mark would write follow the cursor; a
click places one.

<a id="cc_app-level_mark_ui-props"></a>

### fn `props`

```rust
pub fn props(ui: &mut Ui, state: &mut AppState, id: ElementId, mark: &LevelMark)
```

A level mark in the properties palette: its view, the side of its
values, the levels it writes (measured, or set) and whether the raw one shows.

<a id="cc_app-level_mark_ui-type_rows"></a>

### fn `type_rows`

```rust
pub fn type_rows(ui: &mut Ui, state: &mut AppState, tid: ElementTypeId, data: &TypeData)
```

The rows of a level mark type: text size, datum and the suffixes.

<a id="mod-cc_app-library"></a>

## `cc_app::library`

<sub>`crates/cc_app/src/library.rs`</sub>

Component library: browse the component files (`.ccomp`) of the folders
the user adds (such as a copy of the ConstructCraft Components library),
search them, see a component's types, parameters, connectors and plan,
load it into the project, and save the project's components into a
library folder. Listing, loading and saving are engine commands.
The window has a second source, 3D CraftHouse: the open library
published online, listed from its catalog; a component picked there is
downloaded and then loaded like a file of a folder (see
`crate::crafthouse`).
The window is a browser in three columns: filters on the left (the
component kinds, then the folders or the authors), the components as
cards with their 3D thumbnails in the middle, and the details of the one
picked on the right.

**Items:** [`Source`](#cc_app-library-source) · [`Sort`](#cc_app-library-sort) · [`Entry`](#cc_app-library-entry) · [`Library`](#cc_app-library-library) · [`open`](#cc_app-library-open) · [`show`](#cc_app-library-show)

<a id="cc_app-library-source"></a>

### enum `Source`

```rust
pub enum Source
```

Where the window's components come from.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`

**Variants**

- `Folders`

  The folders of the preferences.

- `Online`

  The 3D CraftHouse library, online.

- `PluginCatalog(usize)`

  A Plugin API 3 catalog provider (index into `state.plugins.catalogs`).


<a id="cc_app-library-sort"></a>

### enum `Sort`

```rust
pub enum Sort
```

The order of the cards.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`

**Variants**

- `Name`

  By name, ignoring case.

- `Kind`

  By kind, then by name.


<a id="cc_app-library-entry"></a>

### struct `Entry`

```rust
pub struct Entry
```

A component file found in a library folder (from `component_library_list`)
or listed by the online catalog.

**Traits:** `Debug`, `Clone`, `Default`

**Fields**

- `path: PathBuf`

  The file; online, its path in the catalog.

- `component: String`
- `kind: String`
- `author: String`

  Who made it (online only).

- `types: Vec<(String, String)>`
- `parameters: Vec<String>`
- `connectors: Vec<String>`
- `thumbnail: Option<PathBuf>`

  The picture the online catalog gives for it, as a path under the
  library (checked by `crate::crafthouse::parse_catalog`); `None`
  for a folder's component.


<a id="cc_app-library-library"></a>

### struct `Library`

```rust
pub struct Library
```

State of the open library window.

**Traits:** `Debug`, `Clone`, `Default`

**Fields**

- `source: Source`
- `entries: Vec<Entry>`
- `errors: usize`

  Files that could not be read.

- `search: String`
- `kind: Option<String>`

  Only this kind (by its `Debug` name), or all.

- `folder: Option<PathBuf>`

  Only the components under this library folder (My Folders), or all.

- `author: Option<String>`

  Only the components of this author (3D CraftHouse), or all.

- `sort: Sort`
- `selected: Option<PathBuf>`
- `catalog_category: Option<String>`

  Active category filter for a plugin catalog source.

- `catalog_color: Option<String>`

  Active color filter for a plugin catalog source.

- `catalog_max_w: String`

  Optional max dimension filters (in project units) for a plugin catalog source.

- `catalog_max_d: String`
- `catalog_max_h: String`
- `catalog_selected: Option<String>`

  Selected item id for a plugin catalog source.

- `outlines: Vec<Vec<DVec2>>`

  Plan outlines of the selected component (for its thumbnail).

- `saving: bool`

  The row that saves a project component into a library folder is shown.

- `save_component: Option<String>`

  The project component to save into the library, and the folder.

- `save_folder: Option<PathBuf>`

*Some fields are private.*

<a id="cc_app-library-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

Open the library window, reading the folders.

<a id="cc_app-library-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="mod-cc_app-line_styles_dialog"></a>

## `cc_app::line_styles_dialog`

<sub>`crates/cc_app/src/line_styles_dialog.rs`</sub>

The Line Styles dialog (*Annotate → Line Styles*): the built-in line
styles, read only, and the project's own, whose name, weight, color and
dash pattern are edited in place; *New* adds one and *Delete* removes
the selected one (what uses it moves to the thin style). Every change
runs a `line_style_*` command; OK keeps them, Cancel undoes them all
(`dialog::session`, through `crate::graphics_dialog::Edits`).

**Items:** [`LineStylesDialog`](#cc_app-line_styles_dialog-linestylesdialog) · [`open`](#cc_app-line_styles_dialog-open) · [`show`](#cc_app-line_styles_dialog-show)

<a id="cc_app-line_styles_dialog-linestylesdialog"></a>

### struct `LineStylesDialog`

```rust
pub struct LineStylesDialog
```

The open Line Styles dialog.

*Some fields are private.*

**Methods**

- `pub fn edits_finish(self, state: &mut AppState, keep: bool)`

  Close the dialog's edits: keep them (OK) or undo them (Cancel).


<a id="cc_app-line_styles_dialog-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

<a id="cc_app-line_styles_dialog-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="mod-cc_app-links_ui"></a>

## `cc_app::links_ui`

<sub>`crates/cc_app/src/links_ui.rs`</sub>

Linked models in the application: the Linked Models dialog
(*Insert → Coordination*): the project's links with their file and
whether it was read, where each is placed (offset and rotation), and
whether it is shown and halftone; links added from a file, removed, and
read again. Every change goes through the engine's commands; OK keeps
the dialog's changes, Cancel undoes them.

**Items:** [`LinksDialog`](#cc_app-links_ui-linksdialog) · [`open`](#cc_app-links_ui-open) · [`show`](#cc_app-links_ui-show) · [`add`](#cc_app-links_ui-add)

<a id="cc_app-links_ui-linksdialog"></a>

### struct `LinksDialog`

```rust
pub struct LinksDialog
```

The open Linked Models dialog.

*Some fields are private.*

<a id="cc_app-links_ui-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

<a id="cc_app-links_ui-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="cc_app-links_ui-add"></a>

### fn `add`

```rust
pub fn add(state: &mut AppState)
```

Pick a file and link it.

<a id="mod-cc_app-live_link"></a>

## `cc_app::live_link`

<sub>`crates/cc_app/src/live_link.rs`</sub>

The app's end of the live link (`cc_engine::live`): while the
preference is on, the app listens for `ccad mcp` (an AI agent's MCP
server) and runs the commands it sends in the open project, between
frames, so the user sees each change as it is made. The agent can also
read what the user sees (`context`: the active view, the selection).
Edits wait for a quiet moment: they are refused, with the reason, while a
dialog whose Cancel undoes its edits is open, a component is being edited,
a macro is being recorded or a long task runs. A `macro_run` (a whole job)
waits in line instead, the oldest first, for as long as its `wait` says,
and is dropped if its client goes or another project is opened meanwhile
(`Queue`). Commands that replace the
project (new, open, import) are refused while it has unsaved changes.

**Items:** [`Link`](#cc_app-live_link-link) · [`answer`](#cc_app-live_link-answer) · [`context`](#cc_app-live_link-context)

<a id="cc_app-live_link-link"></a>

### struct `Link`

```rust
pub struct Link
```

The listening side, kept by the app across documents.

**Traits:** `Default`

*Some fields are private.*

**Methods**

- `pub fn follow(&mut self, ctx: &egui::Context, on: bool)`

  Listen while `on` (the preference), stop otherwise.

- `pub fn poll(&mut self, ctx: &egui::Context, state: &mut AppState)`

  Answer the requests waiting; the number of agents connected goes to
  `state.live_clients` for the status bar.


<a id="cc_app-live_link-answer"></a>

### fn `answer`

```rust
pub fn answer(state: &mut AppState, method: &str, params: Value) -> Result<Value, EngineError>
```

The answer to one request.

<a id="cc_app-live_link-context"></a>

### fn `context`

```rust
pub fn context(state: &AppState) -> Value
```

What the user sees: the project, the active view and level, the
selection and the last change.

<a id="mod-cc_app-lps_cabling_ui"></a>

## `cc_app::lps_cabling_ui`

<sub>`crates/cc_app/src/lps_cabling_ui.rs`</sub>

Lightning protection and structured cabling in the app: the tools that
place air terminals, earth electrodes, racks and data outlets (their
built-in types made on first use by `device_type_create`), the earth
ring around the walls, the coverage check (`lps_check`) and the cabling
per rack (`cabling_list`). Every change is an engine command.

**Items:** [`device_tool`](#cc_app-lps_cabling_ui-device_tool) · [`earth_ring`](#cc_app-lps_cabling_ui-earth_ring) · [`show`](#cc_app-lps_cabling_ui-show) · [`meters_text`](#cc_app-lps_cabling_ui-meters_text)

<a id="cc_app-lps_cabling_ui-device_tool"></a>

### fn `device_tool`

```rust
pub fn device_tool(state: &mut AppState, device: DeviceKind)
```

Start placing devices of `device`: its type (made when the project has
none) in the component tool, in the services plan that shows it.

<a id="cc_app-lps_cabling_ui-earth_ring"></a>

### fn `earth_ring`

```rust
pub fn earth_ring(state: &mut AppState)
```

An earth ring around the walls of the active level (or the lowest).

<a id="cc_app-lps_cabling_ui-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="cc_app-lps_cabling_ui-meters_text"></a>

### fn `meters_text`

```rust
pub fn meters_text(v: &Value, decimals: usize) -> String
```

A length in meters from a command's output: `12,5 m` in metric projects
(as always), feet and inches in imperial ones.

<a id="mod-cc_app-macro_ui"></a>

## `cc_app::macro_ui`

<sub>`crates/cc_app/src/macro_ui.rs`</sub>

The macro editor: a panel under the views (like the graph editor, and
never at the same time) where a macro is written, checked and run step
by step, so each step's change is seen in the views above.
The text is read by `cc_engine::script::parse_lines` when it changes (the
gutter's markers) and checked by `script::check` a moment after the last
keystroke; stepping goes through one `script::Stepper`, whose steps follow
the text as long as the steps that ran are unchanged. Each step is one
undo step of the model, as when a macro runs.

**Items:** [`editor_id`](#cc_app-macro_ui-editor_id) · [`MacroEditor`](#cc_app-macro_ui-macroeditor) · [`toggle`](#cc_app-macro_ui-toggle) · [`Action`](#cc_app-macro_ui-action) · [`act`](#cc_app-macro_ui-act) · [`insert_step`](#cc_app-macro_ui-insert_step) · [`open_path`](#cc_app-macro_ui-open_path) · [`keys`](#cc_app-macro_ui-keys) · [`show`](#cc_app-macro_ui-show) · [`dialog`](#cc_app-macro_ui-dialog)

<a id="cc_app-macro_ui-editor_id"></a>

### fn `editor_id`

```rust
pub fn editor_id() -> egui::Id
```

The text field's id (its focus decides where Ctrl+Z goes).

<a id="cc_app-macro_ui-macroeditor"></a>

### struct `MacroEditor`

```rust
pub struct MacroEditor
```

The macro editor's state (`AppState::macro_editor`).

**Traits:** `Default`

**Fields**

- `open: bool`
- `text: String`
- `path: Option<PathBuf>`
- `dirty: bool`

  Changed since it was opened or saved.

- `hovered: bool`

  Whether the pointer is over the panel: its keys go to the macro.

- `single_undo: bool`

  Run to End makes one undo step.


*Some fields are private.*

**Methods**

- `pub fn position(&self) -> usize`

  How many steps have run.

- `pub fn total(&self) -> usize`

  How many steps the text has.

- `pub fn reset_run(&mut self)`

  Forget the run (another project was opened): the text stays.


<a id="cc_app-macro_ui-toggle"></a>

### fn `toggle`

```rust
pub fn toggle(state: &mut AppState)
```

Open or close the panel; opening it hides the graph editor (which keeps its graph).

<a id="cc_app-macro_ui-action"></a>

### enum `Action`

```rust
pub enum Action
```

What a stepping button does.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Step`
- `StepBack`
- `RunToCursor`
- `RunToEnd`
- `Restart`

<a id="cc_app-macro_ui-act"></a>

### fn `act`

```rust
pub fn act(state: &mut AppState, action: Action)
```

Do a stepping action, unless it is unavailable (then say why in the Result pane).

<a id="cc_app-macro_ui-insert_step"></a>

### fn `insert_step`

```rust
pub fn insert_step(state: &mut AppState, command: &str, args: Value, now: f64)
```

Insert a step as a new line after the cursor's line (the command
palette's *Insert* in the editor's mode).

<a id="cc_app-macro_ui-open_path"></a>

### fn `open_path`

```rust
pub fn open_path(state: &mut AppState, path: PathBuf)
```

Open the macro at `path` in the editor.

<a id="cc_app-macro_ui-keys"></a>

### fn `keys`

```rust
pub fn keys(ctx: &egui::Context, state: &mut AppState, save_key: bool, save_as_key: bool) -> bool
```

The editor's keys, while the pointer is over the panel or its text has
focus; returns whether it took Save (Ctrl+S, Ctrl+Shift+S).

<a id="cc_app-macro_ui-show"></a>

### fn `show`

```rust
pub fn show(ui: &mut Ui, state: &mut AppState)
```

The panel: toolbar, editor, and the Result and Problems panes.

<a id="cc_app-macro_ui-dialog"></a>

### fn `dialog`

```rust
pub fn dialog(ctx: &egui::Context, state: &mut AppState)
```

The editor's confirmations: discarding unsaved changes, starting over
without undoing steps that cannot be undone.

<a id="mod-cc_app-material_browser"></a>

## `cc_app::material_browser`

<sub>`crates/cc_app/src/material_browser.rs`</sub>

Material browser: the project's materials in a searchable list and the
selected one's identity, graphics, appearance and physical properties
in tabs. Edits are undoable and the dialog's Cancel reverts them all.

**Items:** [`Tab`](#cc_app-material_browser-tab) · [`Browser`](#cc_app-material_browser-browser) · [`show`](#cc_app-material_browser-show) · [`KEYS`](#cc_app-material_browser-keys)

<a id="cc_app-material_browser-tab"></a>

### enum `Tab`

```rust
pub enum Tab
```

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`

**Variants**

- `Identity`
- `Graphics`
- `Appearance`
- `Physical`

<a id="cc_app-material_browser-browser"></a>

### struct `Browser`

```rust
pub struct Browser
```

Browser state kept between frames.

**Traits:** `Debug`, `Clone`, `Default`

**Fields**

- `selected: Option<String>`
- `tab: Tab`
- `search: String`
- `name_edit: Option<String>`

  Name being typed, committed on Enter or when the field loses focus.

- `error: Option<String>`

<a id="cc_app-material_browser-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="cc_app-material_browser-keys"></a>

### const `KEYS`

```rust
pub const KEYS: [&str; 12]
```

Keys used at runtime (checked by the i18n tests).

<a id="mod-cc_app-material_library_dialog"></a>

## `cc_app::material_library_dialog`

<sub>`crates/cc_app/src/material_library_dialog.rs`</sub>

Material Libraries (*Libraries…* in the Material Browser): the built-in
libraries of materials by region or standard, filtered by region, and
the selected one's materials with their main values. *Load* copies the
materials checked (or all of them) into the project, *Import file…*
reads a library file and *Export materials…* writes the project's
materials as one, for another project or another user. Every change is a
`material_library_*` command; OK keeps them, Cancel undoes them all
(through `crate::graphics_dialog::Edits`), as the Pipe Catalog does.

**Items:** [`MaterialLibraryDialog`](#cc_app-material_library_dialog-materiallibrarydialog) · [`open`](#cc_app-material_library_dialog-open) · [`show`](#cc_app-material_library_dialog-show)

<a id="cc_app-material_library_dialog-materiallibrarydialog"></a>

### struct `MaterialLibraryDialog`

```rust
pub struct MaterialLibraryDialog
```

The open Material Libraries dialog.

**Fields**

- `selected: Option<String>`
- `picked: BTreeSet<String>`

  The materials checked for *Load*, by name.


*Some fields are private.*

<a id="cc_app-material_library_dialog-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

Open the Material Libraries dialog.

<a id="cc_app-material_library_dialog-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="mod-cc_app-mcp_bridge"></a>

## `cc_app::mcp_bridge`

<sub>`crates/cc_app/src/mcp_bridge.rs`</sub>

`constructcraft mcp` (or `--mcp`): MCP clients pointed at the app instead of `ccad` get the
MCP server of the `ccad` next to it, on the same standard input and output, instead of a
window that never answers (issue #265).

**Items:** [`mcp_args`](#cc_app-mcp_bridge-mcp_args) · [`run`](#cc_app-mcp_bridge-run)

<a id="cc_app-mcp_bridge-mcp_args"></a>

### fn `mcp_args`

```rust
pub fn mcp_args(args: &[String]) -> Option<Vec<String>>
```

The `ccad` arguments for the app's arguments, when they ask for the MCP server.

<a id="cc_app-mcp_bridge-run"></a>

### fn `run`

```rust
pub fn run(args: Vec<String>) -> i32
```

Runs `ccad mcp` with the app's standard streams and returns its exit code.

<a id="mod-cc_app-measurements_dialog"></a>

## `cc_app::measurements_dialog`

<sub>`crates/cc_app/src/measurements_dialog.rs`</sub>

The project's Measurements & Quantities dialog (*Manage → Project →
Measurements & Quantities*): how quantities are derived across the
project, starting with a Room Finishes page. Every change runs
`finish_measurement_set` inside one undoable dialog session; OK keeps
the edits and Cancel undoes them all.

**Items:** [`MeasurementsDialog`](#cc_app-measurements_dialog-measurementsdialog) · [`open`](#cc_app-measurements_dialog-open) · [`show`](#cc_app-measurements_dialog-show)

<a id="cc_app-measurements_dialog-measurementsdialog"></a>

### struct `MeasurementsDialog`

```rust
pub struct MeasurementsDialog
```

The open Measurements & Quantities dialog.

**Traits:** `Default`

*Some fields are private.*

<a id="cc_app-measurements_dialog-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

Open the Measurements & Quantities dialog (as a new, undoable dialog session).

<a id="cc_app-measurements_dialog-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

Show the Measurements & Quantities dialog if it is open.

<a id="mod-cc_app-member_host_ui"></a>

## `cc_app::member_host_ui`

<sub>`crates/cc_app/src/member_host_ui.rs`</sub>

Rows shared by the properties of member hosts (steel buildings,
trusses): the member counts and *Reset Members*, and length rows that
report when an edit ends.

**Items:** [`finished`](#cc_app-member_host_ui-finished) · [`length`](#cc_app-member_host_ui-length) · [`member_rows`](#cc_app-member_host_ui-member_rows)

<a id="cc_app-member_host_ui-finished"></a>

### fn `finished`

```rust
pub(crate) fn finished(r: &egui::Response) -> bool
```

Whether a drag or a typed value ended.

<a id="cc_app-member_host_ui-length"></a>

### fn `length`

```rust
pub(crate) fn length(ui: &mut Ui, label: &str, v: &mut f64, range: RangeInclusive<f64>) -> bool
```

A length row; true when the edit ended.

<a id="cc_app-member_host_ui-member_rows"></a>

### fn `member_rows`

```rust
pub(crate) fn member_rows(ui: &mut Ui, host: &dyn MemberHost) -> bool
```

The members and detached counts and *Reset Members* (enabled when a
role is detached); true when it was clicked: the caller clears the
host's detached roles in its own edit.

<a id="mod-cc_app-modify"></a>

## `cc_app::modify`

<sub>`crates/cc_app/src/modify.rs`</sub>

Transform tools on the selection: move, copy, rotate, mirror (picking a
line or drawing the axis) and linear array. Each works in plan views,
previews the result as a ghost of the selection's linework and applies
in one undo step.

**Items:** [`ModifyOptions`](#cc_app-modify-modifyoptions) · [`start`](#cc_app-modify-start) · [`start_pick`](#cc_app-modify-start_pick) · [`paint_ghost`](#cc_app-modify-paint_ghost) · [`handle`](#cc_app-modify-handle) · [`apply_base_target`](#cc_app-modify-apply_base_target) · [`apply_rotation`](#cc_app-modify-apply_rotation) · [`axis_of`](#cc_app-modify-axis_of) · [`apply_mirror`](#cc_app-modify-apply_mirror) · [`align_line`](#cc_app-modify-align_line) · [`align_pick`](#cc_app-modify-align_pick) · [`ALIGN_REFERENCE`](#cc_app-modify-align_reference) · [`align_command`](#cc_app-modify-align_command) · [`join_tool`](#cc_app-modify-join_tool) · [`start_attach`](#cc_app-modify-start_attach) · [`attach_target`](#cc_app-modify-attach_target) · [`attach_tool`](#cc_app-modify-attach_tool) · [`attach_pick`](#cc_app-modify-attach_pick) · [`attach_to`](#cc_app-modify-attach_to) · [`detach_tops`](#cc_app-modify-detach_tops) · [`flip_walls`](#cc_app-modify-flip_walls) · [`join_pick`](#cc_app-modify-join_pick) · [`is_roof`](#cc_app-modify-is_roof) · [`joined_roofs`](#cc_app-modify-joined_roofs) · [`roof_join_hint`](#cc_app-modify-roof_join_hint) · [`start_roof_join`](#cc_app-modify-start_roof_join) · [`roof_join_pick`](#cc_app-modify-roof_join_pick) · [`roof_join_escape`](#cc_app-modify-roof_join_escape) · [`roof_join_tool`](#cc_app-modify-roof_join_tool) · [`unjoin_roofs`](#cc_app-modify-unjoin_roofs) · [`set_pinned`](#cc_app-modify-set_pinned)

<a id="cc_app-modify-modifyoptions"></a>

### struct `ModifyOptions`

```rust
pub struct ModifyOptions
```

Options of the transform tools, kept between uses.

**Traits:** `Debug`, `Clone`, `Default`

**Fields**

- `multiple: bool`

  Copy keeps placing copies from the same base point.

- `rotate_copy: bool`

  Rotate and mirror make a copy instead of moving.

- `mirror_copy: bool`
- `count: u32`

  Number of items in an array, including the original.

- `angle: f64`

  Angle typed in the options bar, degrees.

- `offset: f64`

  Offset distance, meters.

- `point_elevation: f64`

  Elevation of the next terrain point a sketch places, meters above
  the level (kept from one sketch to the next).

- `pad_elevation: f64`

  Elevation of the next building pad sketched, meters above the level.

- `wall_face: Option<cc_core::LocationLine>`

  The face of the walls a sketch's *From Walls* follows (`None`: the
  outside finish faces, the inside ones for ceilings).


<a id="cc_app-modify-start"></a>

### fn `start`

```rust
pub fn start(state: &mut AppState, tool: Tool)
```

Start a transform tool on the current selection; without one, explain.

<a id="cc_app-modify-start_pick"></a>

### fn `start_pick`

```rust
pub fn start_pick(state: &mut AppState, tool: Tool)
```

Start a pick tool (trim, split, offset, align): it acts on clicked elements.

<a id="cc_app-modify-paint_ghost"></a>

### fn `paint_ghost`

```rust
pub(crate) fn paint_ghost(painter: &Painter, xf: &Xf, drawing: &Drawing2D, ids: &BTreeSet<ElementId>, t: &PlanTransform)
```

<a id="cc_app-modify-handle"></a>

### fn `handle`

```rust
pub fn handle(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, level: LevelId, xf: &Xf, drawing: &Drawing2D, tool: &Tool)
```

<a id="cc_app-modify-apply_base_target"></a>

### fn `apply_base_target`

```rust
pub(crate) fn apply_base_target(state: &mut AppState, tool: &Tool, targets: &BTreeSet<ElementId>, delta: DVec2)
```

Move, copy or array the targets by `delta` (the target point less the
base point), as plans and the 3D view pick them.

<a id="cc_app-modify-apply_rotation"></a>

### fn `apply_rotation`

```rust
pub fn apply_rotation(state: &mut AppState, targets: &BTreeSet<ElementId>, center: DVec2, angle: f64)
```

Rotate (or copy rotated) by `angle` radians about `center`, and finish.

<a id="cc_app-modify-axis_of"></a>

### fn `axis_of`

```rust
pub(crate) fn axis_of(state: &AppState, id: ElementId) -> Option<(DVec2, DVec2)>
```

The line of a model element usable as a mirror axis (walls, grids, beams).

<a id="cc_app-modify-apply_mirror"></a>

### fn `apply_mirror`

```rust
pub(crate) fn apply_mirror(state: &mut AppState, targets: &BTreeSet<ElementId>, a: DVec2, b: DVec2)
```

Mirror (or copy mirrored) across the line through `a` and `b`, and finish.

<a id="cc_app-modify-align_line"></a>

### fn `align_line`

```rust
pub(crate) fn align_line(state: &AppState, id: ElementId, at: DVec2, onto: Option<&Path>) -> Option<AlignLine>
```

What Align uses of element `id` picked at `at` in plan, as the engine
does: the side, the line or the center nearest to the pick; of the
element that moves `onto` a reference, only what can go onto it.

<a id="cc_app-modify-align_pick"></a>

### fn `align_pick`

```rust
pub(crate) fn align_pick(state: &AppState, drawing: &Drawing2D, at: DVec2, tol: f64, (but, onto): (Option<ElementId>, Option<&Path>)) -> Option<(ElementId, AlignLine)>
```

The element a click at `at` takes for Align, leaving out the reference
`but`, and what it takes of it: the nearest side, line or center, also
the center of an object no line or fill of which is under the pointer;
once the reference's line `onto` is picked, only what can go onto it.
Among what lies about as near, the one a click selects first.

<a id="cc_app-modify-align_reference"></a>

### const `ALIGN_REFERENCE`

```rust
pub(crate) const ALIGN_REFERENCE: egui::Color32
```

The color of Align's reference line.

<a id="cc_app-modify-align_command"></a>

### fn `align_command`

```rust
pub(crate) fn align_command(id: ElementId, pick: DVec2, reference: ElementId, reference_pick: DVec2, view: Option<cc_core::ViewId>) -> cmd::ElementAlign
```

Align `id` (picked at `pick`) onto `reference` (picked at
`reference_pick`): plan points, or points of `view` (an elevation or a section).

<a id="cc_app-modify-join_tool"></a>

### fn `join_tool`

```rust
pub fn join_tool(resp: &Response, painter: &Painter, state: &mut AppState, xf: &Xf, drawing: &Drawing2D, unjoin: bool)
```

Join or unjoin geometry: the first pick stays, and each further pick is
joined with it (or unjoined from it) until Esc.

<a id="cc_app-modify-start_attach"></a>

### fn `start_attach`

```rust
pub fn start_attach(state: &mut AppState)
```

Attach Top: the selected walls wait for a click on the roof, ceiling or
floor their tops attach to.

<a id="cc_app-modify-attach_target"></a>

### fn `attach_target`

```rust
pub fn attach_target(state: &AppState, id: ElementId) -> bool
```

Whether `id` is something a wall's top attaches to.

<a id="cc_app-modify-attach_tool"></a>

### fn `attach_tool`

```rust
pub fn attach_tool(resp: &Response, painter: &Painter, state: &mut AppState, xf: &Xf, drawing: &Drawing2D)
```

The Attach Top tool: the roof, ceiling or floor under the pointer is
highlighted, and a click attaches the walls' tops to it.

<a id="cc_app-modify-attach_pick"></a>

### fn `attach_pick`

```rust
pub(crate) fn attach_pick(state: &mut AppState, picked: Option<ElementId>)
```

A click of the Attach Top tool in a 3D view on `picked`: a roof, ceiling
or floor takes the walls' tops; anything else repeats the hint.

<a id="cc_app-modify-attach_to"></a>

### fn `attach_to`

```rust
pub(crate) fn attach_to(state: &mut AppState, target: ElementId)
```

Attach the walls the tool holds to `target`, then go back to selecting them.

<a id="cc_app-modify-detach_tops"></a>

### fn `detach_tops`

```rust
pub fn detach_tops(state: &mut AppState)
```

Detach Top: the selected walls keep their own tops again.

<a id="cc_app-modify-flip_walls"></a>

### fn `flip_walls`

```rust
pub fn flip_walls(state: &mut AppState)
```

Flip Walls: swap the exterior and interior sides of the selected walls
(`wall_flip`, one undo step); an error goes to the status bar.

<a id="cc_app-modify-join_pick"></a>

### fn `join_pick`

```rust
pub(crate) fn join_pick(state: &mut AppState, hovered: Option<ElementId>, unjoin: bool)
```

A click of the join tool on `hovered` (a joinable element or nothing):
the first pick stays, each further one is joined with it (or unjoined).

<a id="cc_app-modify-is_roof"></a>

### fn `is_roof`

```rust
pub fn is_roof(state: &AppState, id: ElementId) -> bool
```

Whether `id` is a roof (the only elements Join Roof picks).

<a id="cc_app-modify-joined_roofs"></a>

### fn `joined_roofs`

```rust
pub fn joined_roofs(state: &AppState) -> Vec<ElementId>
```

The selected roofs joined to another (what Unjoin Roof acts on).

<a id="cc_app-modify-roof_join_hint"></a>

### fn `roof_join_hint`

```rust
pub fn roof_join_hint(state: &AppState) -> &'static str
```

The prompt of Join Roof: the wing first, then the roof it meets.

<a id="cc_app-modify-start_roof_join"></a>

### fn `start_roof_join`

```rust
pub fn start_roof_join(state: &mut AppState)
```

Join Roof: one roof selected is taken as the wing, and the tool goes
straight to the roof it meets.

<a id="cc_app-modify-roof_join_pick"></a>

### fn `roof_join_pick`

```rust
pub(crate) fn roof_join_pick(state: &mut AppState, hovered: Option<ElementId>)
```

A click of Join Roof on `hovered` (a roof, or nothing): the first pick
is the wing, the second the roof it meets, and they are joined; the tool
then waits for the next wing.

<a id="cc_app-modify-roof_join_escape"></a>

### fn `roof_join_escape`

```rust
pub fn roof_join_escape(state: &mut AppState) -> bool
```

Esc in Join Roof steps back from the second pick to the first; returns
whether it did (otherwise Esc leaves the tool).

<a id="cc_app-modify-roof_join_tool"></a>

### fn `roof_join_tool`

```rust
pub fn roof_join_tool(resp: &Response, painter: &Painter, state: &mut AppState, xf: &Xf, drawing: &Drawing2D)
```

The Join Roof tool in a 2D view: the roof under the pointer is
highlighted (with the wing picked), and clicks pick roofs.

<a id="cc_app-modify-unjoin_roofs"></a>

### fn `unjoin_roofs`

```rust
pub fn unjoin_roofs(state: &mut AppState)
```

Unjoin Roof: the selected roofs are unjoined from the roofs they were
joined to, in one undo step.

<a id="cc_app-modify-set_pinned"></a>

### fn `set_pinned`

```rust
pub fn set_pinned(state: &mut AppState, pinned: bool)
```

Pin or unpin the selection (one undo step).

<a id="mod-cc_app-modify3d"></a>

## `cc_app::modify3d`

<sub>`crates/cc_app/src/modify3d.rs`</sub>

The modify tools in the 3D view: move, copy, array, rotate and mirror
the selection, align and join geometry. Points are picked on a
horizontal working plane (the level of the elements changed, then the
height of the first point picked) or snapped to model points near the
pointer on screen: corners of solids, column and component insertion
points, wall ends and grid crossings. Every result is a plan transform
run through the same engine commands as in plans, so elements keep their
levels: a level 2 column can be moved or aligned onto a ground-floor one.

**Items:** [`PickCache`](#cc_app-modify3d-pickcache) · [`works_in_3d`](#cc_app-modify3d-works_in_3d) · [`active_3d`](#cc_app-modify3d-active_3d) · [`Frame`](#cc_app-modify3d-frame) · [`PlaneXf`](#cc_app-modify3d-planexf) · [`clip_to`](#cc_app-modify3d-clip_to) · [`ray_plane_z`](#cc_app-modify3d-ray_plane_z) · [`nearest_on_screen`](#cc_app-modify3d-nearest_on_screen) · [`snap_points`](#cc_app-modify3d-snap_points) · [`ortho`](#cc_app-modify3d-ortho) · [`pick_element`](#cc_app-modify3d-pick_element) · [`handle`](#cc_app-modify3d-handle)

<a id="cc_app-modify3d-pickcache"></a>

### struct `PickCache`

```rust
pub struct PickCache
```

Cached pick data of one 3D view.

**Traits:** `Default`

*Some fields are private.*

<a id="cc_app-modify3d-works_in_3d"></a>

### fn `works_in_3d`

```rust
pub fn works_in_3d(tool: &Tool) -> bool
```

Whether `tool` works in the 3D view (it then takes the clicks there).

<a id="cc_app-modify3d-active_3d"></a>

### fn `active_3d`

```rust
pub fn active_3d(state: &AppState) -> bool
```

Whether the active view is a 3D view.

<a id="cc_app-modify3d-frame"></a>

### struct `Frame`

```rust
pub struct Frame
```

The camera of a 3D view as drawn in `rect`.

**Traits:** `Debug`, `Clone`, `Copy`

**Fields**

- `rect: Rect`
- `camera: CameraState`

*Some fields are private.*

**Methods**

- `pub fn new(rect: Rect, camera: CameraState) -> Self`
- `pub fn ray(&self, pos: Pos2) -> Ray`

  The ray through a screen position.

- `pub fn screen(&self, p: DVec3) -> Option<Pos2>`

  Where a world point shows on screen; `None` behind the eye.

- `pub fn segment(&self, a: DVec3, b: DVec3) -> Option<(Pos2, Pos2)>`

  The part of the segment `a`–`b` in front of the camera's near plane,
  on screen: an end behind it moves to where the segment crosses it
  (`None` when the whole segment is behind), so a line passing by the
  eye is not flung across the screen.

- `pub fn ppm_at(&self, p: DVec3) -> f64`

  Screen points per meter at world point `p` (across the line of sight),
  to turn distances on screen into meters there.


<a id="cc_app-modify3d-planexf"></a>

### struct `PlaneXf`

```rust
pub struct PlaneXf
```

A horizontal plane of a 3D view seen as a plan, at height `z`, so that
the previews of the plan tools draw on it (see `PlanScreen`); distances
on screen are measured as they show near the pointer.

**Traits:** `Debug`, `Clone`, `Copy`, `PlanScreen`

**Fields**

- `frame: Frame`
- `z: f64`
- `ppm: f64`

  Screen points per meter near the pointer.


**Methods**

- `pub fn new(frame: Frame, z: f64, at: DVec3) -> Self`

  The plane at height `z`, scaled as it shows at `at`.


<a id="cc_app-modify3d-clip_to"></a>

### fn `clip_to`

```rust
pub fn clip_to(rect: Rect, a: Pos2, b: Pos2) -> Option<(Pos2, Pos2)>
```

The part of the screen segment `a`–`b` inside `rect` (`None` when it
misses it), so that a long dashed line is dashed only where it shows.

<a id="cc_app-modify3d-ray_plane_z"></a>

### fn `ray_plane_z`

```rust
pub fn ray_plane_z(ray: Ray, z: f64) -> Option<DVec3>
```

Where `ray` meets the horizontal plane at height `z` (in front of its origin).

<a id="cc_app-modify3d-nearest_on_screen"></a>

### fn `nearest_on_screen`

```rust
pub fn nearest_on_screen(frame: &Frame, points: impl IntoIterator<Item = DVec3>, cursor: Pos2, radius: f32) -> Option<DVec3>
```

The point that shows nearest to `cursor`, within `radius` points; of
points showing (about) as near, the one closest to the eye.

<a id="cc_app-modify3d-snap_points"></a>

### fn `snap_points`

```rust
pub fn snap_points(project: &Project, geom: &ModelGeometry, shown: &mut dyn FnMut(ElementId) -> bool) -> Vec<DVec3>
```

Model points to snap to: corners of the solids shown, the insertion
points of columns and components and the ends of walls, at the bottom
and top of each.

<a id="cc_app-modify3d-ortho"></a>

### fn `ortho`

```rust
pub fn ortho(a: DVec2, p: DVec2) -> DVec2
```

Keep the plan offset from `a` to `p` along its main axis (Shift).

<a id="cc_app-modify3d-pick_element"></a>

### fn `pick_element`

```rust
pub(crate) fn pick_element(state: &AppState, view_id: ViewId, ray: Ray) -> Option<(ElementId, DVec3)>
```

The element under `ray` among those the view shows, and the point hit.

<a id="cc_app-modify3d-handle"></a>

### fn `handle`

```rust
pub fn handle(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, view_id: ViewId, frame: Frame)
```

Run the active tool in a 3D view (after the scene is painted).

<a id="mod-cc_app-new_component_dialog"></a>

## `cc_app::new_component_dialog`

<sub>`crates/cc_app/src/new_component_dialog.rs`</sub>

The New Component dialog: a name and the kind the component is, picked
from a list that shows the parameters each kind starts with (a generic
component starts with none: they are the user's to add). Create makes
the component through `component_create` and opens it in the component
environment, where it is shaped; cancelling the environment removes it.

**Items:** [`NewComponent`](#cc_app-new_component_dialog-newcomponent) · [`kinds`](#cc_app-new_component_dialog-kinds) · [`open`](#cc_app-new_component_dialog-open) · [`show`](#cc_app-new_component_dialog-show) · [`create`](#cc_app-new_component_dialog-create) · [`place`](#cc_app-new_component_dialog-place)

<a id="cc_app-new_component_dialog-newcomponent"></a>

### struct `NewComponent`

```rust
pub struct NewComponent
```

The dialog's state: the name typed and the kind picked.

**Traits:** `Debug`, `Clone`

**Fields**

- `name: String`
- `kind: ComponentKind`

<a id="cc_app-new_component_dialog-kinds"></a>

### fn `kinds`

```rust
pub(crate) fn kinds() -> Vec<ComponentKind>
```

The kinds a new component may be: title blocks and detail components
are 2D and made in their own places.

<a id="cc_app-new_component_dialog-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

Open the dialog (kept as it is when already open).

<a id="cc_app-new_component_dialog-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="cc_app-new_component_dialog-create"></a>

### fn `create`

```rust
pub fn create(state: &mut AppState, name: &str, kind: ComponentKind)
```

Create the component of `kind` and open it in the component environment.
*Cancel Editing* there removes it, and *Finish* picks the tool that
places it.

<a id="cc_app-new_component_dialog-place"></a>

### fn `place`

```rust
pub fn place(state: &mut AppState, type_id: ElementTypeId)
```

Pick the tool that places the component type `type_id`: doors and
windows go in walls.

<a id="mod-cc_app-new_project_dialog"></a>

## `cc_app::new_project_dialog`

<sub>`crates/cc_app/src/new_project_dialog.rs`</sub>

The New Project dialog: the template a new project starts from, metric
or imperial, picked on one of two cards, or one of the user's template
files, listed under them (see `crate::project_template_ui`). Create goes on to
`actions::guarded`, so the question about unsaved changes comes after
the choice, and cancelling either leaves the open project as it is.

**Items:** [`open`](#cc_app-new_project_dialog-open) · [`show`](#cc_app-new_project_dialog-show)

<a id="cc_app-new_project_dialog-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

Open the dialog with the template picked last (kept when it is already open).

<a id="cc_app-new_project_dialog-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="mod-cc_app-nudge"></a>

## `cc_app::nudge`

<sub>`crates/cc_app/src/nudge.rs`</sub>

The arrow keys in 2D views: each press moves what is selected a little
way along the screen, ten times as far with Shift. How far follows the
zoom, in round steps of about a point on screen.

**Items:** [`canvas`](#cc_app-nudge-canvas) · [`sheet`](#cc_app-nudge-sheet)

<a id="cc_app-nudge-canvas"></a>

### fn `canvas`

```rust
pub fn canvas(ui: &Ui, state: &mut AppState, view: &View, xf: &Xf, drawing: &Drawing2D)
```

Nudge the selection of 2D view `view`, its drawing shown through `xf`:
the elements selected, else the section mark or callout.

<a id="cc_app-nudge-sheet"></a>

### fn `sheet`

```rust
pub fn sheet(ui: &Ui, state: &mut AppState, sheet: ViewId, scale: f64)
```

Nudge the selected viewport of sheet `sheet`, shown at `scale` points
per paper millimeter.

<a id="mod-cc_app-obj_ui"></a>

## `cc_app::obj_ui`

<sub>`crates/cc_app/src/obj_ui.rs`</sub>

Import OBJ and glTF (*Insert → Import OBJ…*, *Import glTF…*): after the
file is picked, a dialog asks what the format does not say (for OBJ the
units and which axis is up; for both one element or one per object),
then `obj_import` or `gltf_import` runs as a background job.

**Items:** [`ObjOptions`](#cc_app-obj_ui-objoptions) · [`import_obj`](#cc_app-obj_ui-import_obj) · [`import_gltf`](#cc_app-obj_ui-import_gltf) · [`show`](#cc_app-obj_ui-show)

<a id="cc_app-obj_ui-objoptions"></a>

### struct `ObjOptions`

```rust
pub struct ObjOptions
```

The choices of the import dialog, kept for the next import.

**Traits:** `Debug`, `Clone`, `Copy`, `Default`

**Fields**

- `units: ObjUnits`
- `z_up: bool`
- `merge: bool`

<a id="cc_app-obj_ui-import_obj"></a>

### fn `import_obj`

```rust
pub fn import_obj(state: &mut AppState)
```

Pick an .obj file and open the options dialog for it.

<a id="cc_app-obj_ui-import_gltf"></a>

### fn `import_gltf`

```rust
pub fn import_gltf(state: &mut AppState)
```

Pick a .glb or .gltf file and open the options dialog for it.

<a id="cc_app-obj_ui-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

The options dialog of a picked file; OK starts the import.

<a id="mod-cc_app-opening_handles"></a>

## `cc_app::opening_handles`

<sub>`crates/cc_app/src/opening_handles.rs`</sub>

The handles of a selected wall opening (issue #627). A wall opening is a
hole with no body of its own: in plans, elevations, sections and 3D views
the one selected alone shows its outline and handles. Its jambs change
its width (the other jamb stays), its sill and head (not in plans) its
sill and height, and a drag inside it (or on its middle handle) moves it
along its wall (and up or down, but in plans). Every drag snaps to the
wall's ends and the edges of its other openings, else to round values,
shows temporary dimensions to its neighbours, and ends in one
`wall_opening_set` (one undo step), the command the palette uses.

**Items:** [`Part`](#cc_app-opening_handles-part) · [`Held`](#cc_app-opening_handles-held) · [`Hole`](#cc_app-opening_handles-hole) · [`dragged`](#cc_app-opening_handles-dragged) · [`command`](#cc_app-opening_handles-command) · [`canvas`](#cc_app-opening_handles-canvas) · [`grab_3d`](#cc_app-opening_handles-grab_3d) · [`paint_3d`](#cc_app-opening_handles-paint_3d)

<a id="cc_app-opening_handles-part"></a>

### enum `Part`

```rust
pub enum Part
```

What a drag holds.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `StartJamb`

  The jamb toward the wall's start.

- `EndJamb`

  The jamb toward the wall's end.

- `Sill`
- `Head`
- `Body`

  The whole opening.


<a id="cc_app-opening_handles-held"></a>

### struct `Held`

```rust
pub struct Held
```

A drag of a handle under way: the opening, the part, the view and where
it was grabbed, wall-local `(u, z)`.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `id: ElementId`
- `part: Part`
- `view: ViewId`

*Some fields are private.*

<a id="cc_app-opening_handles-hole"></a>

### struct `Hole`

```rust
pub struct Hole
```

The wall opening selected alone, as built: its wall, its hole and the
other openings of the wall.

**Traits:** `Debug`, `Clone`

**Fields**

- `id: ElementId`
- `g: WallGeom`
- `u: (f64, f64)`
- `z: (f64, f64)`
- `sill: f64`

  Its sill above its wall's base, as stored.


*Some fields are private.*

**Methods**

- `pub fn selected(state: &AppState, view: ViewId) -> Option<Hole>`

  The wall opening selected alone in `view` (none when pinned or in a wall the view does not build).


<a id="cc_app-opening_handles-dragged"></a>

### fn `dragged`

```rust
pub fn dragged(hole: &Hole, part: Part, grab: (f64, f64), to: (f64, f64), r: f64, step: f64) -> (f64, f64, f64, f64)
```

The opening's hole after dragging `part` from `grab` to `to` (wall-local
`(u, z)`): `(u0, u1, z0, z1)`, snapped (`r` and `step` in meters) and kept
inside the wall and the sizes the opening may have.

<a id="cc_app-opening_handles-command"></a>

### fn `command`

```rust
pub fn command(hole: &Hole, (u0, u1, z0, z1): (f64, f64, f64, f64)) -> Option<WallOpeningSet>
```

The command a drag ending at `(u0, u1, z0, z1)` runs: only what changed; none when nothing did.

<a id="cc_app-opening_handles-canvas"></a>

### fn `canvas`

```rust
pub fn canvas(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, view: ViewId, xf: &Xf, drawing: &Drawing2D) -> bool
```

The handles of the wall opening selected alone in 2D view `view` with
the Select tool: drawn, hovered and dragged. Returns `true` when it took
the pointer (a drag of one under way or starting).

<a id="cc_app-opening_handles-grab_3d"></a>

### fn `grab_3d`

```rust
pub fn grab_3d(ui: &Ui, resp: &Response, state: &mut AppState, view: ViewId, frame: Frame) -> bool
```

Before a 3D view's navigation, with the Select tool: whether the
handles of the wall opening selected alone hold the pointer (a drag of
one under way, or starting now on a handle or inside the hole), so the
view neither orbits nor picks.

<a id="cc_app-opening_handles-paint_3d"></a>

### fn `paint_3d`

```rust
pub fn paint_3d(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, view: ViewId, frame: Frame)
```

Over a 3D view's image, with the Select tool: the outline and handles of
the wall opening selected alone, and the drag under way (see `grab_3d`).

<a id="mod-cc_app-opening_place"></a>

## `cc_app::opening_place`

<sub>`crates/cc_app/src/opening_place.rs`</sub>

Placing a door or window on a wall in a plan or a 3D view (see
`crate::place3d`): where its center goes along the wall, from the
cursor, a snap of its center or one of its edges to an imported drawing
or the underlay (issue #251), or a distance typed from either end of the
wall (issue #250), and the temporary dimensions from its edges to both
ends (issue #713).

**Items:** [`Part`](#cc_app-opening_place-part) · [`Snapped`](#cc_app-opening_place-snapped) · [`Placement`](#cc_app-opening_place-placement) · [`center_range`](#cc_app-opening_place-center_range) · [`face_ends`](#cc_app-opening_place-face_ends) · [`side_of`](#cc_app-opening_place-side_of) · [`place`](#cc_app-opening_place-place) · [`paint_dimensions`](#cc_app-opening_place-paint_dimensions)

<a id="cc_app-opening_place-part"></a>

### enum `Part`

```rust
pub enum Part
```

Which part of the opening a snap lines up.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Center`
- `StartEdge`

  The edge toward the wall's start.

- `EndEdge`

  The edge toward the wall's end.


<a id="cc_app-opening_place-snapped"></a>

### struct `Snapped`

```rust
pub struct Snapped
```

A feature of a drawing the opening was lined up with: the point snapped
to and the part of the opening on it.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `point: DVec2`
- `part: Part`

<a id="cc_app-opening_place-placement"></a>

### struct `Placement`

```rust
pub struct Placement
```

Where the opening goes: its center along the wall, or why it cannot.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `offset: f64`

  Center along the wall (wall-local `u`).

- `snapped: Option<Snapped>`
- `outside: bool`

  The typed distance places it past an end of the wall.


<a id="cc_app-opening_place-center_range"></a>

### fn `center_range`

```rust
pub fn center_range(g: &WallGeom, width: f64) -> Option<(f64, f64)>
```

The range of centers an opening `width` wide may take on `g`, or `None`
when the wall is too short for it.

<a id="cc_app-opening_place-face_ends"></a>

### fn `face_ends`

```rust
pub fn face_ends(g: &WallGeom, side: f64) -> (f64, f64)
```

Where the face of `g` on side `side` (1 left, -1 right) starts and ends
along the wall, after its joins: at a corner the inner face starts past
the centerline's end and the outer one before it (issue #733).

<a id="cc_app-opening_place-side_of"></a>

### fn `side_of`

```rust
pub fn side_of(v: f64) -> f64
```

The side of the wall the cursor at wall-local `v` is on: 1 left, -1 right.

<a id="cc_app-opening_place-place"></a>

### fn `place`

```rust
pub fn place(g: &WallGeom, width: f64, (u, v): (f64, f64), features: &CadSnap, r: f64, typed: &TypedInput) -> Option<Placement>
```

The center of an opening `width` wide on `g` for the cursor at wall-local
`(u, v)`: a typed distance first (the first field from the start of the
face the cursor is beside to the opening's near edge, the second, after
Tab, from its other edge to the end of that face; the active one wins when
both are typed), else a snap of its center or an edge to `features` within `r`,
else the cursor; always kept inside the wall. `None` when the wall is too short.

<a id="cc_app-opening_place-paint_dimensions"></a>

### fn `paint_dimensions`

```rust
pub fn paint_dimensions(painter: &Painter, xf: &impl PlanScreen, g: &WallGeom, (u0, u1): (f64, f64), side: f64, typed: &TypedInput)
```

Draw the temporary dimensions from the edges of the opening, from `u0` to
`u1` along the wall, to the ends of its face on side `side` (1 left, -1
right), beside that face, with the typed values in place of the measures being typed.

<a id="mod-cc_app-paint"></a>

## `cc_app::paint`

<sub>`crates/cc_app/src/paint.rs`</sub>

Painting `Drawing2D`s with egui.

**Items:** [`HIGHLIGHT`](#cc_app-paint-highlight) · [`PREVIEW`](#cc_app-paint-preview) · [`Xf`](#cc_app-paint-xf) · [`PlanScreen`](#cc_app-paint-planscreen) · [`stroke_for`](#cc_app-paint-stroke_for) · [`fill_polygon`](#cc_app-paint-fill_polygon) · [`PaintOptions`](#cc_app-paint-paintoptions) · [`Budget`](#cc_app-paint-budget) · [`frame_left`](#cc_app-paint-frame_left) · [`frame_use`](#cc_app-paint-frame_use) · [`Gate`](#cc_app-paint-gate) · [`Drawn`](#cc_app-paint-drawn) · [`DashRun`](#cc_app-paint-dashrun) · [`paint_drawing`](#cc_app-paint-paint_drawing) · [`prim_shapes`](#cc_app-paint-prim_shapes) · [`text_culled`](#cc_app-paint-text_culled) · [`image_texture`](#cc_app-paint-image_texture) · [`paint_text`](#cc_app-paint-paint_text)

<a id="cc_app-paint-highlight"></a>

### const `HIGHLIGHT`

```rust
pub const HIGHLIGHT: Color32
```

Highlight on the drawing paper, white in both themes.

<a id="cc_app-paint-preview"></a>

### const `PREVIEW`

```rust
pub const PREVIEW: Color32
```

<a id="cc_app-paint-xf"></a>

### struct `Xf`

```rust
pub struct Xf
```

Maps drawing coordinates to the screen.

**Traits:** `Clone`, `Copy`, `PlanScreen`

**Fields**

- `screen: Pos2`

  Screen position of `origin`.

- `origin: DVec2`
- `scale: f64`

  Screen points per drawing unit.

- `turn: DVec2`

  How the drawing is turned on screen, a unit vector (cos, sin):
  `DVec2::X` upright (a turned view, see `cc_views::view_turn`).


**Methods**

- `pub fn to_screen(self, p: DVec2) -> Pos2`
- `pub fn to_world(self, s: Pos2) -> DVec2`
- `pub fn unturn(self, v: DVec2) -> DVec2`

  A screen direction (y up) as a drawing direction.

- `pub fn angle(self) -> f64`

  The turn as an angle, radians counter-clockwise (texts add it).

- `pub fn upright(self) -> bool`

  Whether the drawing shows upright.


<a id="cc_app-paint-planscreen"></a>

### trait `PlanScreen`

```rust
pub trait PlanScreen
```

Where plan points show on screen, for the previews tools draw: a 2D
view's `Xf`, or a horizontal plane of a 3D view
(`crate::modify3d::PlaneXf`), where points behind the eye show nowhere.

**Implemented by (3):** [`cc_app::modify3d::PlaneXf`](cc_app.md#cc_app-modify3d-planexf), [`cc_app::paint::Xf`](cc_app.md#cc_app-paint-xf), `cc_app::paint::&T`

**Required and provided items**

- `fn screen(&self, p: DVec2) -> Option<Pos2>`

  The screen position of plan point `p`, `None` where it does not show.

- `fn ppm(&self) -> f64`

  Screen points per meter (in a 3D view, near the pointer).

- `fn line(&self, a: DVec2, b: DVec2) -> Option<(Pos2, Pos2)>`

  The segment from `a` to `b` on screen: the part of it that shows.


<a id="cc_app-paint-stroke_for"></a>

### fn `stroke_for`

```rust
pub fn stroke_for(style: LineStyle, highlighted: bool) -> Stroke
```

<a id="cc_app-paint-fill_polygon"></a>

### fn `fill_polygon`

```rust
pub fn fill_polygon(painter: &Painter, pts: Vec<Pos2>, color: Color32)
```

<a id="cc_app-paint-paintoptions"></a>

### struct `PaintOptions`

```rust
pub struct PaintOptions<'a>
```

**Fields**

- `highlight: &'a BTreeSet<ElementId>`
- `px_per_mm: f64`

  Screen pixels per paper millimeter, for text.

- `mono: Option<Color32>`

  Draw everything in a single color (ghost previews).

- `only: Option<&'a BTreeSet<ElementId>>`

  Only elements in this set (ghost previews).


<a id="cc_app-paint-budget"></a>

### struct `Budget`

```rust
pub(crate) struct Budget
```

The vertices a drawing still may add, and the pixels its tiny lines took.

**Fields**

- `used: usize`
- `refused: bool`

  Whether anything was refused for want of room.


*Some fields are private.*

**Methods**

- `pub(crate) fn with_left(left: usize) -> Self`

  A budget of `left` vertices.


<a id="cc_app-paint-frame_left"></a>

### fn `frame_left`

```rust
pub(crate) fn frame_left(ctx: &egui::Context) -> usize
```

The vertices the drawings painted so far in this frame left.

<a id="cc_app-paint-frame_use"></a>

### fn `frame_use`

```rust
pub(crate) fn frame_use(ctx: &egui::Context, n: usize)
```

Count `n` vertices as used in this frame.

<a id="cc_app-paint-gate"></a>

### enum `Gate`

```rust
pub(crate) enum Gate<'a>
```

How a primitive is let in: by the budget (painting, or building a
cached drawing), or as an earlier build decided (redrawing part of one).

**Variants**

- `Budget(&'a mut Budget)`
- `Decided(bool)`

<a id="cc_app-paint-drawn"></a>

### enum `Drawn`

```rust
pub(crate) enum Drawn
```

What a primitive draws.

**Variants**

- `Nothing`

  Nothing: out of view, too small, left out or out of budget.

- `Shapes`

  The shapes added to the output.

- `Text { at: Pos2, px: f32 }`

  Its text, at this screen point and size (laid out by the caller).


<a id="cc_app-paint-dashrun"></a>

### struct `DashRun`

```rust
pub(crate) struct DashRun
```

How far along a run of lines that continue one another (each starting
where the one before ended, in the same style and pen: the chords of an
arc) each line starts, so the dashes run on along the whole curve
instead of starting again at every chord, as exports draw them.

**Traits:** `Default`

*Some fields are private.*

**Methods**

- `pub(crate) fn before(d: &Drawing2D, i: usize) -> Self`

  The run as it stands before primitive `i` of `d`.

- `pub(crate) fn next(&mut self, prim: &Prim) -> f64`

  How far along its run `prim` starts, model units (0 for what is not a line).


<a id="cc_app-paint-paint_drawing"></a>

### fn `paint_drawing`

```rust
pub fn paint_drawing(painter: &Painter, d: &Drawing2D, xf: &Xf, opts: &PaintOptions)
```

<a id="cc_app-paint-prim_shapes"></a>

### fn `prim_shapes`

```rust
pub(crate) fn prim_shapes(ctx: &egui::Context, d: &Drawing2D, (prim, along): (&Prim, f64), xf: &Xf, opts: &PaintOptions, clip: egui::Rect, gate: &mut Gate, out: &mut Vec<Shape>) -> Drawn
```

The shapes of one primitive of `d` on screen (into `out`), unless it lies
outside `clip`, is left out by `opts` or `gate` refuses it. A line comes
with how far along its run it starts (`DashRun`). Texts are left to the
caller.

<a id="cc_app-paint-text_culled"></a>

### fn `text_culled`

```rust
pub(crate) fn text_culled(text: &str, px: f32, at: Pos2, clip: egui::Rect) -> bool
```

Whether a text of `px` points at `at` is too small to read or too far
outside `clip` to reach into it.

<a id="cc_app-paint-image_texture"></a>

### fn `image_texture`

```rust
pub(crate) fn image_texture(ctx: &egui::Context, image: &std::sync::Arc<RasterImage>, faded: bool) -> Option<egui::TextureHandle>
```

The texture of `image`, decoded the first time it is shown; `None` when
it cannot be decoded.

<a id="cc_app-paint-paint_text"></a>

### fn `paint_text`

```rust
pub(crate) fn paint_text(painter: &Painter, pos: Pos2, text: &str, px: f32, (anchor, angle): (cc_views::Anchor, f32), (color, font): (Option<[u8; 3]>, Option<&cc_core::TextFont>))
```

Paint `text` at `pos`, `px` points high, rotated by `angle` (radians,
counter-clockwise on the drawing), in its own `color` (`None`: the ink)
and `font` (`None`: the interface's).

<a id="mod-cc_app-paint_cache"></a>

## `cc_app::paint_cache`

<sub>`crates/cc_app/src/paint_cache.rs`</sub>

Painted drawings kept between frames.
A large drawing (an imported DXF holds 100 000 primitives) is slow to
turn into shapes and tessellate, and a 2D view repaints on every pointer
move. `PaintCache` keeps each view's drawing tessellated at the view's
zoom, in screen points relative to where it was built: a frame only
moves the meshes by the pan since. It is built again when the drawing
(its shared allocation), the zoom, the text scale or the pixel density
changes, when the view pans past the area it was built for (the drawing
is built for the view and a view's size around it, or all of it when it
fits there), or when the frame's vertex budget changes what fits. A
change of selection redraws only the chunks holding the elements whose
highlight changed. Texts are laid out every frame (egui keeps the
layouts), since their glyphs live in a font atlas that may be rebuilt.

**Items:** [`PaintCache`](#cc_app-paint_cache-paintcache)

<a id="cc_app-paint_cache-paintcache"></a>

### struct `PaintCache`

```rust
pub struct PaintCache
```

Painted drawings by view.

**Traits:** `Default`

*Some fields are private.*

**Methods**

- `pub fn paint<T: 'static>(&mut self, painter: &Painter, view: ViewId, owner: &Rc<T>, d: &Drawing2D, xf: Xf, highlight: &BTreeSet<ElementId>, px_per_mm: f64) -> Xf`

  Paint `d`, the drawing of `view` belonging to `owner`, with `xf` and
  the selection `highlight` (texts at `px_per_mm`). Returns the
  transform it was painted with: `xf` moved by less than a pixel, so
  the cached meshes stay on whole pixels; what is drawn over the
  drawing should use it.


<a id="mod-cc_app-paint_ui"></a>

## `cc_app::paint_ui`

<sub>`crates/cc_app/src/paint_ui.rs`</sub>

The Paint and Remove Paint tools: click a face of an element in a 3D view
to paint it with the material chosen in the options bar (`paint`), or to
take its paint off (`paint_remove`).

**Items:** [`start`](#cc_app-paint_ui-start) · [`options_bar`](#cc_app-paint_ui-options_bar) · [`pick`](#cc_app-paint_ui-pick)

<a id="cc_app-paint_ui-start"></a>

### fn `start`

```rust
pub fn start(state: &mut AppState, remove: bool)
```

Start painting (or removing paint): the material defaults to the last
one used, else the project's first.

<a id="cc_app-paint_ui-options_bar"></a>

### fn `options_bar`

```rust
pub fn options_bar(ui: &mut Ui, state: &mut AppState, remove: bool)
```

The options bar: the material to paint with, and what to do.

<a id="cc_app-paint_ui-pick"></a>

### fn `pick`

```rust
pub fn pick(state: &mut AppState, view: ViewId, remove: bool, picked: Option<ElementId>, ray: cc_geom::Ray)
```

A click in 3D view `view` with the tool: `picked` is the element under
the pointer, `ray` the pointer's ray.

<a id="mod-cc_app-palette"></a>

## `cc_app::palette`

<sub>`crates/cc_app/src/palette.rs`</sub>

Command palette (Ctrl+Shift+P): search every interface command, the
project's views and the engine's command catalog by name, description
or shortcut, and run the chosen one. Engine commands open a small form
with their JSON arguments, the same ones scripts and the MCP server use.

**Items:** [`Palette`](#cc_app-palette-palette) · [`fold`](#cc_app-palette-fold) · [`open_insert`](#cc_app-palette-open_insert) · [`toggle`](#cc_app-palette-toggle) · [`show`](#cc_app-palette-show) · [`execute`](#cc_app-palette-execute)

<a id="cc_app-palette-palette"></a>

### struct `Palette`

```rust
pub struct Palette
```

The open palette.

**Traits:** `Default`

*Some fields are private.*

**Methods**

- `pub fn new(session: &cc_engine::Session) -> Palette`

  The palette over the session's commands (built-in and plugins').


<a id="cc_app-palette-fold"></a>

### fn `fold`

```rust
pub(crate) fn fold(text: &str) -> String
```

Lowercase without accents, so "niveis" finds "Níveis".

<a id="cc_app-palette-open_insert"></a>

### fn `open_insert`

```rust
pub fn open_insert(state: &mut AppState)
```

Open the palette to insert a command as a step of the macro editor's macro.

<a id="cc_app-palette-toggle"></a>

### fn `toggle`

```rust
pub fn toggle(state: &mut AppState)
```

Open or close the palette.

<a id="cc_app-palette-show"></a>

### fn `show`

```rust
pub fn show(ctx: &egui::Context, state: &mut AppState)
```

<a id="cc_app-palette-execute"></a>

### fn `execute`

```rust
pub(crate) fn execute(state: &mut AppState, name: &str, args: serde_json::Value) -> (Result<serde_json::Value, String>, Vec<String>)
```

Run the engine command `name` with `args` through the session (one undo
step; a plugin command's edits squashed into one, and undone when it
fails): its result or error message, and what a plugin printed meanwhile.
A plugin command that waits for an external program goes on behind
`crate::plugin_job`'s dialog.

<a id="mod-cc_app-parameters_dialog"></a>

## `cc_app::parameters_dialog`

<sub>`crates/cc_app/src/parameters_dialog.rs`</sub>

The Project Parameters dialog: the fields the project adds to the
elements of some categories (or to their types), shared with other
projects through a file. Every change goes through the engine's
commands; OK keeps the dialog's changes, Cancel undoes them. Values are
edited in the properties (see `crate::properties`).

**Items:** [`ParametersDialog`](#cc_app-parameters_dialog-parametersdialog) · [`open`](#cc_app-parameters_dialog-open) · [`kind_label`](#cc_app-parameters_dialog-kind_label) · [`show`](#cc_app-parameters_dialog-show) · [`Owner`](#cc_app-parameters_dialog-owner) · [`value_rows`](#cc_app-parameters_dialog-value_rows)

<a id="cc_app-parameters_dialog-parametersdialog"></a>

### struct `ParametersDialog`

```rust
pub struct ParametersDialog
```

The open Project Parameters dialog.

*Some fields are private.*

**Methods**

- `pub fn set_new_kind(&mut self, kind: ParamType)`

  The kind a new parameter takes.


<a id="cc_app-parameters_dialog-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

<a id="cc_app-parameters_dialog-kind_label"></a>

### fn `kind_label`

```rust
pub fn kind_label(kind: ParamType) -> String
```

The name of a kind of value, translated.

<a id="cc_app-parameters_dialog-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="cc_app-parameters_dialog-owner"></a>

### enum `Owner`

```rust
pub enum Owner
```

Whose project parameter values a property grid edits.

**Traits:** `Debug`, `Clone`, `Copy`

**Variants**

- `Element(cc_core::ElementId)`
- `Type(cc_core::ElementTypeId)`

<a id="cc_app-parameters_dialog-value_rows"></a>

### fn `value_rows`

```rust
pub fn value_rows(ui: &mut Ui, state: &mut AppState, owner: Owner, category: Category)
```

The project parameters of an element (or a type, see `Owner`) of
`category`, one section per group (those of no group under
*Parameters*), each value edited as its kind says. A value not set
shows the kind's default and is set when changed.

<a id="mod-cc_app-phases_dialog"></a>

## `cc_app::phases_dialog`

<sub>`crates/cc_app/src/phases_dialog.rs`</sub>

Construction phases in the application: the Phases dialog (phases,
phase filters and the graphics of each status), the phase rows of view
and element properties, and the Demolish tool. Every change goes through
the engine's commands; OK keeps the dialog's changes, Cancel undoes them.

**Items:** [`PhasesDialog`](#cc_app-phases_dialog-phasesdialog) · [`open`](#cc_app-phases_dialog-open) · [`show`](#cc_app-phases_dialog-show) · [`view_section`](#cc_app-phases_dialog-view_section) · [`element_rows`](#cc_app-phases_dialog-element_rows) · [`demolishable`](#cc_app-phases_dialog-demolishable) · [`demolish`](#cc_app-phases_dialog-demolish) · [`start_demolish`](#cc_app-phases_dialog-start_demolish) · [`demolish_tool`](#cc_app-phases_dialog-demolish_tool)

<a id="cc_app-phases_dialog-phasesdialog"></a>

### struct `PhasesDialog`

```rust
pub struct PhasesDialog
```

The open Phases dialog.

*Some fields are private.*

<a id="cc_app-phases_dialog-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

<a id="cc_app-phases_dialog-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="cc_app-phases_dialog-view_section"></a>

### fn `view_section`

```rust
pub fn view_section(ui: &mut Ui, state: &mut AppState, view: ViewId)
```

The Phasing section of a view's properties (plans, elevations, sections,
3D views and schedules).

<a id="cc_app-phases_dialog-element_rows"></a>

### fn `element_rows`

```rust
pub fn element_rows(ui: &mut Ui, state: &mut AppState, el: &Element)
```

The phases an element is built and demolished in.

<a id="cc_app-phases_dialog-demolishable"></a>

### fn `demolishable`

```rust
pub fn demolishable(state: &AppState, view: ViewId, ids: impl IntoIterator<Item = ElementId>) -> Vec<ElementId>
```

The elements of `ids` standing in the view's phase (existing or new
there), which the view can demolish.

<a id="cc_app-phases_dialog-demolish"></a>

### fn `demolish`

```rust
pub fn demolish(state: &mut AppState, view: ViewId, ids: &[ElementId]) -> bool
```

Demolish `ids` in the view's phase; returns whether it was done.

<a id="cc_app-phases_dialog-start_demolish"></a>

### fn `start_demolish`

```rust
pub fn start_demolish(state: &mut AppState)
```

Starting the Demolish command: a selection standing in the active view's
phase is demolished at once; otherwise the tool waits for clicks or a window.

<a id="cc_app-phases_dialog-demolish_tool"></a>

### fn `demolish_tool`

```rust
pub fn demolish_tool(resp: &egui::Response, painter: &egui::Painter, state: &mut AppState, view: &cc_core::View, xf: &crate::paint::Xf, drawing: &cc_views::Drawing2D)
```

Click elements, or drag a window around them (left to right: inside it;
right to left: touching it), to demolish them in the active view's phase.

<a id="mod-cc_app-pipe_catalog_dialog"></a>

## `cc_app::pipe_catalog_dialog`

<sub>`crates/cc_app/src/pipe_catalog_dialog.rs`</sub>

The Pipe Catalog (*Systems → Plumbing → Pipe Catalog*, also *Manage →
Pipe Catalog*): the project's pipe series and the built-in ones, filtered
by region and use; the selected series' sizes (outside diameter, wall,
inside diameter) and the fittings sold for it. *Load series* copies a
built-in series in, *Create types* makes pipe types of the sizes
checked, *Import file…* and *Export…* read and write series files and
*Delete* removes a project series (its types become free). Every change
is a `pipe_*` command; OK keeps them, Cancel undoes them all
(`dialog::session`, through `crate::graphics_dialog::Edits`).
Also here: the pipe tool's type list grouped by series
(`grouped_types`) and the fittings a new pipe makes, named in the status
bar (`report_fittings`).

**Items:** [`Selection`](#cc_app-pipe_catalog_dialog-selection) · [`PipeCatalogDialog`](#cc_app-pipe_catalog_dialog-pipecatalogdialog) · [`open`](#cc_app-pipe_catalog_dialog-open) · [`open_on`](#cc_app-pipe_catalog_dialog-open_on) · [`show`](#cc_app-pipe_catalog_dialog-show) · [`grouped_types`](#cc_app-pipe_catalog_dialog-grouped_types) · [`fittings_message`](#cc_app-pipe_catalog_dialog-fittings_message) · [`report_fittings`](#cc_app-pipe_catalog_dialog-report_fittings)

<a id="cc_app-pipe_catalog_dialog-selection"></a>

### enum `Selection`

```rust
pub enum Selection
```

A series in the list: one of the project's or a built-in one not yet loaded.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`

**Variants**

- `Project(PipeSeriesId)`
- `BuiltIn(String)`

<a id="cc_app-pipe_catalog_dialog-pipecatalogdialog"></a>

### struct `PipeCatalogDialog`

```rust
pub struct PipeCatalogDialog
```

The open Pipe Catalog.

**Fields**

- `selected: Option<Selection>`
- `picked: BTreeSet<String>`

  The size labels checked for *Create types*.

- `transition: (String, String)`

  The transition being added: the other series' code and the adapter's name.


*Some fields are private.*

<a id="cc_app-pipe_catalog_dialog-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

Open the Pipe Catalog (on series `select`, when given).

<a id="cc_app-pipe_catalog_dialog-open_on"></a>

### fn `open_on`

```rust
pub fn open_on(state: &mut AppState, select: Option<Selection>)
```

Open the Pipe Catalog with `select` selected.

<a id="cc_app-pipe_catalog_dialog-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="cc_app-pipe_catalog_dialog-grouped_types"></a>

### fn `grouped_types`

```rust
pub fn grouped_types(project: &Project, types: Vec<TypeItem>) -> Vec<TypeGroup>
```

The pipe types of `types` grouped by their series, in the series' order
(by name), each group headed by the series' name; free types last, with
no heading.

<a id="cc_app-pipe_catalog_dialog-fittings_message"></a>

### fn `fittings_message`

```rust
pub fn fittings_message(state: &mut AppState, id: ElementId) -> Option<(String, bool)>
```

What the status bar says of the fittings at the ends of pipe `id`: the
catalog ones by name, and the first one the series does not sell with
the reason (None when the pipe meets no catalog fitting).

<a id="cc_app-pipe_catalog_dialog-report_fittings"></a>

### fn `report_fittings`

```rust
pub fn report_fittings(state: &mut AppState, id: ElementId)
```

Name in the status bar the fittings pipe `id` meets (a missing one first, as a warning).

<a id="mod-cc_app-place3d"></a>

## `cc_app::place3d`

<sub>`crates/cc_app/src/place3d.rs`</sub>

Placing and drawing in the 3D view (issue #544): the ghost of a door,
window or niche follows the pointer and snaps into the wall under it,
with the temporary dimensions from its center to the wall's ends and the
typed distances of the plan tool, its center or edges lining up with
those of the wall's other openings (a dashed guide shows which); off any
wall that takes it, the ghost
stands greyed where the pointer is, and a click places nothing. Walls are
drawn point after point on the plane of the work level, snapped as in
plans, with their ghost and temporary dimension. Both are made through
the same engine commands as in plans.

**Items:** [`works_in_3d`](#cc_app-place3d-works_in_3d) · [`Cache`](#cc_app-place3d-cache) · [`handle`](#cc_app-place3d-handle) · [`Aim`](#cc_app-place3d-aim) · [`InWall`](#cc_app-place3d-inwall) · [`Guide`](#cc_app-place3d-guide) · [`opening_lines`](#cc_app-place3d-opening_lines) · [`lined_up`](#cc_app-place3d-lined_up) · [`aim`](#cc_app-place3d-aim) · [`click_hosted`](#cc_app-place3d-click_hosted) · [`ghost_edges`](#cc_app-place3d-ghost_edges) · [`wall_pick`](#cc_app-place3d-wall_pick) · [`wall_click`](#cc_app-place3d-wall_click)

<a id="cc_app-place3d-works_in_3d"></a>

### fn `works_in_3d`

```rust
pub fn works_in_3d(tool: &Tool) -> bool
```

Whether `tool` places or draws in the 3D view (it then takes the clicks there).

<a id="cc_app-place3d-cache"></a>

### struct `Cache`

```rust
pub struct Cache
```

The ghost of one 3D view, kept while what it was built for stays.

**Traits:** `Default`

*Some fields are private.*

<a id="cc_app-place3d-handle"></a>

### fn `handle`

```rust
pub fn handle(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, view_id: ViewId, frame: Frame)
```

Run the active tool in a 3D view (after the scene is painted).

<a id="cc_app-place3d-aim"></a>

### enum `Aim`

```rust
pub(crate) enum Aim
```

Where the ghost of a door, window or niche goes for the pointer.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Variants**

- `Wall(InWall)`

  Into the wall under the pointer.

- `Free { at: DVec3, why: &'static str }`

  Off any wall that takes it: standing at `at` (on what is under the
  pointer, else on the work plane), facing the eye. A click places
  nothing and says why (`why`, a message key).


<a id="cc_app-place3d-inwall"></a>

### struct `InWall`

```rust
pub(crate) struct InWall
```

An opening aimed into a wall.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `host: ElementId`
- `placement: Placement`
- `side: f64`

  The face the pointer is on (1 the wall's left, -1 its right), which
  the opening faces, as in plans.

- `guide: Option<Guide>`

  The other opening of the wall it lines up with.


<a id="cc_app-place3d-guide"></a>

### struct `Guide`

```rust
pub(crate) struct Guide
```

An opening of the wall another one lines up with: where along the wall
(`u`, its edge or center lined up) and its bottom and top.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `u: f64`
- `z0: f64`
- `z1: f64`

<a id="cc_app-place3d-opening_lines"></a>

### fn `opening_lines`

```rust
pub(crate) fn opening_lines(g: &WallGeom) -> CadSnap
```

The lines across wall `g` at the edges and the centers of its openings
and niches: the snap features an opening placed in it lines up with
(see `opening_place::place`), as plans line openings up with the
marks of a drawing.

<a id="cc_app-place3d-lined_up"></a>

### fn `lined_up`

```rust
pub(crate) fn lined_up(g: &WallGeom, placement: &Placement) -> Option<Guide>
```

The opening of `g` that `placement` lined up with, if any.

<a id="cc_app-place3d-aim"></a>

### fn `aim`

```rust
pub(crate) fn aim(state: &AppState, view_id: ViewId, frame: &Frame, cursor: Pos2, width: f64) -> Option<Aim>
```

Where an opening `width` wide goes for the pointer at `cursor`: into the
wall under it (a door or window under it stands for its wall), placed
as the plan tool places it (`opening_place::place`: kept inside the
wall, at the typed distances, its center or an edge lined up with those
of the wall's other openings within the snap distance); else free on
what is under the pointer or on the work plane. `None` when the pointer
is on nothing at all.

<a id="cc_app-place3d-click_hosted"></a>

### fn `click_hosted`

```rust
pub(crate) fn click_hosted(state: &mut AppState, category: Category, type_id: ElementTypeId, aim: &Aim)
```

A click (or Enter after a typed distance) with the opening aimed: it is
made in its wall, through the plan tool's commands; else the status bar
says why not.

<a id="cc_app-place3d-ghost_edges"></a>

### fn `ghost_edges`

```rust
pub(crate) fn ghost_edges(project: &Project, (category, type_id): (Category, ElementTypeId), (width, height): (f64, f64), half: f64, (flip_facing, flip_hand): (bool, bool)) -> Vec<(DVec3, DVec3)>
```

The edges of the pieces of an opening of `type_id`, `size` (width,
height) in a wall `half` thick on each side, as the model builds them
(`cc_geom::opening_parts`), in the opening's own frame: `x` along the
wall from its start edge, `y` across it to the wall's left, `z` up from
its sill.

<a id="cc_app-place3d-wall_pick"></a>

### fn `wall_pick`

```rust
pub(crate) fn wall_pick(state: &mut AppState, frame: &Frame, cursor: Pos2, level: LevelId, shift: bool) -> Option<(crate::tools::Snap, PlaneXf)>
```

The wall tool's point under the pointer at `cursor`: where its ray meets
the plane of `level`, snapped as in plans (the level's model points, the
acquired ones, angle steps and rounded lengths; Shift keeps the main
axis from the chain's anchor), and that plane as the pointer sees it.

<a id="cc_app-place3d-wall_click"></a>

### fn `wall_click`

```rust
pub(crate) fn wall_click(state: &mut AppState, level: LevelId, type_id: ElementTypeId, p: DVec2)
```

A click (or Enter after a typed value) of the wall tool at `p`: the
chain's first point, else the straight wall from its anchor, made and
chained as in plans.

<a id="mod-cc_app-plugin_catalog"></a>

## `cc_app::plugin_catalog`

<sub>`crates/cc_app/src/plugin_catalog.rs`</sub>

Background worker and state for Plugin API 3 Component Library catalogs
(`[[catalogs]]` in `plugin.toml`, `ccad.catalog { load, search, thumbnail, prepare }`).
Because `mlua::Lua` is `!Send`, each active catalog source runs its plugin
inside a dedicated worker thread communicating over `std::sync::mpsc`.
The UI thread never blocks on network or Lua work.

**Items:** [`CatalogCategory`](#cc_app-plugin_catalog-catalogcategory) · [`CatalogItem`](#cc_app-plugin_catalog-catalogitem) · [`CatalogQuery`](#cc_app-plugin_catalog-catalogquery) · [`PreparedLoad`](#cc_app-plugin_catalog-preparedload) · [`LoadState`](#cc_app-plugin_catalog-loadstate) · [`PluginCatalogClient`](#cc_app-plugin_catalog-plugincatalogclient) · [`MAX_THUMBNAIL_BYTES`](#cc_app-plugin_catalog-max_thumbnail_bytes) · [`MAX_THUMBNAIL_SIDE`](#cc_app-plugin_catalog-max_thumbnail_side)

<a id="cc_app-plugin_catalog-catalogcategory"></a>

### struct `CatalogCategory`

```rust
pub struct CatalogCategory
```

A category option returned by `load()`.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`

**Fields**

- `id: String`
- `name: String`
- `count: usize`

<a id="cc_app-plugin_catalog-catalogitem"></a>

### struct `CatalogItem`

```rust
pub struct CatalogItem
```

One catalog item returned by `search(query)`.

**Traits:** `Debug`, `Clone`, `Default`

**Fields**

- `id: String`
- `name: String`
- `subtitle: String`
- `kind: String`
- `article: String`
- `bytes: u64`
- `width: Option<f64>`
- `depth: Option<f64>`
- `height: Option<f64>`
- `colors: Vec<String>`
- `url: String`
- `has_thumbnail: bool`

<a id="cc_app-plugin_catalog-catalogquery"></a>

### struct `CatalogQuery`

```rust
pub struct CatalogQuery
```

Active query parameters sent to the plugin's `search(query)`.

**Traits:** `Debug`, `Clone`, `Default`, `PartialEq`

**Fields**

- `text: String`
- `category: Option<String>`
- `color: Option<String>`
- `max_width: Option<f64>`
- `max_depth: Option<f64>`
- `max_height: Option<f64>`

<a id="cc_app-plugin_catalog-preparedload"></a>

### struct `PreparedLoad`

```rust
pub struct PreparedLoad
```

Result of `prepare(item_id)`: an engine component-load command and its args.

**Traits:** `Debug`, `Clone`

**Fields**

- `command: String`
- `args: Value`
- `path: PathBuf`

<a id="cc_app-plugin_catalog-loadstate"></a>

### enum `LoadState`

```rust
pub enum LoadState
```

**Traits:** `Debug`, `Clone`, `Default`, `PartialEq`, `Eq`

**Variants**

- `Idle`
- `Loading`
- `Ready { total: usize, notice: String, }`
- `Failed(String)`

<a id="cc_app-plugin_catalog-plugincatalogclient"></a>

### struct `PluginCatalogClient`

```rust
pub struct PluginCatalogClient
```

State of one active plugin catalog source in `AppState`.

**Traits:** `Debug`, `Default`

**Fields**

- `state: LoadState`
- `categories: Vec<CatalogCategory>`
- `colors: Vec<String>`
- `items: Vec<CatalogItem>`
- `total_matches: usize`
- `search_error: Option<String>`
- `preparing: Option<String>`
- `prepare_error: Option<String>`

*Some fields are private.*

**Methods**

- `pub fn activate(&mut self, ctx: &Context, plugin_id: &str, catalog_id: &str, plugin_dir: &Path, plugins_folder: Option<&Path>, network_granted: bool)`

  Switch to `(plugin_id, catalog_id)`, starting its worker thread on demand.

- `pub fn reset(&mut self)`
- `pub fn sync(&mut self, query: &CatalogQuery) -> Option<PreparedLoad>`

  Poll worker responses, trigger search when `query` changes, and return
  a `PreparedLoad` if a requested item just finished downloading.

- `pub fn thumbnail(&self, item_id: &str) -> Option<&PathBuf>`
- `pub fn want_thumbnail(&mut self, item_id: &str)`
- `pub fn request_prepare(&mut self, item_id: &str)`
- `pub fn set_loaded(&mut self, plugin_id: &str, catalog_id: &str, categories: Vec<CatalogCategory>, colors: Vec<String>, items: Vec<CatalogItem>)`

  Inject loaded catalog state in UI tests without touching the network.


<a id="cc_app-plugin_catalog-max_thumbnail_bytes"></a>

### const `MAX_THUMBNAIL_BYTES`

```rust
pub const MAX_THUMBNAIL_BYTES: u64
```

Largest thumbnail file a catalog may give, in bytes.

<a id="cc_app-plugin_catalog-max_thumbnail_side"></a>

### const `MAX_THUMBNAIL_SIDE`

```rust
pub const MAX_THUMBNAIL_SIDE: u32
```

Largest thumbnail side, in pixels.

<a id="mod-cc_app-plugin_console"></a>

## `cc_app::plugin_console`

<sub>`crates/cc_app/src/plugin_console.rs`</sub>

The Plugin console: a window (not modal) listing what plugins printed,
their load errors, the errors of their event handlers (and the handlers
turned off), and when the plugins loaded again, each entry with its time
and plugin. It keeps the last `MAX_ENTRIES`; it can show one plugin's
entries, be cleared and be copied to the clipboard.
It is fed by `record`, called where the app takes the plugins'
messages from the session (they still go to the log and the status bar
as before), and by `crate::plugins_ui::load`.

**Items:** [`MAX_ENTRIES`](#cc_app-plugin_console-max_entries) · [`Kind`](#cc_app-plugin_console-kind) · [`Entry`](#cc_app-plugin_console-entry) · [`Console`](#cc_app-plugin_console-console) · [`clock`](#cc_app-plugin_console-clock) · [`record`](#cc_app-plugin_console-record) · [`toggle`](#cc_app-plugin_console-toggle) · [`show`](#cc_app-plugin_console-show)

<a id="cc_app-plugin_console-max_entries"></a>

### const `MAX_ENTRIES`

```rust
pub const MAX_ENTRIES: usize
```

Most entries kept; older ones go first.

<a id="cc_app-plugin_console-kind"></a>

### enum `Kind`

```rust
pub enum Kind
```

What an entry tells.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Output`

  A line a plugin printed.

- `Error`

  A load error, or an event handler's error.

- `Info`

  What the app did: the plugins loaded again, a development copy used.


<a id="cc_app-plugin_console-entry"></a>

### struct `Entry`

```rust
pub struct Entry
```

One entry.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`

**Fields**

- `at: Duration`

  Time since the app started.

- `plugin: String`

  The plugin's id (empty: the app's own entry).

- `kind: Kind`
- `text: String`

**Methods**

- `pub fn line(&self) -> String`

  The entry as one line of text (what Copy gives).


<a id="cc_app-plugin_console-console"></a>

### struct `Console`

```rust
pub struct Console
```

The console's entries and what it shows.

**Traits:** `Debug`, `Default`

**Fields**

- `open: bool`

  The window is open.

- `filter: Option<String>`

  Show only this plugin's entries.


*Some fields are private.*

**Methods**

- `pub fn push(&mut self, plugin: &str, kind: Kind, text: impl Into<String>)`

  Add an entry, dropping the oldest past `MAX_ENTRIES`.

- `pub fn push_message(&mut self, line: &str)`

  Add a message of the plugin host: `[id] text`.

- `pub fn entries(&self) -> impl Iterator<Item = &Entry>`
- `pub fn shown(&self) -> impl Iterator<Item = &Entry>`

  The entries shown: those of the plugin picked, or all.

- `pub fn plugins(&self) -> Vec<String>`

  The plugins that have entries, by id.

- `pub fn clear(&mut self)`
- `pub fn text(&self) -> String`

  The entries shown, one per line.


<a id="cc_app-plugin_console-clock"></a>

### fn `clock`

```rust
pub fn clock(at: Duration) -> String
```

`hh:mm:ss.mmm` of a time since the app started.

<a id="cc_app-plugin_console-record"></a>

### fn `record`

```rust
pub fn record(state: &mut AppState, lines: &[String])
```

The plugins' messages taken from the session: to the log and the console.

<a id="cc_app-plugin_console-toggle"></a>

### fn `toggle`

```rust
pub fn toggle(state: &mut AppState)
```

Open or close the console.

<a id="cc_app-plugin_console-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

The console window, when open.

<a id="mod-cc_app-plugin_dev"></a>

## `cc_app::plugin_dev`

<sub>`crates/cc_app/src/plugin_dev.rs`</sub>

Plugin developer mode (Preferences): every second the plugins folder and
the development folder are listed (the size and modification time of
their `*.lua`, `*.py`, `*.toml` and `*.svg` files, at most `MAX_FILES` files
`MAX_DEPTH` folders deep, hidden folders left out), and the plugins
load again when the listing changed, unless a plugin command is running
(then as soon as it ended). The listing is a plain read of the folders'
metadata on the UI thread: no watcher thread and no new dependency.

**Items:** [`INTERVAL`](#cc_app-plugin_dev-interval) · [`MAX_FILES`](#cc_app-plugin_dev-max_files) · [`MAX_DEPTH`](#cc_app-plugin_dev-max_depth) · [`Stamp`](#cc_app-plugin_dev-stamp) · [`Snapshot`](#cc_app-plugin_dev-snapshot) · [`watched`](#cc_app-plugin_dev-watched) · [`snapshot`](#cc_app-plugin_dev-snapshot) · [`changed`](#cc_app-plugin_dev-changed) · [`Watcher`](#cc_app-plugin_dev-watcher) · [`poll`](#cc_app-plugin_dev-poll)

<a id="cc_app-plugin_dev-interval"></a>

### const `INTERVAL`

```rust
pub const INTERVAL: Duration
```

Time between two listings.

<a id="cc_app-plugin_dev-max_files"></a>

### const `MAX_FILES`

```rust
pub const MAX_FILES: usize
```

Most files listed (all folders together), and how deep.

<a id="cc_app-plugin_dev-max_depth"></a>

### const `MAX_DEPTH`

```rust
pub const MAX_DEPTH: usize
```

<a id="cc_app-plugin_dev-stamp"></a>

### type alias `Stamp`

```rust
pub type Stamp = (u64, Option<SystemTime>)
```

A file's size and modification time.

<a id="cc_app-plugin_dev-snapshot"></a>

### type alias `Snapshot`

```rust
pub type Snapshot = BTreeMap<PathBuf, Stamp>
```

The watched files of a listing, by path.

<a id="cc_app-plugin_dev-watched"></a>

### fn `watched`

```rust
pub fn watched(path: &Path) -> bool
```

Whether a file at `path` is watched (by its extension).

<a id="cc_app-plugin_dev-snapshot"></a>

### fn `snapshot`

```rust
pub fn snapshot(listing: impl IntoIterator<Item = (PathBuf, Stamp)>) -> Snapshot
```

The snapshot of a listing: the watched files, at most `MAX_FILES`.

<a id="cc_app-plugin_dev-changed"></a>

### fn `changed`

```rust
pub fn changed(before: Option<&Snapshot>, now: &Snapshot) -> bool
```

Whether the plugins should load again: a watched file came, went, or
changed size or time (`None`: nothing was listed yet).

<a id="cc_app-plugin_dev-watcher"></a>

### struct `Watcher`

```rust
pub struct Watcher
```

What developer mode keeps between frames.

**Traits:** `Debug`, `Default`

**Fields**

- `pending: bool`

  A change was seen; the plugins load again when nothing runs.


*Some fields are private.*

<a id="cc_app-plugin_dev-poll"></a>

### fn `poll`

```rust
pub fn poll(ctx: &egui::Context, state: &mut AppState)
```

Every frame: in developer mode, list the folders once a second and load
the plugins again after a change (when no plugin command runs).

<a id="mod-cc_app-plugin_form"></a>

## `cc_app::plugin_form`

<sub>`crates/cc_app/src/plugin_form.rs`</sub>

The form of a plugin command: a dialog built from the JSON Schema of its
parameters (`input_schema`), in place of the palette's JSON arguments.
*Plugin Commands* and the palette's plugin entries open it (`open`);
Run goes through the session like the palette's commands, so errors, undo
and what the plugin prints behave the same. A command that waits for an
external program is left pending: the form keeps its state, hidden behind
the progress dialog of `crate::plugin_job`, and shows the result when
the command ends (`job_ended`).
What the form reads of each property of `input_schema.properties`:
`type` (`number`, `integer`, `boolean`, `string`, `array`, `object`; any
other, or none, is a JSON field), `title` (the label; else the name with
`_` as spaces), `description` (the label's tooltip), `default`, `enum`
(strings) with `enum_labels`, `minimum`/`maximum`, and the hint `ui`:
`length` (meters, shown and typed in the project's units), `element` and
`elements` (element ids, picked in the view or taken from the selection,
with an optional `category`), `point` (`[x, y]` in plan meters, picked in
a plan), `level`, `view` and `type` (ids; `type` with an optional
`category`) and `material` (a name), chosen from the project's, and
`save_path`/`open_path` (a file path typed or chosen with Browse… in the
app's save or open dialog, filtered by the property's `extensions`;
the plugin may write or read that file while the command runs). Required
fields come first, in the order `required` lists them; the others go
under *More options*, and are sent only once the user sets them, so the
command's own defaults apply.
Picking hides the dialog and sets `Tool::Pick`: a click in the view
(`pick_tool` in 2D views, `picked_element` from the 3D view) fills
the field and brings the dialog back; Esc or another tool (anything that
leaves `Tool::Pick`) brings it back unchanged.

**Items:** [`Fmt`](#cc_app-plugin_form-fmt) · [`Kind`](#cc_app-plugin_form-kind) · [`Problem`](#cc_app-plugin_form-problem) · [`Misfit`](#cc_app-plugin_form-misfit) · [`Field`](#cc_app-plugin_form-field) · [`kind_of`](#cc_app-plugin_form-kind_of) · [`fields`](#cc_app-plugin_form-fields) · [`fits`](#cc_app-plugin_form-fits) · [`first_problem`](#cc_app-plugin_form-first_problem) · [`args`](#cc_app-plugin_form-args) · [`to_json_text`](#cc_app-plugin_form-to_json_text) · [`from_json`](#cc_app-plugin_form-from_json) · [`title_of`](#cc_app-plugin_form-title_of) · [`parse_category`](#cc_app-plugin_form-parse_category) · [`PluginForm`](#cc_app-plugin_form-pluginform) · [`open`](#cc_app-plugin_form-open) · [`open_prefilled`](#cc_app-plugin_form-open_prefilled) · [`job_ended`](#cc_app-plugin_form-job_ended) · [`show`](#cc_app-plugin_form-show) · [`plain_cell`](#cc_app-plugin_form-plain_cell) · [`choose_path`](#cc_app-plugin_form-choose_path) · [`prompt`](#cc_app-plugin_form-prompt) · [`pick_tool`](#cc_app-plugin_form-pick_tool) · [`picked_element`](#cc_app-plugin_form-picked_element) · [`picked_point`](#cc_app-plugin_form-picked_point)

<a id="cc_app-plugin_form-fmt"></a>

### struct `Fmt`

```rust
pub struct Fmt
```

How lengths and numbers are written and read: the project's units and
the language's decimal symbol.

**Traits:** `Debug`, `Clone`, `Default`

**Fields**

- `units: cc_core::Units`
- `comma: bool`

**Methods**

- `pub fn current() -> Fmt`

  The settings in force (`AppState::sync` sets the project's units each frame).


<a id="cc_app-plugin_form-kind"></a>

### enum `Kind`

```rust
pub enum Kind
```

What a field holds, and so the widget that edits it.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Variants**

- `Number { integer: bool, length: bool, }`

  A number typed in a text field; with `length`, meters in the project's units.

- `Boolean`
- `Choice { values: Vec<String>, labels: Vec<String>, }`

  One string of `values`, shown as `labels`.

- `Text`
- `Element { category: Option<String>, }`

  An element id.

- `Elements { category: Option<String>, }`

  Element ids.

- `Point`

  `[x, y]`, meters in plan.

- `Level`

  A level id.

- `View`

  A view id.

- `Type { category: Option<String>, }`

  A type id.

- `Material`

  A material's name.

- `Path { save: bool, extensions: Vec<String>, }`

  A file path, to write (`save`) or to read, of one of `extensions`
  (lowercase, without the dot; empty: any).

- `Json { want: Option<String>, }`

  Any JSON, typed; `want` is the schema's `object` or `array`, checked.


**Methods**

- `pub fn category(&self) -> Option<&str>`

  The category picks and selections keep to.


<a id="cc_app-plugin_form-problem"></a>

### enum `Problem`

```rust
pub enum Problem
```

Why a field cannot be sent.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Variants**

- `Missing`

  Required and not set.

- `NotNumber`
- `NotInteger`
- `NotLength`
- `Below(f64)`
- `Above(f64)`
- `Json(String)`

  Not valid JSON (the parser's message).

- `WantObject`
- `WantArray`

**Methods**

- `pub fn message(&self, field: &Field, fmt: &Fmt) -> String`

  What to tell the user about `field`.


<a id="cc_app-plugin_form-misfit"></a>

### enum `Misfit`

```rust
pub enum Misfit
```

Why JSON arguments do not fit the form.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Variants**

- `Json(String)`

  Not valid JSON (the parser's message).

- `NotObject`
- `Unknown(String)`

  A property the form has no field for.

- `Wrong(String)`

  A value its field cannot hold (the field's label).


**Methods**

- `pub fn message(&self) -> String`

<a id="cc_app-plugin_form-field"></a>

### struct `Field`

```rust
pub struct Field
```

One parameter of the command.

**Traits:** `Debug`, `Clone`

**Fields**

- `name: String`
- `label: String`
- `description: String`
- `required: bool`
- `kind: Kind`
- `minimum: Option<f64>`
- `maximum: Option<f64>`
- `default: Option<Value>`

  The schema's `default` (left out when its field cannot hold it).

- `touched: bool`

  Set by the user (typed, picked, chosen, cleared): an optional field
  is sent only then.

- `texts: [String; 2]`

  The text of a typed field (a point's x and y).

- `options: Vec<(Value, String)>`

  The choices of a level, view, type or material field: (value, label).


*Some fields are private.*

**Methods**

- `pub fn reset(&mut self, fmt: &Fmt)`

  Back to the default, untouched.

- `pub fn set_value(&mut self, value: Value, fmt: &Fmt)`

  Set the value (a pick, a choice, the selection, JSON).

- `pub fn unset(&mut self)`

  Unset it: an optional field is then not sent.

- `pub fn set_text(&mut self, i: usize, text: String, fmt: &Fmt)`

  The user typed `text` in the text `i` (a point's y is 1).

- `pub fn shown(&self) -> Option<&Value>`

  The value shown: the user's, or else the default.

- `pub fn effective(&self) -> Option<&Value>`

  The value sent: the user's; untouched, a required field's default.

- `pub fn problem(&self) -> Option<Problem>`

  Why the field cannot be sent.

- `pub fn invalid(&self) -> Option<Problem>`

  A problem other than being empty: what makes it show as invalid.


<a id="cc_app-plugin_form-kind_of"></a>

### fn `kind_of`

```rust
pub fn kind_of(prop: &Value) -> Kind
```

The field kind of a property schema.

<a id="cc_app-plugin_form-fields"></a>

### fn `fields`

```rust
pub fn fields(schema: &Value, fmt: &Fmt) -> Vec<Field>
```

The fields of a command's parameters schema: the required ones first,
in the order `required` lists them, then the others.

<a id="cc_app-plugin_form-fits"></a>

### fn `fits`

```rust
pub fn fits(kind: &Kind, v: &Value) -> bool
```

Whether a field of `kind` can hold `v`.

<a id="cc_app-plugin_form-first_problem"></a>

### fn `first_problem`

```rust
pub fn first_problem(fields: &[Field]) -> Option<(&Field, Problem)>
```

The first field that cannot be sent, in the order shown.

<a id="cc_app-plugin_form-args"></a>

### fn `args`

```rust
pub fn args(fields: &[Field]) -> Option<Value>
```

The arguments: every field's value that is sent.

<a id="cc_app-plugin_form-to_json_text"></a>

### fn `to_json_text`

```rust
pub fn to_json_text(fields: &[Field]) -> String
```

The form as JSON arguments (fields that cannot be sent left out).

<a id="cc_app-plugin_form-from_json"></a>

### fn `from_json`

```rust
pub fn from_json(fields: &mut [Field], text: &str, fmt: &Fmt) -> Result<(), Misfit>
```

Fill the form from JSON arguments: properties left out are unset (an
optional field goes back to its default, not sent). Nothing changes
when they do not fit.

<a id="cc_app-plugin_form-title_of"></a>

### fn `title_of`

```rust
pub fn title_of(description: &str, command: &str) -> String
```

The title: the description's first line when it is short (a plugin's
`title` stands there when it gave no description), else the command's
name without the plugin's id, in words.

<a id="cc_app-plugin_form-parse_category"></a>

### fn `parse_category`

```rust
pub fn parse_category(name: &str) -> Option<Category>
```

The category a schema names (`wall`, `cable_tray`…), as the engine reads it.

<a id="cc_app-plugin_form-pluginform"></a>

### struct `PluginForm`

```rust
pub struct PluginForm
```

The open form of a plugin command.

*Some fields are private.*

**Methods**

- `pub fn is_waiting(&self) -> bool`

  Whether its command waits for an external program.

- `pub(crate) fn toggle_json(&mut self, fmt: &Fmt)`

  The JSON button: the form as JSON, or the JSON back in the form
  (staying in JSON, with the reason, when it does not fit).

- `pub fn fields(&self) -> &[Field]`

  The fields (tests).

- `pub fn shows_result(&self) -> bool`

  Whether the result of a run is shown (tests).

- `pub fn shows_json(&self) -> bool`

  Whether the arguments are shown as JSON (tests).

- `pub fn picking(&self) -> Option<usize>`

  The field being picked (tests).

- `pub fn error(&self) -> Option<&str>`

  The error shown over the footer (tests).


<a id="cc_app-plugin_form-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState, command: &str)
```

Open the form of the plugin command `command`. A command without
parameters runs at once, the dialog showing only what it printed or
returned (or its error).

<a id="cc_app-plugin_form-open_prefilled"></a>

### fn `open_prefilled`

```rust
pub fn open_prefilled(state: &mut AppState, command: &str, prefill: Map<String, Value>)
```

`open` with the fields named in `prefill` set to its values (a path
chosen for an exporter or importer). A command whose only parameters
are the prefilled ones runs at once.

<a id="cc_app-plugin_form-job_ended"></a>

### fn `job_ended`

```rust
pub(crate) fn job_ended(state: &mut AppState, result: cc_engine::Result<Value>, printed: Vec<String>)
```

The command waiting for a program ended with `result` (it printed
`printed` since it started waiting): the open form shows it as a run
that ended at once would.

<a id="cc_app-plugin_form-show"></a>

### fn `show`

```rust
pub fn show(ctx: &egui::Context, state: &mut AppState)
```

Every frame: the open form, unless one of its fields is being picked
(then the status bar prompts for the pick).

<a id="cc_app-plugin_form-plain_cell"></a>

### fn `plain_cell`

```rust
pub(crate) fn plain_cell(ui: &mut Ui, field: &mut Field, fmt: &Fmt)
```

The editor of a number, text, boolean or choice field (a plugin's
settings use these); other kinds show nothing.

<a id="cc_app-plugin_form-choose_path"></a>

### fn `choose_path`

```rust
pub(crate) fn choose_path(save: bool, extensions: &[String], filter: Option<&str>, current: &str) -> Option<std::path::PathBuf>
```

The app's save (`save`) or open dialog for a file of one of
`extensions` (any when empty), the filter named `filter` (else the
extensions), starting at `current` when it is a path. A saved path
without an extension gets the first one.

<a id="cc_app-plugin_form-prompt"></a>

### fn `prompt`

```rust
pub(crate) fn prompt(state: &AppState) -> String
```

The prompt of the pick under way, for the options bar.

<a id="cc_app-plugin_form-pick_tool"></a>

### fn `pick_tool`

```rust
pub(crate) fn pick_tool(ui: &Ui, resp: &egui::Response, painter: &egui::Painter, state: &mut AppState, view: &cc_core::View, point: bool, xf: &crate::paint::Xf, drawing: &cc_views::Drawing2D)
```

`Tool::Pick` in a 2D view: an element of the field's category under
the pointer is highlighted and taken by a click; a point (in plans only)
snaps as the drawing tools' points do.

<a id="cc_app-plugin_form-picked_element"></a>

### fn `picked_element`

```rust
pub(crate) fn picked_element(state: &mut AppState, picked: Option<ElementId>)
```

A click while picking (2D or 3D) on `picked`: an element of the field's
category fills it and brings the form back; another one is refused with a
notice; a point field asks for a plan.

<a id="cc_app-plugin_form-picked_point"></a>

### fn `picked_point`

```rust
pub(crate) fn picked_point(state: &mut AppState, p: glam::DVec2)
```

A point picked in a plan fills the point field and brings the form back.

<a id="mod-cc_app-plugin_job"></a>

## `cc_app::plugin_job`

<sub>`crates/cc_app/src/plugin_job.rs`</sub>

A plugin command waiting for an external program (`ccad.process.run`).
The app's session does not block (`cc_engine::Session::set_blocking`):
a plugin command that runs a program is left pending, and `poll` goes
on with it every frame until it ends. Meanwhile a modal dialog shows the
plugin, the program, the time elapsed and the last line it wrote, with
Cancel, which stops the program and undoes what the command did; the
engine runs only queries, and `crate::jobs::busy` keeps shortcuts and
dropped files out. When the command ends, its form shows the result (see
`crate::plugin_form`), or the status bar when no form waits for it.

**Items:** [`poll`](#cc_app-plugin_job-poll) · [`cancel`](#cc_app-plugin_job-cancel) · [`show`](#cc_app-plugin_job-show)

<a id="cc_app-plugin_job-poll"></a>

### fn `poll`

```rust
pub fn poll(ctx: &Context, state: &mut AppState)
```

Every frame: go on with the plugin command waiting, and finish it when it
ended.

<a id="cc_app-plugin_job-cancel"></a>

### fn `cancel`

```rust
pub fn cancel(state: &mut AppState)
```

Stop the program and undo what the command did.

<a id="cc_app-plugin_job-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

The progress dialog of the plugin command waiting.

<a id="mod-cc_app-plugins_ui"></a>

## `cc_app::plugins_ui`

<sub>`crates/cc_app/src/plugins_ui.rs`</sub>

Plugins in the app: loading the plugins of the plugins folder into the
session (their commands join the engine's catalog, the palette and the
ribbon's *Plugin Commands* menu, their buttons make the ribbon's
Plugins tab, see `unavailable` for their `when`, and their exporters
and importers join the ribbon's Export and Import groups, see
`run_file_entry`) and the Plugins window,
which turns them on and off, grants the `files` and `tools` permissions,
chooses the external programs their tools run (`tools_section`), edits
their settings, removes them, and installs and updates them from the
community index.
Plugins run sandboxed in `cc_plugins`; installing is `cc_plugins::store` (checked
archives), and the only network use is here: the index and the archives
it lists, downloaded over HTTPS in background threads with bounded sizes,
only when the user opens the *Available* tab or installs.

**Items:** [`Tab`](#cc_app-plugins_ui-tab) · [`Listed`](#cc_app-plugins_ui-listed) · [`RibbonButton`](#cc_app-plugins_ui-ribbonbutton) · [`FileEntry`](#cc_app-plugins_ui-fileentry) · [`Plugins`](#cc_app-plugins_ui-plugins) · [`busy`](#cc_app-plugins_ui-busy) · [`load`](#cc_app-plugins_ui-load) · [`unavailable`](#cc_app-plugins_ui-unavailable) · [`run_file_entry`](#cc_app-plugins_ui-run_file_entry) · [`open_file_entry`](#cc_app-plugins_ui-open_file_entry) · [`drain_messages`](#cc_app-plugins_ui-drain_messages) · [`reload`](#cc_app-plugins_ui-reload) · [`open`](#cc_app-plugins_ui-open) · [`get`](#cc_app-plugins_ui-get) · [`spawn`](#cc_app-plugins_ui-spawn) · [`show`](#cc_app-plugins_ui-show) · [`command_places`](#cc_app-plugins_ui-command_places)

<a id="cc_app-plugins_ui-tab"></a>

### enum `Tab`

```rust
pub enum Tab
```

Which list the window shows.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`

**Variants**

- `Installed`
- `Available`

<a id="cc_app-plugins_ui-listed"></a>

### struct `Listed`

```rust
pub struct Listed
```

A plugin of the plugins folder, as listed.

**Traits:** `Debug`, `Clone`

**Fields**

- `dir: PathBuf`
- `id: String`
- `name: String`
- `version: String`
- `description: String`
- `usage: String`

  How to use it (the manifest's `usage`, in the current language).

- `authors: Vec<String>`
- `license: String`
- `homepage: String`
- `asks_files: bool`
- `asks_tools: bool`

  It asks for the `tools` permission.

- `asks_network: bool`

  It asks for the `network` permission (api 3).

- `allowed_hosts: Vec<String>`

  The HTTPS hosts declared in `allowed_hosts`.

- `tools: Vec<Tool>`

  Its external programs, with the paths chosen for them.

- `suggestions: Vec<Option<PathBuf>>`

  For each tool, a program of its name found on `PATH` (offered, never
  chosen by itself).

- `commands: Vec<(String, String)>`

  Its commands, when loaded: `(full name, description)`.

- `has_settings: bool`

  It declares settings (shown in the window, also when turned off).

- `error: Option<String>`

  Why it could not be read or loaded.

- `dev: bool`

  It comes from the development folder (developer mode): not removed
  or set up from the window.


<a id="cc_app-plugins_ui-ribbonbutton"></a>

### struct `RibbonButton`

```rust
pub struct RibbonButton
```

A loaded plugin's ribbon button, with what its tooltip tells.

**Traits:** `Debug`, `Clone`

**Fields**

- `plugin_id: String`
- `plugin: String`

  The plugin's name, in the current language.

- `description: String`

  What the command does, in the current language.

- `button: cc_plugins::Button`

<a id="cc_app-plugins_ui-fileentry"></a>

### struct `FileEntry`

```rust
pub struct FileEntry
```

A loaded plugin's exporter or importer, for the ribbon's Export and
Import groups.

**Traits:** `Debug`, `Clone`

**Fields**

- `plugin_id: String`
- `plugin: String`

  The plugin's name, in the current language (the tooltip).

- `action: cc_plugins::FileAction`

<a id="cc_app-plugins_ui-plugins"></a>

### struct `Plugins`

```rust
pub struct Plugins
```

Plugins state of the app (kept when the document changes).

**Traits:** `Debug`, `Default`

**Fields**

- `open: bool`

  The Plugins window is open.

- `tab: Tab`
- `listed: Vec<Listed>`

  The plugins of the folder, read at the last load.

- `selected: Option<String>`

  The plugin picked in the window (by id).

- `search: String`
- `notice: Option<Result<String, String>>`

  The last install or removal, for the window.

- `buttons: Vec<RibbonButton>`

  The loaded plugins' ribbon buttons, in load order then manifest order.

- `catalogs: Vec<cc_plugins::Catalog>`

  The loaded plugins' Component Library catalog sources (api 3).

- `exporters: Vec<FileEntry>`

  The loaded plugins' exporters and importers, in load order then
  manifest order.

- `importers: Vec<FileEntry>`
- `console: crate::plugin_console::Console`

  The Plugin console.

- `dev: crate::plugin_dev::Watcher`

  Developer mode's watch of the plugin folders.


*Some fields are private.*

**Methods**

- `pub fn command_title(&self, full_name: &str) -> Option<&str>`

  The title of the plugin command `full_name`, in the language the
  plugins were loaded in (they load again when it changes).

- `pub fn commands(&self) -> Vec<(&str, &[(String, String)])>`

  The plugin commands, by plugin: `(plugin name, [(command, description)])`.


<a id="cc_app-plugins_ui-busy"></a>

### fn `busy`

```rust
pub fn busy(state: &AppState) -> bool
```

Whether a plugin command runs (it waits for an external program, or a
form waits for it): the plugins are not loaded again meanwhile.

<a id="cc_app-plugins_ui-load"></a>

### fn `load`

```rust
pub fn load(state: &mut AppState)
```

Load the plugins of the plugins folder (and, in developer mode, of the
development folder, whose copy of a plugin wins over the installed one)
into the session, as the preferences say (turned off ones are left out
and run no code; `files` and `tools` only where the user allowed them,
by id), and list them for the window. What they print and their load
errors go to the console.

<a id="cc_app-plugins_ui-unavailable"></a>

### fn `unavailable`

```rust
pub fn unavailable(state: &AppState, when: &[When]) -> Option<String>
```

Why a plugin button whose `when` is `when` is unavailable now (`None`:
it is available); the first term that does not hold tells.

<a id="cc_app-plugins_ui-run_file_entry"></a>

### fn `run_file_entry`

```rust
pub fn run_file_entry(state: &mut AppState, entry: &FileEntry, save: bool)
```

A plugin's exporter (`save`) or importer was clicked: the save or open
dialog for its extensions first, then its command's form with the path
chosen (or the command at once, when the path is its only parameter).

<a id="cc_app-plugins_ui-open_file_entry"></a>

### fn `open_file_entry`

```rust
pub fn open_file_entry(state: &mut AppState, entry: &FileEntry, path: &std::path::Path)
```

The form of an exporter's or importer's command with `path` set.

<a id="cc_app-plugins_ui-drain_messages"></a>

### fn `drain_messages`

```rust
pub fn drain_messages(state: &mut AppState)
```

Every frame: load the plugins again when their folders changed (the
preferences; not while a plugin command runs), and show what plugins
printed while their commands ran (logged, in the console, the last one
in the status bar).

<a id="cc_app-plugins_ui-reload"></a>

### fn `reload`

```rust
pub fn reload(state: &mut AppState)
```

Load the plugins again (the Plugins window's Reload): the permissions
stay, as they are kept by id. Not while a plugin command runs.

<a id="cc_app-plugins_ui-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

Open the Plugins window.

<a id="cc_app-plugins_ui-get"></a>

### fn `get`

```rust
pub(crate) fn get(url: &str, limit: usize) -> Result<Vec<u8>, String>
```

GET an https `url`, at most `limit` bytes.

<a id="cc_app-plugins_ui-spawn"></a>

### fn `spawn`

```rust
pub(crate) fn spawn<T: Send + 'static>(ctx: &Context, name: &str, work: impl FnOnce() -> Result<T, String> + Send + 'static) -> Receiver<Result<T, String>>
```

Run `work` in a background thread; the receiver gets its result and
`ctx` repaints then.

<a id="cc_app-plugins_ui-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="cc_app-plugins_ui-command_places"></a>

### fn `command_places`

```rust
pub fn command_places(plugins: &Plugins, plugin_id: &str, command: &str) -> Vec<String>
```

Where a loaded plugin's command `command` is found in the ribbon: its
buttons (Plugins tab), exporters (File → Export) and importers (Insert →
Import), each as `tab › group › label`.

<a id="mod-cc_app-preferences"></a>

## `cc_app::preferences`

<sub>`crates/cc_app/src/preferences.rs`</sub>

App preferences (not model data): what they hold, how they are kept in
eframe's storage (every key lives here), how the interface follows them,
and the Preferences window (File tab, Ctrl+,, home screen).
Stored values are hostile input: numbers are parsed and clamped, lists
are bounded, and folders that no longer exist are kept but skipped where
they are used. Missing values take defaults that match the behavior
before the window existed.

**Items:** [`UI_SCALES`](#cc_app-preferences-ui_scales) · [`AUTOSAVE_MINUTES`](#cc_app-preferences-autosave_minutes) · [`RECENT_COUNTS`](#cc_app-preferences-recent_counts) · [`MAX_MACROS`](#cc_app-preferences-max_macros) · [`Preferences`](#cc_app-preferences-preferences) · [`load_language`](#cc_app-preferences-load_language) · [`load`](#cc_app-preferences-load) · [`save`](#cc_app-preferences-save) · [`Look`](#cc_app-preferences-look) · [`sync_look`](#cc_app-preferences-sync_look) · [`trim_recent`](#cc_app-preferences-trim_recent) · [`macro_files`](#cc_app-preferences-macro_files) · [`Section`](#cc_app-preferences-section) · [`PreferencesDialog`](#cc_app-preferences-preferencesdialog) · [`open`](#cc_app-preferences-open) · [`show`](#cc_app-preferences-show)

<a id="cc_app-preferences-ui_scales"></a>

### const `UI_SCALES`

```rust
pub const UI_SCALES: [u32; 8]
```

Interface scales offered (percent).

<a id="cc_app-preferences-autosave_minutes"></a>

### const `AUTOSAVE_MINUTES`

```rust
pub const AUTOSAVE_MINUTES: [u32; 6]
```

Autosave intervals offered (minutes; 0 turns autosave off).

<a id="cc_app-preferences-recent_counts"></a>

### const `RECENT_COUNTS`

```rust
pub const RECENT_COUNTS: [usize; 6]
```

Numbers of recent projects offered.

<a id="cc_app-preferences-max_macros"></a>

### const `MAX_MACROS`

```rust
pub const MAX_MACROS: usize
```

The macro menu lists at most this many files.

<a id="cc_app-preferences-preferences"></a>

### struct `Preferences`

```rust
pub struct Preferences
```

The app preferences. Language and the update check's bookkeeping are kept
elsewhere (`i18n`, `Updates`), but stored and restored here too.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `theme: ThemeChoice`
- `check_updates: bool`

  Check for a newer release at startup (at most once a day).

- `ui_scale: u32`

  Interface scale in percent (the egui zoom factor), within `UI_SCALES`'s range.

- `font_size: u32`

  Text size in percent of the normal size, independent of the scale.

- `ribbon_collapsed: bool`

  The ribbon starts collapsed (only its tabs shown).

- `detailed_tooltips: bool`

  Tooltips of commands show what they do and the engine command, not only the name.

- `select_drag_3d: bool`

  A left drag in 3D views draws a selection box (Shift+drag orbits);
  otherwise it orbits and Shift+drag selects.

- `trackpad_pans: bool`

  Two fingers on a trackpad pan the views and a pinch zooms; otherwise
  any scroll zooms, as a mouse wheel does (see `gestures.rs`).

- `cad_blocks: bool`

  Import CAD brings a drawing's blocks in as detail components instead
  of exploding them into the imported drawing.

- `snaps: crate::snaps::SnapSettings`

  Which points the tools snap to.

- `shortcut_keys: BTreeMap<String, String>`

  Custom two-letter keys by command id (`UiCommand::id`); empty keys
  take a command's keys away.

- `library_folders: Vec<PathBuf>`

  Folders of the component library.

- `macro_folder: Option<PathBuf>`

  Where macros are recorded to and listed from.

- `projects_folder: Option<PathBuf>`

  Where the project file dialogs start.

- `templates_folder: Option<PathBuf>`

  Folder of the user's project templates (see `Preferences::templates_dir`).

- `autosave_minutes: u32`

  Minutes between autosave copies of unsaved changes (0: off).

- `recent_count: usize`

  How many recent projects the home screen lists.

- `plugin_folder: Option<PathBuf>`

  Where plugins are installed and loaded from (`None`: the default
  folder, see `Preferences::plugins_dir`).

- `plugins_off: BTreeSet<String>`

  Plugins turned off (by id): not loaded.

- `plugins_files: BTreeSet<String>`

  Plugins the user allowed to work with files (the `files` permission).

- `plugins_tools: BTreeSet<String>`

  Plugins the user allowed to run external programs (the `tools`
  permission).

- `plugins_network: BTreeSet<String>`

  Plugins the user allowed to access HTTPS hosts in `allowed_hosts`
  (the `network` permission).

- `plugin_dev_mode: bool`

  Plugin developer mode: the plugins load again when a file of the
  plugins folder or the development folder changes, and the
  development folder's plugins are loaded (see `crate::plugin_dev`).

- `plugin_dev_folder: Option<PathBuf>`

  The folder of plugins being developed (a plugin's folder or a folder
  of plugins), loaded in developer mode.

- `live_link: bool`

  AI agents (`ccad mcp`) may work on the open project over the live
  link (see `crate::live_link`).

- `panels: crate::side_panels::PanelLayout`

  Where the Project Browser and Properties are docked.

- `structure_material: cc_core::StructuralMaterial`

  The material the Structure tab's column and beam tools place.

- `quick_access: Option<Vec<String>>`

  The commands the user put in the quick access toolbar after Undo and
  Redo, by `UiCommand::id`, in order; `None`: the default set.

- `new_project_system: cc_core::MeasurementSystem`

  The template last picked in the New Project dialog, picked first next time.


**Methods**

- `pub fn read(get: impl Fn(&str) -> Option<String>, zoom: f32) -> Self`

  Read the preferences with `get` (a storage lookup). `zoom` is the
  interface zoom eframe restored, used when no scale was stored yet
  (it kept the Ctrl+Plus/Minus zoom before this preference existed).

- `pub fn write(&self, mut set: impl FnMut(&str, String))`

  Write the preferences with `set` (a storage write).

- `pub fn autosave_interval(&self) -> Option<Duration>`

  Time between autosave copies, or `None` when autosave is off.

- `pub fn macro_dir(&self) -> Option<&Path>`

  The macros folder, if set and present.

- `pub fn projects_dir(&self) -> Option<&Path>`

  The default projects folder, if set and present.

- `pub fn templates_dir(&self) -> Option<PathBuf>`

  The project templates folder: the one set, else `templates` in the
  app's data folder (`None` when there is none).

- `pub fn plugins_dir(&self) -> Option<PathBuf>`

  The plugins folder: the one set, else `plugins` in the app's data
  folder (`None` when there is none).

- `pub fn plugin_dev_dir(&self) -> Option<PathBuf>`

  The plugin development folder, in developer mode (`None` when off or
  not set).

- `pub fn zoom(&self) -> f32`

  The interface zoom factor.

- `pub fn font_scale(&self) -> f32`

  The font size multiplier.


<a id="cc_app-preferences-load_language"></a>

### fn `load_language`

```rust
pub fn load_language(get: impl Fn(&str) -> Option<String>, language: Option<Language>)
```

Set the UI language at startup: `language` (from the command line), else
the stored one, else the operating system's.

<a id="cc_app-preferences-load"></a>

### fn `load`

```rust
pub fn load(state: &mut AppState, get: impl Fn(&str) -> Option<String>, zoom: f32)
```

Restore every other stored preference into `state` at startup (`zoom`: see `Preferences::read`).

<a id="cc_app-preferences-save"></a>

### fn `save`

```rust
pub fn save(state: &AppState, mut set: impl FnMut(&str, String))
```

Store every preference of `state` (and the language).

<a id="cc_app-preferences-look"></a>

### struct `Look`

```rust
pub struct Look
```

What the interface last applied of the preferences (theme, zoom, font size).

**Traits:** `Debug`, `Clone`, `Copy`

*Some fields are private.*

**Methods**

- `pub fn current(ctx: &Context) -> Self`

  The look `ctx` shows now.


<a id="cc_app-preferences-sync_look"></a>

### fn `sync_look`

```rust
pub fn sync_look(ctx: &Context, prefs: &mut Preferences, look: &mut Look)
```

Make the interface follow the preferences; call it once at the start of
every frame. A zoom changed with Ctrl+Plus/Minus since the last frame
becomes the scale preference.

<a id="cc_app-preferences-trim_recent"></a>

### fn `trim_recent`

```rust
pub fn trim_recent(state: &mut AppState)
```

Keep at most `prefs.recent_count` recent projects.

<a id="cc_app-preferences-macro_files"></a>

### fn `macro_files`

```rust
pub fn macro_files(folder: &Path) -> Vec<PathBuf>
```

The macro files (`.ccmacro`) of `folder`, sorted by name: not recursive,
at most `MAX_MACROS`; a missing or unreadable folder has none.

<a id="cc_app-preferences-section"></a>

### enum `Section`

```rust
pub enum Section
```

A page of the Preferences window.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`

**Variants**

- `General`
- `Interface`
- `Drawing`
- `FileLocations`
- `Saving`
- `Shortcuts`

**Methods**

- `pub const ALL: [Section; 6]`
- `pub fn label(self) -> String`

<a id="cc_app-preferences-preferencesdialog"></a>

### struct `PreferencesDialog`

```rust
pub struct PreferencesDialog
```

State of the open Preferences window. Changes show at once; Cancel
restores the values the window opened with.

**Traits:** `Debug`, `Clone`

**Fields**

- `section: Section`

*Some fields are private.*

<a id="cc_app-preferences-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState, section: Section)
```

Open the Preferences window on `section` (or show that section if it is open).

<a id="cc_app-preferences-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="mod-cc_app-preselect"></a>

## `cc_app::preselect`

<sub>`crates/cc_app/src/preselect.rs`</sub>

Tab cycles the pre-selection in 2D views (issue #406). With the Select
tool, the elements under the pointer are candidates in pick order (what a
click takes first, then the others), plus the chain of walls joined to the
first wall among them; Tab and Shift+Tab step through them, the highlight
and the status bar show the current one, and a click selects it.
The raw input hook takes Tab over the canvas (`take_tab`), before egui
moves the keyboard focus with it; the canvas applies the steps in
`frame` the same frame.

**Items:** [`ANCHOR_SLACK`](#cc_app-preselect-anchor_slack) · [`Candidate`](#cc_app-preselect-candidate) · [`candidates`](#cc_app-preselect-candidates) · [`step`](#cc_app-preselect-step) · [`Cycle`](#cc_app-preselect-cycle) · [`TabCycle`](#cc_app-preselect-tabcycle) · [`take_tab`](#cc_app-preselect-take_tab) · [`frame`](#cc_app-preselect-frame) · [`label`](#cc_app-preselect-label)

<a id="cc_app-preselect-anchor_slack"></a>

### const `ANCHOR_SLACK`

```rust
pub const ANCHOR_SLACK: f32
```

How far (screen points) the pointer may move from where Tab was first
pressed before the cycle starts over.

<a id="cc_app-preselect-candidate"></a>

### enum `Candidate`

```rust
pub enum Candidate
```

What a click would select.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`

**Variants**

- `One(ElementId)`
- `Chain(Vec<ElementId>)`

  The walls joined end to end with a wall under the pointer.


**Methods**

- `pub fn ids(&self) -> &[ElementId]`

<a id="cc_app-preselect-candidates"></a>

### fn `candidates`

```rust
pub fn candidates(hits: &[ElementId], mut chain_of: impl FnMut(ElementId) -> Option<Vec<ElementId>>) -> Vec<Candidate>
```

The candidates from the elements under the pointer in pick order
(`Drawing2D::hits_at`): each of them, and right after the first one
that `chain_of` gives a chain for (a wall), that chain when it has more
than one wall.

<a id="cc_app-preselect-step"></a>

### fn `step`

```rust
pub fn step(index: usize, len: usize, delta: i64) -> usize
```

`index` moved `delta` places among `len` candidates, wrapping round.

<a id="cc_app-preselect-cycle"></a>

### struct `Cycle`

```rust
pub struct Cycle
```

A cycle started by Tab: the canvas, where the pointer was, the current
candidate and the document revision.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `view: ViewId`
- `anchor: Pos2`
- `index: usize`
- `revision: u64`

**Methods**

- `pub fn holds(&self, view: ViewId, pointer: Option<Pos2>, revision: u64) -> bool`

  Whether the cycle goes on in the canvas of `view` with the pointer
  at `pointer` (none when it is off the canvas): the same view, the
  pointer within `ANCHOR_SLACK` of the anchor and the document
  unchanged.


<a id="cc_app-preselect-tabcycle"></a>

### struct `TabCycle`

```rust
pub struct TabCycle
```

The interaction state of Tab cycling (in `crate::tools::Interaction`,
so a new tool starts it over).

**Traits:** `Debug`, `Clone`, `Default`

**Fields**

- `armed: Option<Rect>`

  The canvas the Select tool pre-selects in, set each frame the pointer
  is over it: the raw input hook of the next frame takes Tab there.

- `steps: i64`

  Tab presses taken by the hook, not yet applied (Shift+Tab counts -1).

- `cycle: Option<Cycle>`

*Some fields are private.*

<a id="cc_app-preselect-take_tab"></a>

### fn `take_tab`

```rust
pub fn take_tab(armed: Option<Rect>, steps: &mut i64, events: &mut Vec<Event>, blocked: bool) -> bool
```

The raw input hook's part: when the Select tool pre-selected over a
canvas last frame (`armed`), the pointer is still over it and nothing
else wants the keys (`blocked`: a focused widget or a modal dialog),
Tab presses become `steps` and every Tab event is taken out of the
input, so egui does not move the focus. Returns whether it took them.

<a id="cc_app-preselect-frame"></a>

### fn `frame`

```rust
pub fn frame(state: &mut AppState, view: ViewId, rect: Rect, pointer: Option<Pos2>, drawing: &Drawing2D, xf: &Xf, tol: f64) -> (Vec<Candidate>, usize)
```

This frame's candidates in the canvas of `view` and the index of the
current one: the Tab steps applied, the cycle started over where the
rules say, and the canvas armed for the next frame's Tab while the
pointer is over it. While a cycle holds, the candidates are those under
its anchor.

<a id="cc_app-preselect-label"></a>

### fn `label`

```rust
pub fn label(project: &Project, candidate: &Candidate, cycled: Option<(usize, usize)>) -> Option<String>
```

What the status bar says of a candidate: `Category : Type` for an
element, or a chain of walls; with ` (n/m)` while Tab cycles.

<a id="mod-cc_app-profile_sketch"></a>

## `cc_app::profile_sketch`

<sub>`crates/cc_app/src/profile_sketch.rs`</sub>

*Edit Profile*: the profile of a sweep type drawn in a sketch, in the
profile's own plane (x across the path, to its left; y up from the
path's height), which takes the place of the views while it is open.
The sketch is the same as for outlines in plans (its ribbon, tools,
grips, properties and undo); *Finish* runs `sweep_profile_set` with its
curves, so every sweep of the type follows in one undo step.
*Edit sketch* in the Profile Manager opens a sketched structural profile
the same way, around the axes x = 0 and y = 0 of its sketch, with no
level: *Finish* writes its outline and openings with `profile_set`,
keeping the expressions of the points that did not move, and both
*Finish* and *Cancel* go back to the manager.
A wall's elevation profile (*Edit Profile* on a wall, see
`crate::wall_profile_ui`) opens here too, in the wall's frame, with the
wall's reference lines, the levels near it and its hosted openings in
place of the axes.

**Items:** [`target`](#cc_app-profile_sketch-target) · [`curves_of`](#cc_app-profile_sketch-curves_of) · [`open`](#cc_app-profile_sketch-open) · [`edit_selected`](#cc_app-profile_sketch-edit_selected) · [`is_open`](#cc_app-profile_sketch-is_open) · [`section_curves`](#cc_app-profile_sketch-section_curves) · [`open_section`](#cc_app-profile_sketch-open_section) · [`finish_section`](#cc_app-profile_sketch-finish_section) · [`leave_section`](#cc_app-profile_sketch-leave_section) · [`central`](#cc_app-profile_sketch-central)

<a id="cc_app-profile_sketch-target"></a>

### fn `target`

```rust
pub fn target(state: &AppState) -> Option<ElementTypeId>
```

The sweep type *Edit Profile* would open: that of the one selected sweep.

<a id="cc_app-profile_sketch-curves_of"></a>

### fn `curves_of`

```rust
pub fn curves_of(state: &AppState, type_id: ElementTypeId) -> Option<Vec<SketchCurve>>
```

The curves of a sweep type's profile: those it was drawn with, or lines
along its points.

<a id="cc_app-profile_sketch-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState, type_id: ElementTypeId)
```

Open the profile of sweep type `type_id` in a sketch.

<a id="cc_app-profile_sketch-edit_selected"></a>

### fn `edit_selected`

```rust
pub fn edit_selected(state: &mut AppState)
```

*Edit Profile* from the ribbon: the selected sweep's type.

<a id="cc_app-profile_sketch-is_open"></a>

### fn `is_open`

```rust
pub fn is_open(state: &AppState) -> bool
```

Whether the open sketch is a sweep's or a structural profile, or a
wall's elevation profile (which then takes the central area).

<a id="cc_app-profile_sketch-section_curves"></a>

### fn `section_curves`

```rust
pub fn section_curves(project: &Project, id: ProfileId) -> Option<Vec<SketchCurve>>
```

The curves that draw a sketched structural profile: its outline's, then
each opening's.

<a id="cc_app-profile_sketch-open_section"></a>

### fn `open_section`

```rust
pub fn open_section(state: &mut AppState, id: ProfileId) -> bool
```

Open a sketched structural profile in a sketch (*Edit sketch*);
Whether it opened (a profile whose points do not evaluate does not).

<a id="cc_app-profile_sketch-finish_section"></a>

### fn `finish_section`

```rust
pub fn finish_section(state: &mut AppState)
```

*Finish* on a structural profile's sketch: its outline and openings
written with `profile_set` (nothing when they draw the same loops, from
any start and either way round), then
back to the Profile Manager; a sketch that makes no profile stays open
with the reason.

<a id="cc_app-profile_sketch-leave_section"></a>

### fn `leave_section`

```rust
pub fn leave_section(state: &mut AppState, id: ProfileId)
```

Close a structural profile's sketch and go back to the Profile Manager on
it, with the manager's edits from before the sketch.

<a id="cc_app-profile_sketch-central"></a>

### fn `central`

```rust
pub fn central(ui: &mut Ui, state: &mut AppState)
```

The profile's plane in the central area: the path's point and the axes
(a wall's ends, base, top and levels, with what it hosts), the sketch and
its tools; middle or right drag pans, the wheel zooms, a middle double
click fits.

<a id="mod-cc_app-profiles_dialog"></a>

## `cc_app::profiles_dialog`

<sub>`crates/cc_app/src/profiles_dialog.rs`</sub>

The Profile Manager (*Structure → Profiles*, also *Manage → Profiles*):
the project's structural profiles grouped by material, with a search;
the selected one's outline drawn to fit, its name, material and
dimensions (millimeters on screen, meters to the engine) and its section
properties. *New* makes a profile of a standard shape, *Duplicate* copies
one, *Delete* removes one (with the profile that takes its place in the
types using it) and *Import from catalog* copies rows of the built-in
series in. Every change is a `profile_*` command; OK keeps them, Cancel
undoes them all (`dialog::session`, through `crate::graphics_dialog::Edits`).
What is shown is read back with `profiles_list` and `profile_get`.

**Items:** [`shape_key`](#cc_app-profiles_dialog-shape_key) · [`param_key`](#cc_app-profiles_dialog-param_key) · [`ProfilesDialog`](#cc_app-profiles_dialog-profilesdialog) · [`Catalog`](#cc_app-profiles_dialog-catalog) · [`open`](#cc_app-profiles_dialog-open) · [`section_sketch_open`](#cc_app-profiles_dialog-section_sketch_open) · [`settle_abandoned`](#cc_app-profiles_dialog-settle_abandoned) · [`resume`](#cc_app-profiles_dialog-resume) · [`show`](#cc_app-profiles_dialog-show)

<a id="cc_app-profiles_dialog-shape_key"></a>

### fn `shape_key`

```rust
pub fn shape_key(code: &str) -> String
```

The i18n key of a shape code's name (`profile-shape-cold-lipped-u`).

<a id="cc_app-profiles_dialog-param_key"></a>

### fn `param_key`

```rust
pub fn param_key(name: &str) -> String
```

The i18n key of what a shape parameter measures (`profile-param-bf-top`).

<a id="cc_app-profiles_dialog-profilesdialog"></a>

### struct `ProfilesDialog`

```rust
pub struct ProfilesDialog
```

The open Profile Manager.

**Fields**

- `selected: Option<ProfileId>`
- `catalog: Option<Catalog>`

*Some fields are private.*

<a id="cc_app-profiles_dialog-catalog"></a>

### struct `Catalog`

```rust
pub struct Catalog
```

*Import from catalog*: a series, a filter and the designations picked.

**Fields**

- `series: String`

  The series' code.


*Some fields are private.*

<a id="cc_app-profiles_dialog-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

Open the Profile Manager; not while one of its profile sketches is open
(the manager comes back when that sketch closes).

<a id="cc_app-profiles_dialog-section_sketch_open"></a>

### fn `section_sketch_open`

```rust
pub fn section_sketch_open(state: &AppState) -> bool
```

Whether a structural profile's sketch is open (the manager waits for it).

<a id="cc_app-profiles_dialog-settle_abandoned"></a>

### fn `settle_abandoned`

```rust
pub fn settle_abandoned(state: &mut AppState)
```

Keep the manager's edits when its profile sketch closed without going
back to it (another tool, a palette command…), so the shared dialog
session ends and a later dialog's Cancel undoes only its own edits. The
one place that settles them, run when the tool changes and every frame.

<a id="cc_app-profiles_dialog-resume"></a>

### fn `resume`

```rust
pub fn resume(state: &mut AppState, id: ProfileId, edits: Option<Edits>)
```

Open the manager again on profile `id` after its sketch closes, with
`edits`, the ones it had when the sketch opened (a fresh start if none).

<a id="cc_app-profiles_dialog-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="mod-cc_app-project_template_ui"></a>

## `cc_app::project_template_ui`

<sub>`crates/cc_app/src/project_template_ui.rs`</sub>

Save as Template (*File → Save as Template…*, issue #633): asks whether
the model's elements go along, then where to write the template
(`project_template_save`). The New Project dialog lists the templates of
the templates folder (see `crate::preferences::Preferences::templates_dir`).

**Items:** [`open`](#cc_app-project_template_ui-open) · [`show`](#cc_app-project_template_ui-show) · [`write`](#cc_app-project_template_ui-write)

<a id="cc_app-project_template_ui-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

<a id="cc_app-project_template_ui-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="cc_app-project_template_ui-write"></a>

### fn `write`

```rust
pub(crate) fn write(state: &mut AppState, path: &Path, elements: bool)
```

Run `project_template_save`.

<a id="mod-cc_app-properties"></a>

## `cc_app::properties`

<sub>`crates/cc_app/src/properties.rs`</sub>

Properties palette: instance parameters of the selection, or of the active view.
A header block names what is shown (and its type, with "Edit Type"); below
it, parameters are listed in collapsible sections of a two-column table.

**Items:** [`key`](#cc_app-properties-key) · [`body`](#cc_app-properties-body) · [`MultiSummary`](#cc_app-properties-multisummary) · [`underlay_rows`](#cc_app-properties-underlay_rows) · [`underlay_patch`](#cc_app-properties-underlay_patch) · [`length_drag`](#cc_app-properties-length_drag) · [`size_drag`](#cc_app-properties-size_drag) · [`field_label`](#cc_app-properties-field_label) · [`field_name`](#cc_app-properties-field_name) · [`slope_drag`](#cc_app-properties-slope_drag) · [`paper_drag`](#cc_app-properties-paper_drag) · [`weight_drag`](#cc_app-properties-weight_drag) · [`decimal_paper_drag`](#cc_app-properties-decimal_paper_drag) · [`ParamEdit`](#cc_app-properties-paramedit) · [`param_editor`](#cc_app-properties-param_editor) · [`area_drag`](#cc_app-properties-area_drag) · [`volume_drag`](#cc_app-properties-volume_drag) · [`number_drag`](#cc_app-properties-number_drag) · [`param_value`](#cc_app-properties-param_value)

<a id="cc_app-properties-key"></a>

### fn `key`

```rust
pub(crate) fn key(parts: impl Hash) -> u64
```

<a id="cc_app-properties-body"></a>

### fn `body`

```rust
pub fn body(ui: &mut Ui, state: &mut AppState)
```

The properties of the selection (or the active view), under a header drawn by the caller.

<a id="cc_app-properties-multisummary"></a>

### struct `MultiSummary`

```rust
pub struct MultiSummary
```

The selected elements and their parameters as the multi-selection rows read them, kept while
the document and the selection stay the same (copying and serializing every selected element
each frame is costly for large selections).

*Some fields are private.*

<a id="cc_app-properties-underlay_rows"></a>

### fn `underlay_rows`

```rust
pub fn underlay_rows(ui: &mut Ui, state: &AppState, salt: u64, own: Option<cc_core::LevelId>, enabled: bool, u: &mut cc_core::Underlay) -> bool
```

The rows of an underlay (`cc_core::Underlay`): the plan below and the
plan above (none, the next level, or a level), each looking down or up,
and whether it is printed. `own` is the view's level (left out of the
choices), `None` for a template. Returns whether the user changed it.

<a id="cc_app-properties-underlay_patch"></a>

### fn `underlay_patch`

```rust
pub fn underlay_patch(old: &cc_core::Underlay, new: &cc_core::Underlay) -> serde_json::Value
```

The patch of `view_set` or `template_set` that turns a view's or
template's underlay `old` into `new`. Plans set back to none are
cleared (issue #235): the plain JSON of `new` leaves them out, and a
merge would keep the old ones.

<a id="cc_app-properties-length_drag"></a>

### fn `length_drag`

```rust
pub fn length_drag(value: &mut f64) -> DragValue<'_>
```

Number, name, height and computed area of a room.
Drag value for a length stored in meters, shown and typed in the
project's length unit (a typed unit symbol overrides it).

<a id="cc_app-properties-size_drag"></a>

### fn `size_drag`

```rust
pub fn size_drag(value: &mut f64) -> DragValue<'_>
```

Drag value for a small size stored in meters (a layer, a section's side,
a diameter, a riser): a length in metric projects (see `length_drag`),
inches with a fraction in imperial ones (`3/4"`; a bare number typed is
inches, see `format::parse_size`).

<a id="cc_app-properties-field_label"></a>

### fn `field_label`

```rust
pub fn field_label(field: cc_core::ScheduleField) -> String
```

The header of a schedule field as a label in the current units: `Area
(m²)` in metric projects, `Area` in imperial ones, whose values carry
their own symbols (see `cc_core::ScheduleField::key_in`).

<a id="cc_app-properties-field_name"></a>

### fn `field_name`

```rust
pub fn field_name(project: &cc_core::Project, field: cc_core::ScheduleField) -> String
```

`field_label`, where a project parameter's field is named as the parameter.

<a id="cc_app-properties-slope_drag"></a>

### fn `slope_drag`

```rust
pub fn slope_drag(value: &mut f64) -> DragValue<'_>
```

Drag value for a slope stored as rise over run, shown and typed in the
project's slope unit (`8,3 %`, `4,76°`, `6:12`; a typed unit or ratio
overrides it, see `format::parse_slope`).

<a id="cc_app-properties-paper_drag"></a>

### fn `paper_drag`

```rust
pub fn paper_drag(value: &mut f64) -> DragValue<'_>
```

Drag value for a size on paper stored in millimeters (text heights,
bubbles, gaps, sheet sides): ` mm` after the number in metric
projects; in imperial ones inches with a fraction (`3/32"`), typed in
inches unless a unit says otherwise (see `format::parse_paper`).

<a id="cc_app-properties-weight_drag"></a>

### fn `weight_drag`

```rust
pub fn weight_drag(value: &mut f64) -> DragValue<'_>
```

Drag value for a pen weight stored in millimeters: ` mm` after the
number in metric projects, decimal inches in imperial ones (`0.010"`).

<a id="cc_app-properties-decimal_paper_drag"></a>

### fn `decimal_paper_drag`

```rust
pub fn decimal_paper_drag(value: &mut f64) -> DragValue<'_>
```

Drag value for a paper length shown as decimal inches in imperial
projects (`0.125"`, drafting fill patterns), ` mm` after the number in
metric ones.

<a id="cc_app-properties-paramedit"></a>

### enum `ParamEdit`

```rust
pub enum ParamEdit
```

A new value typed in a `param_editor`.

**Variants**

- `Number(f64)`
- `Text(String)`

<a id="cc_app-properties-param_editor"></a>

### fn `param_editor`

```rust
pub fn param_editor(ui: &mut Ui, p: &cc_core::ComponentParam, number: f64, text: &str, materials: &[String]) -> (Response, Option<ParamEdit>)
```

The widget of a component parameter of any kind: a drag value, a
checkbox, a text box, or a list of its choices or of the project's
materials. Returns its response and the new value when it changed.

<a id="cc_app-properties-area_drag"></a>

### fn `area_drag`

```rust
pub fn area_drag(value: &mut f64) -> DragValue<'_>
```

A number field whose typed text is taken when the field is left (Enter,
Tab or a click elsewhere), not at every key. A value written at every key
goes through the model, which clamps or refuses half-typed numbers, and
the field then shows the model's value in place of the text being typed
(issue 319: `1` read `5`, `0.9` over `0.80` gave `0.9.80`). Dragging
still changes the value as it moves.
Drag value for an area stored in square metres, shown and typed in the
project's area unit (another unit's symbol may be typed).

<a id="cc_app-properties-volume_drag"></a>

### fn `volume_drag`

```rust
pub fn volume_drag(value: &mut f64) -> DragValue<'_>
```

Drag value for a volume stored in cubic metres, shown and typed in the
project's volume unit (see `area_drag`).

<a id="cc_app-properties-number_drag"></a>

### fn `number_drag`

```rust
pub fn number_drag(value: &mut f64) -> DragValue<'_>
```

<a id="cc_app-properties-param_value"></a>

### fn `param_value`

```rust
pub fn param_value(value: &mut f64, kind: cc_core::ParamKind) -> DragValue<'_>
```

Drag value for a component parameter, with the unit of its kind.

<a id="mod-cc_app-property_line_ui"></a>

## `cc_app::property_line_ui`

<sub>`crates/cc_app/src/property_line_ui.rs`</sub>

*Massing & Site → Site → Property Line by Table*: a property line
entered as a table of courses (distance and bearing from true north,
optionally a curve), with its misclosure and area shown live; the same
dialog edits the table of a line already made (*Edit Table…* in its
properties). OK runs `property_line_create` or `property_line_set`.

**Items:** [`Row`](#cc_app-property_line_ui-row) · [`PropertyLineDialog`](#cc_app-property_line_ui-propertylinedialog) · [`open`](#cc_app-property_line_ui-open) · [`open_edit`](#cc_app-property_line_ui-open_edit) · [`show`](#cc_app-property_line_ui-show)

<a id="cc_app-property_line_ui-row"></a>

### struct `Row`

```rust
pub struct Row
```

A row of the table as typed.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `distance: f64`
- `bearing: String`
- `curve: bool`
- `radius: f64`
- `turn: Turn`
- `long: bool`

  The longer arc (more than a half circle), as a sketched curve may be:
  kept as read, not edited in the table.


<a id="cc_app-property_line_ui-propertylinedialog"></a>

### struct `PropertyLineDialog`

```rust
pub struct PropertyLineDialog
```

The table being entered.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `id: Option<ElementId>`

  The line whose table is edited; `None` makes a new one.

- `start: [f64; 2]`
- `rows: Vec<Row>`
- `error: Option<String>`
- `opened: Option<Vec<Row>>`

  The rows as the line had them when the dialog opened on it: OK with
  the same rows sends no courses, so the line is not rebuilt from
  bearings rounded to the second.


<a id="cc_app-property_line_ui-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

Open the dialog for a new line: four courses of a square lot to start from.

<a id="cc_app-property_line_ui-open_edit"></a>

### fn `open_edit`

```rust
pub fn open_edit(state: &mut AppState, id: ElementId)
```

Open the dialog on the table of the property line `id`.

<a id="cc_app-property_line_ui-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="mod-cc_app-recovery"></a>

## `cc_app::recovery`

<sub>`crates/cc_app/src/recovery.rs`</sub>

Autosave and crash recovery of the open project (the files are written by
`cc_core::recovery`): a copy of a project with unsaved changes is written
in the background an interval (a preference: a minute by default, or off)
after its last copy; a clean save, close or
exit removes it; a panic writes a final copy and appends to a crash log;
at start-up, copies left by earlier sessions are offered for restoring.

**Items:** [`data_dir`](#cc_app-recovery-data_dir) · [`folder`](#cc_app-recovery-folder) · [`crash_log`](#cc_app-recovery-crash_log) · [`Recovery`](#cc_app-recovery-recovery) · [`log_panic`](#cc_app-recovery-log_panic) · [`log_event`](#cc_app-recovery-log_event) · [`install_panic_hook`](#cc_app-recovery-install_panic_hook)

<a id="cc_app-recovery-data_dir"></a>

### fn `data_dir`

```rust
pub fn data_dir() -> Option<PathBuf>
```

The app's data folder (where eframe keeps its preferences).

<a id="cc_app-recovery-folder"></a>

### fn `folder`

```rust
pub fn folder() -> Option<PathBuf>
```

The folder of the recovery copies.

<a id="cc_app-recovery-crash_log"></a>

### fn `crash_log`

```rust
pub fn crash_log() -> Option<PathBuf>
```

The crash log: one entry per panic, with its message, place and backtrace,
and per failed graphics start-up or lost GPU device.

<a id="cc_app-recovery-recovery"></a>

### struct `Recovery`

```rust
pub struct Recovery
```

Recovery state of the running session.

*Some fields are private.*

**Methods**

- `pub fn new(dir: Option<PathBuf>) -> Self`

  Recovery in `dir`; the entries already there are offered.

- `pub fn set_interval(&mut self, interval: Option<Duration>)`

  Follow the autosave preference: copies every `interval`, or none (`None`).

- `pub fn tick(&mut self, state: &AppState)`

  Called once a frame: write a copy in the background when it is due,
  remove it once the document has no unsaved changes.

- `pub fn write_now(&mut self, state: &AppState)`

  Write a copy now, on this thread (after a panic, before the app goes).

- `pub fn exit(&mut self)`

  A clean exit: the user saved or chose to discard the changes.

- `pub fn dialog(&mut self, ctx: &egui::Context, state: &mut AppState)`

  The start-up dialog offering the copies of earlier sessions.


<a id="cc_app-recovery-log_panic"></a>

### fn `log_panic`

```rust
pub fn log_panic(info: &std::panic::PanicHookInfo<'_>)
```

Append a panic to the crash log (no recursion, no panics: errors are ignored).

<a id="cc_app-recovery-log_event"></a>

### fn `log_event`

```rust
pub fn log_event(what: &str)
```

Append an event that is not a panic (a failed graphics start-up, a lost
GPU device) to the crash log, without a backtrace; errors are ignored.

<a id="cc_app-recovery-install_panic_hook"></a>

### fn `install_panic_hook`

```rust
pub fn install_panic_hook()
```

Install the panic hook: every panic is logged to the crash log, then
reported as before (on the console, in debug builds).

<a id="mod-cc_app-region_ui"></a>

## `cc_app::region_ui`

<sub>`crates/cc_app/src/region_ui.rs`</sub>

Filled and masking regions in the app: *Annotate → Filled Region* and
*Masking Region* open the sketch mode in the active view (a plan,
ceiling plan, elevation, section, legend or drafting view; curves in the
view's drawing coordinates), and *Finish* runs `filled_region_create` or
`masking_region_create` with the curves. *Edit Boundary* on a selected
region redraws it (`sketch_set`). The properties palette shows the
boundary's line style, the view and the area; Type Properties the fill
of a filled region type.

**Items:** [`takes_openings`](#cc_app-region_ui-takes_openings) · [`start`](#cc_app-region_ui-start) · [`create`](#cc_app-region_ui-create) · [`props`](#cc_app-region_ui-props) · [`type_section`](#cc_app-region_ui-type_section)

<a id="cc_app-region_ui-takes_openings"></a>

### fn `takes_openings`

```rust
pub fn takes_openings(category: Category) -> bool
```

Whether a sketch of `category` takes loops inside its outline as openings.

<a id="cc_app-region_ui-start"></a>

### fn `start`

```rust
pub fn start(state: &mut AppState, category: Category)
```

Start sketching a region of `category` in the active view. A project
without a type of it gets one when the first region is made.

<a id="cc_app-region_ui-create"></a>

### fn `create`

```rust
pub fn create(state: &mut AppState, category: Category, type_id: ElementTypeId, curves: Vec<CurveArg>) -> Option<ElementId>
```

Make the region the curves draw in the active view; returns its id.

<a id="cc_app-region_ui-props"></a>

### fn `props`

```rust
pub fn props(ui: &mut Ui, state: &mut AppState, id: ElementId, region: &Region)
```

The properties of a selected region: its boundary style, view and size.

<a id="cc_app-region_ui-type_section"></a>

### fn `type_section`

```rust
pub fn type_section(ui: &mut Ui, state: &mut AppState, ty: &ElementType)
```

The fill of a filled region type in Type Properties: the foreground
and background patterns and their colors.

<a id="mod-cc_app-render_ui"></a>

## `cc_app::render_ui`

<sub>`crates/cc_app/src/render_ui.rs`</sub>

The render window (*View → Render*): the active 3D view path traced
progressively (`cc_raytracing`), the picture on the left (fitted; the
wheel zooms about the pointer, a drag pans, a double click fits again)
and the view's render settings on the right (quality, output,
environment), with *Save Image…*, *Region*, *Render*, *Stop* and *Close*.
The window is a tool, like a viewer, not a data dialog: it has no Cancel.
A setting is written to the view (`view_set`, through
`crate::engine_edit::view`) only when the user changes one, all of them
under one merge key, so whatever is changed in a session of the window is
one undo step; Close keeps it. It is modal, so the model cannot change
under a running render.
The camera is the one the viewport shows when the window opens (its live
camera, not the one last written to the model). A camera still fitted to
the model, or the default camera of a view never shown, is fitted again
for the render's field of view and aspect, as the viewport fits it to its
own.
Rendering runs on two threads of its own, handed copies of the project,
the view's geometry, the view and its temporary visibility: the render
thread builds the scene and traces it, sending a copy of the linear image
at most four times a second (and the last one); the display thread
exposes and tone maps the newest of those (composited over the previous
image for a region) and hands the picture to the window, so neither the
tracing nor the window waits for that. A stop flag ends the render
between steps: *Stop*, closing the window, a new render and dropping the
window (the app closing, the document replaced) all set it, and nothing
waits for the threads. Each render has its own channels and number, so a
late picture of an earlier render never shows in a later one. Exposure and
tone mapping only change how the linear image is shown: changing them
maps the image again (on a thread) without tracing it again.
*Sun Settings…* hides the window and opens the Sun Settings dialog on the
view; when that closes (OK or Cancel) the window opens again on the same
view and camera, without the picture (the light changed).

**Items:** [`Resume`](#cc_app-render_ui-resume) · [`RenderWindow`](#cc_app-render_ui-renderwindow) · [`open`](#cc_app-render_ui-open) · [`open_for`](#cc_app-render_ui-open_for) · [`show`](#cc_app-render_ui-show)

<a id="cc_app-render_ui-resume"></a>

### struct `Resume`

```rust
pub struct Resume
```

What the window keeps of how it was opened (also while Sun Settings,
opened from it, are open).

**Traits:** `Debug`, `Clone`, `Copy`

*Some fields are private.*

<a id="cc_app-render_ui-renderwindow"></a>

### struct `RenderWindow`

```rust
pub struct RenderWindow
```

The open render window.

*Some fields are private.*

<a id="cc_app-render_ui-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

Open the window on the active view (when it is a 3D view).

<a id="cc_app-render_ui-open_for"></a>

### fn `open_for`

```rust
pub fn open_for(state: &mut AppState, view: ViewId)
```

Open the window on `view`, with the camera its viewport shows now.

<a id="cc_app-render_ui-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="mod-cc_app-revisions_ui"></a>

## `cc_app::revisions_ui`

<sub>`crates/cc_app/src/revisions_ui.rs`</sub>

Revisions in the application: the Revisions dialog (*View → Revisions*:
the project's sequence of revisions with their dates, descriptions,
who they are issued to and by, and whether they are issued; how they
are numbered), the Revision Cloud tool (a sketch in the active view,
`revision_cloud_create`) and the revision row of a selected cloud.
Every change goes through the engine's commands; OK keeps the dialog's
changes, Cancel undoes them.

**Items:** [`RevisionsDialog`](#cc_app-revisions_ui-revisionsdialog) · [`open`](#cc_app-revisions_ui-open) · [`show`](#cc_app-revisions_ui-show) · [`props`](#cc_app-revisions_ui-props)

<a id="cc_app-revisions_ui-revisionsdialog"></a>

### struct `RevisionsDialog`

```rust
pub struct RevisionsDialog
```

The open Revisions dialog.

*Some fields are private.*

<a id="cc_app-revisions_ui-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

<a id="cc_app-revisions_ui-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="cc_app-revisions_ui-props"></a>

### fn `props`

```rust
pub fn props(ui: &mut Ui, state: &mut AppState, id: ElementId, cloud: &Region)
```

The properties of a selected revision cloud: its revision and view.

<a id="mod-cc_app-ribbon"></a>

## `cc_app::ribbon`

<sub>`crates/cc_app/src/ribbon.rs`</sub>

Ribbon, options bar and status bar.

**Items:** [`category_icon`](#cc_app-ribbon-category_icon) · [`env_group`](#cc_app-ribbon-env_group) · [`sketch_group`](#cc_app-ribbon-sketch_group) · [`sketch_stacks`](#cc_app-ribbon-sketch_stacks) · [`sketching`](#cc_app-ribbon-sketching) · [`quick_access`](#cc_app-ribbon-quick_access) · [`command_tooltip`](#cc_app-ribbon-command_tooltip) · [`key_cap`](#cc_app-ribbon-key_cap) · [`ribbon`](#cc_app-ribbon-ribbon) · [`dimension_icon`](#cc_app-ribbon-dimension_icon) · [`selected_text`](#cc_app-ribbon-selected_text) · [`env_stacks`](#cc_app-ribbon-env_stacks) · [`places`](#cc_app-ribbon-places) · [`plugin_file_entries`](#cc_app-ribbon-plugin_file_entries) · [`options_bar`](#cc_app-ribbon-options_bar) · [`status_bar`](#cc_app-ribbon-status_bar)

<a id="cc_app-ribbon-category_icon"></a>

### fn `category_icon`

```rust
pub fn category_icon(category: Category) -> Icon
```

Icon of a model category, shared by the ribbon, options bar and browser.

<a id="cc_app-ribbon-env_group"></a>

### fn `env_group`

```rust
pub fn env_group(ui: &mut Ui, state: &mut AppState, caption: String, commands: &[UiCommand])
```

A group of the component environment's ribbon.

<a id="cc_app-ribbon-sketch_group"></a>

### fn `sketch_group`

```rust
pub fn sketch_group(ui: &mut Ui, state: &mut AppState, caption: String, highlight: bool, commands: &[UiCommand])
```

A group of large buttons, on the accent ground when `highlight`.

<a id="cc_app-ribbon-sketch_stacks"></a>

### fn `sketch_stacks`

```rust
pub fn sketch_stacks(ui: &mut Ui, state: &mut AppState, caption: String, highlight: bool, families: &[&[UiCommand]])
```

A group of small buttons in columns, on the accent ground when `highlight`.

<a id="cc_app-ribbon-sketching"></a>

### fn `sketching`

```rust
pub fn sketching(state: &AppState) -> bool
```

Whether the main ribbon shows an open sketch: its Modify tab becomes
*Modify | Create Boundary: …* with the sketch's tools, and the other tabs
wait until it is finished or cancelled (the component environment keeps
its own ribbon).

<a id="cc_app-ribbon-quick_access"></a>

### fn `quick_access`

```rust
pub fn quick_access(state: &AppState) -> Vec<UiCommand>
```

The quick access toolbar's commands after Undo and Redo: the user's
(`Preferences::quick_access`, unknown ids skipped) or the default set.

<a id="cc_app-ribbon-command_tooltip"></a>

### fn `command_tooltip`

```rust
pub fn command_tooltip(response: Response, state: &AppState, command: UiCommand, why: Option<String>) -> Response
```

The rich tooltip of a command: title and shortcut, what it does, why it
is unavailable, and the engine command that scripts call for the same change.
With detailed tooltips off (a preference), only the title, shortcut and
why it is unavailable.
The tooltip also comes with a right-click menu that adds the command to
the quick access toolbar, or removes it from there.

<a id="cc_app-ribbon-key_cap"></a>

### fn `key_cap`

```rust
pub(crate) fn key_cap(ui: &mut Ui, keys: &str) -> egui::Response
```

A keyboard shortcut drawn as a key cap.

<a id="cc_app-ribbon-ribbon"></a>

### fn `ribbon`

```rust
pub fn ribbon(ui: &mut Ui, state: &mut AppState)
```

<a id="cc_app-ribbon-dimension_icon"></a>

### fn `dimension_icon`

```rust
pub fn dimension_icon(mode: DimensionMode) -> Icon
```

<a id="cc_app-ribbon-selected_text"></a>

### fn `selected_text`

```rust
pub fn selected_text(state: &AppState) -> Option<cc_core::ElementId>
```

The text note selected alone, if any.

<a id="cc_app-ribbon-env_stacks"></a>

### fn `env_stacks`

```rust
pub fn env_stacks(ui: &mut Ui, state: &mut AppState, caption: String, families: &[&[UiCommand]])
```

Families of small buttons, each starting its own column.
A captioned group of small buttons in columns (a contextual ribbon's).

<a id="cc_app-ribbon-places"></a>

### fn `places`

```rust
pub fn places(tool: &Tool) -> bool
```

Whether `tool` has its own *Modify | Place …* tab, with its drawing
modes, that the ribbon opens while it is active.

<a id="cc_app-ribbon-plugin_file_entries"></a>

### fn `plugin_file_entries`

```rust
pub(crate) fn plugin_file_entries(ui: &mut Ui, state: &mut AppState, export: bool)
```

The loaded plugins' exporters (`export`) or importers after the built-in
entries of an Export or Import group: a separator, then one button each,
its tooltip naming the plugin. A click asks for the file first (see
`crate::plugins_ui::run_file_entry`).

<a id="cc_app-ribbon-options_bar"></a>

### fn `options_bar`

```rust
pub fn options_bar(ui: &mut Ui, state: &mut AppState)
```

<a id="cc_app-ribbon-status_bar"></a>

### fn `status_bar`

```rust
pub fn status_bar(ui: &mut Ui, state: &mut AppState)
```

<a id="mod-cc_app-room_colors_ui"></a>

## `cc_app::room_colors_ui`

<sub>`crates/cc_app/src/room_colors_ui.rs`</sub>

Room colors in the application: the *Room Colors* row of a floor plan's
properties (by which value, or none) and the Room Colors dialog (the
color of each value, the legend's title, place and ranges). Every change
is a `room_colors_set`; the dialog's OK keeps them, Cancel undoes them.

**Items:** [`applies`](#cc_app-room_colors_ui-applies) · [`rows`](#cc_app-room_colors_ui-rows) · [`RoomColorsDialog`](#cc_app-room_colors_ui-roomcolorsdialog) · [`open`](#cc_app-room_colors_ui-open) · [`show`](#cc_app-room_colors_ui-show)

<a id="cc_app-room_colors_ui-applies"></a>

### fn `applies`

```rust
pub fn applies(state: &AppState, view: ViewId) -> bool
```

Whether `view` can color its rooms (a floor plan of the architecture).

<a id="cc_app-room_colors_ui-rows"></a>

### fn `rows`

```rust
pub fn rows(ui: &mut Ui, state: &mut AppState, id: ViewId)
```

The *Room Colors* rows of a floor plan's properties: the value that
colors its rooms (or none) and the button that opens the dialog.

<a id="cc_app-room_colors_ui-roomcolorsdialog"></a>

### struct `RoomColorsDialog`

```rust
pub struct RoomColorsDialog
```

The open Room Colors dialog of a plan.

*Some fields are private.*

<a id="cc_app-room_colors_ui-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState, view: ViewId)
```

<a id="cc_app-room_colors_ui-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="mod-cc_app-run_section_ui"></a>

## `cc_app::run_section_ui`

<sub>`crates/cc_app/src/run_section_ui.rs`</sub>

Drawing pipes, conduits and cable trays in sections and elevations. The
runs lie in a plane parallel to the view: at the depth of the run the
chain starts on, else (in a section) on the cut plane, so vertical runs
and the runs they join are drawn as they are seen. Clicks chain runs
like the plan tool; a click on a run seen in the view joins it there.

**Items:** [`hosts`](#cc_app-run_section_ui-hosts) · [`level_under`](#cc_app-run_section_ui-level_under) · [`tool`](#cc_app-run_section_ui-tool)

<a id="cc_app-run_section_ui-hosts"></a>

### fn `hosts`

```rust
pub fn hosts(view: &View) -> bool
```

Whether runs are drawn in `view`: sections and elevations.

<a id="cc_app-run_section_ui-level_under"></a>

### fn `level_under`

```rust
pub fn level_under(project: &Project, z: f64) -> Option<LevelId>
```

The level a run whose lower end is at `z` belongs to: the highest level at
or below it, else the lowest.

<a id="cc_app-run_section_ui-tool"></a>

### fn `tool`

```rust
pub fn tool(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, view: &View, type_id: ElementTypeId, run: Run, xf: &Xf, drawing: &Drawing2D)
```

The Pipe, Conduit and Cable Tray tools in a section or elevation.

<a id="mod-cc_app-scale_picker"></a>

## `cc_app::scale_picker`

<sub>`crates/cc_app/src/scale_picker.rs`</sub>

The scale of a view or view template: "Custom…", then the usual scales and the current one
when it is not among them. "Custom…" turns the list into a field for any scale (`1:30`, `30`
or an imperial label, read by `cc_core::scale::parse`).

**Items:** [`show`](#cc_app-scale_picker-show)

<a id="cc_app-scale_picker-show"></a>

### fn `show`

```rust
pub fn show(ui: &mut Ui, id_salt: impl Hash + std::fmt::Debug, system: MeasurementSystem, scale: &mut u32) -> bool
```

Pick `scale` (the ratio N of 1:N); true when it changed this frame.

<a id="mod-cc_app-schedule_ui"></a>

## `cc_app::schedule_ui`

<sub>`crates/cc_app/src/schedule_ui.rs`</sub>

Schedule (table) view, its definition dialog (fields, filter, sorting and
grouping, formatting, appearance) and CSV export.

**Items:** [`Tab`](#cc_app-schedule_ui-tab) · [`open`](#cc_app-schedule_ui-open) · [`props`](#cc_app-schedule_ui-props) · [`show`](#cc_app-schedule_ui-show) · [`dialog`](#cc_app-schedule_ui-dialog)

<a id="cc_app-schedule_ui-tab"></a>

### enum `Tab`

```rust
pub enum Tab
```

The pages of the schedule definition dialog.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`

**Variants**

- `Fields`
- `Filter`
- `Sorting`
- `Formatting`
- `Appearance`

**Methods**

- `pub const ALL: [Tab; 5]`
- `pub fn label(self) -> String`

<a id="cc_app-schedule_ui-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState, view: ViewId, tab: Tab)
```

Open the definition dialog of schedule `view` on `tab`.

<a id="cc_app-schedule_ui-props"></a>

### fn `props`

```rust
pub fn props(ui: &mut Ui, state: &mut AppState, view: ViewId)
```

The rows of a schedule's properties: one per page of its definition, each with its *Edit* button.

<a id="cc_app-schedule_ui-show"></a>

### fn `show`

```rust
pub fn show(ui: &mut Ui, state: &mut AppState, view_id: ViewId)
```

<a id="cc_app-schedule_ui-dialog"></a>

### fn `dialog`

```rust
pub fn dialog(ctx: &Context, state: &mut AppState)
```

The definition of the schedule being edited: fields, filter, sorting and
grouping, formatting and appearance, a page each.

<a id="mod-cc_app-section_box_ui"></a>

## `cc_app::section_box_ui`

<sub>`crates/cc_app/src/section_box_ui.rs`</sub>

The section box of a 3D view on screen: its edges drawn over the image
and, with the Select tool, a grip in the middle of each side that a drag
moves along the side's normal (see `cc_core::section_box`). The cut
follows the drag live; the box is set when the drag ends, one undo step.

**Items:** [`Input`](#cc_app-section_box_ui-input) · [`side_name`](#cc_app-section_box_ui-side_name) · [`input`](#cc_app-section_box_ui-input) · [`paint`](#cc_app-section_box_ui-paint)

<a id="cc_app-section_box_ui-input"></a>

### struct `Input`

```rust
pub struct Input
```

What the pointer did with the box this frame.

**Traits:** `Default`

**Fields**

- `taking: bool`

  A grip is dragged: no orbit, pick or selection box.

- `preview: Option<SectionBox>`

  The box as dragged, for the renderer and the outline.

- `set: Option<(BoxSide, f64)>`

  The drag ended: the side moved and how far (meters, out of the box).


<a id="cc_app-section_box_ui-side_name"></a>

### fn `side_name`

```rust
pub fn side_name(side: BoxSide) -> &'static str
```

A side's name, as `section_box_set` takes it.

<a id="cc_app-section_box_ui-input"></a>

### fn `input`

```rust
pub fn input(ui: &Ui, resp: &Response, view: ViewId, b: &SectionBox, frame: &Frame, select: bool) -> Input
```

Read the pointer over the box of 3D view `view` (active, with the
Select tool `select`): a grip pressed starts a drag, held it previews
the box, released it sets it.

<a id="cc_app-section_box_ui-paint"></a>

### fn `paint`

```rust
pub fn paint(painter: &Painter, view: ViewId, b: &SectionBox, frame: &Frame, select: bool, input: &Input)
```

Draw the box over the 3D image: its twelve edges and, with the Select
tool, its grips (the one dragged highlighted, with its offset).

<a id="mod-cc_app-section_mark"></a>

## `cc_app::section_mark`

<sub>`crates/cc_app/src/section_mark.rs`</sub>

Section marks in plans: picked with the Select tool, moved by dragging,
their ends and the pieces of a split line dragged by their handles,
flipped with Space. Every change goes through `view_set`.

**Items:** [`open`](#cc_app-section_mark-open) · [`select`](#cc_app-section_mark-select) · [`Part`](#cc_app-section_mark-part) · [`flip`](#cc_app-section_mark-flip) · [`set_split`](#cc_app-section_mark-set_split)

<a id="cc_app-section_mark-open"></a>

### fn `open`

```rust
pub fn open(resp: &Response, state: &mut AppState, xf: &Xf, drawing: &Drawing2D) -> bool
```

A double click on a section mark or an elevation marker opens its view
(also when it follows a click so closely that it counts as a triple one).
Returns whether it did.

<a id="cc_app-section_mark-select"></a>

### fn `select`

```rust
pub fn select(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, xf: &Xf, drawing: &Drawing2D) -> bool
```

Section marks under the Select tool in a plan. Returns `true` when they
took the pointer this frame (the element selection is left alone).

<a id="cc_app-section_mark-part"></a>

### enum `Part`

```rust
pub enum Part
```

What a drag of a section mark holds.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Variants**

- `Body`

  The whole mark, moved.

- `End { at_start: bool, fixed: DVec2 }`

  One end; `fixed` is the other.

- `Segment { at_start: bool }`

  The inner end of a split line's piece next to the start or the end.


<a id="cc_app-section_mark-flip"></a>

### fn `flip`

```rust
pub fn flip(state: &mut AppState) -> bool
```

Turn the selected section to look the other way (Space).

<a id="cc_app-section_mark-set_split"></a>

### fn `set_split`

```rust
pub fn set_split(state: &mut AppState, view: ViewId, split: bool)
```

Split the section's line (a piece next to each head, a quarter of it
long), or draw it whole again.

<a id="mod-cc_app-settings"></a>

## `cc_app::settings`

<sub>`crates/cc_app/src/settings.rs`</sub>

Building blocks of settings pages: a dialog body with a sidebar of pages
beside the page shown (the Preferences window), a page title with what
the page holds, groups of setting rows (the setting's name and what it
does on the left, its control on the right, a divider between rows),
switches, segmented choices, framed combo boxes and buttons, folder
fields and the picture cards of the theme.
Every control reports its role and label (`Response::widget_info`), so
the UI tests find a switch as a checkbox by the setting's name.

**Items:** [`SIDEBAR_WIDTH`](#cc_app-settings-sidebar_width) · [`Pane`](#cc_app-settings-pane) · [`sidebar_layout`](#cc_app-settings-sidebar_layout) · [`nav_item`](#cc_app-settings-nav_item) · [`page`](#cc_app-settings-page) · [`group`](#cc_app-settings-group) · [`divider`](#cc_app-settings-divider) · [`setting`](#cc_app-settings-setting) · [`setting_row`](#cc_app-settings-setting_row) · [`list_row`](#cc_app-settings-list_row) · [`note`](#cc_app-settings-note) · [`switch`](#cc_app-settings-switch) · [`switch_setting`](#cc_app-settings-switch_setting) · [`framed`](#cc_app-settings-framed) · [`combo`](#cc_app-settings-combo) · [`button`](#cc_app-settings-button) · [`Segment`](#cc_app-settings-segment) · [`segmented`](#cc_app-settings-segmented) · [`theme_cards`](#cc_app-settings-theme_cards) · [`path_box`](#cc_app-settings-path_box) · [`field`](#cc_app-settings-field) · [`text_edit`](#cc_app-settings-text_edit) · [`columns`](#cc_app-settings-columns) · [`columns_n`](#cc_app-settings-columns_n) · [`file_box`](#cc_app-settings-file_box) · [`combo_items`](#cc_app-settings-combo_items) · [`drag`](#cc_app-settings-drag) · [`drag_wide`](#cc_app-settings-drag_wide) · [`value_row`](#cc_app-settings-value_row) · [`callout`](#cc_app-settings-callout) · [`tabs`](#cc_app-settings-tabs) · [`list_title`](#cc_app-settings-list_title) · [`badge`](#cc_app-settings-badge) · [`card`](#cc_app-settings-card) · [`card_header`](#cc_app-settings-card_header) · [`ROW_PAD_X`](#cc_app-settings-row_pad_x) · [`CELL_GAP`](#cc_app-settings-cell_gap) · [`card_row`](#cc_app-settings-card_row) · [`cell`](#cc_app-settings-cell) · [`empty_state`](#cc_app-settings-empty_state) · [`icon_button`](#cc_app-settings-icon_button) · [`line_sample`](#cc_app-settings-line_sample) · [`paint_line_sample`](#cc_app-settings-paint_line_sample)

<a id="cc_app-settings-sidebar_width"></a>

### const `SIDEBAR_WIDTH`

```rust
pub const SIDEBAR_WIDTH: f32
```

Width of the sidebar of pages.

<a id="cc_app-settings-pane"></a>

### enum `Pane`

```rust
pub enum Pane
```

Which side of a `sidebar_layout` is being drawn.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Sidebar`
- `Page`

<a id="cc_app-settings-sidebar_layout"></a>

### fn `sidebar_layout`

```rust
pub fn sidebar_layout(ui: &mut Ui, title: &str, height: f32, mut pane: impl FnMut(&mut Ui, Pane))
```

A dialog body (of a `Dialog::flush` dialog) as a sidebar of pages under
`title` beside the page: `pane` draws the sidebar's items and then the
page, both `height` tall. The page is padded; a long page scrolls in a
`page`.

<a id="cc_app-settings-nav_item"></a>

### fn `nav_item`

```rust
pub fn nav_item(ui: &mut Ui, icon: Icon, label: &str, selected: bool) -> egui::Response
```

An item of the sidebar: its icon and name, the page shown highlighted.

<a id="cc_app-settings-page"></a>

### fn `page`

```rust
pub fn page(ui: &mut Ui, id: impl std::hash::Hash + std::fmt::Debug, title: &str, description: &str, scroll: bool, add: impl FnOnce(&mut Ui))
```

The page: its title and what it holds, a divider, and `add` drawing the
page's settings in a scroll area (`scroll`: false when `add` scrolls a
part of the page itself, under a search field for instance).

<a id="cc_app-settings-group"></a>

### fn `group`

```rust
pub fn group(ui: &mut Ui, title: &str)
```

A group heading: small muted capitals with space above.

<a id="cc_app-settings-divider"></a>

### fn `divider`

```rust
pub fn divider(ui: &mut Ui)
```

A thin line across the page, between settings.

<a id="cc_app-settings-setting"></a>

### fn `setting`

```rust
pub fn setting<R>(ui: &mut Ui, title: &str, description: Option<&str>, control: impl FnOnce(&mut Ui) -> R) -> R
```

A setting: its name and what it does (wrapped) on the left, `control`
on the right (laid out right to left, centered on the text), then a
divider.

<a id="cc_app-settings-setting_row"></a>

### fn `setting_row`

```rust
pub fn setting_row<R>(ui: &mut Ui, title: &str, description: Option<&str>, control: impl FnOnce(&mut Ui) -> R) -> R
```

A `setting` without the divider under it: something more of the
setting follows (call `divider` after it).

<a id="cc_app-settings-list_row"></a>

### fn `list_row`

```rust
pub fn list_row<R>(ui: &mut Ui, title: &str, control: impl FnOnce(&mut Ui) -> R) -> R
```

A row of a long list (the commands and their keys): a `setting` with
less space around it.

<a id="cc_app-settings-note"></a>

### fn `note`

```rust
pub fn note(ui: &mut Ui, text: &str)
```

A text under the settings, in small muted type (what a group does).

<a id="cc_app-settings-switch"></a>

### fn `switch`

```rust
pub fn switch(ui: &mut Ui, on: &mut bool, label: &str) -> egui::Response
```

An on/off switch for a setting named `label` (reported as a checkbox).

<a id="cc_app-settings-switch_setting"></a>

### fn `switch_setting`

```rust
pub fn switch_setting(ui: &mut Ui, title: &str, description: Option<&str>, on: &mut bool) -> egui::Response
```

A `setting` turned on and off by a `switch`.

<a id="cc_app-settings-framed"></a>

### fn `framed`

```rust
pub fn framed(ui: &mut Ui)
```

Make the combo boxes, buttons and text fields drawn in `ui` framed and
filled like fields, as they stand on the page and not in a table.

<a id="cc_app-settings-combo"></a>

### fn `combo`

```rust
pub fn combo<T: PartialEq + Copy>(ui: &mut Ui, id: impl std::hash::Hash + std::fmt::Debug, width: f32, value: &mut T, options: impl IntoIterator<Item = T>, label: impl Fn(T) -> String) -> bool
```

A framed combo box `width` wide choosing among `options`.

<a id="cc_app-settings-button"></a>

### fn `button`

```rust
pub fn button(ui: &mut Ui, enabled: bool, text: &str) -> egui::Response
```

A framed button.

<a id="cc_app-settings-segment"></a>

### struct `Segment`

```rust
pub struct Segment<T>
```

One option of a `segmented` control: what it shows, at what size, and
its name (its tooltip and accessible label when it shows something else).

**Fields**

- `value: T`
- `text: String`
- `text_size: f32`
- `name: String`

<a id="cc_app-settings-segmented"></a>

### fn `segmented`

```rust
pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: Vec<Segment<T>>) -> bool
```

Options side by side in one pill, the chosen one raised.

<a id="cc_app-settings-theme_cards"></a>

### fn `theme_cards`

```rust
pub fn theme_cards(ui: &mut Ui, value: &mut ThemeChoice)
```

The theme as three picture cards (light, dark, the system's), each a
small window drawn in that theme's colors, the chosen one outlined.

<a id="cc_app-settings-path_box"></a>

### fn `path_box`

```rust
pub fn path_box(ui: &mut Ui, path: Option<&Path>, empty: &str, missing_text: &str)
```

A folder as a field-like box: its icon and path (shortened to fit,
whole on hover), or `empty`; a folder that is gone is marked `missing`.

<a id="cc_app-settings-field"></a>

### fn `field`

```rust
pub fn field<R>(ui: &mut Ui, label: &str, hint: Option<&str>, add: impl FnOnce(&mut Ui) -> R) -> R
```

A form field: its name above `add` (an input as wide as the form, see
`text_edit`), and what it is for under it.

<a id="cc_app-settings-text_edit"></a>

### fn `text_edit`

```rust
pub fn text_edit(text: &mut String, width: f32) -> egui::TextEdit<'_>
```

A one-line text input of a form, `width` wide (`f32::INFINITY`: the whole row).

<a id="cc_app-settings-columns"></a>

### fn `columns`

```rust
pub fn columns(ui: &mut Ui, gap: f32, column: impl FnMut(&mut Ui, usize))
```

Two columns of fields side by side, `gap` apart; `column` draws column 0 then 1.

<a id="cc_app-settings-columns_n"></a>

### fn `columns_n`

```rust
pub fn columns_n(ui: &mut Ui, n: usize, gap: f32, mut column: impl FnMut(&mut Ui, usize))
```

`n` columns of fields side by side, `gap` apart; `column` draws each in turn.

<a id="cc_app-settings-file_box"></a>

### fn `file_box`

```rust
pub fn file_box(ui: &mut Ui, icon: Icon, name: &str)
```

The file a dialog works on: its icon and name in a box across the form.

<a id="cc_app-settings-combo_items"></a>

### fn `combo_items`

```rust
pub fn combo_items<T: PartialEq + Copy>(ui: &mut Ui, id: impl std::hash::Hash + std::fmt::Debug, width: f32, value: &mut T, items: &[(T, String)]) -> bool
```

A framed combo box choosing among `items` (value and name).

<a id="cc_app-settings-drag"></a>

### fn `drag`

```rust
pub fn drag(ui: &mut Ui, value: egui::DragValue<'_>) -> egui::Response
```

A framed number field.

<a id="cc_app-settings-drag_wide"></a>

### fn `drag_wide`

```rust
pub fn drag_wide(ui: &mut Ui, value: egui::DragValue<'_>) -> egui::Response
```

A framed number field as wide as the form's column (in a `field`).

<a id="cc_app-settings-value_row"></a>

### fn `value_row`

```rust
pub fn value_row(ui: &mut Ui, title: &str, value: &str)
```

A setting that only shows a value (a result), in the value's weight.

<a id="cc_app-settings-callout"></a>

### fn `callout`

```rust
pub fn callout(ui: &mut Ui, color: Color32, text: &str)
```

A message across the form in a tinted box: `color` is its tone
(`PALETTE.warning`, `danger`, `success`, or `text_muted` for a note).

<a id="cc_app-settings-tabs"></a>

### fn `tabs`

```rust
pub fn tabs<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, items: &[(T, String)])
```

Tabs as a row of names over a line, the current one underlined in the accent.

<a id="cc_app-settings-list_title"></a>

### fn `list_title`

```rust
pub fn list_title(ui: &mut Ui, title: &str, count: Option<usize>, actions: impl FnOnce(&mut Ui))
```

A section title over a list, with a count and room on the right for
its buttons (`actions`, laid out right to left).

<a id="cc_app-settings-badge"></a>

### fn `badge`

```rust
pub fn badge(ui: &mut Ui, text: &str, color: Color32) -> egui::Response
```

A small rounded label in `color` on a tint of it.

<a id="cc_app-settings-card"></a>

### fn `card`

```rust
pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R
```

A bordered card holding the rows of a list (`card_row`).

<a id="cc_app-settings-card_header"></a>

### fn `card_header`

```rust
pub fn card_header(ui: &mut Ui, columns: &[(f32, String)])
```

The column names of a card: each name and the x where its cell starts
(from the left of the row content, as the rows lay out their cells).

<a id="cc_app-settings-row_pad_x"></a>

### const `ROW_PAD_X`

```rust
pub const ROW_PAD_X: f32
```

Space at the left and right of the rows of a card.

<a id="cc_app-settings-cell_gap"></a>

### const `CELL_GAP`

```rust
pub const CELL_GAP: f32
```

Space between the cells of a card row.

<a id="cc_app-settings-card_row"></a>

### fn `card_row`

```rust
pub fn card_row<R>(ui: &mut Ui, id: impl std::hash::Hash + std::fmt::Debug, height: f32, selected: bool, last: bool, add: impl FnOnce(&mut Ui) -> R) -> (R, egui::Response)
```

A row of a card, `height` tall: highlighted when `selected`, tinted
when hovered; `add` lays the cells out left to right (centered). The
response is the row background (a click on it), and a divider follows
unless it is the `last`.

<a id="cc_app-settings-cell"></a>

### fn `cell`

```rust
pub fn cell<R>(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui) -> R) -> R
```

A cell of a card row, `width` wide (its content left to right, centered).

<a id="cc_app-settings-empty_state"></a>

### fn `empty_state`

```rust
pub fn empty_state(ui: &mut Ui, icon: Icon, text: &str)
```

A message in the middle of an empty list.

<a id="cc_app-settings-icon_button"></a>

### fn `icon_button`

```rust
pub fn icon_button(ui: &mut Ui, icon: Icon, label: &str, enabled: bool, danger: bool) -> egui::Response
```

A small square button with `icon` (and `label` as its tooltip and
accessible name); `danger` tints it red on hover.

<a id="cc_app-settings-line_sample"></a>

### fn `line_sample`

```rust
pub fn line_sample(ui: &mut Ui, size: egui::Vec2, weight_mm: f64, color: Color32, dashes_mm: &[f64]) -> egui::Response
```

A line as it prints: `weight_mm` thick, in `color`, dashed by `dashes_mm`
(dash, gap, …), across a strip of white paper.

<a id="cc_app-settings-paint_line_sample"></a>

### fn `paint_line_sample`

```rust
pub fn paint_line_sample(painter: &egui::Painter, rect: Rect, weight_mm: f64, color: Color32, dashes_mm: &[f64])
```

`line_sample` painted in `rect`.

<a id="mod-cc_app-sheet"></a>

## `cc_app::sheet`

<sub>`crates/cc_app/src/sheet.rs`</sub>

Sheet composer: paper, title block and placed viewports.

**Items:** [`show`](#cc_app-sheet-show) · [`crop_side_moved`](#cc_app-sheet-crop_side_moved) · [`crop_from_sheet`](#cc_app-sheet-crop_from_sheet)

<a id="cc_app-sheet-show"></a>

### fn `show`

```rust
pub fn show(ui: &mut Ui, state: &mut AppState, sheet_id: ViewId)
```

<a id="cc_app-sheet-crop_side_moved"></a>

### fn `crop_side_moved`

```rust
pub(crate) fn crop_side_moved(r: cc_core::CropBox, side: usize, at: DVec2) -> cc_core::CropBox
```

`r` (sheet millimeters) with side `side` moved to `at`, stopping short of
the opposite side.

<a id="cc_app-sheet-crop_from_sheet"></a>

### fn `crop_from_sheet`

```rust
pub(crate) fn crop_from_sheet(state: &mut AppState, sheet_id: ViewId, index: usize, crop: cc_views::PlacedCrop, side: usize, to: cc_core::CropBox)
```

Crop the view of viewport `index` of sheet `sheet_id` to `to` (sheet
millimeters; `crop` is where it was), as dragging side `side` of its crop
on the sheet (issue #655): the view gets that crop with Crop View on, and
the viewport moves so the sides not dragged stay where they were on the
sheet. One undo step.

<a id="mod-cc_app-sheet_props"></a>

## `cc_app::sheet_props`

<sub>`crates/cc_app/src/sheet_props.rs`</sub>

A sheet's rows in the properties palette: its number, title block,
paper and issue date, and the title block's per-sheet fields. Each
change runs `sheet_set` (through `crate::engine_edit::sheet`).

**Items:** [`today_iso`](#cc_app-sheet_props-today_iso) · [`rows`](#cc_app-sheet_props-rows) · [`fields_section`](#cc_app-sheet_props-fields_section) · [`title_block_error`](#cc_app-sheet_props-title_block_error)

<a id="cc_app-sheet_props-today_iso"></a>

### fn `today_iso`

```rust
pub fn today_iso() -> String
```

Today as `YYYY-MM-DD`.

<a id="cc_app-sheet_props-rows"></a>

### fn `rows`

```rust
pub fn rows(ui: &mut Ui, state: &mut AppState, id: ViewId)
```

The sheet's own rows (inside its properties section).

<a id="cc_app-sheet_props-fields_section"></a>

### fn `fields_section`

```rust
pub fn fields_section(ui: &mut Ui, state: &mut AppState, id: ViewId)
```

One row per per-sheet field: empty shows (and uses) the type's text.

<a id="cc_app-sheet_props-title_block_error"></a>

### fn `title_block_error`

```rust
pub fn title_block_error(state: &AppState) -> Option<String>
```

The first piece of the active sheet's title block that does not draw,
as a status bar message.

<a id="mod-cc_app-side_panels"></a>

## `cc_app::side_panels`

<sub>`crates/cc_app/src/side_panels.rs`</sub>

The side panels, Project Browser and Properties: docked on either side of
the window, stacked in one column or each in a column of its own. A panel
moves by dragging its header onto a side or another panel, or from the
header's context menu; the layout is a preference (`PanelLayout`).

**Items:** [`Pane`](#cc_app-side_panels-pane) · [`Side`](#cc_app-side_panels-side) · [`PanelLayout`](#cc_app-side_panels-panellayout) · [`Target`](#cc_app-side_panels-target) · [`show`](#cc_app-side_panels-show) · [`menu`](#cc_app-side_panels-menu) · [`target_at`](#cc_app-side_panels-target_at)

<a id="cc_app-side_panels-pane"></a>

### enum `Pane`

```rust
pub enum Pane
```

A side panel.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`

**Variants**

- `Browser`
- `Properties`

**Methods**

- `pub const ALL: [Pane; 2]`
- `pub fn title(self) -> String`

<a id="cc_app-side_panels-side"></a>

### enum `Side`

```rust
pub enum Side
```

A side of the window.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`

**Variants**

- `Left`
- `Right`

<a id="cc_app-side_panels-panellayout"></a>

### struct `PanelLayout`

```rust
pub struct PanelLayout
```

Where the panels are: the columns on each side, from the window's edge
inward, each stacking its panels top to bottom. Every panel is in exactly
one column and no column is empty.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`, `Default`

**Fields**

- `left: Vec<Vec<Pane>>`
- `right: Vec<Vec<Pane>>`

**Methods**

- `pub fn side(&self, side: Side) -> &Vec<Vec<Pane>>`
- `pub fn find(&self, pane: Pane) -> Option<(Side, usize, usize)>`

  The side, column (from the edge) and row of `pane`.

- `pub fn apply(&mut self, pane: Pane, target: Target) -> bool`

  Move `pane` to `target`; false when nothing changed (or the target
  names the pane itself).

- `pub fn to_text(&self) -> String`

  The stored form: `left=browser+properties;right=`, columns separated by
  commas and the panels of a column by `+`.

- `pub fn from_text(text: &str) -> Option<Self>`

  Read `Self::to_text`'s form; `None` unless it names every panel once.


<a id="cc_app-side_panels-target"></a>

### enum `Target`

```rust
pub enum Target
```

Where a moved panel goes.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Edge(Side)`

  A column of its own at the window's edge on that side.

- `Stack { other: Pane, below: bool }`

  In `other`'s column, above or below it.

- `Beside { other: Pane, right: bool }`

  A column of its own next to `other`'s, to its right or left on screen.


<a id="cc_app-side_panels-show"></a>

### fn `show`

```rust
pub fn show(ui: &mut Ui, state: &mut AppState)
```

Show the side panels; call it after the top and bottom bars and before
the central area.

<a id="cc_app-side_panels-menu"></a>

### fn `menu`

```rust
pub fn menu(ui: &mut Ui, state: &mut AppState, pane: Pane) -> bool
```

The docking choices for `pane`; true when one was taken.

<a id="cc_app-side_panels-target_at"></a>

### fn `target_at`

```rust
pub fn target_at(pos: Pos2, pane: Pane, area: Rect, rects: &[(Pane, Rect)]) -> Option<(Target, Rect)>
```

Where a panel dragged to `pos` would go, and the area that shows it:
the strips along the window's sides dock it there, and over another
panel the nearest edge picks above, below, left or right of it.

<a id="mod-cc_app-site_ui"></a>

## `cc_app::site_ui`

<sub>`crates/cc_app/src/site_ui.rs`</sub>

Site Location (Manage → Project): a window with an OpenStreetMap map, an
address search, a marker fixed at the center and the square of map data
to bring in. The map moves under the marker; OK stores the location,
elevation, true north and address (`site_set`); *Import Context* also
downloads the map data of the square (Overpass) and runs
`site_context_import`. Map tiles, the search and the elevation come
from public services in background threads (never in tests); tiles are
kept in memory while the window is open.
Usage policies followed: an identifying User-Agent, at most two tile
connections, one search per second and only on request (no
autocomplete), and the OpenStreetMap attribution on the map.

**Items:** [`SiteDialog`](#cc_app-site_ui-sitedialog) · [`open`](#cc_app-site_ui-open) · [`show`](#cc_app-site_ui-show)

<a id="cc_app-site_ui-sitedialog"></a>

### struct `SiteDialog`

```rust
pub struct SiteDialog
```

The open Site Location window.

*Some fields are private.*

<a id="cc_app-site_ui-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

Open the window on the project's location (else a view of the whole country map).

<a id="cc_app-site_ui-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="mod-cc_app-sketch_mode"></a>

## `cc_app::sketch_mode`

<sub>`crates/cc_app/src/sketch_mode.rs`</sub>

Sketch mode: the outline of a floor, ceiling, roof, foundation slab or
mass drawn with lines, rectangles, polygons, circles, arcs and ellipses
(see `cc_core::sketch`), in the active plan. The ribbon shows the
drawing tools and *Finish*/*Cancel* while the sketch is open; in its
*Select* mode a click picks a curve, whose grips stretch it and whose
values the properties palette edits; a window picks the curves inside it
(or, dragged to the left, those it touches) and a double click the chain
of joined curves. The modify tools move, copy, rotate and mirror the
picked curves, and offset, trim, extend and split curves (see
`cc_core::sketch_edit`). *Finish* creates the element (or draws the
edited element's outline again, *Edit Boundary*) through the engine's
`curves`; the sketch's own changes undo inside it. A terrain's sketch
also takes its measured points (*Point*, at the elevation in the options
bar), which undo with the curves.

**Items:** [`MIN_SIDES`](#cc_app-sketch_mode-min_sides) · [`MAX_SIDES`](#cc_app-sketch_mode-max_sides) · [`Target`](#cc_app-sketch_mode-target) · [`Draw`](#cc_app-sketch_mode-draw) · [`Session`](#cc_app-sketch_mode-session) · [`curve_grips`](#cc_app-sketch_mode-curve_grips) · [`spline_moved`](#cc_app-sketch_mode-spline_moved) · [`moved`](#cc_app-sketch_mode-moved) · [`boundary_target`](#cc_app-sketch_mode-boundary_target) · [`has_boundary`](#cc_app-sketch_mode-has_boundary) · [`edit_boundary`](#cc_app-sketch_mode-edit_boundary) · [`takes_points`](#cc_app-sketch_mode-takes_points) · [`cancel`](#cc_app-sketch_mode-cancel) · [`finish`](#cc_app-sketch_mode-finish) · [`error_text`](#cc_app-sketch_mode-error_text) · [`escape`](#cc_app-sketch_mode-escape) · [`set_draw`](#cc_app-sketch_mode-set_draw) · [`pick_walls`](#cc_app-sketch_mode-pick_walls) · [`set_wall_face`](#cc_app-sketch_mode-set_wall_face) · [`canvas`](#cc_app-sketch_mode-canvas) · [`interact`](#cc_app-sketch_mode-interact) · [`draw`](#cc_app-sketch_mode-draw) · [`finish_spline`](#cc_app-sketch_mode-finish_spline) · [`title`](#cc_app-sketch_mode-title) · [`ribbon`](#cc_app-sketch_mode-ribbon) · [`groups`](#cc_app-sketch_mode-groups) · [`options`](#cc_app-sketch_mode-options) · [`draw_hint`](#cc_app-sketch_mode-draw_hint) · [`properties`](#cc_app-sketch_mode-properties)

<a id="cc_app-sketch_mode-min_sides"></a>

### const `MIN_SIDES`

```rust
pub(crate) const MIN_SIDES: usize
```

The fewest and most sides a polygon takes.

<a id="cc_app-sketch_mode-max_sides"></a>

### const `MAX_SIDES`

```rust
pub(crate) const MAX_SIDES: usize
```

<a id="cc_app-sketch_mode-target"></a>

### enum `Target`

```rust
pub enum Target
```

What finishing the sketch makes.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `New { category: Category, type_id: ElementTypeId }`

  A new element of `category` and type.

- `Edit { id: ElementId }`

  A new outline for an element (*Edit Boundary*).

- `Piece`

  A piece of the component environment (see `Session::piece`).

- `Profile { type_id: ElementTypeId }`

  The profile of a sweep type (*Edit Profile*, see `crate::profile_sketch`).

- `Section { profile: ProfileId }`

  Section = a structural profile's sketch (*Edit sketch* in the Profile Manager,
  see `crate::profile_sketch`).

- `WallProfile { wall: ElementId }`

  A wall's elevation profile, in its own elevation frame (`u` along the
  wall from its start, `z` above its base; see `crate::wall_profile_ui`).

- `Sheet`

  Lines of a title block on its Sheet view (see `crate::title_block_env`).

- `Detail`

  Detail lines being drawn (see `crate::detail_ui`): each curve
  becomes an element as soon as it is drawn, so there is nothing to finish.

- `Walls`

  Walls drawn as shapes (see `crate::wall_draw_ui`): each shape
  becomes walls as soon as it is drawn.


<a id="cc_app-sketch_mode-draw"></a>

### enum `Draw`

```rust
pub enum Draw
```

How clicks draw.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`

**Variants**

- `Select`

  Pick curves to change them.

- `Line`

  Two points, chained by default.

- `Rect`

  Two opposite corners.

- `Polygon`

  The center, then a corner.

- `PolygonOut`

  The center, then the middle of a side.

- `Circle`

  The center, then a point on it.

- `Arc3`

  The two ends, then a point on the arc.

- `ArcCenter`

  The center, the start, then the end.

- `ArcTangent`

  From the free end of a curve, along it, to the end.

- `Ellipse`

  The center, the end of an axis, then the other axis's half length.

- `Spline`

  Points a smooth curve passes through: a click on the last point
  (a double click) or Enter ends it, a click on the first closes it.

- `Move`

  Move the picked curves: base point, then target.

- `Copy`

  Copies of the picked curves: base point, then targets.

- `Rotate`

  Rotate the picked curves: center, reference direction, final direction.

- `MirrorPick`

  Mirror the picked curves across a line of the sketch.

- `MirrorAxis`

  Mirror the picked curves across an axis drawn with two points.

- `Offset`

  A copy of a curve, or of its chain, at a distance.

- `TrimCorner`

  Two curves trimmed or extended to meet.

- `TrimExtend`

  Curves trimmed or extended to a reference curve.

- `Split`

  A curve split in two.

- `Point`

  A terrain's measured point, at the elevation of the options bar.


**Methods**

- `pub fn on_selection(self) -> bool`

  The tools that act on the picked curves.


<a id="cc_app-sketch_mode-session"></a>

### struct `Session`

```rust
pub struct Session
```

An open sketch.

**Traits:** `Debug`, `Clone`

**Fields**

- `target: Target`
- `curves: Vec<SketchCurve>`
- `draw: Draw`
- `picks: Vec<DVec2>`

  Points picked for the curve being drawn.

- `chain: bool`

  Lines continue from the last end.

- `sides: usize`

  Sides of the next polygon.

- `selected: BTreeSet<usize>`
- `piece: Option<crate::component_sketch::PieceSketch>`

  What a sketch of the component environment makes.

- `points: Vec<DVec3>`

  A terrain's measured points (plan position and elevation above the
  level); the elevation of the next one is in the options bar
  (`crate::modify::ModifyOptions::point_elevation`).

- `selected_points: BTreeSet<usize>`

  The picked points (indices into `points`), deleted with the curves.

- `typed: TypedInput`

  Values typed after the first point (a length and an angle, or a
  rectangle's width and depth; Tab switches the field).

- `from_walls: Vec<Vec<SketchCurve>>`

  The lines each *From Walls* added, side by side along the walls'
  loop, so a new wall face moves those not changed since (#496).


*Some fields are private.*

**Methods**

- `pub fn new(target: Target, curves: Vec<SketchCurve>) -> Self`
- `pub fn typing(&self) -> bool`

  The tool takes typed values: it has its first point and the next
  one ends a segment from it (a line, a radius, an axis, a move) or is
  a rectangle's opposite corner.

- `pub fn typed_point(&self, p: DVec2) -> DVec2`

  The point the cursor `p` stands for with the typed values: along
  the cursor's direction from the last pick at the typed length (and
  angle from the X axis), or a rectangle's corner with the typed width
  and depth on the cursor's side.

- `pub fn nothing_selected(&self) -> bool`

  Nothing is picked: no curve and no point.

- `pub fn clear_selection(&mut self)`

  Unpick every curve and point.

- `pub fn add_point(&mut self, p: DVec3)`

  Add a terrain point (one undo step).

- `pub fn open_path(&self) -> bool`

  The sketch is a sweep's path, open by design.

- `pub fn add(&mut self, curves: Vec<SketchCurve>)`
- `pub fn add_from_walls(&mut self, curves: Vec<SketchCurve>)`

  Add the lines *From Walls* made (one undo step), remembering them so
  a new wall face can move them.

- `pub fn refit_walls(&mut self, fresh: &[SketchCurve]) -> usize`

  Move the lines *From Walls* added, those still as they were made, to
  `fresh`: the same walls' loop on another face, side for side (the
  loop has the same sides in the same order whatever the face). Lines
  the user moved, trimmed or deleted stay as they are. One undo step;
  returns how many lines moved.

- `pub fn can_undo(&self) -> bool`
- `pub fn can_redo(&self) -> bool`
- `pub fn undo(&mut self)`
- `pub fn redo(&mut self)`
- `pub fn delete_selected(&mut self)`

  Remove the selected curves and points (one undo step).

- `pub fn set_curve(&mut self, i: usize, curve: SketchCurve)`

  Change curve `i` (one undo step).

- `pub fn transform_selected(&mut self, t: &PlanTransform, copy: bool) -> BTreeSet<usize>`

  The picked curves moved by `t` (one undo step), or copies of them;
  returns the copies' indices.

- `pub fn snap_points(&self) -> Vec<DVec2>`

  Ends, centers and middles to snap to.


<a id="cc_app-sketch_mode-curve_grips"></a>

### fn `curve_grips`

```rust
pub(crate) fn curve_grips(c: &SketchCurve) -> Vec<(u8, DVec2)>
```

The grips of a curve, each with its handle number (see `moved`).

<a id="cc_app-sketch_mode-spline_moved"></a>

### fn `spline_moved`

```rust
pub(crate) fn spline_moved(points: &[DVec2], closed: bool, k: usize, p: DVec2) -> Vec<DVec2>
```

A spline with its control point `k` moved to `p`: a point it passes
through takes its handles along; a handle keeps the curve smooth there,
turning the other handle of its point to stay in line.

<a id="cc_app-sketch_mode-moved"></a>

### fn `moved`

```rust
pub(crate) fn moved(c: &SketchCurve, which: u8, p: DVec2) -> SketchCurve
```

Curve `c` with its grip `which` moved to `p`.

<a id="cc_app-sketch_mode-boundary_target"></a>

### fn `boundary_target`

```rust
pub fn boundary_target(state: &AppState) -> Option<ElementId>
```

The element whose boundary *Edit Boundary* would open: one selected
floor, ceiling, roof or mass (any sketched outline), or property line.

<a id="cc_app-sketch_mode-has_boundary"></a>

### fn `has_boundary`

```rust
pub fn has_boundary(e: &cc_core::Element) -> bool
```

Whether *Edit Boundary* opens `e`: a sketched outline, or a property line's chain.

<a id="cc_app-sketch_mode-edit_boundary"></a>

### fn `edit_boundary`

```rust
pub fn edit_boundary(state: &mut AppState)
```

Open the sketch of the selected element's outline (*Edit Boundary*).

<a id="cc_app-sketch_mode-takes_points"></a>

### fn `takes_points`

```rust
pub fn takes_points(state: &AppState) -> bool
```

The open sketch makes (or edits) a terrain, which takes measured points.

<a id="cc_app-sketch_mode-cancel"></a>

### fn `cancel`

```rust
pub fn cancel(state: &mut AppState)
```

Leave the sketch without changing the model.

<a id="cc_app-sketch_mode-finish"></a>

### fn `finish`

```rust
pub fn finish(state: &mut AppState)
```

Make the element (or its new outline) from the sketch; a sketch that
does not close shows where and stays open.

<a id="cc_app-sketch_mode-error_text"></a>

### fn `error_text`

```rust
pub fn error_text(e: &SketchError) -> String
```

A sketch error as a message.

<a id="cc_app-sketch_mode-escape"></a>

### fn `escape`

```rust
pub fn escape(state: &mut AppState)
```

Escape: end the spline or drop the curve being drawn, then leave the drawing tool, then the selection.

<a id="cc_app-sketch_mode-set_draw"></a>

### fn `set_draw`

```rust
pub fn set_draw(state: &mut AppState, draw: Draw)
```

Pick a drawing or modify tool; those acting on the picked curves need some.

<a id="cc_app-sketch_mode-pick_walls"></a>

### fn `pick_walls`

```rust
pub fn pick_walls(state: &mut AppState)
```

Add lines along the loop of the level's walls, on the face of each wall
chosen in the options bar (issue #311).

<a id="cc_app-sketch_mode-set_wall_face"></a>

### fn `set_wall_face`

```rust
pub fn set_wall_face(state: &mut AppState, face: cc_core::LocationLine)
```

Choose the face of the walls *From Walls* follows; the lines it already
added and that were not changed since move to the new face (#496).

<a id="cc_app-sketch_mode-canvas"></a>

### fn `canvas`

```rust
pub fn canvas(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, level: Option<LevelId>, xf: &Xf)
```

The sketch in a plan (or, for regions, any view that holds drawings,
with no level): its curves, the tool's preview, snapping, picks and grips.

<a id="cc_app-sketch_mode-interact"></a>

### fn `interact`

```rust
pub fn interact(ui: &Ui, resp: &Response, painter: &Painter, s: &mut Session, opts: &crate::modify::ModifyOptions, raw: Option<DVec2>, snapped: Option<Snap>, xf: &Xf) -> Option<String>
```

The sketch in a canvas (a plan, or a view of the component environment):
its curves, where it does not close, and the active tool at the cursor
(`raw`, and `snapped` where it snaps). Returns a message for the status bar.

<a id="cc_app-sketch_mode-draw"></a>

### fn `draw`

```rust
pub(crate) fn draw(click: bool, painter: &Painter, s: &mut Session, p: DVec2, xf: &Xf, tol: f64)
```

The drawing tools: preview at `p`, and a click adds a point or the curve.

<a id="cc_app-sketch_mode-finish_spline"></a>

### fn `finish_spline`

```rust
pub(crate) fn finish_spline(s: &mut Session, closed: bool)
```

Add the spline through the picks (closed back to the first when
`closed`) and start a new one.

<a id="cc_app-sketch_mode-title"></a>

### fn `title`

```rust
pub fn title(state: &AppState) -> String
```

What the open sketch makes or edits, as the ribbon names it.

<a id="cc_app-sketch_mode-ribbon"></a>

### fn `ribbon`

```rust
pub fn ribbon(ui: &mut Ui, state: &mut AppState)
```

The sketch's own ribbon (in the component environment): its title over its groups.

<a id="cc_app-sketch_mode-groups"></a>

### fn `groups`

```rust
pub fn groups(ui: &mut Ui, state: &mut AppState, contextual: bool)
```

The sketch's groups: Select, the Modify tools, the Draw group (the
drawing tools and what this sketch draws besides: lines from walls,
points of a terrain) and Mode (Finish, Cancel). In the main ribbon's
Modify tab (`contextual`) Draw and Mode stand on the accent ground, as
a placing tool's do.

<a id="cc_app-sketch_mode-options"></a>

### fn `options`

```rust
pub fn options(ui: &mut Ui, state: &mut AppState)
```

The options bar: chaining, polygon sides, the modify tools' options and the hint.

<a id="cc_app-sketch_mode-draw_hint"></a>

### fn `draw_hint`

```rust
pub(crate) fn draw_hint(draw: Draw, picks: usize) -> String
```

What to click next with `draw`, `picks` points picked (also the Detail
Line tool's hint).

<a id="cc_app-sketch_mode-properties"></a>

### fn `properties`

```rust
pub fn properties(ui: &mut Ui, state: &mut AppState)
```

The selected curve's values in the properties palette.

<a id="mod-cc_app-snap_geom"></a>

## `cc_app::snap_geom`

<sub>`crates/cc_app/src/snap_geom.rs`</sub>

Snap points that come from two pieces of geometry, or from the point a
segment is drawn from (issue #159): where lines and arcs cross, the foot
of the perpendicular from the anchor, and the points where a line from
the anchor touches an arc or circle. Lines are segments, arcs are
`cc_core::arc::Arc`s (a whole circle sweeps a full turn).

**Items:** [`crossing`](#cc_app-snap_geom-crossing) · [`perpendicular`](#cc_app-snap_geom-perpendicular) · [`tangent`](#cc_app-snap_geom-tangent)

<a id="cc_app-snap_geom-crossing"></a>

### fn `crossing`

```rust
pub fn crossing(lines: &[(DVec2, DVec2)], arcs: &[Arc], raw: DVec2, r: f64) -> Option<DVec2>
```

The crossing of two of the `lines` and `arcs` nearest `raw`, within `r`.

<a id="cc_app-snap_geom-perpendicular"></a>

### fn `perpendicular`

```rust
pub fn perpendicular(anchor: DVec2, lines: &[(DVec2, DVec2)], arcs: &[Arc], raw: DVec2, r: f64) -> Option<DVec2>
```

The foot of the perpendicular from `anchor` to one of the `lines` (on
the segment) or `arcs` (towards or away from the center, on the arc)
nearest `raw`, within `r`.

<a id="cc_app-snap_geom-tangent"></a>

### fn `tangent`

```rust
pub fn tangent(anchor: DVec2, arcs: &[Arc], raw: DVec2, r: f64) -> Option<DVec2>
```

A point where a line from `anchor` touches one of the `arcs`, nearest
`raw`, within `r` (none from inside a circle).

<a id="mod-cc_app-snaps"></a>

## `cc_app::snaps`

<sub>`crates/cc_app/src/snaps.rs`</sub>

Object snaps (issue #317): which points the tools snap to (a preference),
and the snap points of the elements a view draws, so that every element
shown has them, not only those the tools know by their geometry.

**Items:** [`SnapSettings`](#cc_app-snaps-snapsettings) · [`SnapOption`](#cc_app-snaps-snapoption) · [`drawing_snap`](#cc_app-snaps-drawing_snap)

<a id="cc_app-snaps-snapsettings"></a>

### struct `SnapSettings`

```rust
pub struct SnapSettings
```

Which object snaps are on. Rounding free points to the zoom's increment
and the angle increments from the point a segment starts at stay.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`

**Fields**

- `enabled: bool`

  Off: no object snap at all, whatever the others say.

- `elements: bool`

  Every element the view draws, by its lines; otherwise only the points
  and lines the tools take from the model (walls, grids, outlines).

- `endpoint: bool`
- `midpoint: bool`
- `center: bool`
- `intersection: bool`
- `perpendicular: bool`
- `tangent: bool`
- `nearest: bool`

  The nearest point of a line or an arc.

- `alignment: bool`

  Guides from points acquired by hovering them.


**Methods**

- `pub fn get(&self, option: SnapOption) -> bool`
- `pub fn get_mut(&mut self, option: SnapOption) -> &mut bool`
- `pub fn effective(self) -> Self`

  The settings the tools go by: with the master switch off, no kind is on.

- `pub fn to_text(self) -> String`

  As stored: the codes of the options that are off, separated by commas
  (so an option added later is on for settings stored before it).

- `pub fn from_text(text: &str) -> Self`

  Read what `Self::to_text` wrote; unknown codes are ignored.


<a id="cc_app-snaps-snapoption"></a>

### enum `SnapOption`

```rust
pub enum SnapOption
```

A snap setting: its storage code and the key of its name.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Enabled`
- `Elements`
- `Endpoint`
- `Midpoint`
- `Center`
- `Intersection`
- `Perpendicular`
- `Tangent`
- `Nearest`
- `Alignment`

**Methods**

- `pub const ALL: [SnapOption; 10]`
- `pub const KINDS: [SnapOption; 8]`

  The kinds of snap point, which the master switch turns off together.

- `pub fn code(self) -> &'static str`
- `pub fn key(self) -> &'static str`

  The i18n key of its name.


<a id="cc_app-snaps-drawing_snap"></a>

### fn `drawing_snap`

```rust
pub fn drawing_snap(drawing: &Drawing2D, raw: DVec2, r: f64, out: &mut CadSnap)
```

Snap features of the elements `drawing` shows near `raw`: the lines
passing within `r`, their ends where they are corners and their
midpoints. See `Drawing2D::lines_near` for what is left out.

<a id="mod-cc_app-stair_ui"></a>

## `cc_app::stair_ui`

<sub>`crates/cc_app/src/stair_ui.rs`</sub>

Stair and ramp controls: the plan layout (options bar and properties), the
construction and step rules of stair types, the rules of ramp types, and their checks.

**Items:** [`Edited`](#cc_app-stair_ui-edited) · [`layout_controls`](#cc_app-stair_ui-layout_controls) · [`build_rows`](#cc_app-stair_ui-build_rows) · [`posts_rows`](#cc_app-stair_ui-posts_rows) · [`rules_rows`](#cc_app-stair_ui-rules_rows) · [`check_rows`](#cc_app-stair_ui-check_rows) · [`create_command`](#cc_app-stair_ui-create_command) · [`tool_options`](#cc_app-stair_ui-tool_options) · [`ramp_layout_controls`](#cc_app-stair_ui-ramp_layout_controls) · [`ramp_rules_rows`](#cc_app-stair_ui-ramp_rules_rows) · [`ramp_check_rows`](#cc_app-stair_ui-ramp_check_rows) · [`ramp_command`](#cc_app-stair_ui-ramp_command) · [`ramp_tool_options`](#cc_app-stair_ui-ramp_tool_options)

<a id="cc_app-stair_ui-edited"></a>

### struct `Edited`

```rust
pub struct Edited
```

What a set of controls did this frame.

**Traits:** `Default`

**Fields**

- `changed: bool`
- `done: bool`

  A drag or text edit ended, or a discrete choice was made.


<a id="cc_app-stair_ui-layout_controls"></a>

### fn `layout_controls`

```rust
pub fn layout_controls(ui: &mut Ui, salt: u64, layout: &mut StairLayout, table: bool) -> Edited
```

Shape, turn, riser count, tread and the sizes the shape uses.

<a id="cc_app-stair_ui-build_rows"></a>

### fn `build_rows`

```rust
pub fn build_rows(ui: &mut Ui, salt: u64, build: &mut StairBuild) -> Edited
```

Construction of a stair type: solid, cast in place (waist) or assembled
(stringers and treads).

<a id="cc_app-stair_ui-posts_rows"></a>

### fn `posts_rows`

```rust
pub fn posts_rows(ui: &mut Ui, layout: &mut StairLayout, g: &cc_geom::StairGeom, build: &StairBuild) -> Edited
```

The posts under each landing of an assembled stair: a checkbox for each
place round its edge its beams reach.

<a id="cc_app-stair_ui-rules_rows"></a>

### fn `rules_rows`

```rust
pub fn rules_rows(ui: &mut Ui, salt: u64, rules: &mut StairRules, max_riser: f64, tread: f64) -> Edited
```

Step rules of a stair type: how the tread is set and the comfort limits.

<a id="cc_app-stair_ui-check_rows"></a>

### fn `check_rows`

```rust
pub fn check_rows(ui: &mut Ui, g: &cc_geom::StairGeom)
```

Riser, tread, Blondel's step and the broken rules of a laid-out stair.

<a id="cc_app-stair_ui-create_command"></a>

### fn `create_command`

```rust
pub fn create_command(layout: StairLayout, start: [f64; 2], direction: f64, level: cc_core::LevelId, type_id: cc_core::ElementTypeId) -> cc_engine::commands::stair::StairCreate
```

The engine command creating a stair with `layout`.

<a id="cc_app-stair_ui-tool_options"></a>

### fn `tool_options`

```rust
pub fn tool_options(ui: &mut Ui, state: &mut AppState)
```

Options bar of the stair tool.

<a id="cc_app-stair_ui-ramp_layout_controls"></a>

### fn `ramp_layout_controls`

```rust
pub fn ramp_layout_controls(ui: &mut Ui, salt: u64, layout: &mut cc_core::RampLayout, table: bool) -> Edited
```

Shape, turn, slope and the sizes a ramp's shape uses.

<a id="cc_app-stair_ui-ramp_rules_rows"></a>

### fn `ramp_rules_rows`

```rust
pub fn ramp_rules_rows(ui: &mut Ui, rules: &mut cc_core::RampRules) -> Edited
```

Accessibility rules of a ramp type.

<a id="cc_app-stair_ui-ramp_check_rows"></a>

### fn `ramp_check_rows`

```rust
pub fn ramp_check_rows(ui: &mut Ui, g: &cc_geom::RampGeom)
```

Slope, flights and the broken rules of a laid-out ramp.

<a id="cc_app-stair_ui-ramp_command"></a>

### fn `ramp_command`

```rust
pub fn ramp_command(layout: cc_core::RampLayout, start: [f64; 2], direction: f64, level: cc_core::LevelId, type_id: cc_core::ElementTypeId) -> cc_engine::commands::ramp::RampCreate
```

The engine command creating a ramp with `layout`.

<a id="cc_app-stair_ui-ramp_tool_options"></a>

### fn `ramp_tool_options`

```rust
pub fn ramp_tool_options(ui: &mut Ui, state: &mut AppState)
```

Options bar of the ramp tool.

<a id="mod-cc_app-state"></a>

## `cc_app::state`

<sub>`crates/cc_app/src/state.rs`</sub>

Application state shared by all panels and views.

**Items:** [`RibbonTab`](#cc_app-state-ribbontab) · [`PendingAction`](#cc_app-state-pendingaction) · [`Dialogs`](#cc_app-state-dialogs) · [`StatusHint`](#cc_app-state-statushint) · [`AppState`](#cc_app-state-appstate)

<a id="cc_app-state-ribbontab"></a>

### enum `RibbonTab`

```rust
pub enum RibbonTab
```

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`

**Variants**

- `File`
- `Architecture`
- `Structure`
- `Mep`

  Building services: plumbing and electrical.

- `MassingSite`

  Conceptual masses and the terrain.

- `Insert`

  Importing and exporting files, loading components.

- `Modify`
- `Annotate`
- `View`
- `Manage`
- `Plugins`

  The buttons of the loaded plugins (shown only when there are some).


<a id="cc_app-state-pendingaction"></a>

### enum `PendingAction`

```rust
pub enum PendingAction
```

An action that discards unsaved changes, waiting for confirmation.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Variants**

- `New(cc_core::MeasurementSystem)`

  A new project from the template of this measurement system.

- `NewFromTemplate(std::path::PathBuf)`

  A new project from this template file.

- `Open`
- `OpenPath(std::path::PathBuf)`
- `OpenSample(&'static str)`
- `ImportIfc`
- `ImportRvt`
- `Close`
- `Quit`

<a id="cc_app-state-dialogs"></a>

### struct `Dialogs`

```rust
pub struct Dialogs
```

**Traits:** `Default`

**Fields**

- `project_info: bool`
- `units: bool`
- `measurements: Option<crate::measurements_dialog::MeasurementsDialog>`

  The project's Measurements & Quantities dialog.

- `global_params: Option<crate::global_params_ui::GlobalParamsDialog>`

  The project's Global Parameters dialog.

- `material_browser: crate::material_browser::Browser`
- `levels: bool`
- `materials: bool`
- `type_editor: Option<ElementTypeId>`
- `new_component: Option<crate::new_component_dialog::NewComponent>`

  The New Component dialog: the name typed and the kind picked.

- `type_rename: Option<String>`

  Type name being edited by "Rename" in the type dialog.

- `type_rename_focus: bool`

  The rename field takes the focus on its next frame.

- `type_layers_open: bool`

  The layer editor is expanded in the type dialog.

- `edit_start: Option<usize>`

  Undo depth when the open data dialog started editing (see `dialog::session`).

- `level_selected: Option<LevelId>`

  Level picked in the levels dialog: the one a level is added above or below.

- `delete_level: Option<LevelId>`

  Level waiting for delete confirmation.

- `schedule_def: Option<ViewId>`

  Schedule whose definition dialog is open, and the page it shows.

- `schedule_tab: crate::schedule_ui::Tab`
- `confirm: Option<PendingAction>`
- `new_project: Option<cc_core::MeasurementSystem>`

  The New Project dialog, with the template picked in it.

- `new_project_files: Vec<std::path::PathBuf>`

  The template files the New Project dialog lists, and the one picked (instead of `new_project`).

- `new_project_file: Option<std::path::PathBuf>`
- `template_save: Option<bool>`

  The Save as Template dialog: whether the model's elements go along.

- `error: Option<String>`
- `fonts: Option<String>`

  A message to read about the project's fonts.

- `about: bool`
- `systems: bool`

  Plumbing systems and electrical circuits.

- `sizing: bool`

  Sizing of the pipes and circuits.

- `lps_check: bool`

  The lightning protection coverage check, with the class it checks
  and its last result (class, document revision, `lps_check` output).

- `lps_class: cc_core::LpsClass`
- `lps_result: Option<(cc_core::LpsClass, u64, serde_json::Value)>`
- `cabling: bool`

  The structured cabling per rack, with its last result (document revision, `cabling_list` output).

- `cabling_result: Option<(u64, serde_json::Value)>`
- `graphics: Option<crate::graphics_dialog::GraphicsDialog>`

  Visibility/Graphics of a view or view template.

- `element_override: Option<crate::graphics_dialog::OverrideDialog>`

  Graphic overrides of the selected elements in a view.

- `filters: Option<crate::graphics_dialog::FilterEditor>`

  The view filter editor.

- `templates: Option<crate::graphics_dialog::TemplateManager>`

  The view template manager.

- `phases: Option<crate::phases_dialog::PhasesDialog>`

  Phases, phase filters and phase graphics.

- `zones: Option<crate::zones_ui::ZonesDialog>`
- `revisions: Option<crate::revisions_ui::RevisionsDialog>`
- `room_colors: Option<crate::room_colors_ui::RoomColorsDialog>`

  The room colors of a floor plan.

- `area_schemes: Option<crate::area_ui::SchemesDialog>`

  The area schemes.

- `parameters: Option<crate::parameters_dialog::ParametersDialog>`
- `clash: Option<crate::clash_ui::ClashDialog>`

  The Clash Detection dialog.

- `links: Option<crate::links_ui::LinksDialog>`

  The Linked Models dialog.

- `design_options: Option<crate::design_options_ui::OptionsDialog>`

  Design option sets and their options.

- `browser_org: Option<crate::browser_org_dialog::BrowserOrgDialog>`

  The project browser's organization schemes.

- `line_styles: Option<crate::line_styles_dialog::LineStylesDialog>`

  The project's line styles.

- `tag_types: Option<crate::tag_type_ui::TagTypesDialog>`

  The tag and view mark types (*Annotate → Tag Types*).

- `sun: Option<crate::sun_ui::SunDialog>`

  The Sun Settings of a view.

- `render: Option<crate::render_ui::RenderWindow>`

  The render window of a 3D view (*View → Render*).

- `render_resume: Option<crate::render_ui::Resume>`

  The render window waiting for Sun Settings, opened from it, to close.

- `fill_patterns: Option<crate::fill_patterns_dialog::FillPatternsDialog>`

  The fill pattern manager.

- `profiles: Option<crate::profiles_dialog::ProfilesDialog>`

  The Profile Manager.

- `pipe_catalog: Option<crate::pipe_catalog_dialog::PipeCatalogDialog>`

  The Pipe Catalog.

- `finishes: Option<crate::finish_manager::FinishManagerDialog>`

  The Finish Manager.

- `material_library: Option<crate::material_library_dialog::MaterialLibraryDialog>`

  The Material Libraries dialog, over the Material Browser.

- `grid_frame: Option<crate::grid_frame_ui::GridFrameDialog>`

  *Structure → Grid Frame*.

- `property_line: Option<crate::property_line_ui::PropertyLineDialog>`

  *Massing & Site → Property Line by Table*, and *Edit Table…* of a property line.

- `group_rename: Option<crate::group_ui::RenameDialog>`

  Rename Group.

- `steel_building: Option<crate::steel_building_ui::SteelBuildingDialog>`

  *Structure → Steel Building*.

- `wall_framing: Option<crate::wall_framing_ui::WallFramingDialog>`

  *Structure → Light Steel Frame / Wood Frame*.

- `profiles_resume: Option<crate::graphics_dialog::Edits>`

  The Profile Manager's edits while one of its profiles is in a
  sketch (*Edit sketch*): Finish and Cancel open it again with them, so
  its Cancel still undoes everything.

- `library: Option<crate::library::Library>`

  The component library window.

- `obj_import: Option<std::path::PathBuf>`

  The .obj file whose import options are being asked.

- `gltf_export: Option<std::path::PathBuf>`

  The .glb file whose export options are being asked.

- `gltf_draco: bool`

  Whether the last glTF export compressed its meshes with Draco.

- `obj_options: crate::obj_ui::ObjOptions`

  The last choices of the OBJ import dialog.

- `preferences: Option<crate::preferences::PreferencesDialog>`

  The Preferences window.

- `plugin_form: Option<crate::plugin_form::PluginForm>`

  The form of a plugin command (see `crate::plugin_form`).


<a id="cc_app-state-statushint"></a>

### struct `StatusHint`

```rust
pub struct StatusHint
```

A status bar text that lasts while something sets it every frame, such
as what the pointer pre-selects: the status bar, drawn before the views,
shows what the last frame set, and `StatusHint::end_frame` asks for
one more frame when that changes, so the text never stays behind.

**Traits:** `Debug`, `Clone`, `Default`, `PartialEq`

*Some fields are private.*

**Methods**

- `pub fn shown(&self) -> Option<&str>`

  The text to show in place of the message.

- `pub fn set(&mut self, text: String)`

  Shows `text` until a frame no longer sets it.

- `pub fn begin_frame(&mut self)`

  Starts a frame: what it does not set goes.

- `pub fn end_frame(&mut self) -> bool`

  Ends a frame: the text set in it is shown next; true when that
  changed what is shown (the caller repaints).


<a id="cc_app-state-appstate"></a>

### struct `AppState`

```rust
pub struct AppState
```

**Fields**

- `session: Session`

  The engine session: document, derived geometry, drawings and sheets.

- `multi_summary: Option<std::sync::Arc<crate::properties::MultiSummary>>`

  The multi-selection rows' copy of the selected elements, per revision and selection.

- `paint_cache: crate::paint_cache::PaintCache`

  The 2D views' drawings as painted, kept between frames.

- `snap_cache: Option<(u64, Option<LevelId>, std::sync::Arc<crate::tools::ModelSnaps>)>`

  The model's snap candidates (document revision, level, candidates).

- `cad_snap_index: std::collections::HashMap<ElementId, crate::tools::CadIndexEntry>`

  Each imported drawing's snap index, kept while its drawing stays the same.

- `selection: BTreeSet<ElementId>`
- `tool: Tool`
- `interaction: Interaction`
- `modify: crate::modify::ModifyOptions`

  Options of the transform tools.

- `dim_continuous: bool`

  Continuous (chained) placement of aligned and linear dimensions.

- `grid_pick_walls: bool`

  The grid tool makes grids on the walls clicked rather than drawing them.

- `truss: crate::tools::TrussOptions`

  Options of the truss tool.

- `bracing: crate::tools::BracingOptions`

  Options of the bracing tool.

- `mep: crate::tools::MepOptions`

  Options of the pipe, conduit and device tools.

- `curtain: crate::curtain_ui::CurtainOptions`

  Options of the Curtain Grid tool.

- `paint_material: String`

  The material of the Paint tool.

- `active_view: Option<ViewId>`
- `view2d: HashMap<ViewId, View2DState>`
- `view3d: HashMap<ViewId, View3DState>`
- `open_requests: Vec<ViewId>`

  Views the dock should open (or focus) this frame.

- `open_tabs: usize`

  View tabs open (kept by the dock each frame).

- `close_with_last_view: bool`

  The last open view was closed: the project closes with it on the next frame.

- `close_others_than: Option<ViewId>`

  Close every view tab but this one on the next frame.

- `tab_bar: crate::tab_list::TabBar`

  The open views list of the tab bars: tabs drawn, to reveal and to close.

- `dialogs: Dialogs`
- `ribbon_tab: RibbonTab`
- `ribbon_tab_before: Option<RibbonTab>`

  The tab shown before a selection brought Modify forward, shown again
  when the selection is cleared while Modify is still the tab.

- `ribbon_collapsed: bool`

  The ribbon shows only its tabs; clicking one shows its panel over the views (`ribbon_peek`).

- `ribbon_peek: bool`
- `palette: Option<crate::palette::Palette>`

  The open command palette.

- `rename: Option<(ViewId, String)>`

  Browser inline rename in progress.

- `browser_search: String`

  What the project browser's search field holds: the rows shown are those it finds.

- `sheet_selection: Option<(ViewId, usize)>`

  Selected viewport on a sheet: (sheet, viewport index).

- `section_selection: Option<ViewId>`

  View whose mark is selected: a section's in a plan (see
  `crate::section_mark`) or a callout's (see `crate::callout_ui`).

- `crop_selection: Option<ViewId>`

  View whose crop region is picked (its edge grips show; see `crate::crop_ui`).

- `message: String`

  Status bar message.

- `live_clients: usize`

  AI agents connected over the live link (see `crate::live_link`).

- `hint: StatusHint`

  A transient status bar text shown in place of the message (see `StatusHint`).

- `cursor: Option<glam::DVec2>`

  Cursor position in the active 2D view's coordinates.

- `key_sequence: crate::key_sequence::KeySequence`

  Typed shortcut keys (e.g. "WA").

- `typed: crate::tools::TypedInput`

  Typed length for the wall tool.

- `wall_height: f64`

  Default height for new walls.

- `hosted_sill: Option<f64>`

  Sill of the windows and niches the hosted tool places, set in the
  options bar (`None`: the type's; issue #304). Changing the tool or
  its type clears it (see `crate::tools::hosted_sill`).

- `tool_system: cc_core::MeasurementSystem`

  The measurement system the tools' sizes were last set for (see
  `AppState::follow_system`).

- `wall_location_line: cc_core::LocationLine`

  Location line for new walls.

- `stair_layout: cc_core::StairLayout`

  Plan layout for new stairs (shape, turn, landing, winders, radius).

- `sweep: crate::tools::SweepOptions`

  Options for new swept profiles (height, closed path, side).

- `railing_host: crate::tools::RailingHostOptions`

  Railings on a picked stair or ramp instead of a drawn path.

- `ramp_layout: cc_core::RampLayout`

  Plan layout for new ramps (shape, turn, slope, landing, radius).

- `wall_mode: crate::tools::WallMode`

  What the wall tool draws: lines, arcs (start, end, then a point on
  the arc) or splines (the points the wall passes through).

- `wall_draw: crate::wall_draw_ui::WallDrawOptions`

  The options of the wall tool's shapes (offset, radius, sides, joins).

- `wall_shape: Option<crate::wall_draw_ui::ShapeDraw>`

  The wall shape being drawn (see `crate::wall_draw_ui`).

- `ribbon_tab_before_tool: Option<RibbonTab>`

  The ribbon tab shown before a tool with its own *Modify | Place* tab
  was picked, to go back to when it ends.

- `ribbon_sketching: bool`

  The ribbon showed an open sketch in its Modify tab last frame (see
  `ribbon::follow_sketch`).

- `strip_arc: bool`

  The footing tool, with a strip type, draws arc strips as the wall tool draws arcs.

- `beam_arc: bool`

  The beam tool draws arc beams the same way.

- `wall_top_level: Option<LevelId>`

  Level new walls rise to (`None`: unconnected, `wall_height` tall).

- `last_plan_level: Option<LevelId>`

  The level of the plan view last active: the one tools draw on in a
  3D view (see `AppState::work_level`).

- `quit_confirmed: bool`

  Allow the window to close after the user confirmed.

- `textures_to_free: Vec<egui::TextureId>`

  egui textures of closed 3D views, freed by the app when the GPU is available.

- `generation: u64`

  Bumped whenever the document is replaced (new/open).

- `show_home: bool`

  The home screen is shown instead of the project.

- `project_open: bool`

  A project is open (false after "Close Project" and at startup without
  a file; the document is then an unused placeholder).

- `recent: Vec<std::path::PathBuf>`

  Recently opened or saved projects, most recent first.

- `recent_components: Vec<std::path::PathBuf>`

  Component files recently opened from the home screen or saved, most recent first.

- `prefs: crate::preferences::Preferences`

  The app preferences (saved with eframe; see `preferences.rs`).

- `updates: crate::update::Updates`

  Update checks and the notice of a newer release.

- `plugins: crate::plugins_ui::Plugins`

  The plugins of the plugins folder and the Plugins window.

- `crafthouse: crate::crafthouse::CraftHouse`

  The 3D CraftHouse catalog and the components downloaded from it.

- `plugin_catalog: crate::plugin_catalog::PluginCatalogClient`

  Active Plugin API 3 Component Library catalog worker.

- `site: Option<crate::site_ui::SiteDialog>`

  The open Site Location window.

- `thumbnail_jobs: Vec<crate::thumbnails::Job>`
- `job: Option<crate::jobs::Job>`

  The file being opened or imported on a worker thread (see `jobs.rs`).

- `requested_samples: std::collections::BTreeSet<&'static str>`

  Samples whose thumbnail was already requested this session.

- `requested_components: std::collections::BTreeSet<std::path::PathBuf>`

  Component files of the home screen whose thumbnail was already requested this session.

- `clipboard: crate::clipboard::Clipboard`

  Cut or copied elements of this document.

- `groups: crate::group_ui::Groups`

  The group being edited and the preview of the group being placed.

- `zoom_default: crate::canvas::ZoomCommand`

  Command of the views' zoom button (the last one chosen from its menu).

- `value_edit: Option<crate::dim_edit::ValueEdit>`

  Value field open over a view (dimension values).

- `component_env: Option<crate::component_env::Env>`

  The component modeling environment, when open (it replaces the views).

- `sketch: Option<crate::sketch_mode::Session>`

  The open sketch of an outline (see `crate::sketch_mode`).

- `text_edit: Option<crate::text_tool::TextEditor>`

  Text editor open over a view (text notes).

- `text_options: crate::text_tool::TextOptions`

  Options of the text tools.

- `detail: crate::detail_ui::DetailOptions`

  Options of the Detail Line tool (mode and line style).

- `detail_draw: Option<crate::detail_ui::DetailDraw>`

  Detail lines being drawn (the picks of the curve in progress).

- `detail_component: crate::detail_component_ui::PlaceOptions`

  Options of the Detail Component tool (rotation, scale, mirror).

- `level_mark_spot: cc_core::level_mark::SpotKind`

  What the Level Mark tool places: levels, spot coordinates or spot slopes.

- `callout: crate::callout_ui::CalloutOptions`

  Options of the Callout tool (scale, drafting view pointed to).

- `interior_walls: bool`

  The Interior Elevation tool makes a view per wall of the space
  instead of four directions (see `crate::interior_ui`).

- `graph: crate::graph_ui::GraphEditor`

  The visual programming editor (see `crate::graph_ui`).

- `macro_editor: crate::macro_ui::MacroEditor`

  The macro editor (see `crate::macro_ui`).


*Some fields are private.*

**Methods**

- `pub fn new(doc: Document) -> Self`
- `pub fn replace_document(&mut self, doc: Document)`

  Replace the document (new/open), resetting view state. The plugins
  hear `project_opened` for it.

- `pub fn close_document(&mut self, doc: Document)`

  Replace the document by the blank one behind the home screen after
  closing a project: like `AppState::replace_document`, but the
  plugins hear no `project_opened` (no project was opened).

- `pub fn follow_system(&mut self)`

  Tool sizes still at one measurement system's default take the other
  system's when the project's changes (a new imperial project, or its
  units switched): new walls 3 m or 10'-0" tall, offsets and truss
  depths 1 m or 3'-0", the gaps and spiral radii of new stairs and
  ramps (see `cc_core::Defaults::flights`). Sizes the user typed stay.

- `pub fn sync(&mut self)`

  Rebuild derived geometry after model changes and drop stale selection.

- `pub fn project(&self) -> &Project`
- `pub fn drawing(&mut self, view: ViewId) -> Option<Rc<Drawing2D>>`

  Cached drawing for a graphical view.

- `pub fn invalidate_drawings(&mut self)`

  Drop cached drawings (e.g. after a language change alters their text).

- `pub fn sheet(&mut self, view: ViewId) -> Option<Rc<cc_views::Sheet>>`

  Cached composition of a sheet view (paper millimeters).

- `pub fn open_view(&mut self, view: ViewId)`
- `pub fn follow_selection(&mut self)`

  Picking objects with the Select tool opens the Modify tab (drawing
  tools, which select what they create, keep their tab); clearing the
  selection goes back to the tab shown before, if Modify is still shown.

- `pub fn typing_segment(&self) -> bool`

  A segment is being drawn with typed input (wall, grid, move, copy,
  array), or a door or window placed at a typed distance (issue #250).

- `pub fn typing_two_lengths(&self) -> bool`

  The tool takes two typed lengths (Tab switches between them): a door
  or window's distances from the start and from the end of its wall.

- `pub fn set_tool(&mut self, tool: Tool)`
- `pub fn active_level(&self) -> Option<LevelId>`

  Level of the active plan view, if the active view is a plan.

- `pub fn work_level(&self) -> Option<LevelId>`

  The level the tools that draw in a 3D view work on (issue #544): the
  active plan's, else that of the plan view last active, else the
  project's first level.

- `pub fn delete_selection(&mut self)`
- `pub fn create_element(&mut self, name: String, level: LevelId, type_id: ElementTypeId, kind: cc_core::ElementKind) -> ElementId`

  Create an element in one transaction and select it (test setup; the
  tools create elements through engine commands).

- `pub fn view_title(&self, view: ViewId) -> String`

  Title shown in tabs and window title for a view.


<a id="mod-cc_app-steel_building_ui"></a>

## `cc_app::steel_building_ui`

<sub>`crates/cc_app/src/steel_building_ui.rs`</sub>

*Structure → Steel Building*: the dialog that runs
`steel_building_create` on the active level, and the properties of a
selected building (every parameter, through `element_set`, which
regenerates its members in the same undo step).

**Items:** [`SteelBuildingDialog`](#cc_app-steel_building_ui-steelbuildingdialog) · [`open`](#cc_app-steel_building_ui-open) · [`show`](#cc_app-steel_building_ui-show) · [`edit`](#cc_app-steel_building_ui-edit) · [`props`](#cc_app-steel_building_ui-props)

<a id="cc_app-steel_building_ui-steelbuildingdialog"></a>

### struct `SteelBuildingDialog`

```rust
pub struct SteelBuildingDialog
```

**Traits:** `Debug`, `Clone`, `Default`

**Fields**

- `span: f64`
- `eave_height: f64`
- `slope_percent: f64`
- `roof: FrameRoof`
- `bays: u32`
- `bay_spacing: f64`
- `origin: [f64; 2]`
- `rotation: f64`
- `column_type: Option<ElementTypeId>`

  `None`: the catalog default.

- `rafter_type: Option<ElementTypeId>`
- `purlins: bool`
- `purlin_type: Option<ElementTypeId>`
- `purlin_spacing: f64`
- `girts: bool`
- `girt_type: Option<ElementTypeId>`
- `girt_spacing: f64`
- `error: Option<String>`

<a id="cc_app-steel_building_ui-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

<a id="cc_app-steel_building_ui-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="cc_app-steel_building_ui-edit"></a>

### fn `edit`

```rust
pub fn edit(state: &mut AppState, id: ElementId, field: &str, f: impl FnOnce(&mut SteelBuilding))
```

Change building `id` as `f` changes a copy of it (`element_set`, which
regenerates its members); edits under one `field` merge while dragging.

<a id="cc_app-steel_building_ui-props"></a>

### fn `props`

```rust
pub fn props(ui: &mut Ui, state: &mut AppState, id: ElementId, building: &SteelBuilding)
```

The rows of a selected steel building.

<a id="mod-cc_app-sun_overlay"></a>

## `cc_app::sun_overlay`

<sub>`crates/cc_app/src/sun_overlay.rs`</sub>

A 3D view's sun: the light the renderer draws it with
(`cc_render::Light`) and its sun path diagram painted over the image
(`cc_views::sun_path::diagram`, projected through the live camera).
Both are resolved once per document revision and kept: a sun placed
relative to the view (lighting `relative_to_view`) is resolved again
when the live camera turns, so it follows the viewer while orbiting;
every other sun stays put. The diagram's ring and paths do not depend on
the camera; only the sun's disc of a view-relative sun moves with it.
The diagram is drawn over the model (never hidden by it) and is not
picked.

**Items:** [`SunView`](#cc_app-sun_overlay-sunview)

<a id="cc_app-sun_overlay-sunview"></a>

### struct `SunView`

```rust
pub struct SunView
```

A 3D view's resolved sun.

**Traits:** `Default`

*Some fields are private.*

**Methods**

- `pub fn update(&mut self, project: &Project, geom: &ModelGeometry, view: &View, revision: u64, camera: &CameraState) -> Option<cc_render::Light>`

  Bring the light and the diagram up to date for `view` at document
  `revision`, the viewer looking through `camera`; returns the light
  (`None`: the view has no sun, and the camera's light is used).

- `pub fn paint(&self, painter: &Painter, frame: &Frame)`

  Paint the sun path diagram (when the view shows it) through `frame`.


<a id="mod-cc_app-sun_ui"></a>

## `cc_app::sun_ui`

<sub>`crates/cc_app/src/sun_ui.rs`</sub>

The Sun Settings dialog (*View → Sun Settings*, and the *Sun* row of a
view's properties): how a view places its sun (one moment, a study over
one or several days, or a light from a direction given by hand), the
project's sun presets, the site's time zone and what is drawn (the sun
path, shadows, a ground plane). Every change runs a command as it is
made (`view_set`, `sun_preset_*`, `site_set`), so the view behind shows
it at once; OK keeps them all as one undo step, Cancel undoes them
(`dialog::session`, through `crate::graphics_dialog::Edits`).
The Site Location window is not opened from here: it keeps its own
dialog session, which would end this one's. A hint names where it is.

**Items:** [`SunDialog`](#cc_app-sun_ui-sundialog) · [`open`](#cc_app-sun_ui-open) · [`open_for`](#cc_app-sun_ui-open_for) · [`show`](#cc_app-sun_ui-show) · [`view_rows`](#cc_app-sun_ui-view_rows)

<a id="cc_app-sun_ui-sundialog"></a>

### struct `SunDialog`

```rust
pub struct SunDialog
```

The open Sun Settings dialog.

*Some fields are private.*

<a id="cc_app-sun_ui-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

Open the dialog on the active view (when it takes a sun).

<a id="cc_app-sun_ui-open_for"></a>

### fn `open_for`

```rust
pub fn open_for(state: &mut AppState, view: ViewId)
```

Open the dialog on `view`. A view without a sun gets the default one,
inside the dialog's edits (Cancel takes it away again).

<a id="cc_app-sun_ui-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="cc_app-sun_ui-view_rows"></a>

### fn `view_rows`

```rust
pub fn view_rows(ui: &mut Ui, state: &mut AppState, id: ViewId)
```

The sun rows of a view's graphics section: the *Sun* button (it opens
the dialog), when the view has a sun the sun path and shadows, and the
view's shading (ambient light and shadow intensity).

<a id="mod-cc_app-systems_dialog"></a>

## `cc_app::systems_dialog`

<sub>`crates/cc_app/src/systems_dialog.rs`</sub>

Plumbing systems, electrical circuits, the structured cabling of racks
and lightning protection systems: names, codes, colors, the board (or
rack) feeding each circuit (or cabling) and its voltage, with the
circuits' loads.
Every change is an engine command (`system_*`); Cancel undoes them all.

**Items:** [`panels`](#cc_app-systems_dialog-panels) · [`boards`](#cc_app-systems_dialog-boards) · [`system_combo`](#cc_app-systems_dialog-system_combo) · [`show`](#cc_app-systems_dialog-show) · [`sizing`](#cc_app-systems_dialog-sizing)

<a id="cc_app-systems_dialog-panels"></a>

### fn `panels`

```rust
pub fn panels(state: &AppState) -> Vec<(ElementId, String)>
```

The distribution boards of the project: (element, label).

<a id="cc_app-systems_dialog-boards"></a>

### fn `boards`

```rust
pub fn boards(state: &AppState, board: DeviceKind) -> Vec<(ElementId, String)>
```

The boards (or racks) of the project: (element, label).

<a id="cc_app-systems_dialog-system_combo"></a>

### fn `system_combo`

```rust
pub fn system_combo(ui: &mut Ui, state: &AppState, id: impl std::hash::Hash + std::fmt::Debug, classes: &[SystemClass], current: &mut Option<SystemId>) -> bool
```

A choice of the systems of the families `classes` (any, when empty), with "none".

<a id="cc_app-systems_dialog-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="cc_app-systems_dialog-sizing"></a>

### fn `sizing`

```rust
pub fn sizing(ctx: &Context, state: &mut AppState)
```

The sizing of the pipes and circuits (`mep_sizing`), with a button that
gives undersized pipes the required diameters (`mep_size_apply`).

<a id="mod-cc_app-tab_list"></a>

## `cc_app::tab_list`

<sub>`crates/cc_app/src/tab_list.rs`</sub>

The open views list at the right end of each view tab bar (#371). When
many views are open their tabs overflow the bar; the button lists the
bar's views, grouped by view type as the project browser groups them, to
bring one to the front, and closes the others or all of them.

**Items:** [`BUTTON_WIDTH`](#cc_app-tab_list-button_width) · [`TabBar`](#cc_app-tab_list-tabbar) · [`show`](#cc_app-tab_list-show)

<a id="cc_app-tab_list-button_width"></a>

### const `BUTTON_WIDTH`

```rust
pub const BUTTON_WIDTH: i8
```

Width kept free at the right end of each tab bar for the button.

<a id="cc_app-tab_list-tabbar"></a>

### struct `TabBar`

```rust
pub struct TabBar
```

What the tab bars need between frames.

**Traits:** `Debug`, `Default`

**Fields**

- `tab_rects: HashMap<ViewId, Rect>`

  Where each tab was drawn in the last frame.

- `reveal: Option<ViewId>`

  A tab brought to the front, to scroll into view once drawn.

- `close: Vec<ViewId>`

  Tabs to close on the next frame.


<a id="cc_app-tab_list-show"></a>

### fn `show`

```rust
pub fn show(ui: &mut Ui, dock: &mut DockState<ViewId>, state: &mut AppState, style: &egui_dock::Style)
```

The button of every tab bar of `dock`, drawn after the dock, which kept
`style`'s right margin of each bar free for it; and the tab brought to
the front scrolled into view.

<a id="mod-cc_app-table"></a>

## `cc_app::table`

<sub>`crates/cc_app/src/table.rs`</sub>

Property table primitives shared by the properties palette and dialogs:
collapsible sections of two-column rows, header blocks and padded content.

**Items:** [`ROW_H`](#cc_app-table-row_h) · [`LABEL_SHARE`](#cc_app-table-label_share) · [`FONT_SIZE`](#cc_app-table-font_size) · [`font_size`](#cc_app-table-font_size) · [`section`](#cc_app-table-section) · [`section_closed`](#cc_app-table-section_closed) · [`set_filter`](#cc_app-table-set_filter) · [`row`](#cc_app-table-row) · [`row_tip`](#cc_app-table-row_tip) · [`boxed`](#cc_app-table-boxed) · [`checkbox`](#cc_app-table-checkbox) · [`labeled_checkbox`](#cc_app-table-labeled_checkbox) · [`button_row`](#cc_app-table-button_row) · [`readonly_row`](#cc_app-table-readonly_row) · [`header_block`](#cc_app-table-header_block) · [`padded`](#cc_app-table-padded) · [`live_text`](#cc_app-table-live_text) · [`commit_text`](#cc_app-table-commit_text)

<a id="cc_app-table-row_h"></a>

### const `ROW_H`

```rust
pub const ROW_H: f32
```

Height of a table row and of a section header.

<a id="cc_app-table-label_share"></a>

### const `LABEL_SHARE`

```rust
pub const LABEL_SHARE: f32
```

Share of the table width taken by the label column.

<a id="cc_app-table-font_size"></a>

### const `FONT_SIZE`

```rust
pub const FONT_SIZE: f32
```

<a id="cc_app-table-font_size"></a>

### fn `font_size`

```rust
pub fn font_size() -> f32
```

Text size of the tables, following the font size preference.

<a id="cc_app-table-section"></a>

### fn `section`

```rust
pub fn section(ui: &mut Ui, id: &str, title: String, add: impl FnOnce(&mut Ui))
```

Collapsible section header; `add` draws the rows while it is open.

<a id="cc_app-table-section_closed"></a>

### fn `section_closed`

```rust
pub fn section_closed(ui: &mut Ui, id: &str, title: String, add: impl FnOnce(&mut Ui))
```

A `section` closed until the user opens it (then it stays as they left it).

<a id="cc_app-table-set_filter"></a>

### fn `set_filter`

```rust
pub fn set_filter(ctx: &egui::Context, text: Option<String>)
```

Search the rows drawn from now on for `text` (lowercase, no accents;
see `crate::palette::fold`), or stop with `None`. The properties panel
sets it around its body, so dialogs drawn later are not searched.

<a id="cc_app-table-row"></a>

### fn `row`

```rust
pub fn row<R>(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui) -> R) -> R
```

One table row: a label cell and a value cell filled by `add`.

<a id="cc_app-table-row_tip"></a>

### fn `row_tip`

```rust
pub fn row_tip<R>(ui: &mut Ui, label: &str, tip: Option<&str>, add: impl FnOnce(&mut Ui) -> R) -> R
```

`row` whose label shows `tip` when hovered (else the label itself).

<a id="cc_app-table-boxed"></a>

### fn `boxed`

```rust
pub fn boxed<'a>(checkbox: egui::Checkbox<'a>) -> impl egui::Widget + 'a
```

A checkbox that shows its box wherever it stands. Table cells are flat
(no border or fill until hovered), which would leave an unticked box the
color of the background.

<a id="cc_app-table-checkbox"></a>

### fn `checkbox`

```rust
pub fn checkbox(ui: &mut Ui, checked: &mut bool) -> egui::Response
```

A checkbox without text, as `boxed`.

<a id="cc_app-table-labeled_checkbox"></a>

### fn `labeled_checkbox`

```rust
pub fn labeled_checkbox(ui: &mut Ui, checked: &mut bool, text: impl Into<egui::WidgetText>) -> egui::Response
```

A checkbox with a text beside it, as `boxed`.

<a id="cc_app-table-button_row"></a>

### fn `button_row`

```rust
pub fn button_row<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R
```

A row of buttons across the whole table, wrapping when they do not fit;
`add` draws them.

<a id="cc_app-table-readonly_row"></a>

### fn `readonly_row`

```rust
pub fn readonly_row(ui: &mut Ui, label: &str, value: String)
```

A row whose value cannot be edited (shown dimmed).

<a id="cc_app-table-header_block"></a>

### fn `header_block`

```rust
pub fn header_block(ui: &mut Ui, icon: Icon, title: &str, subtitle: &str)
```

Header with a large icon tile, a title and a subtitle.

<a id="cc_app-table-padded"></a>

### fn `padded`

```rust
pub fn padded<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R
```

Content with the panel's side padding (headers, buttons, lists).

<a id="cc_app-table-live_text"></a>

### fn `live_text`

```rust
pub fn live_text(ui: &mut Ui, salt: impl std::hash::Hash + std::fmt::Debug, text: &mut String, add: impl FnOnce(&mut Ui, &mut String) -> egui::Response) -> egui::Response
```

A single-line text field over a value read from the model every frame.
While it has the focus it shows what was typed, not the value read back,
so a command that trims or refuses the text mid-typing (a trailing
space, an emptied name) or a value only kept when the field is left
never undoes the typing. `text` holds what was typed this frame; `salt`
names the field (unique among those shown), `add` draws it.

<a id="cc_app-table-commit_text"></a>

### fn `commit_text`

```rust
pub fn commit_text(ui: &mut Ui, salt: impl std::hash::Hash + std::fmt::Debug, current: &str, width: f32, hint: &str) -> Option<String>
```

A one-line field that hands back its text, trimmed, when Enter is
pressed or it loses the focus, and only if it changed. While focused it
keeps what is typed; otherwise it shows `current`. `hint` shows when empty.

<a id="mod-cc_app-tag_type_ui"></a>

## `cc_app::tag_type_ui`

<sub>`crates/cc_app/src/tag_type_ui.rs`</sub>

Tags, grid bubbles and view marks in the interface: the Type Properties
sections of tag types (text lines with `{Field}`s, symbol, sizes, pens,
colors, leader, orientation), of grid types (bubbles, text, pen, color,
line pattern) and of view mark types (head, texts, arrow, heads, line);
the Tag Types dialog (*Annotate → Tag Types*), which lists the tag
types per target and the view mark types and creates, duplicates and
opens them; the *Tag* section of a selected element's properties and the
tag type rows of a view's properties. Every change runs an engine
command: `type_set` (through `crate::engine_edit::element_type`),
`tag_type_create`, `view_mark_type_create`, `type_duplicate`, `tag_set`
and `view_set` (through `crate::engine_edit::view`).

**Items:** [`target_label`](#cc_app-tag_type_ui-target_label) · [`mark_kind_label`](#cc_app-tag_type_ui-mark_kind_label) · [`tag_fields`](#cc_app-tag_type_ui-tag_fields) · [`type_sections`](#cc_app-tag_type_ui-type_sections) · [`Kind`](#cc_app-tag_type_ui-kind) · [`Pick`](#cc_app-tag_type_ui-pick) · [`TagTypesDialog`](#cc_app-tag_type_ui-tagtypesdialog) · [`open_list`](#cc_app-tag_type_ui-open_list) · [`show`](#cc_app-tag_type_ui-show) · [`reset_tag`](#cc_app-tag_type_ui-reset_tag) · [`hide_tag`](#cc_app-tag_type_ui-hide_tag) · [`element_section`](#cc_app-tag_type_ui-element_section) · [`view_rows`](#cc_app-tag_type_ui-view_rows)

<a id="cc_app-tag_type_ui-target_label"></a>

### fn `target_label`

```rust
pub fn target_label(target: TagTarget) -> String
```

The name of what a tag type tags.

<a id="cc_app-tag_type_ui-mark_kind_label"></a>

### fn `mark_kind_label`

```rust
pub fn mark_kind_label(kind: MarkKind) -> String
```

The name of what a view mark type marks.

<a id="cc_app-tag_type_ui-tag_fields"></a>

### fn `tag_fields`

```rust
pub fn tag_fields(project: &cc_core::Project, target: TagTarget) -> Vec<(String, String)>
```

The `{Field}`s a tag of `target` may write: its name in braces and its
label, the tag keys first, then the target's schedule fields.

<a id="cc_app-tag_type_ui-type_sections"></a>

### fn `type_sections`

```rust
pub fn type_sections(ui: &mut Ui, state: &mut AppState, ty: &ElementType)
```

The sections of a tag, grid or view mark type; nothing for other types.

<a id="cc_app-tag_type_ui-kind"></a>

### enum `Kind`

```rust
pub enum Kind
```

What a row of the Tag Types dialog stands for.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Tag(TagTarget)`
- `Mark(MarkKind)`

<a id="cc_app-tag_type_ui-pick"></a>

### enum `Pick`

```rust
pub enum Pick
```

A row of the dialog: a type, or the built-in default of a kind with none.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Type(ElementTypeId)`
- `Default(Kind)`

<a id="cc_app-tag_type_ui-tagtypesdialog"></a>

### struct `TagTypesDialog`

```rust
pub struct TagTypesDialog
```

The open Tag Types dialog.

**Fields**

- `selected: Option<Pick>`

*Some fields are private.*

<a id="cc_app-tag_type_ui-open_list"></a>

### fn `open_list`

```rust
pub fn open_list(state: &mut AppState)
```

<a id="cc_app-tag_type_ui-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="cc_app-tag_type_ui-reset_tag"></a>

### fn `reset_tag`

```rust
pub fn reset_tag(state: &mut AppState, view: ViewId, id: ElementId)
```

Put the tag of `id` in `view` back as the view draws it by default.

<a id="cc_app-tag_type_ui-hide_tag"></a>

### fn `hide_tag`

```rust
pub fn hide_tag(state: &mut AppState, view: ViewId, id: ElementId)
```

Hide the tag of `id` in `view` (a grid's bubbles).

<a id="cc_app-tag_type_ui-element_section"></a>

### fn `element_section`

```rust
pub fn element_section(ui: &mut Ui, state: &mut AppState, el: &Element)
```

The *Tag* section of a selected element that has a tag in the active
view (a tagged element in a plan, a grid in a plan, an elevation or a
section).

<a id="cc_app-tag_type_ui-view_rows"></a>

### fn `view_rows`

```rust
pub fn view_rows(ui: &mut Ui, state: &mut AppState, id: ViewId)
```

A view's tag rows: the tag type per target of a floor or ceiling plan,
the mark type of a section or an elevation.

<a id="mod-cc_app-text_tool"></a>

## `cc_app::text_tool`

<sub>`crates/cc_app/src/text_tool.rs`</sub>

Text notes in 2D views: the Text tool (single-line or multiline text,
optionally with a leader of one or two segments), the Add Leader tool and
the text editor shown over the view. Notes are created and changed
through the engine's commands.

**Items:** [`LeaderShape`](#cc_app-text_tool-leadershape) · [`TextOptions`](#cc_app-text_tool-textoptions) · [`TextTarget`](#cc_app-text_tool-texttarget) · [`TextEditor`](#cc_app-text_tool-texteditor) · [`text_tool`](#cc_app-text_tool-text_tool) · [`add_leader_tool`](#cc_app-text_tool-add_leader_tool) · [`canvas`](#cc_app-text_tool-canvas) · [`show`](#cc_app-text_tool-show) · [`options`](#cc_app-text_tool-options) · [`symbol_combo`](#cc_app-text_tool-symbol_combo)

<a id="cc_app-text_tool-leadershape"></a>

### enum `LeaderShape`

```rust
pub enum LeaderShape
```

The leader a new text gets.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`

**Variants**

- `None`
- `Straight`

  One segment from the text to the point.

- `Elbow`

  Two segments: from the text to an elbow, then to the point.


**Methods**

- `pub const ALL: [LeaderShape; 3]`
- `pub fn key(self) -> &'static str`

<a id="cc_app-text_tool-textoptions"></a>

### struct `TextOptions`

```rust
pub struct TextOptions
```

Options of the text tools (kept between uses, shown in the options bar).

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Default`

**Fields**

- `multiline: bool`
- `width: f64`

  Wrapping width of multiline text, paper millimeters.

- `leader: LeaderShape`
- `symbol: LeaderSymbol`

<a id="cc_app-text_tool-texttarget"></a>

### enum `TextTarget`

```rust
pub enum TextTarget
```

What the editor's text goes to.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Variants**

- `New { type_id: ElementTypeId, position: DVec2, leaders: Vec<Leader>, width: Option<f64> }`

  A new note at `position` with `leaders`.

- `Existing(ElementId)`

  An existing note.


<a id="cc_app-text_tool-texteditor"></a>

### struct `TextEditor`

```rust
pub struct TextEditor
```

The text editor open over a view.

**Traits:** `Debug`, `Clone`

*Some fields are private.*

<a id="cc_app-text_tool-text_tool"></a>

### fn `text_tool`

```rust
pub fn text_tool(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, view: &cc_core::View, type_id: ElementTypeId, xf: &Xf, px_per_mm: f64)
```

The Text tool: click the leader's end and elbow (when the options ask for
a leader), then where the text goes, and type it.

<a id="cc_app-text_tool-add_leader_tool"></a>

### fn `add_leader_tool`

```rust
pub fn add_leader_tool(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, view: &cc_core::View, id: ElementId, xf: &Xf, px_per_mm: f64)
```

The Add Leader tool: click the end (and elbow) of a new leader of note `id`.

<a id="cc_app-text_tool-canvas"></a>

### fn `canvas`

```rust
pub fn canvas(resp: &Response, state: &mut AppState, view: ViewId, xf: &Xf, drawing: &Drawing2D) -> bool
```

A double click on a note with the Select tool opens it in the editor.
Returns true when the pointer was used.

<a id="cc_app-text_tool-show"></a>

### fn `show`

```rust
pub fn show(ui: &Ui, state: &mut AppState, view: ViewId)
```

The text editor over `view`, when open there: Enter (single-line) or
Ctrl+Enter (multiline) or OK applies, Esc or Cancel closes it.

<a id="cc_app-text_tool-options"></a>

### fn `options`

```rust
pub fn options(ui: &mut Ui, state: &mut AppState, adding_leader: bool)
```

Options bar of the text tools.

<a id="cc_app-text_tool-symbol_combo"></a>

### fn `symbol_combo`

```rust
pub fn symbol_combo(ui: &mut Ui, id: impl std::hash::Hash + std::fmt::Debug, symbol: &mut LeaderSymbol) -> bool
```

A combo box of leader symbols; returns whether it changed.

<a id="mod-cc_app-theme"></a>

## `cc_app::theme`

<sub>`crates/cc_app/src/theme.rs`</sub>

Visual theme: color tokens, typography and spacing applied to egui.
Colors are defined once in `Palette` and every panel reads them from
`PALETTE` instead of hard-coding values, so the look stays consistent.
`LIGHT` and `DARK` hold the tokens of the two themes; `PALETTE` reads
the one the interface shows (`sync` follows the egui theme each frame),
and `ThemeChoice` is the user's preference: light, dark or the system's.

**Items:** [`Palette`](#cc_app-theme-palette) · [`LIGHT`](#cc_app-theme-light) · [`DARK`](#cc_app-theme-dark) · [`palette`](#cc_app-theme-palette) · [`FONT_SCALE_RANGE`](#cc_app-theme-font_scale_range) · [`font_scale`](#cc_app-theme-font_scale) · [`set_font_scale`](#cc_app-theme-set_font_scale) · [`ShownPalette`](#cc_app-theme-shownpalette) · [`PALETTE`](#cc_app-theme-palette) · [`sync`](#cc_app-theme-sync) · [`ThemeChoice`](#cc_app-theme-themechoice) · [`set_theme`](#cc_app-theme-set_theme) · [`APP_ICON_PNG`](#cc_app-theme-app_icon_png) · [`logo`](#cc_app-theme-logo) · [`RADIUS`](#cc_app-theme-radius) · [`semibold`](#cc_app-theme-semibold) · [`title`](#cc_app-theme-title) · [`panel_header`](#cc_app-theme-panel_header) · [`caption`](#cc_app-theme-caption) · [`muted`](#cc_app-theme-muted) · [`apply`](#cc_app-theme-apply) · [`fonts_with`](#cc_app-theme-fonts_with) · [`dock_style`](#cc_app-theme-dock_style)

<a id="cc_app-theme-palette"></a>

### struct `Palette`

```rust
pub struct Palette
```

Color tokens of a theme.

**Traits:** `Debug`, `Clone`, `Copy`

**Fields**

- `app_bg: Color32`

  Application background behind panels (ribbon strip, dock gaps).

- `panel: Color32`

  Side panels, ribbon and popups.

- `surface: Color32`

  Section headers and subtle fills inside panels.

- `canvas: Color32`

  Background of view tabs and the home screen.

- `paper: Color32`

  Paper under 2D drawings: white in both themes, since drawings are
  dark lines and text.

- `sheet_bg: Color32`

  Area around a sheet.

- `border: Color32`
- `border_strong: Color32`
- `text: Color32`
- `text_muted: Color32`
- `text_faint: Color32`
- `accent: Color32`
- `accent_soft: Color32`
- `accent_text: Color32`
- `hover: Color32`
- `pressed: Color32`
- `danger: Color32`
- `warning: Color32`
- `success: Color32`

  Positive actions: badges of commands that create something.

- `temporary: Color32`

  Border of a view with temporary hide/isolate.

- `icon_ink: Color32`

  Plain interface icons (strokes).

- `icon_tint: Color32`

  Second tone of two-tone icons (their soft fills).

- `matte: Color32`

  Neutral dark matte around a rendered picture (dark in both themes,
  so the picture's tones read the same).

- `matte_text: Color32`

  Text and marks drawn on `Palette::matte`.

- `syntax_command: Color32`

  The command names of a macro in the macro editor.

- `dark: bool`

  Whether this is a dark theme (egui base visuals).


<a id="cc_app-theme-light"></a>

### const `LIGHT`

```rust
pub const LIGHT: Palette
```

Color tokens of the light theme.

<a id="cc_app-theme-dark"></a>

### const `DARK`

```rust
pub const DARK: Palette
```

Color tokens of the dark theme.

<a id="cc_app-theme-palette"></a>

### fn `palette`

```rust
pub fn palette(ctx: &egui::Context) -> &'static Palette
```

The palette of the theme `ctx` shows.

<a id="cc_app-theme-font_scale_range"></a>

### const `FONT_SCALE_RANGE`

```rust
pub const FONT_SCALE_RANGE: std::ops::RangeInclusive<f32>
```

Smallest and largest font size multipliers.

<a id="cc_app-theme-font_scale"></a>

### fn `font_scale`

```rust
pub fn font_scale() -> f32
```

The multiplier of the interface text sizes (see `set_font_scale`).

<a id="cc_app-theme-set_font_scale"></a>

### fn `set_font_scale`

```rust
pub fn set_font_scale(ctx: &egui::Context, scale: f32)
```

Make the interface text `scale` times its normal size (independent of
the interface zoom): the text styles of both themes and the property
tables follow it. Out-of-range values are clamped.

<a id="cc_app-theme-shownpalette"></a>

### struct `ShownPalette`

```rust
pub struct ShownPalette
```

The palette of the theme shown: read like a constant (`PALETTE.text`).

**Traits:** `Debug`, `Clone`, `Copy`, `std::ops::Deref`

<a id="cc_app-theme-palette"></a>

### static `PALETTE`

```rust
pub static PALETTE: ShownPalette
```

The colors of the theme the interface shows (see `sync`).

<a id="cc_app-theme-sync"></a>

### fn `sync`

```rust
pub fn sync(ctx: &egui::Context)
```

Make `PALETTE` follow the theme `ctx` shows; call it at the start of
every frame (the system theme may change at any time).

<a id="cc_app-theme-themechoice"></a>

### enum `ThemeChoice`

```rust
pub enum ThemeChoice
```

The user's theme preference.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`

**Variants**

- `System`

  Follow the operating system.

- `Light`
- `Dark`

**Methods**

- `pub const ALL: [ThemeChoice; 3]`
- `pub fn code(self) -> &'static str`

  Stored form of the preference.

- `pub fn from_code(code: &str) -> Option<Self>`
- `pub fn label(self) -> String`

<a id="cc_app-theme-set_theme"></a>

### fn `set_theme`

```rust
pub fn set_theme(ctx: &egui::Context, choice: ThemeChoice)
```

Show the theme `choice` asks for.

<a id="cc_app-theme-app_icon_png"></a>

### const `APP_ICON_PNG`

```rust
pub const APP_ICON_PNG: &[u8]
```

The application icon (256 px PNG).

<a id="cc_app-theme-logo"></a>

### fn `logo`

```rust
pub fn logo(ctx: &egui::Context) -> Option<egui::TextureHandle>
```

Texture of the application icon, loaded by `apply` for the ribbon.

<a id="cc_app-theme-radius"></a>

### const `RADIUS`

```rust
pub const RADIUS: u8
```

Corner radius of buttons, fields and popups.

<a id="cc_app-theme-semibold"></a>

### fn `semibold`

```rust
pub fn semibold() -> FontFamily
```

Font family of the semibold weight, for titles and emphasis.

<a id="cc_app-theme-title"></a>

### fn `title`

```rust
pub fn title(text: impl Into<String>) -> RichText
```

Section or panel title text.

<a id="cc_app-theme-panel_header"></a>

### fn `panel_header`

```rust
pub fn panel_header(ui: &mut egui::Ui, title_text: &str, subtitle: Option<&str>) -> egui::Response
```

Full-width header strip at the top of a side panel; its response covers the strip.

<a id="cc_app-theme-caption"></a>

### fn `caption`

```rust
pub fn caption(text: impl Into<String>) -> RichText
```

Small uppercase-free caption, used for group labels.

<a id="cc_app-theme-muted"></a>

### fn `muted`

```rust
pub fn muted(text: impl Into<String>) -> RichText
```

Secondary text.

<a id="cc_app-theme-apply"></a>

### fn `apply`

```rust
pub fn apply(ctx: &egui::Context)
```

Install fonts, text styles, spacing and colors.

<a id="cc_app-theme-fonts_with"></a>

### fn `fonts_with`

```rust
pub fn fonts_with<'a>(chosen: impl Iterator<Item = (&'a cc_core::TextFont, &'a FontFamily)>) -> FontDefinitions
```

The interface's fonts and the drawing fonts `chosen`, each under its
family: its own face, Inter's for the letters it lacks, then the interface's.

<a id="cc_app-theme-dock_style"></a>

### fn `dock_style`

```rust
pub fn dock_style(style: &egui::Style) -> egui_dock::Style
```

Dock (view tabs) style matching the theme.

<a id="mod-cc_app-thumbnails"></a>

## `cc_app::thumbnails`

<sub>`crates/cc_app/src/thumbnails.rs`</sub>

Thumbnails: a small render of a project's model, shown on the home screen,
and of a component file, shown in the component library; stored in the application
data folder.

**Items:** [`SIZE`](#cc_app-thumbnails-size) · [`Job`](#cc_app-thumbnails-job) · [`project_file`](#cc_app-thumbnails-project_file) · [`sample_file`](#cc_app-thumbnails-sample_file) · [`component_file`](#cc_app-thumbnails-component_file) · [`component_scene`](#cc_app-thumbnails-component_scene) · [`process`](#cc_app-thumbnails-process)

<a id="cc_app-thumbnails-size"></a>

### const `SIZE`

```rust
pub const SIZE: [u32; 2]
```

Thumbnail size in pixels (3:2).

<a id="cc_app-thumbnails-job"></a>

### enum `Job`

```rust
pub enum Job
```

A thumbnail waiting to be rendered (rendering needs the GPU, which only the
app loop has).

**Traits:** `Debug`, `Clone`, `PartialEq`

**Variants**

- `Project(PathBuf)`

  The open document, saved at this path.

- `Component(PathBuf)`

  A component file, for the component library (see `component_file`).

- `Sample(&'static str)`

  A bundled sample project.


<a id="cc_app-thumbnails-project_file"></a>

### fn `project_file`

```rust
pub fn project_file(path: &Path) -> Option<PathBuf>
```

<a id="cc_app-thumbnails-sample_file"></a>

### fn `sample_file`

```rust
pub fn sample_file(name: &str) -> Option<PathBuf>
```

<a id="cc_app-thumbnails-component_file"></a>

### fn `component_file`

```rust
pub fn component_file(path: &Path) -> Option<PathBuf>
```

The thumbnail of the component file `path`: a 3D render of its first
type, shown in the component library's list. Its name follows the
file's size and modification time, so a file that changed gets a new one.

<a id="cc_app-thumbnails-component_scene"></a>

### fn `component_scene`

```rust
pub fn component_scene(path: &Path) -> Option<cc_engine::Session>
```

A new project with one instance of the first type of the component
file `path`, to render its thumbnail: placed at the origin, or, a door
or a window, in a wall just long enough to take it and a little taller
(a window on a low sill). `None` when the
file does not load or its component cannot be placed.

<a id="cc_app-thumbnails-process"></a>

### fn `process`

```rust
pub fn process(state: &mut AppState, rs: &egui_wgpu::RenderState, ctx: &egui::Context)
```

Render pending thumbnails: the projects' at once, one component's a
frame (its scene takes a while to build), asking `ctx` for another
frame while some are left.

<a id="mod-cc_app-title_bar"></a>

## `cc_app::title_bar`

<sub>`crates/cc_app/src/title_bar.rs`</sub>

The window's own title bar (#564): the app has no system title bar, so
the first row of the ribbon (or of the home screen) carries the app icon,
the name of the open file, centered, and the window buttons at the right
(minimize, maximize or restore, close). Dragging the row's empty space
moves the window and a double click maximizes or restores it; the window
edges resize it. On macOS the system's own buttons stay at the left, over
the row (`main.rs` asks for a full-size content view).

**Items:** [`HEIGHT`](#cc_app-title_bar-height) · [`own_buttons`](#cc_app-title_bar-own_buttons) · [`window_title`](#cc_app-title_bar-window_title) · [`title`](#cc_app-title_bar-title) · [`row`](#cc_app-title_bar-row) · [`resize_edges`](#cc_app-title_bar-resize_edges)

<a id="cc_app-title_bar-height"></a>

### const `HEIGHT`

```rust
pub const HEIGHT: f32
```

Height of the title row.

<a id="cc_app-title_bar-own_buttons"></a>

### fn `own_buttons`

```rust
pub const fn own_buttons() -> bool
```

The window has no system decorations: the app draws its buttons and
handles moving and resizing (on macOS the system still draws its buttons).

<a id="cc_app-title_bar-window_title"></a>

### fn `window_title`

```rust
pub fn window_title(path: Option<&std::path::Path>, name: &str, dirty: bool) -> String
```

The window title of an open project: the name of its file (`casa.ccad`),
or, not saved yet, the project's name; ` *` when it has unsaved changes.
The project's name alone stayed "New Project" in files saved under
another name (#498).

<a id="cc_app-title_bar-title"></a>

### fn `title`

```rust
pub fn title(state: &AppState) -> String
```

The title of the window as it is now: the open file, or the app alone.

<a id="cc_app-title_bar-row"></a>

### fn `row`

```rust
pub fn row(ui: &mut Ui, title: &str, contents: impl FnOnce(&mut Ui))
```

The title row: the app icon, then `contents` (left to right), `title`
centered in the window where it fits, and the window buttons.

<a id="cc_app-title_bar-resize_edges"></a>

### fn `resize_edges`

```rust
pub fn resize_edges(ctx: &egui::Context)
```

The window's edges and corners resize it (a window without system
decorations has no frame to drag), above every other widget.

<a id="mod-cc_app-title_block_env"></a>

## `cc_app::title_block_env`

<sub>`crates/cc_app/src/title_block_env.rs`</sub>

The title block editor: the component environment for a title block
(`ComponentKind::TitleBlock`). One *Sheet* view takes the place of the
plan, front, side and 3D views: the paper at a preview size (the sheet
the editor opened from, or A0–A4 portrait or landscape), its four edges
as locked reference planes, the component's own reference planes, and
the title block's pieces with their fields filled in (from that sheet,
else sample values) or shown as typed.
The canvas works in paper meters (millimeters / `MM`), so the sketch's
snapping to the millimeter, its pick distances and typed lengths
measure the printed paper; pieces are written in millimeters, the unit
of title block expressions. A coordinate on an edge is written `0`,
`SheetWidth` or `SheetHeight`, one on a reference plane as its name, so
the piece follows the paper. Every change is a `component_*` command.

**Items:** [`MM`](#cc_app-title_block_env-mm) · [`Preview`](#cc_app-title_block_env-preview) · [`SheetEditor`](#cc_app-title_block_env-sheeteditor) · [`is_open`](#cc_app-title_block_env-is_open) · [`sheet_title_block_of`](#cc_app-title_block_env-sheet_title_block_of) · [`sheet_title_block`](#cc_app-title_block_env-sheet_title_block) · [`edit_sheet`](#cc_app-title_block_env-edit_sheet) · [`new_title_block`](#cc_app-title_block_env-new_title_block) · [`iso_paper`](#cc_app-title_block_env-iso_paper) · [`paper`](#cc_app-title_block_env-paper) · [`scope_extra`](#cc_app-title_block_env-scope_extra) · [`SheetPlane`](#cc_app-title_block_env-sheetplane) · [`planes`](#cc_app-title_block_env-planes) · [`plane_view`](#cc_app-title_block_env-plane_view) · [`field_value`](#cc_app-title_block_env-field_value) · [`central`](#cc_app-title_block_env-central) · [`text_box`](#cc_app-title_block_env-text_box) · [`piece_at`](#cc_app-title_block_env-piece_at) · [`pieces_in`](#cc_app-title_block_env-pieces_in) · [`Picture`](#cc_app-title_block_env-picture) · [`picture`](#cc_app-title_block_env-picture) · [`picture_file`](#cc_app-title_block_env-picture_file) · [`image_rect`](#cc_app-title_block_env-image_rect) · [`pick_image`](#cc_app-title_block_env-pick_image) · [`coordinate`](#cc_app-title_block_env-coordinate) · [`place_text`](#cc_app-title_block_env-place_text) · [`field_menu`](#cc_app-title_block_env-field_menu) · [`insert_field`](#cc_app-title_block_env-insert_field) · [`sheet_plane_from_line`](#cc_app-title_block_env-sheet_plane_from_line) · [`is_sheet_sketch`](#cc_app-title_block_env-is_sheet_sketch) · [`start_lines`](#cc_app-title_block_env-start_lines) · [`chains`](#cc_app-title_block_env-chains) · [`finish_stroke`](#cc_app-title_block_env-finish_stroke) · [`edit_stroke`](#cc_app-title_block_env-edit_stroke) · [`delete_pieces`](#cc_app-title_block_env-delete_pieces) · [`ribbon`](#cc_app-title_block_env-ribbon) · [`options`](#cc_app-title_block_env-options) · [`panel_content`](#cc_app-title_block_env-panel_content)

<a id="cc_app-title_block_env-mm"></a>

### const `MM`

```rust
pub const MM: f64
```

Millimeters per canvas unit (the canvas is in paper meters).

<a id="cc_app-title_block_env-preview"></a>

### enum `Preview`

```rust
pub enum Preview
```

The paper the Sheet view shows.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Variants**

- `Sheet(ViewId)`

  A sheet's own paper.

- `Paper { size: SheetSize, portrait: bool }`

  An ISO size, portrait or landscape.


<a id="cc_app-title_block_env-sheeteditor"></a>

### struct `SheetEditor`

```rust
pub struct SheetEditor
```

The Sheet view's state.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `sheet: Option<ViewId>`

  The sheet the editor opened from: fields read it (else sample values).

- `preview: Preview`
- `raw_keys: bool`

  Show `{keys}` as typed instead of their values.

- `editing: Option<(usize, Vec<ProfilePoint>)>`

  The stroke whose sketch is open, with its points as they were.


*Some fields are private.*

**Methods**

- `pub fn new(sheet: Option<ViewId>, system: MeasurementSystem) -> Self`

  The editor of `sheet`'s title block, else previewed on the paper of
  a new sheet of the project's `system`.


<a id="cc_app-title_block_env-is_open"></a>

### fn `is_open`

```rust
pub fn is_open(state: &AppState) -> bool
```

Whether the component environment shows a title block.

<a id="cc_app-title_block_env-sheet_title_block_of"></a>

### fn `sheet_title_block_of`

```rust
pub fn sheet_title_block_of(state: &AppState, id: ViewId) -> Option<ElementTypeId>
```

The title block type of sheet `id`.

<a id="cc_app-title_block_env-sheet_title_block"></a>

### fn `sheet_title_block`

```rust
pub fn sheet_title_block(state: &AppState) -> Option<ElementTypeId>
```

The active sheet's title block type.

<a id="cc_app-title_block_env-edit_sheet"></a>

### fn `edit_sheet`

```rust
pub fn edit_sheet(state: &mut AppState, id: ViewId)
```

*Edit Title Block* on sheet `id`: make it the active view, then open its
title block on it. `open_view` only queues the tab, so the active view is
set here for the editor to read the sheet.

<a id="cc_app-title_block_env-new_title_block"></a>

### fn `new_title_block`

```rust
pub fn new_title_block(state: &mut AppState)
```

*New Title Block*: a copy of the standard layout under a name no type and
no component uses (`title_block_create` refuses both), opened.

<a id="cc_app-title_block_env-iso_paper"></a>

### fn `iso_paper`

```rust
pub fn iso_paper(size: SheetSize, portrait: bool) -> DVec2
```

An ISO paper in millimeters, portrait (long side up) or landscape.

<a id="cc_app-title_block_env-paper"></a>

### fn `paper`

```rust
pub fn paper(state: &AppState, preview: Preview) -> DVec2
```

The paper shown, millimeters.

<a id="cc_app-title_block_env-scope_extra"></a>

### fn `scope_extra`

```rust
pub fn scope_extra(paper: DVec2) -> [(&'static str, f64); 2]
```

The names expressions read for the paper, millimeters.

<a id="cc_app-title_block_env-sheetplane"></a>

### struct `SheetPlane`

```rust
pub struct SheetPlane
```

A line pieces snap to and are written against.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `name: String`

  What a coordinate on it is written as (`0`, `SheetWidth`, a plane's name).

- `label: String`

  What the canvas labels it.

- `vertical: bool`

  A vertical line (it fixes x); else horizontal (it fixes y).

- `at: f64`

  Where it stands, millimeters.

- `edge: bool`

  A paper edge (locked).


<a id="cc_app-title_block_env-planes"></a>

### fn `planes`

```rust
pub fn planes(def: &ComponentDef, paper: DVec2) -> Vec<SheetPlane>
```

The four paper edges, then the component's planes square to x or y
that resolve on this paper.

<a id="cc_app-title_block_env-plane_view"></a>

### fn `plane_view`

```rust
pub fn plane_view(planes: &[SheetPlane], k: f64) -> ComponentView
```

The planes as the lines of a `ComponentView`, `k` canvas units per
millimeter: the sketch snaps to them (`crate::component_sketch::snap`)
and writes coordinates on them as their names.

<a id="cc_app-title_block_env-field_value"></a>

### fn `field_value`

```rust
pub fn field_value(state: &AppState, ed: &SheetEditor, def: &ComponentDef, key: &str) -> Option<String>
```

The value of field `key` in the preview: from the sheet the editor
opened from, else a sample; `paper` is always the preview's.

<a id="cc_app-title_block_env-central"></a>

### fn `central`

```rust
pub fn central(ui: &mut Ui, state: &mut AppState)
```

The Sheet view: the paper, the planes, the title block, and the tools.

<a id="cc_app-title_block_env-text_box"></a>

### fn `text_box`

```rust
pub fn text_box(t: &SheetText) -> (DVec2, DVec2)
```

A text's extents (millimeters): as wide as its font sets it (estimated
for the default one) and 1.5 × its height per line, from its anchor, turned.

<a id="cc_app-title_block_env-piece_at"></a>

### fn `piece_at`

```rust
pub fn piece_at(pieces: &SheetPieces, p: DVec2, tol: f64) -> Option<usize>
```

The piece at `p` (millimeters): a text whose box holds it, else the
nearest stroke within `tol`, else a picture under it.

<a id="cc_app-title_block_env-pieces_in"></a>

### fn `pieces_in`

```rust
pub fn pieces_in(pieces: &SheetPieces, a: DVec2, b: DVec2) -> Vec<usize>
```

The pieces wholly inside the window from `a` to `b` (millimeters), in order.

<a id="cc_app-title_block_env-picture"></a>

### struct `Picture`

```rust
pub struct Picture
```

A picture for the Image tool: PNG, JPEG, GIF, BMP or WebP bytes (an SVG
drawn into a PNG), and its width / height.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `bytes: Vec<u8>`
- `aspect: f64`

<a id="cc_app-title_block_env-picture"></a>

### fn `picture`

```rust
pub fn picture(bytes: Vec<u8>) -> Option<Picture>
```

The picture in a file's bytes; an SVG is drawn into a PNG. `None` for
anything else, a file over the picture size limit, or a reader that
fails (a panic in a decoder is caught: files are hostile input).
usvg parses and renders nested elements recursively, and a deeply nested
file could overflow the caller's stack, which aborts the process; so the
file is read on a thread of its own with a large stack.

<a id="cc_app-title_block_env-picture_file"></a>

### fn `picture_file`

```rust
pub fn picture_file(path: &std::path::Path) -> Result<Picture, String>
```

The picture in file `path`; a file over the picture size limit is
refused before it is read.

<a id="cc_app-title_block_env-image_rect"></a>

### fn `image_rect`

```rust
pub fn image_rect(a: DVec2, b: DVec2, aspect: f64, free: bool) -> (DVec2, DVec2)
```

The rectangle a picture dragged from `a` to `b` fills (millimeters):
its bottom-left corner and size; the size keeps `aspect` (width /
height) unless `free`, following the longer dragged side.

<a id="cc_app-title_block_env-pick_image"></a>

### fn `pick_image`

```rust
pub fn pick_image(state: &mut AppState)
```

*Image*: pick a picture file, then drag its rectangle.

<a id="cc_app-title_block_env-coordinate"></a>

### fn `coordinate`

```rust
pub fn coordinate(planes: &[SheetPlane], value: f64, vertical: bool) -> String
```

The expression of a coordinate `value` (millimeters): the name of an
edge or plane standing there, else the number to a hundredth.

<a id="cc_app-title_block_env-place_text"></a>

### fn `place_text`

```rust
pub fn place_text(state: &mut AppState, planes: &[SheetPlane], at: DVec2)
```

Place a text at `at` (millimeters) and pick it.

<a id="cc_app-title_block_env-field_menu"></a>

### fn `field_menu`

```rust
pub fn field_menu(p: &cc_core::Project, def: &ComponentDef) -> Vec<(String, Vec<(String, String)>)>
```

The *Insert field* menu: groups of (name shown, key). The fixed fields,
with `issue_date` right after `date`, then a `project:` key per project
field and a `param:` key per text parameter of the title block.

<a id="cc_app-title_block_env-insert_field"></a>

### fn `insert_field`

```rust
pub fn insert_field(text: &str, key: &str, at: Option<usize>) -> (String, usize)
```

`text` with `{key}` inserted at character `at` (the end when `None` or
past it), and the character the cursor goes to after it.

<a id="cc_app-title_block_env-sheet_plane_from_line"></a>

### fn `sheet_plane_from_line`

```rust
pub fn sheet_plane_from_line(a: DVec2, b: DVec2) -> Option<(&'static str, f64)>
```

The plane two clicks (millimeters) make: `x` (a vertical line) or `y`,
and its position to a tenth of a millimeter.

<a id="cc_app-title_block_env-is_sheet_sketch"></a>

### fn `is_sheet_sketch`

```rust
pub fn is_sheet_sketch(state: &AppState) -> bool
```

Whether the open sketch draws a title block's lines.

<a id="cc_app-title_block_env-start_lines"></a>

### fn `start_lines`

```rust
pub fn start_lines(state: &mut AppState)
```

*Lines*: a new sketch on the Sheet view.

<a id="cc_app-title_block_env-chains"></a>

### fn `chains`

```rust
pub fn chains(curves: &[SketchCurve]) -> Vec<(Vec<SketchCurve>, bool)>
```

The curves in chains joined end to end (a chain stops where more than
two curves meet), each with whether it closes.

<a id="cc_app-title_block_env-finish_stroke"></a>

### fn `finish_stroke`

```rust
pub fn finish_stroke(state: &mut AppState)
```

*Finish* of a lines sketch: each chain becomes a stroke, closed when its
ends meet; an edited stroke takes the first chain. A chain that does not
make a stroke keeps the sketch open with the reason.

<a id="cc_app-title_block_env-edit_stroke"></a>

### fn `edit_stroke`

```rust
pub fn edit_stroke(state: &mut AppState, index: usize)
```

*Edit Sketch* of stroke `index`: its lines and arcs on the Sheet view.

<a id="cc_app-title_block_env-delete_pieces"></a>

### fn `delete_pieces`

```rust
pub fn delete_pieces(state: &mut AppState, list: &[usize])
```

Delete pieces `list`, in one step.

<a id="cc_app-title_block_env-ribbon"></a>

### fn `ribbon`

```rust
pub fn ribbon(ui: &mut Ui, state: &mut AppState)
```

The *Create* tab of the title block editor.

<a id="cc_app-title_block_env-options"></a>

### fn `options`

```rust
pub fn options(ui: &mut Ui, state: &mut AppState)
```

The options bar: the preview paper, raw keys, and the tool's hint.

<a id="cc_app-title_block_env-panel_content"></a>

### fn `panel_content`

```rust
pub fn panel_content(ui: &mut Ui, state: &mut AppState, name: &str, def: &ComponentDef)
```

The left panel: name, type, parameters (and the paper's size), and the
picked piece or plane.

<a id="mod-cc_app-tools"></a>

## `cc_app::tools`

<sub>`crates/cc_app/src/tools.rs`</sub>

Modeling tools: selection, walls, hosted openings, sketches, sections,
rooms, grids and dimensions.

**Items:** [`Tool`](#cc_app-tools-tool) · [`DimensionMode`](#cc_app-tools-dimensionmode) · [`Drag`](#cc_app-tools-drag) · [`Interaction`](#cc_app-tools-interaction) · [`ChainAt`](#cc_app-tools-chainat) · [`ChainStep`](#cc_app-tools-chainstep) · [`chain_back`](#cc_app-tools-chain_back) · [`chain_forward`](#cc_app-tools-chain_forward) · [`DimChain`](#cc_app-tools-dimchain) · [`Snap`](#cc_app-tools-snap) · [`snap_at`](#cc_app-tools-snap_at) · [`snap_on_level`](#cc_app-tools-snap_on_level) · [`along_line`](#cc_app-tools-along_line) · [`SNAP_PX`](#cc_app-tools-snap_px) · [`cad_snap`](#cc_app-tools-cad_snap) · [`CadIndexEntry`](#cc_app-tools-cadindexentry) · [`underlay_snap`](#cc_app-tools-underlay_snap) · [`round_step`](#cc_app-tools-round_step) · [`round_fine`](#cc_app-tools-round_fine) · [`select_box`](#cc_app-tools-select_box) · [`ModelSnaps`](#cc_app-tools-modelsnaps) · [`draw_snap`](#cc_app-tools-draw_snap) · [`label`](#cc_app-tools-label) · [`TEMP_DIM`](#cc_app-tools-temp_dim) · [`dim_text`](#cc_app-tools-dim_text) · [`temp_measure`](#cc_app-tools-temp_measure) · [`temp_dimension`](#cc_app-tools-temp_dimension) · [`dimension_line`](#cc_app-tools-dimension_line) · [`TypedInput`](#cc_app-tools-typedinput) · [`handle`](#cc_app-tools-handle) · [`run_create`](#cc_app-tools-run_create) · [`MepOptions`](#cc_app-tools-mepoptions) · [`device_type`](#cc_app-tools-device_type) · [`ComponentGroup`](#cc_app-tools-componentgroup) · [`component_group`](#cc_app-tools-component_group) · [`tool_types`](#cc_app-tools-tool_types) · [`mep_component_type`](#cc_app-tools-mep_component_type) · [`Run`](#cc_app-tools-run) · [`default_run_offset`](#cc_app-tools-default_run_offset) · [`TrussOptions`](#cc_app-tools-trussoptions) · [`truss_command`](#cc_app-tools-truss_command) · [`BracingOptions`](#cc_app-tools-bracingoptions) · [`bracing_command`](#cc_app-tools-bracing_command) · [`foundation_type`](#cc_app-tools-foundation_type) · [`is_strip`](#cc_app-tools-is_strip) · [`grid_crossings`](#cc_app-tools-grid_crossings) · [`beam_command`](#cc_app-tools-beam_command) · [`RailingHostOptions`](#cc_app-tools-railinghostoptions) · [`railing_host`](#cc_app-tools-railing_host) · [`SweepOptions`](#cc_app-tools-sweepoptions) · [`finish_sweep`](#cc_app-tools-finish_sweep) · [`finish_railing`](#cc_app-tools-finish_railing) · [`chained_segment`](#cc_app-tools-chained_segment) · [`linear_direction`](#cc_app-tools-linear_direction) · [`draw_line_guide`](#cc_app-tools-draw_line_guide) · [`paint_dimension`](#cc_app-tools-paint_dimension) · [`line_at`](#cc_app-tools-line_at) · [`point_on_segment`](#cc_app-tools-point_on_segment) · [`arc_at`](#cc_app-tools-arc_at) · [`place_wall_segment`](#cc_app-tools-place_wall_segment) · [`wall_body`](#cc_app-tools-wall_body) · [`WallMode`](#cc_app-tools-wallmode) · [`spline_wall_escape`](#cc_app-tools-spline_wall_escape) · [`arc_preview`](#cc_app-tools-arc_preview) · [`takes_sill`](#cc_app-tools-takes_sill) · [`SILL_RANGE`](#cc_app-tools-sill_range) · [`hosted_sill`](#cc_app-tools-hosted_sill) · [`create_opening`](#cc_app-tools-create_opening) · [`add_opening`](#cc_app-tools-add_opening) · [`resize_cursor`](#cc_app-tools-resize_cursor) · [`move_elements`](#cc_app-tools-move_elements) · [`copy_elements`](#cc_app-tools-copy_elements) · [`duplicate`](#cc_app-tools-duplicate) · [`rotate_elements`](#cc_app-tools-rotate_elements) · [`mirror_elements`](#cc_app-tools-mirror_elements) · [`rotate_selection`](#cc_app-tools-rotate_selection)

<a id="cc_app-tools-tool"></a>

### enum `Tool`

```rust
pub enum Tool
```

**Traits:** `Debug`, `Clone`, `PartialEq`

**Variants**

- `Select`
- `Wall { type_id: ElementTypeId, }`
- `Hosted { category: Category, type_id: ElementTypeId, }`
- `Sketch { category: Category, type_id: ElementTypeId, }`
- `Section`
- `Callout`

  Draw a callout's rectangle in a plan, section or elevation.

- `InteriorElevation`

  Place an interior elevation marker in a space of a floor plan (see
  `crate::interior_ui`).

- `DetailLine`

  Draw detail lines in the active 2D view (mode and style in
  `AppState::detail`, see `crate::detail_ui`).

- `Room { type_id: ElementTypeId, }`
- `RoomSeparator`

  Room separation lines, drawn by two clicks (their type is made by the engine).

- `AreaBoundary`

  Area boundary lines of the active area plan's scheme, drawn by two clicks.

- `Area`

  Areas of the active area plan's scheme, placed by a click inside its lines.

- `Grid { type_id: ElementTypeId, }`
- `Dimension { type_id: ElementTypeId, mode: DimensionMode, }`
- `Column { type_id: ElementTypeId, material: Option<cc_core::StructuralMaterial>, }`
- `Beam { type_id: ElementTypeId, material: Option<cc_core::StructuralMaterial>, }`
- `Footing { type_id: ElementTypeId, }`

  Click to place a pad footing; Space turns it by 90°. With a strip
  type, draw strip footings as walls are drawn (lines or arcs).

- `Truss { material: cc_core::StructuralMaterial, }`

  Click the two ends of a truss (options in `AppState::truss`) of the Structure tab's material.

- `Bracing { material: cc_core::StructuralMaterial, }`

  Click the two column axes of a braced bay (options in `AppState::bracing`).

- `Stair { type_id: ElementTypeId, }`
- `Ramp { type_id: ElementTypeId, }`
- `Railing { type_id: ElementTypeId, }`
- `Sweep { type_id: ElementTypeId, }`

  Click the points of a swept profile's path (options in `AppState::sweep`).

- `Component { type_id: ElementTypeId, }`
- `Pipe { type_id: ElementTypeId, }`

  Click the ends of pipe runs, one after the other (options in `AppState::mep`).

- `Conduit { type_id: ElementTypeId, }`

  Click the ends of conduit runs, one after the other.

- `CableTray { type_id: ElementTypeId, }`

  Click the ends of cable tray runs, one after the other.

- `LightningConductor { type_id: ElementTypeId, }`

  Click the ends of lightning protection conductors, one after the other.

- `Valve { type_id: ElementTypeId, }`

  Click a pipe to place a valve on it.

- `Move`
- `Copy`
- `Rotate`
- `Mirror { draw: bool, }`

  Mirror across a picked line (`draw: false`) or a drawn axis.

- `Array`
- `TrimCorner`
- `TrimExtend`
- `Split`
- `Offset`
- `Align`
- `PushPull`

  Push or pull a face of a mass in a 3D view.

- `ToggleJoin`

  Click near a wall end to allow or disallow its join.

- `Measure`

  Measure between two points; the result stays until the next pick.

- `JoinGeometry { unjoin: bool, }`

  Pick an element, then others to join (or unjoin) their geometry with it.

- `JoinRoof`

  Pick a roof (a wing or bay), then the roof it meets, to join them
  (the first pick is kept in `interaction.targets`).

- `AttachTop`

  Click the roof, ceiling or floor the selected walls' tops attach to
  (the walls are kept in `interaction.targets`).

- `Paste`

  Place the clipboard with a click.

- `PlaceGroup { group: cc_core::GroupId, }`

  Place copies of a group with clicks (see `crate::group_ui`).

- `MatchType`

  Pick an element, then click others to give them its type.

- `Text { type_id: ElementTypeId, }`

  Place text notes (options in `AppState::text_options`).

- `LevelMark { type_id: ElementTypeId, }`

  Place level marks in plans, elevations and sections.

- `DetailComponent { type_id: ElementTypeId, }`

  Place detail components in 2D views (options in `AppState::detail_component`).

- `AddLeader { id: ElementId, }`

  Add a leader to the text note `id`.

- `Opening { host: ElementId, floor: bool, }`

  Sketch an opening in `host`: a courtyard in a roof, or a shaft or
  stairwell in a floor (`floor`).

- `Demolish`

  Click elements to demolish them in the view's phase.

- `Interact`

  Click placed components to run their actions (see `crate::interact`).

- `CurtainGrid`

  Click curtain walls to edit their grids and panels (options in `AppState::curtain`).

- `Paint { remove: bool, }`

  Click faces in a 3D view to paint them with `AppState::paint_material`
  (or to take their paint off).

- `Pick { point: bool, }`

  Pick an element (or, with `point`, a point in a plan) for a field of
  a plugin command's form, hidden meanwhile (see `crate::plugin_form`).


**Methods**

- `pub fn name_key(&self, project: &Project) -> &'static str`

  Translation key of the tool's name as the options bar shows it: the
  footing tool drawing a strip type is named for strips, the component
  tool for the plumbing fixtures or devices it places.

- `pub fn key(&self) -> &'static str`

  Translation key of the tool name.

- `pub fn type_id(&self) -> Option<ElementTypeId>`
- `pub fn material(&self) -> Option<cc_core::StructuralMaterial>`

  The structural material a column or beam tool's types keep to.

- `pub fn category(&self) -> Option<Category>`
- `pub fn with_type(&self, id: ElementTypeId) -> Tool`
- `pub fn similar(project: &Project, e: &cc_core::Element) -> Option<Tool>`

  The tool that draws another element like `e` (*Create Similar*,
  #405): its category's tool with its type (a foundation slab's
  sketch, a dimension's kind). `None` for elements that are not drawn
  with a tool.

- `pub fn for_category(project: &Project, category: Category) -> Option<Tool>`

  Tool for creating elements of `category` with its default type
  (foundations: a pad footing with the first pad type).


<a id="cc_app-tools-dimensionmode"></a>

### enum `DimensionMode`

```rust
pub enum DimensionMode
```

What the dimension tool places.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`, `Default`

**Variants**

- `Aligned`
- `Linear`

  Horizontal or vertical, chosen by where the line is placed.

- `Ordinate`

  Running dimensions from an origin, horizontal or vertical.

- `Angular`
- `Radial`
- `Diameter`

**Methods**

- `pub const ALL: [DimensionMode; 6]`
- `pub fn key(self) -> &'static str`
- `pub fn hint_key(self) -> &'static str`

<a id="cc_app-tools-drag"></a>

### enum `Drag`

```rust
pub enum Drag
```

**Traits:** `Debug`, `Clone`

**Variants**

- `Box { start: Pos2, }`
- `Grip { id: ElementId, at_start: bool, fixed: DVec2, }`

  An end handle of a wall, beam or grid; `fixed` is the other end.

- `DetailGrip { id: ElementId, which: u8, }`

  A grip of a selected detail line (see `crate::sketch_mode::moved` for `which`).

- `Knot { id: ElementId, knot: usize, }`

  A point a spline wall passes through (its `knot`-th, between its
  ends): it moves with its handles.

- `Bend { id: ElementId, a: DVec2, b: DVec2, }`

  The curvature handle of an arc wall from `a` to `b`: the arc passes through the cursor.

- `Move { start: DVec2, ids: Vec<ElementId>, copy: bool, }`
- `DimLine { ids: Vec<ElementId>, lead: ElementId, start: DVec2, }`

  The line of dimensions, away from or toward what they measure; `lead`
  is the one the drag started on (see `dim_edit::drag_line`).

- `Tag { tag: cc_views::TagHandle, start: DVec2, }`

  The tag of an element, as drawn when the drag started.

- `TagRotate { tag: cc_views::TagHandle, }`

  The grip that turns the tag of a selected element.

- `FittingTag { tag: cc_views::FittingTagHandle, start: DVec2, }`

  The label of a fitting in a services plan, as drawn when the drag started.

- `Bubble { bubble: cc_views::BubbleHandle, start: DVec2, }`

  A grid's bubble, as drawn when the drag started.

- `LevelHead { level: LevelId, head: cc_views::LevelHeadHandle, kink: bool, start: DVec2, }`

  A head of a level in an elevation or a section, as drawn when the
  drag started (see `crate::level_head_ui`).

- `Mark { mark: cc_views::MarkHandle, start: DVec2, }`

  An elevation's marker in a floor plan, as drawn when the drag started.

- `RoomLegend { lo: DVec2, hi: DVec2, start: DVec2, }`

  The room colors legend of a floor plan: its corners when the drag started.

- `Section { view: ViewId, part: crate::section_mark::Part, start: DVec2, }`

  A section's mark in a plan: the whole mark, an end or a piece of
  its split line, grabbed at `start`.

- `Callout { view: ViewId, part: crate::callout_ui::Part, start: DVec2, }`

  A callout's mark: the whole mark or a corner, grabbed at `start`.

- `InteriorCrop { view: ViewId, side: usize, rect: cc_core::CropBox, }`

  A side of an interior elevation's crop region (as
  `crate::interior_ui::crop_handles` counts them), dragged from `rect`.

- `Opening(crate::opening_handles::Held)`

  A handle of the wall opening selected alone (see `crate::opening_handles`).

- `CropEdge { view: ViewId, edge: cc_core::CropEdge, }`

  An edge grip of a view's crop region (see `crate::crop_ui`).

- `CropVertex { view: ViewId, index: usize, }`

  A corner of a view's edited crop shape (see `crate::crop_ui`).

- `CropBreak { view: ViewId, index: usize, end: bool, }`

  A side of a view break's strip: its start, or its end with `end`.

- `CropAnnotation { view: ViewId, edge: cc_core::CropEdge, }`

  A side grip of a view's annotation crop: sets that side's offset.

- `Hotspot { id: ElementId, name: String, z: f64, shape: cc_core::HotspotShape, color: Color32, }`

  A hotspot of a scripted component, at elevation `z` (absolute).


<a id="cc_app-tools-interaction"></a>

### struct `Interaction`

```rust
pub struct Interaction
```

Transient state of the active tool.

**Traits:** `Debug`, `Clone`, `Default`

**Fields**

- `targets_lines: Vec<(glam::DVec2, glam::DVec2)>`

  Lines under the measuring tool's first pick.

- `anchor: Option<DVec2>`

  Wall chain anchor or section start.

- `points: Vec<DVec2>`

  Sketch points.

- `flip_hand: bool`
- `wall_flip: bool`

  The wall tool draws walls with their sides swapped: the exterior on
  the right of the line drawn (Space while drawing).

- `drag: Option<Drag>`
- `targets: Vec<ElementId>`

  Elements a transform tool acts on (the selection when it started).

- `center: Option<DVec2>`

  Rotation center.

- `placing_center: bool`

  The next click sets the rotation center.

- `tracked: Vec<DVec2>`

  Points acquired for alignment guides (see `snap`).

- `prev_dir: Option<DVec2>`

  Direction back along the previous segment of a chain (angle reference).

- `rotation: f64`

  Rotation of the next component, degrees.

- `plane_z: Option<f64>`

  Height of the working plane of a tool in the 3D view (the first point picked).

- `dim_chain: Option<DimChain>`

  The dimension chain being continued (continuous dimensioning).

- `push: Option<(ElementId, cc_core::mass::MassFace, glam::DVec3, glam::DVec3)>`

  Push/pull: the mass face picked (the mass, the face, a point on it and its outward normal).

- `chain: Vec<ChainStep>`

  The segments a chain tool placed, latest last (see `chain_back`).

- `chain_redo: Vec<ChainStep>`

  Segments taken back, latest last, for redo.

- `tag_menu: Option<(ViewId, ElementId)>`

  The tag (or grid bubbles) a context menu was opened on: the view and the element.

- `fitting_menu: Option<(ViewId, String)>`

  The fitting label a context menu was opened on: the view and the fitting's key.

- `level_menu: Option<(ViewId, LevelId)>`

  The level a context menu was opened on in an elevation or a section: the view and the level.

- `element_menu: Option<ViewId>`

  The view whose right-click menu of the selection (or of the view) is open (see `crate::context_menu`).

- `tool_menu: Option<ViewId>`

  The view whose right-click menu of the active tool is open (see `crate::context_menu::tool`).

- `tab: crate::preselect::TabCycle`

  Tab cycling the Select tool's pre-selection (issue #406).


**Methods**

- `pub fn is_idle(&self) -> bool`

<a id="cc_app-tools-chainat"></a>

### struct `ChainAt`

```rust
pub struct ChainAt
```

Where a chain stands: its anchor, the direction angles are measured
from, and the elevation a pipe or conduit run goes on at.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Default`

*Some fields are private.*

<a id="cc_app-tools-chainstep"></a>

### struct `ChainStep`

```rust
pub struct ChainStep
```

A segment a chain tool placed: the chain before and after it, its undo
steps (a pipe's rise and run are two), and the document revision it left
(or, taken back, the revision the undo left), so a step is only taken
back or redone when nothing else changed the model meanwhile.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

*Some fields are private.*

<a id="cc_app-tools-chain_back"></a>

### fn `chain_back`

```rust
pub fn chain_back(state: &mut AppState) -> bool
```

Backspace or Ctrl+Z while a chain tool is drawing: take back the last
segment (undoing it) and go on from where it started, without leaving
the tool; with no segment left, drop the start point. A railing's last
point and an arc wall's picked end go first. Returns whether it did
anything.

<a id="cc_app-tools-chain_forward"></a>

### fn `chain_forward`

```rust
pub fn chain_forward(state: &mut AppState) -> bool
```

Ctrl+Y after `chain_back`: place the segment again and go on from its end.

<a id="cc_app-tools-dimchain"></a>

### struct `DimChain`

```rust
pub struct DimChain
```

A chain of dimensions being placed: the next one measures from `last`
(the origin of ordinate dimensions, which stays) along `dir` and sits on
the line through `line`.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`

**Fields**

- `view: ViewId`
- `last: DVec2`
- `dir: DVec2`
- `line: DVec2`
- `linear: bool`

  Linear (horizontal or vertical) rather than aligned dimensions.

- `ordinate: bool`

  Running dimensions from the origin `last`.


<a id="cc_app-tools-snap"></a>

### struct `Snap`

```rust
pub(crate) struct Snap
```

**Traits:** `Debug`, `Clone`, `Copy`

**Fields**

- `point: DVec2`

*Some fields are private.*

**Methods**

- `pub(crate) fn plain(point: DVec2, on_point: bool) -> Self`

  A snap to `point`, shown as an end point when `on_point`, else free.

- `pub(crate) fn nearest(point: DVec2) -> Self`

  A snap to the nearest point of a line.

- `pub(crate) fn is_free(&self) -> bool`

  Whether nothing was snapped to.


<a id="cc_app-tools-snap_at"></a>

### fn `snap_at`

```rust
pub(crate) fn snap_at(state: &mut AppState, level: Option<LevelId>, raw: DVec2, anchor: Option<DVec2>, extra: &[DVec2], scale: f64, ortho: bool) -> Snap
```

Snap through `snap` with the interaction's acquired points, and
acquire the point when it is a model point.

<a id="cc_app-tools-snap_on_level"></a>

### fn `snap_on_level`

```rust
pub(crate) fn snap_on_level(state: &mut AppState, level: Option<LevelId>, raw: DVec2, anchor: Option<DVec2>, extra: &[DVec2], scale: f64, ortho: bool, cad: &cc_core::cad::CadSnap) -> Snap
```

`snap_at` with the snap features `cad` in place of those of the active
view's drawing: what a tool drawing on a level's plane in a 3D view
snaps to (the level's model points, the acquired ones, angles and
rounded lengths), where the view draws no plan.

<a id="cc_app-tools-along_line"></a>

### fn `along_line`

```rust
pub(crate) fn along_line(s: Snap, fixed: DVec2, dir: DVec2, step: f64) -> Snap
```

`s` held on the line from `fixed` along the unit `dir`: the foot of the
snapped point on it, at a length rounded to `step` unless the snapped
point lies on the line already. A guide runs along the line.

<a id="cc_app-tools-snap_px"></a>

### const `SNAP_PX`

```rust
pub(crate) const SNAP_PX: f64
```

Snap distance on screen, points.

<a id="cc_app-tools-cad_snap"></a>

### fn `cad_snap`

```rust
pub(crate) fn cad_snap(state: &mut AppState, raw: DVec2, r: f64) -> cc_core::cad::CadSnap
```

Snap features of the imported drawings and detail lines shown in the
active view near `raw`, and of the lines of its underlay (the other
levels' plans drawn under it).

<a id="cc_app-tools-cadindexentry"></a>

### type alias `CadIndexEntry`

```rust
pub type CadIndexEntry = (std::sync::Arc<cc_core::CadDrawing>, std::sync::Arc<cc_core::cad::CadSnapIndex>)
```

An imported drawing and the snap index built from it.

<a id="cc_app-tools-underlay_snap"></a>

### fn `underlay_snap`

```rust
pub(crate) fn underlay_snap(drawing: &Drawing2D, raw: DVec2, r: f64, out: &mut cc_core::cad::CadSnap)
```

Lines of `drawing`'s underlay passing within `r` of `raw`, with their
ends and midpoints (the underlay has no arcs: plans draw them as chords).

<a id="cc_app-tools-round_step"></a>

### fn `round_step`

```rust
pub(crate) fn round_step(scale: f64) -> f64
```

Increment for rounding free coordinates at the current zoom: 1 cm to
10 m in metric projects, 1/2" to 20'-0" in imperial ones, so drawn
lengths land on round values of the project's system.

<a id="cc_app-tools-round_fine"></a>

### fn `round_fine`

```rust
pub(crate) fn round_fine(meters: f64) -> f64
```

`meters` rounded to a millimeter, or to 1/16" in imperial projects
(component reference planes and sketches), to 1e-7 m so it writes short.

<a id="cc_app-tools-select_box"></a>

### fn `select_box`

```rust
pub(crate) fn select_box(painter: &egui::Painter, start: egui::Pos2, cur: egui::Pos2)
```

Snap `raw` to model points, wall lines, alignments and angle/length
increments. `tracked` are points acquired by hovering them earlier:
with the anchor and `extra` they cast horizontal, vertical and wall-line
guides; a crossing of two guides, or of a guide with the current
direction from the anchor, is a snap point.
The selection rectangle from `start` to `cur`: a window (solid outline)
dragged to the right, a crossing (dashed, green) dragged to the left.

<a id="cc_app-tools-modelsnaps"></a>

### struct `ModelSnaps`

```rust
pub(crate) struct ModelSnaps
```

The model's snap candidates on a level: element ends, midpoints, lines and arcs, outlines,
grid lines and crossings, risers. They depend only on the model, so they are gathered once
per revision and level (see `model_snaps_cached`), not on every pointer move.

**Traits:** `Debug`, `Default`

*Some fields are private.*

<a id="cc_app-tools-draw_snap"></a>

### fn `draw_snap`

```rust
pub(crate) fn draw_snap(painter: &Painter, xf: &impl PlanScreen, s: Snap)
```

<a id="cc_app-tools-label"></a>

### fn `label`

```rust
pub(crate) fn label(painter: &Painter, pos: Pos2, text: String)
```

<a id="cc_app-tools-temp_dim"></a>

### const `TEMP_DIM`

```rust
pub(crate) const TEMP_DIM: Color32
```

Color of temporary dimensions.

<a id="cc_app-tools-dim_text"></a>

### fn `dim_text`

```rust
pub(crate) fn dim_text(painter: &Painter, pos: Pos2, text: String, angle: f32, strong: bool)
```

Text on a light background, centered at `pos` and rotated by `angle`
(radians, screen orientation), kept upright.

<a id="cc_app-tools-temp_measure"></a>

### fn `temp_measure`

```rust
pub(crate) fn temp_measure(painter: &Painter, xf: &Xf, a: DVec2, b: DVec2) -> (Pos2, egui::Vec2, f32)
```

Temporary dimension measuring from `a` to `b` (both drawn as small
ticks on the measuring line). Returns the screen center, size and
rotation of its value, for clicking.

<a id="cc_app-tools-temp_dimension"></a>

### fn `temp_dimension`

```rust
pub(crate) fn temp_dimension(painter: &Painter, xf: &impl PlanScreen, a: DVec2, p: DVec2, reference: Option<DVec2>, typed: Option<&TypedInput>, side: f64)
```

Temporary dimension of a segment being drawn from `a` to `p`: a
dimension line beside it with its length (or the typed value) and an
arc with the angle to `reference` (the previous segment, or the X axis).

<a id="cc_app-tools-dimension_line"></a>

### fn `dimension_line`

```rust
pub(crate) fn dimension_line(painter: &Painter, xf: &impl PlanScreen, a: DVec2, p: DVec2, typed: &str, active: bool, side: f64)
```

A temporary dimension line beside the segment from `a` to `p` (to its
left, `side` further out) with its length, or the `typed` value;
`active` marks the field typing goes to.

<a id="cc_app-tools-typedinput"></a>

### struct `TypedInput`

```rust
pub struct TypedInput
```

Values typed while drawing a segment: digits go to the active field
(length, or angle after Tab), in the project's length unit and degrees.

**Traits:** `Debug`, `Clone`, `Default`, `PartialEq`

**Fields**

- `length: String`
- `angle: String`
- `angle_active: bool`

  Typing goes to the angle.


**Methods**

- `pub fn is_empty(&self) -> bool`
- `pub fn clear(&mut self)`
- `pub fn push(&mut self, ch: char)`
- `pub fn pop(&mut self)`
- `pub fn length_value(&self) -> Option<f64>`
- `pub fn angle_value(&self) -> Option<f64>`
- `pub fn second_length(&self) -> Option<f64>`

  The second field read as a length, for tools that take two (a
  rectangle's width and depth).

- `pub fn type_char(&mut self, ch: char, second_is_length: bool) -> bool`

  Takes a character typed into the active field, if it belongs in a
  value: digits and decimal marks, and in feet and inches the marks,
  fractions (`12'6 1/2"`) and, inside a length already started, a space
  or a dash. `second_is_length` when the second field is a length too.

- `pub fn apply(&self, a: DVec2, p: DVec2, reference: Option<DVec2>) -> DVec2`

  The end of a segment from `a` toward the cursor `p`, with the typed
  length and the typed angle from `reference` (the X axis by default;
  the angle turns to the cursor's side of it).


<a id="cc_app-tools-handle"></a>

### fn `handle`

```rust
pub fn handle(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, view: &View, xf: &Xf, drawing: &Drawing2D)
```

<a id="cc_app-tools-run_create"></a>

### fn `run_create`

```rust
pub(crate) fn run_create<C: cc_engine::Command + serde::Serialize>(state: &mut AppState, command: C) -> Option<ElementId>
```

Run a creating command: the new element is selected; a refusal goes to the status bar.

<a id="cc_app-tools-mepoptions"></a>

### struct `MepOptions`

```rust
pub struct MepOptions
```

Options of the pipe and conduit tools and of placing devices, kept between uses.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `system: Option<cc_core::SystemId>`

  System of new pipes.

- `circuit: Option<cc_core::SystemId>`

  Circuit of new conduits and devices.

- `data: Option<cc_core::SystemId>`

  Cabling (a rack's data system) of new data outlets.

- `lightning: Option<cc_core::SystemId>`

  Lightning protection system of new conductors and devices (`None`: the engine's default).

- `offset: Option<f64>`

  Elevation of new pipes and conduits above the level (`None`: the engine's default).

- `slope: Option<f64>`

  Fall of new pipes, percent (`None`: the default for the system and diameter).

- `chain: Option<f64>`

  Elevation where the next run of a chain starts (the end of the last one).

- `rise: Option<f64>`

  Elevation a chain goes up or down to at its last point before the next
  run (a vertical run), set by changing the elevation while drawing.

- `depth: Option<f64>`

  In a section or elevation, how far along the view direction the chain
  being drawn lies (`cc_views::Frame::depth`).


<a id="cc_app-tools-device_type"></a>

### fn `device_type`

```rust
pub fn device_type(project: &Project, type_id: ElementTypeId) -> Option<cc_core::DeviceKind>
```

The device kind of a component type, if it is an electrical device.

<a id="cc_app-tools-componentgroup"></a>

### enum `ComponentGroup`

```rust
pub enum ComponentGroup
```

The ribbon tool that places a component type: the generic component tool,
plumbing fixtures, electrical devices, or a device with a tool of its own
(`commands::DEVICE_TOOLS`). The options bar lists the types of one of these.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Variants**

- `Generic`
- `Fixture`
- `Device`
- `Own(cc_core::DeviceKind)`

<a id="cc_app-tools-component_group"></a>

### fn `component_group`

```rust
pub fn component_group(project: &Project, type_id: ElementTypeId) -> ComponentGroup
```

Which tool places `type_id` (`Generic` for any type that is no fixture or device).

<a id="cc_app-tools-tool_types"></a>

### fn `tool_types`

```rust
pub fn tool_types(project: &Project, category: Category, type_id: ElementTypeId, material: Option<cc_core::StructuralMaterial>) -> Vec<(ElementTypeId, String)>
```

The types the options bar offers to a tool of `category` placing `type_id`:
all of the category, but for components only those placed by the same
tool (fixtures, electrical devices, a device with its own tool, the rest).

<a id="cc_app-tools-mep_component_type"></a>

### fn `mep_component_type`

```rust
pub fn mep_component_type(project: &Project, device: bool) -> Option<ElementTypeId>
```

The first component type that is an electrical device (`device`) or a plumbing fixture.

<a id="cc_app-tools-run"></a>

### enum `Run`

```rust
pub enum Run
```

What a run tool draws.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Drop`

**Variants**

- `Pipe`
- `Conduit`
- `Tray`
- `Conductor`

<a id="cc_app-tools-default_run_offset"></a>

### fn `default_run_offset`

```rust
pub fn default_run_offset(project: &Project, run: Run, system: Option<cc_core::SystemId>, level: Option<LevelId>) -> f64
```

The elevation above the level new runs of `run` take when none is set
(pipes by the kind of `system`, conduits and trays by `level`).

<a id="cc_app-tools-trussoptions"></a>

### struct `TrussOptions`

```rust
pub struct TrussOptions
```

Truss tool options, kept between uses.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `shape: cc_core::truss::TrussShape`
- `pattern: cc_core::truss::TrussPattern`
- `height: f64`

  Chord to chord (flat), or the rise (mono, gable), meters.

- `panels: u32`

  Number of panels; 0 picks about one per 1.5 m.

- `copies: u32`
- `spacing: f64`

  Copy to copy, meters.


<a id="cc_app-tools-truss_command"></a>

### fn `truss_command`

```rust
pub fn truss_command(o: &TrussOptions, material: cc_core::StructuralMaterial, level: LevelId, a: DVec2, b: DVec2) -> cc_engine::commands::framing::TrussCreate
```

The command the tool runs for a truss from `a` to `b`.

<a id="cc_app-tools-bracingoptions"></a>

### struct `BracingOptions`

```rust
pub struct BracingOptions
```

Bracing tool options, kept between uses.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `pattern: cc_core::bracing::BracingPattern`
- `height: f64`

  One storey, meters.

- `stories: u32`
- `flip: bool`

  A diagonal rises toward the first click instead of the second.

- `alternate: bool`

  Diagonals change direction storey by storey.


<a id="cc_app-tools-bracing_command"></a>

### fn `bracing_command`

```rust
pub fn bracing_command(o: &BracingOptions, material: cc_core::StructuralMaterial, level: LevelId, a: DVec2, b: DVec2) -> cc_engine::commands::bracing::BracingCreate
```

The command the tool runs for a braced bay from `a` to `b`.

<a id="cc_app-tools-foundation_type"></a>

### fn `foundation_type`

```rust
pub fn foundation_type(project: &Project, kind: cc_core::FoundationKind) -> Option<ElementTypeId>
```

The first foundation type of `kind`.

<a id="cc_app-tools-is_strip"></a>

### fn `is_strip`

```rust
pub fn is_strip(project: &Project, type_id: ElementTypeId) -> bool
```

<a id="cc_app-tools-grid_crossings"></a>

### fn `grid_crossings`

```rust
pub(crate) fn grid_crossings(project: &Project) -> Vec<DVec2>
```

Intersections of grid lines, offered as snap points.

<a id="cc_app-tools-beam_command"></a>

### fn `beam_command`

```rust
pub fn beam_command(level: LevelId, type_id: ElementTypeId, a: DVec2, b: DVec2, bulge: f64) -> create::BeamCreate
```

Two clicks: start and end of a beam. Its top is at the level above by default.
The command the beam tool runs for a beam from `a` to `b` (an arc with a `bulge`).

<a id="cc_app-tools-railinghostoptions"></a>

### struct `RailingHostOptions`

```rust
pub struct RailingHostOptions
```

Options of the railing tool: put railings on a stair or ramp picked in
the view instead of drawing a path.

**Traits:** `Debug`, `Clone`, `Copy`, `Default`, `PartialEq`

**Fields**

- `on: bool`
- `both: bool`

  Both sides of the host, not only the side nearest the click.


<a id="cc_app-tools-railing_host"></a>

### fn `railing_host`

```rust
pub fn railing_host(state: &AppState, id: ElementId) -> bool
```

Whether `id` is a stair or a ramp (an element railings can follow).

<a id="cc_app-tools-sweepoptions"></a>

### struct `SweepOptions`

```rust
pub struct SweepOptions
```

Options of the swept profile tool.

**Traits:** `Debug`, `Clone`, `Copy`, `Default`, `PartialEq`

**Fields**

- `base_offset: f64`

  Height of the path above the level.

- `closed: bool`

  The path runs back to its first point.

- `flip: bool`

  The profile on the right of the path.


<a id="cc_app-tools-finish_sweep"></a>

### fn `finish_sweep`

```rust
pub fn finish_sweep(state: &mut AppState, level: LevelId, type_id: ElementTypeId)
```

Create the swept profile from the points clicked so far.

<a id="cc_app-tools-finish_railing"></a>

### fn `finish_railing`

```rust
pub fn finish_railing(state: &mut AppState, level: LevelId, type_id: ElementTypeId)
```

Create the railing from the points clicked so far.

<a id="cc_app-tools-chained_segment"></a>

### fn `chained_segment`

```rust
pub(crate) fn chained_segment(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, level: LevelId, xf: &Xf) -> Option<(DVec2, DVec2)>
```

Chained two-click lines with typed lengths, snapped on `level`: the
segment drawn when a click (or Enter) ends one; the next starts there.

<a id="cc_app-tools-linear_direction"></a>

### fn `linear_direction`

```rust
pub(crate) fn linear_direction(a: DVec2, b: DVec2, cursor: DVec2) -> DVec2
```

Horizontal or vertical measuring direction for a linear dimension from
`a` to `b`, by where the cursor places the line: above or below the
points' box measures horizontally, beside it vertically.

<a id="cc_app-tools-draw_line_guide"></a>

### fn `draw_line_guide`

```rust
pub(crate) fn draw_line_guide(painter: &Painter, xf: &Xf, reference: DVec2, point: DVec2)
```

The dashed guide from the end of another dimension's line to the line
being placed on it.

<a id="cc_app-tools-paint_dimension"></a>

### fn `paint_dimension`

```rust
pub(crate) fn paint_dimension(painter: &Painter, xf: &Xf, d: &cc_core::Dimension, scale: u32, style: &cc_core::dim_style::DimensionStyle)
```

Paint a dimension being placed, as it will be drawn.

<a id="cc_app-tools-line_at"></a>

### fn `line_at`

```rust
pub(crate) fn line_at(drawing: &Drawing2D, p: DVec2, tol: f64) -> Option<(DVec2, DVec2)>
```

The linework segment (of an element) nearest to `p` within `tol`.

<a id="cc_app-tools-point_on_segment"></a>

### fn `point_on_segment`

```rust
pub(crate) fn point_on_segment(a: DVec2, b: DVec2, p: DVec2, tol: f64) -> bool
```

Whether `p` lies on the segment `a`-`b` within `tol`.

<a id="cc_app-tools-arc_at"></a>

### fn `arc_at`

```rust
pub(crate) fn arc_at(drawing: &Drawing2D, p: DVec2, tol: f64) -> Option<(DVec2, f64)>
```

An arc or circle drawn as a chain of short segments near `p`: its
center and radius. Needs four consecutive points of one element on a
common circle (corners of straight linework do not qualify).

<a id="cc_app-tools-place_wall_segment"></a>

### fn `place_wall_segment`

```rust
pub(crate) fn place_wall_segment(state: &mut AppState, level: LevelId, type_id: ElementTypeId, a: DVec2, p: DVec2)
```

The wall tool's straight wall from the chain's anchor `a` to `p`, in a
plan or a 3D view: made through `wall_create`, and the chain goes on from `p`.

<a id="cc_app-tools-wall_body"></a>

### fn `wall_body`

```rust
pub(crate) fn wall_body(state: &AppState, type_id: ElementTypeId) -> (f64, f64)
```

Where the body of the walls the tool draws lies: its centerline across
from the drawn location line (to its left; to its right for a flipped
wall, which runs the other way), and half its thickness.

<a id="cc_app-tools-wallmode"></a>

### enum `WallMode`

```rust
pub enum WallMode
```

What the wall tool draws.

**Traits:** `Debug`, `Clone`, `Copy`, `Default`, `PartialEq`, `Eq`

**Variants**

- `Line`

  Straight walls from point to point.

- `Arc`

  Arcs: the start, the end, then a point on the arc.

- `Spline`

  A smooth curve through the points clicked (see `cc_core::wall_spline`).

- `Rect`

  Four walls from two opposite corners.

- `Polygon`

  A regular polygon by its center and a corner.

- `PolygonOut`

  A regular polygon by its center and the middle of a side.

- `Circle`

  Two half-circle walls by the center and a point on the circle.

- `ArcCenter`

  An arc by its center, start and end.

- `ArcTangent`

  An arc tangent to the free end of a wall.

- `Ellipse`

  Spline walls along an ellipse: its center, an axis end, the other axis.

- `Fillet`

  An arc wall rounding the corner of two straight walls.

- `PickLines`

  Walls along picked lines (detail lines and grids).


**Methods**

- `pub fn shape(self) -> Option<crate::sketch_mode::Draw>`

  The sketch tool that draws the shape modes (see `crate::wall_draw_ui`).


<a id="cc_app-tools-spline_wall_escape"></a>

### fn `spline_wall_escape`

```rust
pub fn spline_wall_escape(state: &mut AppState) -> bool
```

Esc while a spline wall is being drawn ends it where it is, as it ends
a chain of straight walls (issue #401): the wall through the points
clicked is made. A curve that makes no wall is dropped with the reason
in the status bar; a single point is left to the caller to drop.
Returns whether it did, so the next Esc leaves the tool.

<a id="cc_app-tools-arc_preview"></a>

### fn `arc_preview`

```rust
pub(crate) fn arc_preview(painter: &Painter, xf: &Xf, a: DVec2, b: DVec2, bulge: f64, center: f64, half: f64)
```

Preview of an arc wall drawn from `a` to `b` with `bulge`: its location
line and faces, as in `paint_wall_preview`.

<a id="cc_app-tools-takes_sill"></a>

### fn `takes_sill`

```rust
pub(crate) fn takes_sill(category: Category) -> bool
```

Whether the hosted tool of `category` takes a sill in the options bar
(windows, niches and wall openings; doors stand on the floor).

<a id="cc_app-tools-sill_range"></a>

### const `SILL_RANGE`

```rust
pub(crate) const SILL_RANGE: std::ops::RangeInclusive<f64>
```

The sills the options bar accepts, meters: those niche types may have,
which `window_create` and `niche_create` both take.

<a id="cc_app-tools-hosted_sill"></a>

### fn `hosted_sill`

```rust
pub(crate) fn hosted_sill(chosen: Option<f64>, category: Category, ty: &cc_core::ElementType) -> f64
```

The sill the hosted tool places an opening of type `ty` at: the options
bar's `chosen` one for windows and niches (issue #304), else the type's.

<a id="cc_app-tools-create_opening"></a>

### fn `create_opening`

```rust
pub(crate) fn create_opening(state: &mut AppState, category: Category, type_id: ElementTypeId, host: ElementId, offset: f64, sill: f64, flip_facing: bool, flip_hand: bool)
```

Create a door, window or niche of `type_id` in wall `host`, centered
`offset` along it, through the same commands in every view.

<a id="cc_app-tools-add_opening"></a>

### fn `add_opening`

```rust
pub fn add_opening(state: &mut AppState, host: ElementId, pts: Vec<DVec2>)
```

Add the sketched outline `pts` as an opening of `roof` (refused, with a
message, when it is not inside the roof or overlaps another opening).
Add the sketched opening `pts` to the roof or floor `host`.

<a id="cc_app-tools-resize_cursor"></a>

### fn `resize_cursor`

```rust
pub(crate) fn resize_cursor(dir: egui::Vec2) -> egui::CursorIcon
```

Resize cursor along a screen direction (end handles stretch along the element).

<a id="cc_app-tools-move_elements"></a>

### fn `move_elements`

```rust
pub fn move_elements(state: &mut AppState, ids: &[ElementId], delta: DVec2)
```

Translate elements; hosted elements slide along their host unless it moves too.

<a id="cc_app-tools-copy_elements"></a>

### fn `copy_elements`

```rust
pub fn copy_elements(state: &mut AppState, ids: &[ElementId], delta: DVec2, count: u32) -> Vec<ElementId>
```

Copy elements by `delta`, `count` times (an array); the copies are selected and returned.

<a id="cc_app-tools-duplicate"></a>

### fn `duplicate`

```rust
pub fn duplicate(state: &mut AppState, ids: &[ElementId], delta: DVec2)
```

Copy elements by `delta`; hosted elements follow copied hosts.

<a id="cc_app-tools-rotate_elements"></a>

### fn `rotate_elements`

```rust
pub fn rotate_elements(state: &mut AppState, ids: &[ElementId], center: DVec2, angle: f64, copy: bool) -> Vec<ElementId>
```

Rotate (or copy rotated) by `angle` radians about `center`; returns the
elements rotated or created (copies are selected).

<a id="cc_app-tools-mirror_elements"></a>

### fn `mirror_elements`

```rust
pub fn mirror_elements(state: &mut AppState, ids: &[ElementId], a: DVec2, b: DVec2, copy: bool) -> Vec<ElementId>
```

Mirror (or copy mirrored) across the line through `a` and `b`; returns the
elements mirrored or created (copies are selected).

<a id="cc_app-tools-rotate_selection"></a>

### fn `rotate_selection`

```rust
pub fn rotate_selection(state: &mut AppState) -> bool
```

Space on a selection: components and columns turn 90° about their
insertion point, doors and windows flip to the other side of the wall,
walls swap their exterior and interior sides (their doors and windows
going with them). Returns whether anything changed (one undo step), and
says so in the status bar; walls that cannot be flipped say why there.

<a id="mod-cc_app-trench_ui"></a>

## `cc_app::trench_ui`

<sub>`crates/cc_app/src/trench_ui.rs`</sub>

Trenches in the properties panel and in their type's dialog: pipes and
quantities of one, width, layers and sides of a type.

**Items:** [`props`](#cc_app-trench_ui-props) · [`type_section`](#cc_app-trench_ui-type_section)

<a id="cc_app-trench_ui-props"></a>

### fn `props`

```rust
pub fn props(ui: &mut Ui, state: &mut AppState, el: &Element, t: &Trench)
```

A trench: how many pipes it holds, its size, its volumes and what is wrong with it.

<a id="cc_app-trench_ui-type_section"></a>

### fn `type_section`

```rust
pub fn type_section(ui: &mut Ui, state: &mut AppState, tid: ElementTypeId, spec: &TrenchSpec)
```

The rows of a trench type.

<a id="mod-cc_app-truss_ui"></a>

## `cc_app::truss_ui`

<sub>`crates/cc_app/src/truss_ui.rs`</sub>

Trusses in the app: the Truss tool's options bar and the properties of a
selected truss (every parameter through `element_set`, which regenerates
its members in the same undo step).

**Items:** [`patterns_for`](#cc_app-truss_ui-patterns_for) · [`tool_options`](#cc_app-truss_ui-tool_options) · [`edit`](#cc_app-truss_ui-edit) · [`props`](#cc_app-truss_ui-props)

<a id="cc_app-truss_ui-patterns_for"></a>

### fn `patterns_for`

```rust
pub fn patterns_for(shape: TrussShape) -> Vec<TrussPattern>
```

The patterns offered for a shape (gable-only ones on gables).

<a id="cc_app-truss_ui-tool_options"></a>

### fn `tool_options`

```rust
pub fn tool_options(ui: &mut Ui, state: &mut AppState)
```

The options bar of the Truss tool.

<a id="cc_app-truss_ui-edit"></a>

### fn `edit`

```rust
pub fn edit(state: &mut AppState, id: ElementId, field: &str, f: impl FnOnce(&mut Truss))
```

Change truss `id` as `f` changes a copy of it (`element_set`, which
regenerates its members); edits under one `field` merge while dragging.

<a id="cc_app-truss_ui-props"></a>

### fn `props`

```rust
pub fn props(ui: &mut Ui, state: &mut AppState, id: ElementId, truss: &Truss)
```

The rows of a selected truss.

<a id="mod-cc_app-type_dialog"></a>

## `cc_app::type_dialog`

<sub>`crates/cc_app/src/type_dialog.rs`</sub>

Type Properties dialog: switch, duplicate and rename types, edit the
compound structure (layers) and the type parameters in sections.

**Items:** [`update`](#cc_app-type_dialog-update) · [`show`](#cc_app-type_dialog-show)

<a id="cc_app-type_dialog-update"></a>

### fn `update`

```rust
pub(crate) fn update(state: &mut AppState, tid: ElementTypeId, field: &str, f: impl FnOnce(&mut ElementType))
```

Apply `f` to type `tid`, merging consecutive edits of the same field.

<a id="cc_app-type_dialog-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="mod-cc_app-units_dialog"></a>

## `cc_app::units_dialog`

<sub>`crates/cc_app/src/units_dialog.rs`</sub>

Project Units dialog: unit, decimals and symbol of each quantity, the
currency and the number style, with a live sample of each format.

**Items:** [`show`](#cc_app-units_dialog-show)

<a id="cc_app-units_dialog-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="mod-cc_app-update"></a>

## `cc_app::update`

<sub>`crates/cc_app/src/update.rs`</sub>

Update notice: at startup (at most once a day) and on request, the app
asks GitHub for the latest release of ConstructCraft in a background thread
and, when it is newer than this build, shows a notice with a link to the
release page. Checks only notify; *Update Now* (see `crate::update_install`)
downloads, verifies and installs a release, and only when the user asks.
The one request is an HTTPS GET of `RELEASES_API` with a short timeout
and a bounded response; every failure is silent (logged) and reported as
"could not check" only when the user asked. Automatic checks can be turned
off in the About dialog, and the environment variable `NO_CHECK_ENV`
turns every check off (CI and tests). The Microsoft Store package never
checks (the Store updates it; see `store_install`). Version comparison and the response
parsing are pure functions, tested without a network.

**Items:** [`RELEASES_API`](#cc_app-update-releases_api) · [`NO_CHECK_ENV`](#cc_app-update-no_check_env) · [`CHECK_INTERVAL`](#cc_app-update-check_interval) · [`Version`](#cc_app-update-version) · [`Release`](#cc_app-update-release) · [`Outcome`](#cc_app-update-outcome) · [`store_install`](#cc_app-update-store_install) · [`current`](#cc_app-update-current) · [`evaluate`](#cc_app-update-evaluate) · [`disabled_by_env`](#cc_app-update-disabled_by_env) · [`auto_check_due`](#cc_app-update-auto_check_due) · [`now`](#cc_app-update-now) · [`Updates`](#cc_app-update-updates) · [`Install`](#cc_app-update-install) · [`Plan`](#cc_app-update-plan) · [`plan`](#cc_app-update-plan) · [`notice`](#cc_app-update-notice)

<a id="cc_app-update-releases_api"></a>

### const `RELEASES_API`

```rust
pub const RELEASES_API: &str
```

The GitHub API endpoint of the latest (non-draft, non-prerelease) release.

<a id="cc_app-update-no_check_env"></a>

### const `NO_CHECK_ENV`

```rust
pub const NO_CHECK_ENV: &str
```

Set (to anything but `0` or nothing) to turn every update check off.

<a id="cc_app-update-check_interval"></a>

### const `CHECK_INTERVAL`

```rust
pub const CHECK_INTERVAL: Duration
```

Time between automatic checks.

<a id="cc_app-update-version"></a>

### struct `Version`

```rust
pub struct Version
```

A release version `major.minor.patch` (build metadata ignored).

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash`, `std::fmt::Display`

**Fields**

- `major: u64`
- `minor: u64`
- `patch: u64`

**Methods**

- `pub fn parse(text: &str) -> Option<Version>`

  Parse `1.2.3` or `v1.2.3` (build metadata `+...` ignored). Pre-releases
  (`1.2.3-beta`) and anything else give `None`.


<a id="cc_app-update-release"></a>

### struct `Release`

```rust
pub struct Release
```

A published release.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`

**Fields**

- `version: Version`
- `url: String`

  Its page on GitHub (built from the tag, never taken from the response).

- `assets: Vec<crate::update_install::Asset>`

  Its packages and checksum list (only links to this repository's releases).


<a id="cc_app-update-outcome"></a>

### enum `Outcome`

```rust
pub enum Outcome
```

The result of a check.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`

**Variants**

- `UpToDate`
- `Available(Release)`
- `Failed`

  No answer, or one that could not be read.

- `Disabled`

  Checks are turned off by `NO_CHECK_ENV`.

- `Store`

  This copy comes from the Microsoft Store, which updates it: the app never checks.


<a id="cc_app-update-store_install"></a>

### fn `store_install`

```rust
pub fn store_install() -> bool
```

Whether this copy is the Microsoft Store package (the Store updates it).

<a id="cc_app-update-current"></a>

### fn `current`

```rust
pub fn current() -> Option<Version>
```

The version of this build.

<a id="cc_app-update-evaluate"></a>

### fn `evaluate`

```rust
pub fn evaluate(current: Version, json: &str) -> Outcome
```

Compare the latest-release JSON of the GitHub API with `current`.
Drafts and pre-releases are ignored (reported as up to date).

<a id="cc_app-update-disabled_by_env"></a>

### fn `disabled_by_env`

```rust
pub fn disabled_by_env() -> bool
```

Whether `NO_CHECK_ENV` turns checks off.

<a id="cc_app-update-auto_check_due"></a>

### fn `auto_check_due`

```rust
pub fn auto_check_due(enabled: bool, last_check: Option<u64>, now: u64) -> bool
```

Whether an automatic check is due: turned on, and none in the last
`CHECK_INTERVAL` (or the clock went back). Times are seconds since the Unix epoch.

<a id="cc_app-update-now"></a>

### fn `now`

```rust
pub fn now() -> u64
```

Seconds since the Unix epoch (0 if the clock is before it).

<a id="cc_app-update-updates"></a>

### struct `Updates`

```rust
pub struct Updates
```

Update checks of the app: when the last ran, the check in progress and what to show.

**Traits:** `Debug`, `Default`

**Fields**

- `last_check: Option<u64>`

  When the last check started (seconds since the Unix epoch).

- `skipped: Option<Version>`

  A version the user chose to skip: its notice is not shown again.

- `available: Option<Release>`

  A newer release whose notice is shown.

- `report: Option<Outcome>`

  The result of a check the user asked for, shown in a dialog.

- `install: Option<Install>`

  Update Now: its progress or result, shown in a dialog.

- `on_exit: Option<crate::update_install::Next>`

  What an installed update starts when the app closes (the new version, or the installer).


*Some fields are private.*

**Methods**

- `pub fn start_if_due(&mut self, ctx: &egui::Context, enabled: bool)`

  Start an automatic check if one is due (`enabled`: the preference is on).

- `pub fn start(&mut self, ctx: &egui::Context, manual: bool)`

  Start a check (`manual`: the user asked, so the result is reported).

- `pub fn checking(&self) -> bool`

  A check the user asked for is running.

- `pub fn cancel_report(&mut self)`

  Stop reporting the check in progress (it still finishes quietly).

- `pub fn poll(&mut self)`

  Take the result of the check in progress, if it arrived.

- `pub fn update_now(&mut self, ctx: &egui::Context, release: &Release)`

  Update Now: install `release` here (or show how), in the update dialog.

- `pub fn poll_install(&mut self)`

  Take the result of Update Now, if it arrived.

- `pub fn dismiss(&mut self)`

  Hide the notice until the next check.

- `pub fn skip(&mut self)`

  Hide the notice and do not notify this version again.


<a id="cc_app-update-install"></a>

### enum `Install`

```rust
pub enum Install
```

Update Now, as the dialog shows it.

**Traits:** `Debug`

**Variants**

- `Running(Version, String, crate::update_install::Running)`

  Downloading and verifying `version` (its release page for a manual download).

- `Ready(Version, crate::update_install::Next)`

  Done: what is left to do.

- `Command(String, String)`

  The package manager updates this copy: the command, and the release page.

- `Failed(String, String)`

  Failed (why, and the release page for a manual download).


<a id="cc_app-update-plan"></a>

### enum `Plan`

```rust
pub enum Plan
```

How Update Now would update to `release` here, if it can.

**Variants**

- `Install(crate::update_install::InstallKind, crate::update_install::Asset, String)`

  Download, verify and install `package` (with the release's checksum list).

- `Command(String)`

  Show the package manager's command.


<a id="cc_app-update-plan"></a>

### fn `plan`

```rust
pub fn plan(release: &Release) -> Option<Plan>
```

What Update Now does for `release` on this installation, or `None` (Download only).

<a id="cc_app-update-notice"></a>

### fn `notice`

```rust
pub fn notice(ui: &mut egui::Ui, updates: &mut Updates)
```

The notice of a newer release, in one row: message, Download, Skip, dismiss.
Shows nothing without one.

<a id="mod-cc_app-update_install"></a>

## `cc_app::update_install`

<sub>`crates/cc_app/src/update_install.rs`</sub>

One-click updates: download the package of a newer release that fits
how this copy was installed, verify it, and put it in place.
Verification is never skipped: the package's SHA-256 must match the
release's `SHA256SUMS.txt`, both fetched over HTTPS from the release's
own download links on GitHub. A package that does not match is deleted
and nothing is replaced. What "put in place" means:

- AppImage: written next to the running AppImage, then renamed over it
  (one file system, so the swap is atomic; the running copy keeps its
  file), and the app offers to restart.
- Windows installer (`.msi`, under Program Files): run `msiexec /passive`
  when the app closes; the installer starts ConstructCraft again when it
  is done (its `LaunchApp` action, asked for with `LAUNCHAPP=1`).
- Windows `.zip` (anywhere else on Windows, `ccad.exe` beside the app):
  the archive is unpacked in a staging folder by the app's own ZIP reader
  (no script or other program is started), the running executables
  are renamed to `.old` (Windows allows renaming a running program) and
  the new ones take their names; the `.old` files go at the next start.
- Microsoft Store package (MSIX, under `WindowsApps`): never; the Store
  updates it, and the app does not check for updates at all.
- macOS app: the `.dmg` is opened; the user drags the app to Applications.
- `.deb`: never replaced; the window shows the `apt` command.
- Anything else (`.tar.gz`, builds from source): Download only.

**Items:** [`DOWNLOAD_PREFIX`](#cc_app-update_install-download_prefix) · [`SUMS`](#cc_app-update_install-sums) · [`Asset`](#cc_app-update_install-asset) · [`assets_of`](#cc_app-update_install-assets_of) · [`InstallKind`](#cc_app-update_install-installkind) · [`detect`](#cc_app-update_install-detect) · [`this_install`](#cc_app-update_install-this_install) · [`package_for`](#cc_app-update_install-package_for) · [`installs_itself`](#cc_app-update_install-installs_itself) · [`deb_command`](#cc_app-update_install-deb_command) · [`expected_sha256`](#cc_app-update_install-expected_sha256) · [`Progress`](#cc_app-update_install-progress) · [`Next`](#cc_app-update_install-next) · [`install`](#cc_app-update_install-install) · [`swap_executable`](#cc_app-update_install-swap_executable) · [`remove_old_executables`](#cc_app-update_install-remove_old_executables) · [`installer_command`](#cc_app-update_install-installer_command) · [`finish`](#cc_app-update_install-finish) · [`Running`](#cc_app-update_install-running)

<a id="cc_app-update_install-download_prefix"></a>

### const `DOWNLOAD_PREFIX`

```rust
pub const DOWNLOAD_PREFIX: &str
```

Packages and the checksum list must come from this repository's releases.

<a id="cc_app-update_install-sums"></a>

### const `SUMS`

```rust
pub const SUMS: &str
```

The checksum list every release carries.

<a id="cc_app-update_install-asset"></a>

### struct `Asset`

```rust
pub struct Asset
```

A file attached to a release.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`

**Fields**

- `name: String`
- `url: String`

<a id="cc_app-update_install-assets_of"></a>

### fn `assets_of`

```rust
pub fn assets_of(release: &serde_json::Value) -> Vec<Asset>
```

The assets of a release response that can be downloaded safely: plain
file names, links under `DOWNLOAD_PREFIX`.

<a id="cc_app-update_install-installkind"></a>

### enum `InstallKind`

```rust
pub enum InstallKind
```

How this copy of ConstructCraft was installed.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`

**Variants**

- `AppImage(PathBuf)`

  An AppImage (the file).

- `Msi`

  The Windows installer, under Program Files.

- `Store`

  The Microsoft Store package (MSIX, under `WindowsApps`): the Store updates it, and the
  app never checks for updates.

- `Portable(PathBuf)`

  The Windows `.zip`: this executable (with `ccad.exe` beside it).

- `MacApp`

  A macOS `.app` (from the `.dmg`).

- `Deb`

  The Debian package, under `/usr`.

- `Other`

  Anything else: Download only.


<a id="cc_app-update_install-detect"></a>

### fn `detect`

```rust
pub fn detect(os: &str, exe: Option<&Path>, env: impl Fn(&str) -> Option<String>) -> InstallKind
```

Tell how a copy was installed from the OS (`std::env::consts::OS`), its
executable and the environment (`env`).

<a id="cc_app-update_install-this_install"></a>

### fn `this_install`

```rust
pub fn this_install() -> InstallKind
```

This copy's installation.

<a id="cc_app-update_install-package_for"></a>

### fn `package_for`

```rust
pub fn package_for<'a>(kind: &InstallKind, arch: &str, assets: &'a [Asset]) -> Option<&'a Asset>
```

The release package for `kind` on `arch` (`std::env::consts::ARCH`), by the
end of its name (release names carry the version).

<a id="cc_app-update_install-installs_itself"></a>

### fn `installs_itself`

```rust
pub fn installs_itself(kind: &InstallKind) -> bool
```

Whether Update Now can install for `kind` (the others get Download, or a command).

<a id="cc_app-update_install-deb_command"></a>

### fn `deb_command`

```rust
pub fn deb_command(asset: &Asset) -> String
```

The command that installs a downloaded `.deb`.

<a id="cc_app-update_install-expected_sha256"></a>

### fn `expected_sha256`

```rust
pub fn expected_sha256(sums: &str, name: &str) -> Option<String>
```

The lowercase hex SHA-256 that `SHA256SUMS.txt` (`<hex>  <name>` or
`<hex> *<name>` lines) gives for `name`.

<a id="cc_app-update_install-progress"></a>

### struct `Progress`

```rust
pub struct Progress
```

Progress of an update, shared with the window that shows it.

**Traits:** `Debug`, `Default`

**Fields**

- `done: AtomicU64`
- `total: AtomicU64`

  The package's size when the server gives it (0: unknown).

- `cancel: AtomicBool`

<a id="cc_app-update_install-next"></a>

### enum `Next`

```rust
pub enum Next
```

What to do once the package is in place.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`

**Variants**

- `Restart(PathBuf)`

  The new version replaced this one: start this program when the app closes.

- `Installer(PathBuf, String)`

  Run this installer (`.msi`) when the app closes, then start the app. The SHA-256 it was
  verified with at download is checked again just before it runs: it waits in the temporary
  folder, where another program could replace it.

- `Opened`

  The disk image was opened: the user finishes in the Finder.


<a id="cc_app-update_install-install"></a>

### fn `install`

```rust
pub fn install(kind: &InstallKind, package: &Asset, sums_url: &str, progress: &Progress) -> Result<Next, String>
```

Download, verify and put in place `package` of the release whose checksum
list is `sums_url`, for this installation. Runs on a background thread.

<a id="cc_app-update_install-swap_executable"></a>

### fn `swap_executable`

```rust
pub fn swap_executable(current: &Path, new: &Path) -> Result<(), String>
```

Replace the (possibly running) executable `current` with `new`: `current`
is renamed to `<name>.old` first, and put back if the new one can't take
its place.

<a id="cc_app-update_install-remove_old_executables"></a>

### fn `remove_old_executables`

```rust
pub fn remove_old_executables(exe: &Path)
```

Remove the `.old` executables a previous update left beside `exe`.

<a id="cc_app-update_install-installer_command"></a>

### fn `installer_command`

```rust
pub fn installer_command(msi: &Path) -> (&'static str, Vec<std::ffi::OsString>)
```

The command that runs the installer `msi`: Windows Installer itself, showing its progress, with
no script in between. The installer starts the new version when it is done; if the user cancels
it, the old version is still installed.

<a id="cc_app-update_install-finish"></a>

### fn `finish`

```rust
pub fn finish(next: &Next)
```

Start what an update left to do, as the app closes.

<a id="cc_app-update_install-running"></a>

### struct `Running`

```rust
pub struct Running
```

A running update: its progress, and the result when it is done.

**Traits:** `std::fmt::Debug`

**Fields**

- `progress: Arc<Progress>`

*Some fields are private.*

**Methods**

- `pub fn start(ctx: &egui::Context, kind: InstallKind, package: Asset, sums_url: String) -> Result<Running, String>`

  Start installing `package` on a background thread.

- `pub fn poll(&self) -> Option<Result<Next, String>>`

  The result, once the thread is done.


<a id="mod-cc_app-view3d"></a>

## `cc_app::view3d`

<sub>`crates/cc_app/src/view3d.rs`</sub>

Interactive 3D view backed by `cc_render::Renderer3D`.

**Items:** [`View3DState`](#cc_app-view3d-view3dstate) · [`HALF_FOV_DEG`](#cc_app-view3d-half_fov_deg) · [`fit_camera`](#cc_app-view3d-fit_camera) · [`set_projection`](#cc_app-view3d-set_projection) · [`toggle_projection`](#cc_app-view3d-toggle_projection) · [`set_section_box`](#cc_app-view3d-set_section_box) · [`section_box_command`](#cc_app-view3d-section_box_command) · [`set_home`](#cc_app-view3d-set_home) · [`show`](#cc_app-view3d-show) · [`model_view`](#cc_app-view3d-model_view) · [`look_at`](#cc_app-view3d-look_at)

<a id="cc_app-view3d-view3dstate"></a>

### struct `View3DState`

```rust
pub struct View3DState
```

**Fields**

- `camera: CameraState`
- `texture: Option<egui::TextureId>`
- `picks: crate::modify3d::PickCache`

  Snap points and previews of the modify tools.

- `place: crate::place3d::Cache`

  The ghost of the opening being placed.

- `pixel_size: Option<[u32; 2]>`

  Size of the viewport in pixels when last drawn (the render window's *View size*).


*Some fields are private.*

**Methods**

- `pub(crate) fn auto_fitted(&self) -> bool`

  Whether the camera is still the one fitted to the model (never moved
  since: a resized view fits it again).

- `pub fn request_fit(&mut self)`

  Frame the model on the next frame, remembering the camera.

- `pub fn nav(&self) -> ZoomNav`
- `pub fn apply(&mut self, cmd: ZoomCommand)`

  Run a zoom command of the view toolbar ("fit all" is handled by the caller).


<a id="cc_app-view3d-half_fov_deg"></a>

### const `HALF_FOV_DEG`

```rust
pub(crate) const HALF_FOV_DEG: f64
```

Half the vertical field of view.

<a id="cc_app-view3d-fit_camera"></a>

### fn `fit_camera`

```rust
pub fn fit_camera(camera: &mut CameraState, geom: &cc_geom::ModelGeometry, aspect: f32)
```

Zoom the camera to frame the whole model.

<a id="cc_app-view3d-set_projection"></a>

### fn `set_projection`

```rust
pub fn set_projection(state: &mut AppState, view: ViewId, projection: cc_core::CameraProjection)
```

Switch 3D view `view` to `projection` (`view_set`, one undo step). The
live camera is kept first, so only the projection changes; the height
seen at the target stays (see `CameraState::view_height`).

<a id="cc_app-view3d-toggle_projection"></a>

### fn `toggle_projection`

```rust
pub fn toggle_projection(state: &mut AppState, view: ViewId)
```

Switch 3D view `view` between perspective and orthographic projection.

<a id="cc_app-view3d-set_section_box"></a>

### fn `set_section_box`

```rust
pub fn set_section_box(state: &mut AppState, view: ViewId, on: bool)
```

Turn the section box of 3D view `view` on (fitting one around the
model when it has none) or off, keeping the box (`section_box_set`).

<a id="cc_app-view3d-section_box_command"></a>

### fn `section_box_command`

```rust
pub fn section_box_command(state: &mut AppState, view: ViewId)
```

The Section Box command of 3D view `view`: a box around the selection
when there is one, else the box turned on or off.

<a id="cc_app-view3d-set_home"></a>

### fn `set_home`

```rust
pub fn set_home(state: &mut AppState, view: ViewId, home: Option<CameraState>)
```

Save `home` as the camera the home of 3D view `view` goes back to, or
(`None`) go back to the default view (`view_set`, one undo step).

<a id="cc_app-view3d-show"></a>

### fn `show`

```rust
pub fn show(ui: &mut Ui, state: &mut AppState, view_id: ViewId, render_state: Option<&egui_wgpu::RenderState>)
```

<a id="cc_app-view3d-model_view"></a>

### fn `model_view`

```rust
pub fn model_view(state: &mut AppState) -> Option<ViewId>
```

A 3D view of the model to show something in: the active view when it is
one (not the analytical model or the reinforcement), else the first such
view, else a new one. The view is opened.

<a id="cc_app-view3d-look_at"></a>

### fn `look_at`

```rust
pub fn look_at(state: &mut AppState, view: ViewId, target: DVec3, distance: f64, direction: Option<DVec3>)
```

Turn 3D view `view`'s camera to `target` from `distance` (meters),
looking along `direction` when given (else keeping its angles). The
camera before is kept for "previous".

<a id="mod-cc_app-view_cube"></a>

## `cc_app::view_cube`

<sub>`crates/cc_app/src/view_cube.rs`</sub>

Navigation cube for 3D views: a cube aligned with the world axes and a
compass ring, drawn in the view's corner.
Each cube face is split into a 3 x 3 grid: the center cell looks at the
face, edge cells look along the edge and corner cells give the
isometric views (26 directions). Dragging the cube orbits, dragging the
ring turns around the vertical axis, and the home button returns to the
view's home (the default view unless one was saved). A right click opens
a menu: home, saving the current view as home, perspective or
orthographic projection, and the standard directions.

**Items:** [`KEYS`](#cc_app-view_cube-keys) · [`CubeAction`](#cc_app-view_cube-cubeaction) · [`angles_from`](#cc_app-view_cube-angles_from) · [`show`](#cc_app-view_cube-show)

<a id="cc_app-view_cube-keys"></a>

### const `KEYS`

```rust
pub const KEYS: [&str; 19]
```

Translation keys used at runtime (checked by the i18n tests).

<a id="cc_app-view_cube-cubeaction"></a>

### struct `CubeAction`

```rust
pub struct CubeAction
```

What the user asked of the cube this frame.

**Traits:** `Debug`, `Default`

**Fields**

- `look_from: Option<DVec3>`

  View from this direction (unit vector from the target to the eye).

- `orbit: Option<Vec2>`

  Orbit by a drag (as on the canvas).

- `turn: f64`

  Turn around Z by this many degrees.

- `home: bool`
- `projection: Option<CameraProjection>`

  Switch to this projection (the menu).

- `save_home: Option<bool>`

  Save the current camera as the view's home (`Some(true)`) or forget
  the saved one (`Some(false)`).


<a id="cc_app-view_cube-angles_from"></a>

### fn `angles_from`

```rust
pub fn angles_from(dir: DVec3, yaw: f64) -> (f64, f64)
```

Yaw and pitch that look at the target from `dir` (keeping `yaw` when looking straight down or up).

<a id="cc_app-view_cube-show"></a>

### fn `show`

```rust
pub fn show(ui: &mut Ui, view: Rect, cam: &CameraState, north: glam::DVec2, home_saved: bool) -> CubeAction
```

Show the cube in the top-right corner of `view`, its compass turned to
`north` (true north in plan, a unit vector; project +Y without a site);
`home_saved` when the view has a home of its own (see `menu`).

<a id="mod-cc_app-wall_draw_ui"></a>

## `cc_app::wall_draw_ui`

<sub>`crates/cc_app/src/wall_draw_ui.rs`</sub>

The wall tool's shapes (issue #497): rectangles, inscribed and
circumscribed polygons, circles, arcs by their center or tangent to a
wall's free end, and ellipses are drawn with the sketch mode's curve
tools (see `crate::sketch_mode::draw`) and become walls through
`walls_create` as soon as each shape is done, with the options bar's
offset, corner radius and join setting; *Fillet* rounds the corner of
two straight walls (`wall_fillet`) and *Pick Lines* puts walls along
detail lines and grids (with *Chain*, along the detail lines joined to
the one picked). The ribbon shows these modes in the *Modify | Place
Wall* tab while the tool is active.

**Items:** [`WallDrawOptions`](#cc_app-wall_draw_ui-walldrawoptions) · [`ShapeDraw`](#cc_app-wall_draw_ui-shapedraw) · [`handles`](#cc_app-wall_draw_ui-handles) · [`tool`](#cc_app-wall_draw_ui-tool) · [`typing`](#cc_app-wall_draw_ui-typing) · [`escape`](#cc_app-wall_draw_ui-escape) · [`set_mode`](#cc_app-wall_draw_ui-set_mode) · [`options`](#cc_app-wall_draw_ui-options) · [`hint`](#cc_app-wall_draw_ui-hint)

<a id="cc_app-wall_draw_ui-walldrawoptions"></a>

### struct `WallDrawOptions`

```rust
pub struct WallDrawOptions
```

The options of the wall tool's shapes (kept between uses, in the options bar).

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Default`

**Fields**

- `offset: f64`

  How far the walls lie from the shape drawn: to the left of an open
  chain, outside a closed one (negative the other way), meters.

- `radius: f64`

  The radius that rounds the corners of rectangles and polygons (0:
  sharp), and with it a circle takes one click, meters.

- `fillet_radius: f64`

  The radius of *Fillet*, meters.

- `sides: usize`

  Sides of the next polygon.

- `join: bool`

  The walls' ends may join other walls.

- `chain: bool`

  *Pick Lines* takes the chain of detail lines joined to the one picked.


<a id="cc_app-wall_draw_ui-shapedraw"></a>

### struct `ShapeDraw`

```rust
pub struct ShapeDraw
```

The shape being drawn on a level.

**Traits:** `Debug`, `Clone`

*Some fields are private.*

**Methods**

- `pub fn typed_mut(&mut self) -> &mut TypedInput`

  The values typed for the shape being drawn.


<a id="cc_app-wall_draw_ui-handles"></a>

### fn `handles`

```rust
pub fn handles(mode: WallMode) -> bool
```

Whether the wall tool's `mode` is drawn here (else by `crate::tools`).

<a id="cc_app-wall_draw_ui-tool"></a>

### fn `tool`

```rust
pub fn tool(ui: &Ui, resp: &Response, painter: &Painter, state: &mut AppState, level: LevelId, type_id: ElementTypeId, xf: &Xf, drawing: &Drawing2D)
```

The wall tool in a plan, in a mode `handles` takes.

<a id="cc_app-wall_draw_ui-typing"></a>

### fn `typing`

```rust
pub fn typing(state: &AppState) -> bool
```

The shape being drawn takes typed values now (a length, a radius, a
rectangle's sides).

<a id="cc_app-wall_draw_ui-escape"></a>

### fn `escape`

```rust
pub fn escape(state: &mut AppState) -> bool
```

Esc while a shape is drawn or a fillet's first wall is picked: drop the
typed value, else the points, else the first wall. Returns whether it did.

<a id="cc_app-wall_draw_ui-set_mode"></a>

### fn `set_mode`

```rust
pub fn set_mode(state: &mut AppState, mode: WallMode)
```

Pick the wall tool's mode: the points of the shape being drawn are dropped.

<a id="cc_app-wall_draw_ui-options"></a>

### fn `options`

```rust
pub fn options(ui: &mut Ui, state: &mut AppState)
```

The options bar's fields of the shape modes: offset, radius, sides,
joins and chain.

<a id="cc_app-wall_draw_ui-hint"></a>

### fn `hint`

```rust
pub fn hint(state: &AppState) -> String
```

The hint of a mode `handles`, by how far the shape has got.

<a id="mod-cc_app-wall_framing_ui"></a>

## `cc_app::wall_framing_ui`

<sub>`crates/cc_app/src/wall_framing_ui.rs`</sub>

*Structure → Light Steel Frame / Wood Frame*: the dialog that runs
`wall_framing_create` on the selected walls (or the active level's), the
properties of a selected framing (through `element_set`, which
regenerates its members in the same undo step), and the *Framing* row
of its members.

**Items:** [`WallFramingDialog`](#cc_app-wall_framing_ui-wallframingdialog) · [`open`](#cc_app-wall_framing_ui-open) · [`walls_to_frame`](#cc_app-wall_framing_ui-walls_to_frame) · [`command`](#cc_app-wall_framing_ui-command) · [`show`](#cc_app-wall_framing_ui-show) · [`edit`](#cc_app-wall_framing_ui-edit) · [`props`](#cc_app-wall_framing_ui-props) · [`member_row`](#cc_app-wall_framing_ui-member_row)

<a id="cc_app-wall_framing_ui-wallframingdialog"></a>

### struct `WallFramingDialog`

```rust
pub struct WallFramingDialog
```

**Traits:** `Debug`, `Clone`

**Fields**

- `system: FramingSystem`
- `spacing: f64`
- `stud_type: Option<ElementTypeId>`

  `None`: the catalog default.

- `track_type: Option<ElementTypeId>`
- `header_type: Option<ElementTypeId>`
- `double_top: bool`
- `blocking: bool`
- `error: Option<String>`

**Methods**

- `pub fn new(system: FramingSystem) -> Self`

  The system's defaults: spacing, top plates, catalog types, no blocking.


<a id="cc_app-wall_framing_ui-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState, system: FramingSystem)
```

<a id="cc_app-wall_framing_ui-walls_to_frame"></a>

### fn `walls_to_frame`

```rust
pub fn walls_to_frame(state: &AppState) -> Vec<ElementId>
```

The walls OK frames: the selected walls, or every wall of the active
level when nothing is selected (a selection without walls frames
nothing); only straight walls not framed yet.

<a id="cc_app-wall_framing_ui-command"></a>

### fn `command`

```rust
pub fn command(d: &WallFramingDialog, walls: &[ElementId]) -> WallFramingCreate
```

The command OK runs for `walls`.

<a id="cc_app-wall_framing_ui-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="cc_app-wall_framing_ui-edit"></a>

### fn `edit`

```rust
pub fn edit(state: &mut AppState, id: ElementId, field: &str, f: impl FnOnce(&mut WallFraming))
```

Change framing `id` as `f` changes a copy of it (`element_set`, which
regenerates its members); edits under one `field` merge while dragging.

<a id="cc_app-wall_framing_ui-props"></a>

### fn `props`

```rust
pub fn props(ui: &mut Ui, state: &mut AppState, id: ElementId, framing: &WallFraming)
```

The rows of a selected framing.

<a id="cc_app-wall_framing_ui-member_row"></a>

### fn `member_row`

```rust
pub fn member_row(ui: &mut Ui, state: &mut AppState, member: ElementId)
```

The *Framing* row of a member of a wall framing: its button selects the framing.

<a id="mod-cc_app-wall_profile_ui"></a>

## `cc_app::wall_profile_ui`

<sub>`crates/cc_app/src/wall_profile_ui.rs`</sub>

*Edit Profile* of a wall (issue #306): the outline of a straight wall's
face in its own elevation frame (`u` meters along the wall from its start,
at the left; `z` meters above its base), drawn in the profile sketch's
canvas (see `crate::profile_sketch`) with the sketch's own tools, lines
and arcs. The wall's ends, base and nominal top and the levels near it are
reference lines the sketch snaps to; the doors, windows and niches the
wall hosts are drawn faintly, as the outline must hold them. *Finish* runs
`sketch_set` on the wall (one undo step), and warns when hosted elements
no longer fit; *Reset Profile* runs `wall_profile_remove`.

**Items:** [`Context`](#cc_app-wall_profile_ui-context) · [`selected_wall`](#cc_app-wall_profile_ui-selected_wall) · [`why_not`](#cc_app-wall_profile_ui-why_not) · [`refusal`](#cc_app-wall_profile_ui-refusal) · [`reset_refusal`](#cc_app-wall_profile_ui-reset_refusal) · [`is_open`](#cc_app-wall_profile_ui-is_open) · [`open`](#cc_app-wall_profile_ui-open) · [`edit_selected`](#cc_app-wall_profile_ui-edit_selected) · [`reset_selected`](#cc_app-wall_profile_ui-reset_selected) · [`finish`](#cc_app-wall_profile_ui-finish) · [`misfits`](#cc_app-wall_profile_ui-misfits) · [`context`](#cc_app-wall_profile_ui-context) · [`snap`](#cc_app-wall_profile_ui-snap) · [`paint_context`](#cc_app-wall_profile_ui-paint_context) · [`paint_error`](#cc_app-wall_profile_ui-paint_error) · [`palette_rows`](#cc_app-wall_profile_ui-palette_rows)

<a id="cc_app-wall_profile_ui-context"></a>

### struct `Context`

```rust
pub struct Context
```

What the profile sketch shows around the curves, in the wall's frame.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `length: f64`

  The wall's length (its end at `u = length`).

- `height: f64`

  The wall's nominal height (its top at `z = height`).

- `levels: Vec<(String, f64)>`

  The levels near the wall: name and height above the wall's base.

- `openings: Vec<[f64; 4]>`

  The doors, windows and niches it hosts, as `[u0, u1, z0, z1]`.


**Methods**

- `pub fn extent(&self) -> [DVec2; 2]`

  The points the canvas fits: the wall's nominal rectangle.


<a id="cc_app-wall_profile_ui-selected_wall"></a>

### fn `selected_wall`

```rust
pub fn selected_wall(state: &AppState) -> Option<ElementId>
```

The wall selected alone, if any.

<a id="cc_app-wall_profile_ui-why_not"></a>

### fn `why_not`

```rust
pub fn why_not(project: &Project, e: &Element, w: &Wall) -> Option<String>
```

Why wall `e` takes no profile (the engine's reasons), or `None` when it does.

<a id="cc_app-wall_profile_ui-refusal"></a>

### fn `refusal`

```rust
pub fn refusal(state: &AppState) -> Option<String>
```

Why *Edit Profile* cannot run now, or `None` when it can.

<a id="cc_app-wall_profile_ui-reset_refusal"></a>

### fn `reset_refusal`

```rust
pub fn reset_refusal(state: &AppState) -> Option<String>
```

Why *Reset Profile* cannot run now, or `None` when it can.

<a id="cc_app-wall_profile_ui-is_open"></a>

### fn `is_open`

```rust
pub fn is_open(state: &AppState) -> bool
```

Whether the open sketch is a wall's profile.

<a id="cc_app-wall_profile_ui-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState, wall: ElementId) -> bool
```

Open wall `wall`'s profile in a sketch; whether it opened.

<a id="cc_app-wall_profile_ui-edit_selected"></a>

### fn `edit_selected`

```rust
pub fn edit_selected(state: &mut AppState)
```

*Edit Profile*: the selected wall's.

<a id="cc_app-wall_profile_ui-reset_selected"></a>

### fn `reset_selected`

```rust
pub fn reset_selected(state: &mut AppState)
```

*Reset Profile*: the selected wall's profile removed (one undo step).

<a id="cc_app-wall_profile_ui-finish"></a>

### fn `finish`

```rust
pub fn finish(state: &mut AppState)
```

*Finish*: the wall takes the sketch as its profile with `sketch_set`
(nothing when the curves did not change). A sketch that makes no
profile stays open with the reason, marked in the canvas; hosted
elements the new profile leaves out are counted in the status bar.

<a id="cc_app-wall_profile_ui-misfits"></a>

### fn `misfits`

```rust
pub fn misfits(project: &Project, wall: ElementId) -> usize
```

How many doors, windows and niches wall `wall` hosts lie outside its
profile (they cut nothing: the geometry leaves out what the profile does
not hold, see `cc_geom::build`).

<a id="cc_app-wall_profile_ui-context"></a>

### fn `context`

```rust
pub fn context(project: &Project, wall: ElementId, curves: &[SketchCurve]) -> Option<Context>
```

What the canvas shows around the sketch of wall `wall`'s profile.

<a id="cc_app-wall_profile_ui-snap"></a>

### fn `snap`

```rust
pub fn snap(s: &Session, c: &Context, raw: DVec2, tol: f64, shift: bool) -> Snap
```

Snap `raw`: to the sketch's points, the wall's corners and its hosted
elements' corners, then to the reference lines (where two cross, or the
nearest), then the millimeter grid; Shift keeps the line from the last
pick horizontal or vertical.

<a id="cc_app-wall_profile_ui-paint_context"></a>

### fn `paint_context`

```rust
pub fn paint_context(painter: &Painter, rect: egui::Rect, xf: &Xf, c: &Context)
```

The wall's reference lines, the levels near it and its hosted elements.

<a id="cc_app-wall_profile_ui-paint_error"></a>

### fn `paint_error`

```rust
pub fn paint_error(painter: &Painter, xf: &Xf, s: &Session, c: &Context)
```

Where the sketch makes no profile for the wall (too far past its ends, or a
vertical line crossing it more than twice), marked as the sketch marks
where it does not close; the sketch's own marks are left to it.

<a id="cc_app-wall_profile_ui-palette_rows"></a>

### fn `palette_rows`

```rust
pub fn palette_rows(ui: &mut Ui, state: &mut AppState, el: &Element, w: &Wall)
```

The *Profile* section of a straight wall's properties: whether it has a
profile, and the buttons that edit and remove it.

<a id="mod-cc_app-zones_ui"></a>

## `cc_app::zones_ui`

<sub>`crates/cc_app/src/zones_ui.rs`</sub>

Zones in the application: the Zones dialog (*Manage → Zones*: the
project's zones with their color, name, number, description, rooms and
area; the selected rooms put in a zone) and the zone row of a room's
properties. Every change goes through the engine's commands; OK keeps
the dialog's changes, Cancel undoes them.

**Items:** [`ZonesDialog`](#cc_app-zones_ui-zonesdialog) · [`open`](#cc_app-zones_ui-open) · [`show`](#cc_app-zones_ui-show) · [`room_row`](#cc_app-zones_ui-room_row)

<a id="cc_app-zones_ui-zonesdialog"></a>

### struct `ZonesDialog`

```rust
pub struct ZonesDialog
```

The open Zones dialog.

*Some fields are private.*

<a id="cc_app-zones_ui-open"></a>

### fn `open`

```rust
pub fn open(state: &mut AppState)
```

<a id="cc_app-zones_ui-show"></a>

### fn `show`

```rust
pub fn show(ctx: &Context, state: &mut AppState)
```

<a id="cc_app-zones_ui-room_row"></a>

### fn `room_row`

```rust
pub fn room_row(ui: &mut Ui, state: &mut AppState, id: ElementId, current: Option<ZoneId>)
```

The zone row of a room's properties.

{% endraw %}
