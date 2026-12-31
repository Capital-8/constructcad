# `cc_skp` API

{% raw %}
[← API reference](index.md) · Generated from the source by `cargo run -p api_doc`; edit the doc comments, not this page.

SketchUp (.skp) files: reader (current and legacy formats, scenes and
per-definition instanced scenes) and writer (`create` for the classic
format, `create_vff` for SketchUp 2021 and later, `edit`).
Derived from the MIT-licensed OpenSKP toolkit (see `LICENSE`), without its
exporters to other formats; no external dependencies. Lengths in the
parsed model are inches, as in the file.
```rust
use cc_skp::{ParseOptions, SkpFile};
let model = SkpFile::open("building.skp")?.parse(&ParseOptions::default())?;
println!("{} {} definitions", model.version, model.definitions.len());
```

## Modules

| Module | Items | Summary |
|---|---|---|
| [`cc_skp`](#mod-cc_skp) | 0 | SketchUp (.skp) files: reader (current and legacy formats, scenes and per-definition instanced scenes) and writer (`create` for the classic format, `create_vff` for SketchUp 2021 and later, `edit`). |
| [`cc_skp::create`](#mod-cc_skp-create) | 34 | Create new legacy-format (v17) `.skp` files from scratch. |
| [`cc_skp::create::archive`](#mod-cc_skp-create-archive) | 20 | `ArchiveWriter` - the write-side mirror of the legacy reader's MFC `CArchive` slot/class-ref bookkeeping, plus every entity record encoder the builder uses. |
| [`cc_skp::create::blank_document`](#mod-cc_skp-create-blank_document) | 42 | Construct an empty classic-format (SketchUp 2017, v17) `.skp` document in code. |
| [`cc_skp::create::geometry`](#mod-cc_skp-create-geometry) | 14 | Small geometry/linear-algebra helpers for the writer. |
| [`cc_skp::create_vff`](#mod-cc_skp-create_vff) | 3 | Native VFF (SketchUp 2021+) `.skp` writer. |
| [`cc_skp::create_vff::archive`](#mod-cc_skp-create_vff-archive) | 10 | The VFF container: the embedded ZIP archive and its header integrity word. |
| [`cc_skp::create_vff::blank`](#mod-cc_skp-create_vff-blank) | 339 | Construct an empty VFF-format (SketchUp 2021+) `.skp` document in code. |
| [`cc_skp::create_vff::builder`](#mod-cc_skp-create_vff-builder) | 18 | The VFF (SketchUp 2021+) writer builder. |
| [`cc_skp::create_vff::jpeg`](#mod-cc_skp-create_vff-jpeg) | 1 | PNG and 8-bit JPEG average RGB decoding for VFF textured materials. |
| [`cc_skp::create_vff::template`](#mod-cc_skp-create_vff-template) | 223 | Template document model for the VFF writer. |
| [`cc_skp::create_vff::tlv`](#mod-cc_skp-create_vff-tlv) | 11 | Minimal record-tree primitives for the SketchUp VFF `model.dat` format. |
| [`cc_skp::create_vff::uv`](#mod-cc_skp-create_vff-uv) | 14 | Per-face texture placement for the VFF writer. |
| [`cc_skp::curves`](#mod-cc_skp-curves) | 11 | Loose-edge chaining and analytic-arc recovery, shared by the baked and the instanced scene builders (Python port extension: `openskp/_curves.py`; the C++ port has no equivalent). |
| [`cc_skp::deflate`](#mod-cc_skp-deflate) | 2 | A small pure-Rust DEFLATE (RFC 1951) / zlib (RFC 1950) compressor: hash-chain LZ77 with optional one-step lazy matching, and per block the cheapest of stored / fixed-Huffman / dynamic-Huffman coding. |
| [`cc_skp::earcut`](#mod-cc_skp-earcut) | 4 | 2D ear-clipping polygon triangulation with hole support, ported from Mapbox's "earcut" (https://github.com/mapbox/earcut) — the same algorithm used by the Python, TypeScript, .NET, Dart, and C++ ports. |
| [`cc_skp::edit`](#mod-cc_skp-edit) | 8 | Load an existing legacy-format `.skp` file and rebuild it as a new, independent `SkpBuilder` (`edit.hpp` / `edit.cpp`, itself a port of Python's `openskp.edit`). |
| [`cc_skp::errors`](#mod-cc_skp-errors) | 3 | Structured parse errors (`errors.hpp` / `errors.cpp`). |
| [`cc_skp::face_groups`](#mod-cc_skp-face_groups) | 20 | Local-space face grouping shared by the baked (`scene_build.rs`) and instanced (`instanced_scene_build.rs`) scene builders (`face_groups.hpp` / `face_groups.cpp`). |
| [`cc_skp::glb_textures`](#mod-cc_skp-glb_textures) | 10 | Colorized texture baking, built-in PNG decode/encode (on top of in-tree `inflate` / `deflate` / `zip`), and header-level pixel-count limits. |
| [`cc_skp::inflate`](#mod-cc_skp-inflate) | 7 | Pure-Rust DEFLATE (RFC 1951) and zlib (RFC 1950) decoder, replacing the parts of miniz's `tinfl` / `mz_uncompress` the reader uses. |
| [`cc_skp::instanced_scene`](#mod-cc_skp-instanced_scene) | 8 | The instanced scene graph (`instanced_scene.hpp`). |
| [`cc_skp::instanced_scene_build`](#mod-cc_skp-instanced_scene_build) | 1 | The instanced scene builder (`instanced_scene.cpp`'s `build_instanced_scene_raw`), plus the Python port's loose-edge curve resources (`instanced_scene.py`'s `curve_resources`). |
| [`cc_skp::internal`](#mod-cc_skp-internal) | 26 | Reader infrastructure shared by the VFF reader, the legacy reader and the scene builders (`internal.hpp`). |
| [`cc_skp::internal::build_model`](#mod-cc_skp-internal-build_model) | 4 | Shapes a `RawParsed` into the public `SkpModel` (`model.cpp`'s `build_model`). |
| [`cc_skp::internal::bytes`](#mod-cc_skp-internal-bytes) | 15 | Bounds-checked little-endian readers, var-ints and the TLV walkers (`tlv.cpp`). |
| [`cc_skp::internal::core`](#mod-cc_skp-internal-core) | 7 | The VFF (2021+) reader: ZIP container, material/style XML, and the model.dat record walk (`core.cpp`). |
| [`cc_skp::internal::geometry`](#mod-cc_skp-internal-geometry) | 12 | VFF geometry, layer, material-id and definition collection (`geometry.cpp`). |
| [`cc_skp::internal::pages_dimensions`](#mod-cc_skp-internal-pages_dimensions) | 7 | VFF (2021+) scenes ("pages") and linear dimensions (`pages_dimensions.cpp`, itself a port of Python's `_core.py`). |
| [`cc_skp::internal::strconv`](#mod-cc_skp-internal-strconv) | 4 | C library string-to-number conversions with the C++ `std::stoi` / `std::stoll` / `std::stod` semantics the reader relies on: leading whitespace is skipped, the longest valid prefix is converted, trailing text is ignored, and "no conversion" or "out of range" is `None` (where the C++ would throw). |
| [`cc_skp::internal::transforms`](#mod-cc_skp-internal-transforms) | 5 | Instance transform helpers (`transforms.cpp`). |
| [`cc_skp::internal::vff`](#mod-cc_skp-internal-vff) | 5 | Header, version and meta.dat helpers (`vff.cpp`). |
| [`cc_skp::internal::xml`](#mod-cc_skp-internal-xml) | 8 | Hand-written equivalents of the `std::regex` patterns core.cpp uses to pull attributes out of material.xml / style.xml. |
| [`cc_skp::legacy`](#mod-cc_skp-legacy) | 15 | Legacy (pre-2021 MFC `CArchive`) reader: SketchUp 3 through 2020 (`legacy.cpp`). |
| [`cc_skp::legacy::archive`](#mod-cc_skp-legacy-archive) | 4 | The MFC object-graph walk (`legacy.cpp`'s `struct Archive`, the per-class readers and `walk_model`). |
| [`cc_skp::legacy::archive::walk`](#mod-cc_skp-legacy-archive-walk) | 5 | Slot-base discovery and the complete classic archive walk. |
| [`cc_skp::legacy::pages`](#mod-cc_skp-legacy-pages) | 2 | Scenes (CViewPage records) in a classic file's document tail (`legacy.cpp`'s `scan_pages_for_layers` and `read_page_list`). |
| [`cc_skp::legacy::reader`](#mod-cc_skp-legacy-reader) | 3 | The bounds-checked cursor the legacy archive reads through (`legacy.cpp`'s `struct R`). |
| [`cc_skp::legacy::styles`](#mod-cc_skp-legacy-styles) | 1 | Classic (SketchUp 2020 and older) model styles (`CSkpStyle` objects in the file tail; `legacy.cpp`'s `read_model_styles`, #739). |
| [`cc_skp::legacy::value`](#mod-cc_skp-legacy-value) | 16 | Classic MFC archive decoded value types (`legacy.cpp`'s `V`). |
| [`cc_skp::model`](#mod-cc_skp-model) | 50 | The parsed SketchUp model (`model.hpp` / `model.cpp`). |
| [`cc_skp::observability`](#mod-cc_skp-observability) | 10 | Parse progress and log callbacks (`observability.hpp`). |
| [`cc_skp::parser`](#mod-cc_skp-parser) | 7 | Public entry points (`parser.hpp` / `parser.cpp`). |
| [`cc_skp::scene`](#mod-cc_skp-scene) | 13 | The baked, world-space scene (`scene.hpp`). |
| [`cc_skp::scene_build`](#mod-cc_skp-scene_build) | 18 | The baked scene builder (`scene.cpp`'s `build_scene_raw`), plus the Python port's loose-edge curve sets (`scene.py`'s `curve_sets`). |
| [`cc_skp::transforms`](#mod-cc_skp-transforms) | 11 | Texture-projection and matrix helpers for code that builds its own geometry from a parsed model (Python's `openskp.transforms`). |
| [`cc_skp::triangulator`](#mod-cc_skp-triangulator) | 3 | Face normals and planar-face triangulation (`triangulator.hpp` / `triangulator.cpp`). |
| [`cc_skp::zip`](#mod-cc_skp-zip) | 6 | Minimal in-memory ZIP reader replacing the miniz `mz_zip_reader_*` calls core.cpp makes: init from memory, file count/stat, locate by name, and extract to memory (stored or deflated, CRC-checked). |

<a id="mod-cc_skp"></a>

## `cc_skp`

<sub>`crates/cc_skp/src/lib.rs`</sub>

**Re-exports**

- `pub use edit::{OpenExistingError, OpenExistingResult, open_existing}`
- `pub use errors::SkpParseError`
- `pub use glb_textures::{DecodedRgbaImage, ImageCodec}`
- `pub use instanced_scene::{ InstancedCurveResource, InstancedMeshResource, InstancedNode, InstancedScene, LocalCurve, LocalPrimitive, SceneBounds, }`
- `pub use model::{ ArcCurve, AttributeKind, ByteBuffer, CoEdge, Color3, Color4, ConstructionLine, ConstructionPoint, Definition, Dimension, Edge, EntityId, Face, Instance, Layer, LooseEdgeRun, METRES_TO_INCHES, Material, OrderedAttributeDict, OrderedAttributeDictList, PAGE_USE_AXES, PAGE_USE_CAMERA, PAGE_USE_HIDDEN, PAGE_USE_HIDDEN_GEOMETRY, PAGE_USE_HIDDEN_LAYERS, PAGE_USE_HIDDEN_OBJECTS, PAGE_USE_RENDERING_OPTIONS, PAGE_USE_SECTION_PLANES, PAGE_USE_SHADOW_INFO, Page, ParsedAttrDict, ParsedAttrDictionaries, ParsedAttribute, SectionPlane, SkpModel, StringDictionaries, Style, StyleItem, StyleWatermark, TextEntity, Texture, Vec3, Vertex, ViewCamera, loose_edge_runs, stringify_attr_dict, stringify_attr_dictionaries, }`
- `pub use observability::{LogLevel, PROGRESS_INTERVAL, ParseOptions, ParseProgress, ParseStage, stage_name}`
- `pub use parser::{ ModelHeader, SkpFile, SkpVisitor, build_instanced_scene, build_scene, parse_skp, parse_skp_streaming, }`
- `pub use scene::{ CurveArc, CurveSetMetadata, GlbPrimitive, GltfMaterial, InstanceNode, MESH_ORIGIN_THRESHOLD_M, MeshMetadata, PbrMetallicRoughness, Scene, SceneTexture, world_positions, }`
- `pub use transforms::{compute_face_uv, face_uv_basis, instance_matrix_to_4x4}`
- `pub use triangulator::{compute_face_normal, triangulate_face_3d}`
- `pub use create::{ ArcOptions, AttributeDict, AttributeValue, CircleOptions, ComponentDefinitionBuilder, DefinitionHandle, DefinitionOptions, DimensionOptions, DocumentOptions, FaceOptions, GroupInstanceOptions, GroupOptions, GuideOptions, ImageOptions, InstanceOptions, LayerOptions, MaterialOptions, PolylineOptions, SceneOptions, SectionPlaneOptions, SkpBuilder, SkpWriteError, TextOptions, TextureMaterialOptions, create, create_with_model_attributes, }`

<a id="mod-cc_skp-create"></a>

## `cc_skp::create`

<sub>`crates/cc_skp/src/create/mod.rs`</sub>

Create new legacy-format (v17) `.skp` files from scratch.
A from-scratch binary writer for the same MFC `CArchive` object-stream format the legacy
reader decodes, built by inverting that reader's own proven logic (the class-ref/back-ref
protocol, entity preambles, drawbase records). Ported from OpenSKP's C++ `create.cpp` (itself a
port of the SketchUp-SDK-cross-checked Python writer) and kept byte-for-byte identical to it.
No SketchUp SDK is involved at any point.
**Scope:** planar faces from vertex coordinates (vertices/edges shared automatically wherever
coordinates coincide exactly), faces with holes, `auto_triangulate` fan-splitting of
non-planar polygons; solid-color and PNG/JPEG-textured materials with optional explicit UV
positioning; named layers; reusable component definitions with positioned instances; groups;
nested definitions and nested group instances; per-instance rotation and hidden state; custom
attribute dictionaries; true `CArcCurve` circles/arcs and `CCurve` polylines; Image entities;
free linear dimensions, leader texts, construction lines/points and section planes.
Coordinates are in **inches**, SketchUp's native internal unit. Every file opens to OpenSKP's
default perspective three-quarter start view (`eye = (90, -120, 80)`, `target = (0, 0, 0)`,
`fov = 35` degrees) and the `"OpenSKP Default"` style (plain white background, neutral
front/back face shading, sky and ground disabled).
**Empty-document construction.** `blank_document::build_blank_v17` synthesizes the entire
classic v17 empty document field by field in Rust and returns both the serialized bytes and the
named offsets and MFC store-map slots where this module splices new records and renumbers
downstream object references. No SketchUp-written file or byte blob is bundled.
```rust
use cc_skp::create::{create, FaceOptions};
let mut builder = create();
let red = builder.add_material("Red", [255, 0, 0], None)?;
let roof = builder.add_layer("Roof", &Default::default())?;
let options = FaceOptions { material: Some(red), layer: Some(roof), ..Default::default() };
builder.add_face(&[[0.0, 0.0, 0.0], [100.0, 0.0, 0.0], [100.0, 100.0, 0.0], [0.0, 100.0, 0.0]], &options)?;
builder.save("output.skp")?;
```

**Re-exports**

- `pub use blank_document::{ BlankDocument, CameraBodyParams, ClassicAttrVal, ClassicDefaults, SCAFFOLD_SHA256, VERSION_MAP_V17, build_blank_v17, build_blank_v17_with_defaults, extract_classic_defaults, pack_camera_body, }`
- `pub use crate::model::{AttributeValue, Color3, Color4, OrderedAttributeDict, OrderedAttributeDictList}`

**Items:** [`blank_doc`](#cc_skp-create-blank_doc) · [`Point3`](#cc_skp-create-point3) · [`Matrix3x3`](#cc_skp-create-matrix3x3) · [`Rotation`](#cc_skp-create-rotation) · [`UvPoint`](#cc_skp-create-uvpoint) · [`UvCorrespondence`](#cc_skp-create-uvcorrespondence) · [`DEFAULT_DIMENSION_OFFSET`](#cc_skp-create-default_dimension_offset) · [`DEFAULT_TEXT_LEADER`](#cc_skp-create-default_text_leader) · [`SkpWriteError`](#cc_skp-create-skpwriteerror) · [`AttributeDict`](#cc_skp-create-attributedict) · [`MaterialColor`](#cc_skp-create-materialcolor) · [`DocumentOptions`](#cc_skp-create-documentoptions) · [`GuideOptions`](#cc_skp-create-guideoptions) · [`DimensionOptions`](#cc_skp-create-dimensionoptions) · [`SectionPlaneOptions`](#cc_skp-create-sectionplaneoptions) · [`SceneOptions`](#cc_skp-create-sceneoptions) · [`TextOptions`](#cc_skp-create-textoptions) · [`FaceOptions`](#cc_skp-create-faceoptions) · [`CircleOptions`](#cc_skp-create-circleoptions) · [`ArcOptions`](#cc_skp-create-arcoptions) · [`PolylineOptions`](#cc_skp-create-polylineoptions) · [`DefinitionOptions`](#cc_skp-create-definitionoptions) · [`LayerOptions`](#cc_skp-create-layeroptions) · [`InstanceOptions`](#cc_skp-create-instanceoptions) · [`GroupOptions`](#cc_skp-create-groupoptions) · [`GroupInstanceOptions`](#cc_skp-create-groupinstanceoptions) · [`MaterialOptions`](#cc_skp-create-materialoptions) · [`TextureMaterialOptions`](#cc_skp-create-texturematerialoptions) · [`ImageOptions`](#cc_skp-create-imageoptions) · [`DefinitionHandle`](#cc_skp-create-definitionhandle) · [`SkpBuilder`](#cc_skp-create-skpbuilder) · [`create`](#cc_skp-create-create) · [`create_with_model_attributes`](#cc_skp-create-create_with_model_attributes) · [`ComponentDefinitionBuilder`](#cc_skp-create-componentdefinitionbuilder)

<a id="cc_skp-create-blank_doc"></a>

### fn `blank_doc`

```rust
pub(super) fn blank_doc() -> &'static BlankDocument
```

<a id="cc_skp-create-point3"></a>

### type alias `Point3`

```rust
pub type Point3 = [f64; 3]
```

A 3D point (x, y, z) in inches.

<a id="cc_skp-create-matrix3x3"></a>

### type alias `Matrix3x3`

```rust
pub type Matrix3x3 = [f64; 9]
```

Row-major 3x3 rotation/scale matrix.

<a id="cc_skp-create-rotation"></a>

### type alias `Rotation`

```rust
pub type Rotation = (Point3, f64)
```

A rotation as (axis, angle in radians), right-hand rule; the axis need not be unit length.

<a id="cc_skp-create-uvpoint"></a>

### type alias `UvPoint`

```rust
pub type UvPoint = (Point3, [f64; 2])
```

One (world point, (u, v)) correspondence for explicit texture positioning.

<a id="cc_skp-create-uvcorrespondence"></a>

### type alias `UvCorrespondence`

```rust
pub type UvCorrespondence = Vec<UvPoint>
```

Exactly 3 `UvPoint`s - the minimum that fully determines an affine UV mapping.

<a id="cc_skp-create-default_dimension_offset"></a>

### const `DEFAULT_DIMENSION_OFFSET`

```rust
pub const DEFAULT_DIMENSION_OFFSET: f64
```

The C++ default for `SkpBuilder::add_dimension`'s `offset`, in inches.

<a id="cc_skp-create-default_text_leader"></a>

### const `DEFAULT_TEXT_LEADER`

```rust
pub const DEFAULT_TEXT_LEADER: Point3
```

The C++ default for `SkpBuilder::add_text`'s `leader`, in inches.

<a id="cc_skp-create-skpwriteerror"></a>

### struct `SkpWriteError`

```rust
pub struct SkpWriteError
```

Raised when a `.skp` file cannot be constructed.

**Traits:** `Clone`, `Debug`, `PartialEq`, `Eq`, `fmt::Display`, `std::error::Error`

*Some fields are private.*

**Methods**

- `pub(crate) fn new(message: impl Into<String>) -> Self`
- `pub fn message(&self) -> &str`

  The human-readable reason.


<a id="cc_skp-create-attributedict"></a>

### type alias `AttributeDict`

```rust
pub type AttributeDict = BTreeMap<String, AttributeValue>
```

A named dictionary of custom key/value metadata - the same mechanism SketchUp's own "dynamic
component" attributes use. Keys are written in sorted order.

<a id="cc_skp-create-materialcolor"></a>

### trait `MaterialColor`

```rust
pub trait MaterialColor
```

A material color: an opaque `Color3` (alpha 255) or a full `Color4`.

**Implemented by (2):** [`cc_skp::model::Color3`](cc_skp.md#cc_skp-model-color3), [`cc_skp::model::Color4`](cc_skp.md#cc_skp-model-color4)

**Required and provided items**

- `fn to_rgba(self) -> Color4`

  The color as RGBA.


<a id="cc_skp-create-documentoptions"></a>

### struct `DocumentOptions`

```rust
pub struct DocumentOptions
```

Display settings supported by the legacy document scaffold, for
`SkpBuilder::set_document_options`.

**Traits:** `Clone`, `Debug`, `PartialEq`, `Default`

**Fields**

- `length_unit: i32`

  Native UnitsOptions values: inches=0, feet=1, mm=2, cm=3, metres=4, yards=5.

- `length_precision: i32`
- `style_items: BTreeMap<i32, f64>`

  Native style item ids and scalar values (colours are packed ABGR u32 values). Only items
  present in the bundled legacy style are updated; newer items are ignored.

- `no_scale_mask: u32`

  The model's own scale-grip suppression mask (see
  `DefinitionOptions::no_scale_mask`), used when the file is placed as a component.


<a id="cc_skp-create-guideoptions"></a>

### struct `GuideOptions`

```rust
pub struct GuideOptions
```

Options for `add_construction_line` / `add_construction_point` on `SkpBuilder` and
`ComponentDefinitionBuilder`.

**Traits:** `Clone`, `Debug`, `PartialEq`, `Default`

**Fields**

- `layer: Option<i32>`

  Layer handle (from `add_layer`); `None` = default (Layer0).

- `hidden: bool`

  Hides the guide itself (SketchUp's "Hide" on this specific guide).

- `attributes: AttributeDict`

  Custom metadata, written under a dictionary named `attribute_dict_name`.

- `attribute_dict_name: String`
- `attribute_dicts: Vec<(String, AttributeDict)>`

  Several named dictionaries, in this order (instead of `attributes`).

- `ordered_attribute_dicts: OrderedAttributeDictList`

  Like `attribute_dicts`, but the entries of each dictionary keep their order too.


<a id="cc_skp-create-dimensionoptions"></a>

### struct `DimensionOptions`

```rust
pub struct DimensionOptions
```

Drawing properties for linear dimensions.

**Traits:** `Clone`, `Debug`, `Default`, `PartialEq`, `Eq`

**Fields**

- `layer: Option<i32>`

  Layer handle (from `add_layer`); `None` = Layer0.

- `hidden: bool`
- `text: String`

  Text shown instead of the measured length (`Dimension#text`); empty = the auto-computed
  measurement.


<a id="cc_skp-create-sectionplaneoptions"></a>

### struct `SectionPlaneOptions`

```rust
pub struct SectionPlaneOptions
```

Drawing properties for section planes.

**Traits:** `Clone`, `Copy`, `Debug`, `Default`, `PartialEq`, `Eq`

**Fields**

- `layer: Option<i32>`

  Layer handle (from `add_layer`); `None` = Layer0.

- `hidden: bool`
- `locked: bool`

<a id="cc_skp-create-sceneoptions"></a>

### struct `SceneOptions`

```rust
pub struct SceneOptions
```

Camera and tag-visibility options for `SkpBuilder::add_scene`.

**Traits:** `Clone`, `Debug`, `PartialEq`, `Default`

**Fields**

- `up: Option<Point3>`

  Camera up vector; `None` = world +Z made orthogonal to the view direction
  (`+Y` when looking straight down).

- `perspective: bool`

  `false` for a parallel (orthographic) camera; `true` (default) for perspective.

- `fov: f64`

  Field of view in degrees for a perspective view (default `35.0`).

- `ortho_height: f64`

  Visible height in inches for a parallel view (default `200.0`).

- `hidden_layers: Vec<i32>`

  Layer handles (from `add_layer`) hidden when this scene is active.


<a id="cc_skp-create-textoptions"></a>

### struct `TextOptions`

```rust
pub struct TextOptions
```

Text placement and drawing properties; point/leader are in owner-local inches.

**Traits:** `Clone`, `Copy`, `Debug`, `PartialEq`, `Default`

**Fields**

- `layer: Option<i32>`
- `hidden: bool`
- `leader_type: i32`

  Zero with no screen position writes model text with a hidden leader (native type 2).

- `arrow_type: i32`
- `screen_position: Option<[f64; 2]>`

  Normalized screen fractions for screen text; overrides the leader type.

- `display_leader: bool`

  Hide the leader without turning owner-local text into screen text.


<a id="cc_skp-create-faceoptions"></a>

### struct `FaceOptions`

```rust
pub struct FaceOptions
```

Options for `add_face`.

**Traits:** `Clone`, `Debug`, `PartialEq`, `Default`

**Fields**

- `material: Option<i32>`

  Front-side material handle (from `add_material`/`add_texture_material`); `None` = default.

- `layer: Option<i32>`

  Layer handle (from `add_layer`); `None` = Layer0.

- `back_material: Option<i32>`

  Back-side material handle; `None` = default.

- `hidden: bool`

  Hides the face itself.

- `soft_edges: bool`

  Edge flags, applied only to edges NEWLY declared by this call (a shared edge keeps the
  flags it was first declared with).

- `smooth_edges: bool`
- `hidden_edges: bool`
- `front_uv: Option<UvCorrespondence>`

  Explicit front-side texture positioning: exactly 3 (point, (u, v)) pairs, (u, v) in tiles
  of the image. Works on a face of any orientation.

- `back_uv: Option<UvCorrespondence>`
- `attributes: AttributeDict`

  Custom metadata, written under a dictionary named `attribute_dict_name`.

- `attribute_dict_name: String`
- `attribute_dicts: Vec<(String, AttributeDict)>`

  Ordered sequence of `(dict_name, entries)` attribute dictionaries (mutually exclusive with
  `attributes`).

- `ordered_attribute_dicts: OrderedAttributeDictList`

  Ordered sequence of `OrderedAttributeDict`s preserving exact entry order and all 13 types.

- `auto_triangulate: bool`

  Fan-triangulate a non-coplanar polygon from `points[0]` into real triangles instead of
  failing. Already-planar input is still written as one face. Not compatible with
  `front_uv`/`back_uv`; ignored when `holes` is non-empty.

- `holes: Vec<Vec<Point3>>`

  Closed polygons cut out of the face, on the outer boundary's plane. Pass a hole wound
  either way: it is saved wound opposite to the outer boundary, as SketchUp saves it.


<a id="cc_skp-create-circleoptions"></a>

### struct `CircleOptions`

```rust
pub struct CircleOptions
```

Options for `add_circle`.

**Traits:** `Clone`, `Debug`, `PartialEq`, `Default`

**Fields**

- `num_segments: u32`

  Tessellation segment count, 3-255 (SketchUp's own circle tool defaults to 24).

- `material: Option<i32>`
- `layer: Option<i32>`
- `back_material: Option<i32>`
- `hidden: bool`
- `front_uv: Option<UvCorrespondence>`

  Explicit texture positioning, scaled by the material's applied size like `FaceOptions`.

- `back_uv: Option<UvCorrespondence>`
- `attributes: AttributeDict`
- `attribute_dict_name: String`
- `attribute_dicts: Vec<(String, AttributeDict)>`
- `ordered_attribute_dicts: OrderedAttributeDictList`

<a id="cc_skp-create-arcoptions"></a>

### struct `ArcOptions`

```rust
pub struct ArcOptions
```

Options for `add_arc`.

**Traits:** `Clone`, `Copy`, `Debug`, `PartialEq`, `Default`

**Fields**

- `num_segments: u32`

  Segment count, 3-255.

- `hidden_edges: bool`
- `soft_edges: bool`
- `smooth_edges: bool`

<a id="cc_skp-create-polylineoptions"></a>

### struct `PolylineOptions`

```rust
pub struct PolylineOptions
```

Options for `add_polyline`.

**Traits:** `Clone`, `Copy`, `Debug`, `Default`, `PartialEq`, `Eq`

**Fields**

- `closed: bool`

  Also connects the last point back to the first.

- `layer: Option<i32>`

  Layer handle (from `add_layer`) for every edge of the polyline; `None` = Layer0.

- `hidden_edges: bool`
- `soft_edges: bool`
- `smooth_edges: bool`

<a id="cc_skp-create-definitionoptions"></a>

### struct `DefinitionOptions`

```rust
pub struct DefinitionOptions
```

Options for `SkpBuilder::add_component_definition`.

**Traits:** `Clone`, `Debug`, `PartialEq`, `Default`

**Fields**

- `attributes: AttributeDict`

  Custom metadata on the definition itself, under `attribute_dict_name`.

- `attribute_dict_name: String`
- `attribute_dicts: Vec<(String, AttributeDict)>`
- `ordered_attribute_dicts: OrderedAttributeDictList`
- `guid: String`

  Canonical UUID: 32 hex digits or 8-4-4-4-12, case-insensitive. Empty creates a new identity.

- `no_scale_mask: u32`

  SketchUp's native scale-grip suppression mask: bits 0-6 hide the X, Y, Z, XZ, YZ, XY and
  XYZ scale handles of the definition's instances. Unknown bits are written as given.

- `always_faces_camera: bool`
- `shadows_face_sun: bool`
- `is_group: bool`

<a id="cc_skp-create-layeroptions"></a>

### struct `LayerOptions`

```rust
pub struct LayerOptions
```

Options for `SkpBuilder::add_layer`.

**Traits:** `Clone`, `Debug`, `Default`, `PartialEq`

**Fields**

- `color: Option<Color4>`

  The layer's display color; `None` writes all-zero bytes.

- `hidden: bool`

  The layer's own visibility (the layer panel checkbox).

- `extra_dictionaries: BTreeMap<String, AttributeDict>`

  Named attribute dictionaries written onto the layer; the writer reserves no names.

- `ordered_attribute_dicts: OrderedAttributeDictList`

<a id="cc_skp-create-instanceoptions"></a>

### struct `InstanceOptions`

```rust
pub struct InstanceOptions
```

Options for `add_instance`.

**Traits:** `Clone`, `Debug`, `PartialEq`, `Default`

**Fields**

- `name: Option<String>`

  Defaults to the definition's name.

- `translation: Point3`

  Applied after the matrix, in inches.

- `matrix3x3: Option<Matrix3x3>`

  Rotation/scale (identity if unset). At most one of `matrix3x3`/`rotation`.

- `rotation: Option<Rotation>`
- `material: Option<i32>`

  Applied to the instance itself, not its contents.

- `layer: Option<i32>`
- `attributes: AttributeDict`

  Custom metadata on this placement (not its definition), under `attribute_dict_name`.

- `attribute_dict_name: String`
- `attribute_dicts: Vec<(String, AttributeDict)>`
- `ordered_attribute_dicts: OrderedAttributeDictList`
- `hidden: bool`

  Hides this placement; its contents still exist in the file.


<a id="cc_skp-create-groupoptions"></a>

### struct `GroupOptions`

```rust
pub struct GroupOptions
```

Options for `SkpBuilder::add_group`.

**Traits:** `Clone`, `Debug`, `PartialEq`, `Default`

**Fields**

- `name: Option<String>`

  Defaults to "Group".

- `translation: Point3`
- `matrix3x3: Option<Matrix3x3>`
- `rotation: Option<Rotation>`
- `material: Option<i32>`
- `layer: Option<i32>`
- `attributes: AttributeDict`

  Custom metadata; a group only gets a real attribute container when this is non-empty
  (openskp#261).

- `attribute_dict_name: String`
- `attribute_dicts: Vec<(String, AttributeDict)>`
- `ordered_attribute_dicts: OrderedAttributeDictList`
- `hidden: bool`

<a id="cc_skp-create-groupinstanceoptions"></a>

### struct `GroupInstanceOptions`

```rust
pub struct GroupInstanceOptions
```

Options for `ComponentDefinitionBuilder::add_group_instance`; same shape as
`GroupOptions`, but the name defaults to the placed definition's name.

**Traits:** `Clone`, `Debug`, `PartialEq`, `Default`

**Fields**

- `name: Option<String>`
- `translation: Point3`
- `matrix3x3: Option<Matrix3x3>`
- `rotation: Option<Rotation>`
- `material: Option<i32>`
- `layer: Option<i32>`
- `attributes: AttributeDict`
- `attribute_dict_name: String`
- `attribute_dicts: Vec<(String, AttributeDict)>`
- `ordered_attribute_dicts: OrderedAttributeDictList`
- `hidden: bool`

<a id="cc_skp-create-materialoptions"></a>

### struct `MaterialOptions`

```rust
pub struct MaterialOptions
```

Options for `SkpBuilder::add_material_with_options`.

**Traits:** `Clone`, `Debug`, `PartialEq`, `Default`

**Fields**

- `opacity: Option<f64>`
- `attributes: AttributeDict`
- `attribute_dict_name: String`
- `attribute_dicts: Vec<(String, AttributeDict)>`
- `ordered_attribute_dicts: OrderedAttributeDictList`

<a id="cc_skp-create-texturematerialoptions"></a>

### struct `TextureMaterialOptions`

```rust
pub struct TextureMaterialOptions
```

Options for `SkpBuilder::add_texture_material_with_options` and
`SkpBuilder::add_texture_material_bytes`.

**Traits:** `Clone`, `Debug`, `Default`, `PartialEq`

**Fields**

- `applied_height: Option<f64>`
- `applied_width: Option<f64>`
- `opacity: Option<f64>`
- `filename: Option<String>`

  Stored `CTexture` path; `None` stores the file name of `image_path` without its folder (or
  `name` + `.png`/`.jpg`/`.tif` for `add_texture_material_bytes`).


<a id="cc_skp-create-imageoptions"></a>

### struct `ImageOptions`

```rust
pub struct ImageOptions
```

Options for `SkpBuilder::add_image`.

**Traits:** `Clone`, `Debug`, `Default`, `PartialEq`

**Fields**

- `translation: Point3`
- `matrix3x3: Option<Matrix3x3>`

  Rotation/scale (identity if unset). At most one of `matrix3x3`/`rotation`.

- `rotation: Option<Rotation>`
- `layer: Option<i32>`
- `hidden: bool`
- `filename: Option<String>`

  Stored `CTexture` path; `None` stores the file name of `image_path` without its folder.


<a id="cc_skp-create-definitionhandle"></a>

### struct `DefinitionHandle`

```rust
pub struct DefinitionHandle
```

A reference to a component/group definition of one `SkpBuilder`, used to place it
(`add_instance`/`add_group_instance`) or to reopen its `ComponentDefinitionBuilder`.

**Traits:** `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`, `Hash`

*Some fields are private.*

<a id="cc_skp-create-skpbuilder"></a>

### struct `SkpBuilder`

```rust
pub struct SkpBuilder
```

Accumulates geometry and writes it into a new legacy-format (v17) `.skp` file.
Sections are spliced into the scaffold in a fixed order, so calls must follow it: materials,
then layers, then component definitions/groups, then root-level geometry and placements.
Each step's archive slot numbering depends on the final size of every earlier one.

**Traits:** `Debug`, `Default`, `ReplayTarget`

*Some fields are private.*

**Methods**

- `pub fn new() -> Self`

  An empty builder. See also `create`.

- `pub(crate) fn with_blank_document(doc: BlankDocument, model_guid: Option<[u8; 16]>) -> Self`
- `pub fn materials_by_name(&self) -> &BTreeMap<String, i32>`

  Every material registered so far, by name, with its handle.

- `pub fn layers_by_name(&self) -> &BTreeMap<String, i32>`

  Every layer registered so far, by name, with its handle.

- `pub fn use_deterministic_ids(&mut self, timestamp: u32)`

  Replace random GUIDs and the current time with a fixed, reproducible sequence (GUID `n`
  is bytes `n*16 + i` with the v4 bits applied; every timestamp is `timestamp`). Only for
  byte-exact tests: real files need unique GUIDs.

- `pub fn set_guid(&mut self, guid: &str) -> Result<(), SkpWriteError>`

  Set the file/model UUID (also its identity when imported as a component). Accepts 32 hex
  digits or 8-4-4-4-12, case-insensitive; empty generates a new UUID.

- `pub fn set_document_options(&mut self, options: &DocumentOptions) -> Result<(), SkpWriteError>`

  Set decimal display units and basic working/saved style values, without scaling geometry.

- `pub fn debug_geometry_next_slot(&self) -> Option<i32>`

  The root geometry writer's next archive slot, once root geometry exists (test hook).

- `pub fn add_material(&mut self, name: &str, color: impl MaterialColor, opacity: Option<f64>) -> Result<i32, SkpWriteError>`

  Register a solid-color material and return its handle for `material` options. `color` is
  a `Color3` (opaque) or `Color4`. Registering an existing name returns its handle.
  Materials must all come before any layer, definition or geometry.

- `pub fn add_material_with_options(&mut self, name: &str, color: impl MaterialColor, options: &MaterialOptions) -> Result<i32, SkpWriteError>`

  Register a solid-color material with `MaterialOptions` (including optional custom
  attribute dictionaries).

- `pub fn add_texture_material(&mut self, name: &str, image_path: impl AsRef<Path>, applied_height: Option<f64>, applied_width: Option<f64>, opacity: Option<f64>) -> Result<i32, SkpWriteError>`

  Register an image-textured material from a PNG, JPEG, or TIFF file (detected from its
  magic bytes) and return its handle. Same ordering rules as
  [`add_material`](Self::add_material).
  `applied_height`/`applied_width` (default 1.0) are the inches of model space one tile of
  the image covers. A face textured without positioning carries no UV record, so this pair
  IS its mapping. The path string itself is embedded in the file.

- `pub fn add_texture_material_with_options(&mut self, name: &str, image_path: impl AsRef<Path>, options: &TextureMaterialOptions) -> Result<i32, SkpWriteError>`

  Register an image-textured material with full `TextureMaterialOptions` (including an
  optional stored `filename` overriding `image_path`).

- `pub fn add_texture_material_with_attributes(&mut self, name: &str, image_path: impl AsRef<Path>, options: &TextureMaterialOptions, attributes: &MaterialOptions) -> Result<i32, SkpWriteError>`

  Register an image-textured material with `TextureMaterialOptions` and `MaterialOptions`
  attribute dictionaries.

- `pub fn add_texture_material_bytes(&mut self, name: &str, image_bytes: &[u8], options: &TextureMaterialOptions) -> Result<i32, SkpWriteError>`

  Register an image-textured material directly from raw PNG, JPEG, or TIFF `image_bytes`.
  When `options.filename` is `None`, stores `name` plus `.png`, `.jpg`, or `.tif` from the
  image's own magic bytes.

- `pub fn add_texture_material_bytes_with_attributes(&mut self, name: &str, image_bytes: &[u8], options: &TextureMaterialOptions, attributes: &MaterialOptions) -> Result<i32, SkpWriteError>`

  Register an image-textured material from raw PNG, JPEG, or TIFF `image_bytes` with
  `MaterialOptions` attribute dictionaries.

- `pub fn register_builtin_layer0(&mut self) -> Result<i32, SkpWriteError>`

  Bind the built-in `Layer0` slot from the blank document (shifted by `material_shift`) into
  `layers_by_name` without writing a second `Layer0` record. Must be called after materials.

- `pub fn add_layer(&mut self, name: &str, options: &LayerOptions) -> Result<i32, SkpWriteError>`

  Register a layer and return its handle for `layer` options. Registering an existing name
  returns its handle (and ignores `options`). Must come before any definition or geometry.

- `pub fn add_component_definition(&mut self, name: &str, options: &DefinitionOptions) -> Result<ComponentDefinitionBuilder<'_>, SkpWriteError>`

  Start a reusable component definition: add its geometry through the returned builder,
  `close()` it, then place it with [`add_instance`](Self::add_instance). Must come before
  any root-level geometry, and only one definition may be open at a time.

- `pub fn add_group(&mut self, options: &GroupOptions) -> Result<ComponentDefinitionBuilder<'_>, SkpWriteError>`

  Start a group: add its geometry through the returned builder; `close()` places it at
  `options.translation`/`matrix3x3` automatically. Same ordering rule as
  [`add_component_definition`](Self::add_component_definition).

- `pub fn definition(&mut self, handle: DefinitionHandle) -> Result<ComponentDefinitionBuilder<'_>, SkpWriteError>`

  Reopen the builder of one of this builder's definitions (e.g. to `close()` it later).

- `pub fn add_instance(&mut self, definition: DefinitionHandle, options: &InstanceOptions) -> Result<(), SkpWriteError>`

  Place one instance of a closed definition in the model.

- `pub fn add_group_instance(&mut self, definition: DefinitionHandle, options: &GroupInstanceOptions) -> Result<(), SkpWriteError>`

  Place a closed definition at the root level as a *group* (`CGroup`), flagging its
  definition as a group definition.

- `pub fn add_image(&mut self, image_path: impl AsRef<Path>, width: f64, height: f64, options: &ImageOptions) -> Result<(), SkpWriteError>`

  Place a SketchUp Image entity (File > Import > Image): a picture as its own object, with
  its own Outliner classification and explode behavior, unlike a textured face.
  `width`/`height` size its quad in inches (in the XY plane before placement); the image
  covers it edge to edge regardless of the file's own pixel aspect ratio. It registers a
  texture material internally, so it must come before any layer, definition or geometry.
  The quad's UVs are pinned explicitly with the default 1.0 applied size, which makes the
  reader's divide-by-applied-height a no-op. CImage's schema version is an unverified guess
  (no real SketchUp-authored Image sample was available).

- `pub fn add_face(&mut self, points: &[Point3], options: &FaceOptions) -> Result<(), SkpWriteError>`

  Add one planar face: 3+ coplanar points (inches) in order, without repeating the first.
  Vertices/edges are shared with earlier faces wherever coordinates match exactly.

- `pub fn add_circle(&mut self, center: Point3, normal: Point3, radius: f64, options: &CircleOptions) -> Result<(), SkpWriteError>`

  Add one circular face - a true SketchUp circle (editable by radius, one "Curve" entity),
  not loose edges tracing it. `normal` need not be unit length.

- `pub fn add_arc(&mut self, center: Point3, normal: Point3, radius: f64, start_angle: f64, end_angle: f64, options: &ArcOptions) -> Result<(), SkpWriteError>`

  Add one partial (open) arc - a genuine arc entity, edges only, no face. Angles (radians)
  sweep from a fixed 0-angle reference direction in the arc's plane chosen from `normal`;
  either direction and sweeps beyond a full turn are valid.

- `pub fn add_polyline(&mut self, points: &[Point3], options: &PolylineOptions) -> Result<(), SkpWriteError>`

  Add one freeform polyline (at least 2 points) - a chain of edges grouped into one genuine
  "Curve" entity. No face.

- `pub fn add_dimension(&mut self, p1: Point3, p2: Point3, offset: f64) -> Result<(), SkpWriteError>`

  Add a FREE linear dimension between two world-space points. `offset` is the dimension
  line's signed offset from the measured segment, in inches (C++ default:
  `DEFAULT_DIMENSION_OFFSET`).

- `pub fn add_dimension_with_offset_vector(&mut self, p1: Point3, p2: Point3, offset_vector: Point3) -> Result<(), SkpWriteError>`

  Add a linear dimension placed by an offset vector (inches, in the same space as the
  endpoints): its component perpendicular to `p1`->`p2` sets the plane and side of the
  dimension line. Coordinates must be finite and the endpoints distinct; a zero offset is
  supported. (C++: the `add_dimension` overload taking a `Point3` offset.)

- `pub fn add_dimension_with_options(&mut self, p1: Point3, p2: Point3, offset_vector: Point3, options: &DimensionOptions) -> Result<(), SkpWriteError>`

  Add a linear dimension placed by an offset vector, with optional tag, hidden state, and
  custom label text.

- `pub fn add_text(&mut self, text: &str, point: Point3, leader: Point3) -> Result<(), SkpWriteError>`

  Add a leader text anchored at `point`, its label at `point + leader` (C++ default:
  `DEFAULT_TEXT_LEADER`).

- `pub fn add_text_with_options(&mut self, text: &str, point: Point3, leader: Point3, options: &TextOptions) -> Result<(), SkpWriteError>`

  Add leader or screen text with explicit placement and drawing options.

- `pub fn add_construction_line(&mut self, point: Point3, point2: Option<Point3>, direction: Option<Point3>, options: &GuideOptions) -> Result<(), SkpWriteError>`

  Add a construction (guide) line through `point`: pass exactly one of `point2` (a bounded
  segment, like `Entities#add_cline(p1, p2)`) or `direction` (unbounded, like
  `Entities#add_cline(point, vector)`). `options` places the guide on a layer, hides
  it and attaches attribute dictionaries.

- `pub fn add_construction_point(&mut self, position: Point3, options: &GuideOptions) -> Result<(), SkpWriteError>`

  Add a construction (guide) point. `options` places the guide on a layer, hides it
  and attaches attribute dictionaries.

- `pub fn add_section_plane(&mut self, point: Point3, normal: Point3) -> Result<(), SkpWriteError>`

  Add a section plane through `point` with `normal` (any length), like
  `Entities#add_section_plane([point, normal])`.

- `pub fn add_section_plane_with_options(&mut self, point: Point3, normal: Point3, options: &SectionPlaneOptions) -> Result<(), SkpWriteError>`

  Add a section plane through `point` with `normal` (any length) and optional tag, hidden,
  and locked flags.

- `pub fn add_scene(&mut self, name: &str, eye: Point3, target: Point3, options: &SceneOptions) -> Result<(), SkpWriteError>`

  Add a scene (SketchUp's Scenes tabs; a "page" in the SDK): a named camera plus the layers
  (tags) it hides. Captures everything (flags `0x7F`), keeps insertion order, and selects the
  first scene without changing the model start camera.

- `pub fn to_bytes(&mut self) -> Result<Vec<u8>, SkpWriteError>`

  The finished file's bytes. Fails if nothing was added at the root level (a closed group
  counts) or a definition is still open while groups wait to be placed.

- `pub fn save(&mut self, path: impl AsRef<Path>) -> Result<(), SkpWriteError>`

  Write the finished file to `path`.


<a id="cc_skp-create-create"></a>

### fn `create`

```rust
pub fn create() -> SkpBuilder
```

Start building a new legacy-format (v17) `.skp` file. Same as `SkpBuilder::new`.

<a id="cc_skp-create-create_with_model_attributes"></a>

### fn `create_with_model_attributes`

```rust
pub fn create_with_model_attributes(ordered_attribute_dicts: OrderedAttributeDictList) -> Result<SkpBuilder, SkpWriteError>
```

Start building a new legacy-format (v17) `.skp` file carrying `ordered_attribute_dicts` on the
model entity itself (`SUModelGetAttributeDictionaries`).

<a id="cc_skp-create-componentdefinitionbuilder"></a>

### struct `ComponentDefinitionBuilder`

```rust
pub struct ComponentDefinitionBuilder<'a>
```

Accumulates one component/group definition's geometry. Obtained from
`SkpBuilder::add_component_definition`, `SkpBuilder::add_group` or
`SkpBuilder::definition`; it borrows the builder, so finish the definition (`close()`)
before going back to the builder - only one definition can be open at a time anyway.
```rust
let mut builder = create();
let mut chair = builder.add_component_definition("Chair", &DefinitionOptions::default())?;
chair.add_face(&[[0.0, 0.0, 0.0], [20.0, 0.0, 0.0], [20.0, 20.0, 0.0], [0.0, 20.0, 0.0]], &FaceOptions::default())?;
let chair = chair.close()?;
builder.add_instance(chair, &InstanceOptions { translation: [100.0, 0.0, 0.0], ..Default::default() })?;
```

**Traits:** `Debug`

*Some fields are private.*

**Methods**

- `pub fn name(&self) -> &str`

  This definition's name.

- `pub fn closed(&self) -> bool`

  True once `close()` has succeeded; no more geometry may be added.

- `pub fn slot(&self) -> i32`

  This definition's archive slot number.

- `pub fn handle(&self) -> DefinitionHandle`

  A handle for placing this definition (valid even before it closes).

- `pub fn add_face(&mut self, points: &[Point3], options: &FaceOptions) -> Result<(), SkpWriteError>`

  Add one planar face - like `SkpBuilder::add_face`, but vertices/edges are shared only
  within this definition.

- `pub fn add_circle(&mut self, center: Point3, normal: Point3, radius: f64, options: &CircleOptions) -> Result<(), SkpWriteError>`

  Add one circular face - like `SkpBuilder::add_circle`.

- `pub fn add_arc(&mut self, center: Point3, normal: Point3, radius: f64, start_angle: f64, end_angle: f64, options: &ArcOptions) -> Result<(), SkpWriteError>`

  Add one partial (open) arc - like `SkpBuilder::add_arc`.

- `pub fn add_polyline(&mut self, points: &[Point3], options: &PolylineOptions) -> Result<(), SkpWriteError>`

  Add one freeform polyline - like `SkpBuilder::add_polyline`.

- `pub fn add_dimension(&mut self, p1: Point3, p2: Point3, offset: f64) -> Result<(), SkpWriteError>`

  Add a free linear dimension - like `SkpBuilder::add_dimension`, in definition-local
  inches.

- `pub fn add_dimension_with_offset_vector(&mut self, p1: Point3, p2: Point3, offset_vector: Point3) -> Result<(), SkpWriteError>`

  Add a linear dimension placed by an offset vector - like
  `SkpBuilder::add_dimension_with_offset_vector`, in definition-local inches.

- `pub fn add_dimension_with_options(&mut self, p1: Point3, p2: Point3, offset_vector: Point3, options: &DimensionOptions) -> Result<(), SkpWriteError>`

  Add a linear dimension placed by an offset vector, with optional tag and hidden state.

- `pub fn add_text(&mut self, text: &str, point: Point3, leader: Point3, options: &TextOptions) -> Result<(), SkpWriteError>`

  Add owner-local leader or screen text, with optional tag and hidden state.

- `pub fn add_construction_line(&mut self, point: Point3, point2: Option<Point3>, direction: Option<Point3>, options: &GuideOptions) -> Result<(), SkpWriteError>`

  Add a construction line - like `SkpBuilder::add_construction_line`, in
  definition-local inches.

- `pub fn add_construction_point(&mut self, position: Point3, options: &GuideOptions) -> Result<(), SkpWriteError>`

  Add a construction point - like `SkpBuilder::add_construction_point`, in
  definition-local inches.

- `pub fn add_section_plane(&mut self, point: Point3, normal: Point3) -> Result<(), SkpWriteError>`

  Add a section plane inside this component definition.

- `pub fn add_section_plane_with_options(&mut self, point: Point3, normal: Point3, options: &SectionPlaneOptions) -> Result<(), SkpWriteError>`

  Add a section plane inside this component definition with optional tag, hidden, and locked
  flags.

- `pub fn add_instance(&mut self, definition: DefinitionHandle, options: &InstanceOptions) -> Result<(), SkpWriteError>`

  Place an instance of another (closed) definition of the same builder inside this one.

- `pub fn add_group_instance(&mut self, definition: DefinitionHandle, options: &GroupInstanceOptions) -> Result<(), SkpWriteError>`

  Place another definition inside this one as a *group* (`CGroup`) rather than a component
  instance. A nested group can't be declared inline (this format can't embed one
  definition's declaration inside another's): build it with `add_component_definition`
  first, then place it here.

- `pub fn close(&mut self) -> Result<DefinitionHandle, SkpWriteError>`

  Finalize this definition: patch its entity count, write its tail (GUID/name/thumbnail)
  and, for a group, queue its placement. Fails if it has no geometry or is already closed.
  Returns the definition's handle.


<a id="mod-cc_skp-create-archive"></a>

## `cc_skp::create::archive`

<sub>`crates/cc_skp/src/create/archive.rs`</sub>

`ArchiveWriter` - the write-side mirror of the legacy reader's MFC `CArchive` slot/class-ref
bookkeeping, plus every entity record encoder the builder uses.

**Items:** [`PutLe`](#cc_skp-create-archive-putle) · [`read_u16_at`](#cc_skp-create-archive-read_u16_at) · [`write_u16_at`](#cc_skp-create-archive-write_u16_at) · [`write_u32_at`](#cc_skp-create-archive-write_u32_at) · [`shift_ref`](#cc_skp-create-archive-shift_ref) · [`backref_bytes`](#cc_skp-create-archive-backref_bytes) · [`StoredScene`](#cc_skp-create-archive-storedscene) · [`detect_image_subtype`](#cc_skp-create-archive-detect_image_subtype) · [`IdSource`](#cc_skp-create-archive-idsource) · [`archive_uuid`](#cc_skp-create-archive-archive_uuid) · [`new_archive_uuid`](#cc_skp-create-archive-new_archive_uuid) · [`AttributeDictList`](#cc_skp-create-archive-attributedictlist) · [`Topology`](#cc_skp-create-archive-topology) · [`EdgeFlags`](#cc_skp-create-archive-edgeflags) · [`ArcCurveParams`](#cc_skp-create-archive-arccurveparams) · [`ChainCurve`](#cc_skp-create-archive-chaincurve) · [`FaceSpec`](#cc_skp-create-archive-facespec) · [`TextureSource`](#cc_skp-create-archive-texturesource) · [`Placement`](#cc_skp-create-archive-placement) · [`ArchiveWriter`](#cc_skp-create-archive-archivewriter)

<a id="cc_skp-create-archive-putle"></a>

### trait `PutLe`

```rust
pub(super) trait PutLe
```

Little-endian appends onto a byte buffer.

**Implemented by (1):** `cc_skp::create::archive::Vec`

**Required and provided items**

- `fn put_u16(&mut self, v: u16)`
- `fn put_u32(&mut self, v: u32)`
- `fn put_f64(&mut self, v: f64)`
- `fn put_zeros(&mut self, n: usize)`

<a id="cc_skp-create-archive-read_u16_at"></a>

### fn `read_u16_at`

```rust
pub(super) fn read_u16_at(buf: &[u8], pos: usize) -> u16
```

<a id="cc_skp-create-archive-write_u16_at"></a>

### fn `write_u16_at`

```rust
pub(super) fn write_u16_at(buf: &mut [u8], pos: usize, v: u16)
```

<a id="cc_skp-create-archive-write_u32_at"></a>

### fn `write_u32_at`

```rust
pub(super) fn write_u32_at(buf: &mut [u8], pos: usize, v: u32)
```

<a id="cc_skp-create-archive-shift_ref"></a>

### fn `shift_ref`

```rust
pub(super) fn shift_ref(buf: &mut Vec<u8>, pos: usize, shift: i32) -> usize
```

Renumber the u16 slot reference at `pos` by `shift`, keeping its 0x8000 class-ref tag bit.
Widens to the 6-byte escape form if the new slot lands at or past 0x7FFF: 0x7FFF is the
archive's big-tag escape marker and 0x8000|0x7FFF == 0xFFFF its new-class marker, so neither
can be an ordinary slot number. Returns how many bytes the field grew by (0 or 4).

<a id="cc_skp-create-archive-backref_bytes"></a>

### fn `backref_bytes`

```rust
pub(super) fn backref_bytes(slot: i32) -> Vec<u8>
```

<a id="cc_skp-create-archive-storedscene"></a>

### struct `StoredScene`

```rust
pub(super) struct StoredScene
```

**Traits:** `Clone`, `Debug`

**Fields**

- `name: String`
- `eye: Point3`
- `target: Point3`
- `up: Point3`
- `perspective: bool`
- `fov: f64`
- `ortho_height: f64`
- `hidden_layers: Vec<i32>`

<a id="cc_skp-create-archive-detect_image_subtype"></a>

### fn `detect_image_subtype`

```rust
pub(super) fn detect_image_subtype(image_bytes: &[u8]) -> Result<u32, SkpWriteError>
```

CDib's image format tag from the file's own magic bytes: 4 for PNG, 1 for JPEG, 3 for TIFF.

<a id="cc_skp-create-archive-idsource"></a>

### enum `IdSource`

```rust
pub(super) enum IdSource
```

Where definition/instance GUIDs and definition timestamps come from.

**Traits:** `Clone`, `Debug`

**Variants**

- `Random`

  Random v4 GUIDs and the current time - what real files get.

- `Deterministic { next: u32, timestamp: u32 }`

  Reproducible output for byte-exact tests: GUID `n` is bytes `n*16 + i` (with the v4
  version/variant bits applied) and every timestamp is fixed.


**Methods**

- `pub fn guid(&mut self) -> [u8; 16]`
- `pub fn timestamp(&self) -> u32`

<a id="cc_skp-create-archive-archive_uuid"></a>

### fn `archive_uuid`

```rust
pub(super) fn archive_uuid(value: &str, ids: &mut IdSource) -> Result<[u8; 16], SkpWriteError>
```

Legacy CArchive UUID fields use Windows GUID byte order, unlike the canonical string.

<a id="cc_skp-create-archive-new_archive_uuid"></a>

### fn `new_archive_uuid`

```rust
pub(super) fn new_archive_uuid(ids: &mut IdSource) -> [u8; 16]
```

A new GUID, in file order.

<a id="cc_skp-create-archive-attributedictlist"></a>

### type alias `AttributeDictList`

```rust
pub(super) type AttributeDictList = OrderedAttributeDictList
```

Ordered list of named attribute dictionaries, in write order.

<a id="cc_skp-create-archive-topology"></a>

### struct `Topology`

```rust
pub(super) struct Topology
```

The vertex/edge sharing state of one entity list (the root model or one definition).

**Traits:** `Debug`, `Default`

*Some fields are private.*

<a id="cc_skp-create-archive-edgeflags"></a>

### struct `EdgeFlags`

```rust
pub(super) struct EdgeFlags
```

**Traits:** `Clone`, `Copy`, `Debug`, `Default`

**Fields**

- `hidden: bool`
- `soft: bool`
- `smooth: bool`

<a id="cc_skp-create-archive-arccurveparams"></a>

### struct `ArcCurveParams`

```rust
pub(super) struct ArcCurveParams
```

Curve parameters shared by every edge of a circle/arc - see `write_arc_curve`.

**Traits:** `Clone`, `Copy`, `Debug`

**Fields**

- `center: Point3`
- `normal: Point3`
- `xaxis: Point3`

  The arc's fixed 0-angle reference direction (unit vector times radius).

- `start_angle: f64`
- `end_angle: f64`
- `yaxis: Point3`
- `num_segments: u32`

<a id="cc_skp-create-archive-chaincurve"></a>

### enum `ChainCurve`

```rust
pub(super) enum ChainCurve<'a>
```

The curve object an edge chain's edges share, declared inline by its first new edge.

**Traits:** `Clone`, `Copy`, `Debug`

**Variants**

- `None`
- `Arc(&'a ArcCurveParams)`
- `Polyline`

<a id="cc_skp-create-archive-facespec"></a>

### struct `FaceSpec`

```rust
pub(super) struct FaceSpec<'a>
```

Everything about one face except its outer boundary points.

**Traits:** `Clone`, `Copy`, `Debug`

**Fields**

- `material: i32`
- `layer: i32`
- `back_material: i32`
- `hidden: bool`
- `edges: EdgeFlags`
- `front_uv: Option<&'a [UvPoint]>`
- `back_uv: Option<&'a [UvPoint]>`
- `attribute_dicts: &'a [OrderedAttributeDict]`
- `curve: Option<&'a ArcCurveParams>`
- `holes: &'a [Vec<Point3>]`

<a id="cc_skp-create-archive-texturesource"></a>

### struct `TextureSource`

```rust
pub(super) struct TextureSource<'a>
```

A texture image to embed: its bytes, the path string stored with it, and its CDib subtype.

**Traits:** `Clone`, `Copy`, `Debug`

**Fields**

- `bytes: &'a [u8]`
- `path: &'a str`
- `subtype: u32`

<a id="cc_skp-create-archive-placement"></a>

### struct `Placement`

```rust
pub(super) struct Placement<'a>
```

One placement of a definition (component instance, group or image).

**Traits:** `Clone`, `Copy`, `Debug`

**Fields**

- `definition_slot: i32`
- `name: &'a str`
- `translation: Point3`
- `matrix3x3: Option<Matrix3x3>`
- `material: i32`
- `layer: i32`
- `attribute_dicts: &'a [OrderedAttributeDict]`
- `hidden: bool`

<a id="cc_skp-create-archive-archivewriter"></a>

### struct `ArchiveWriter`

```rust
pub(super) struct ArchiveWriter
```

**Traits:** `Clone`, `Debug`

**Fields**

- `next_slot: i32`
- `class_slot: HashMap<&'static str, i32>`
- `next_pid: u64`
- `buf: Vec<u8>`
- `dim_font_slot: Option<i32>`

  One CSkFont per file: serialized inline at the first dimension/text's font field and
  back-referenced afterwards (shared from `definition_writer` into `geometry_writer`).


*Some fields are private.*

**Methods**

- `pub fn new(next_slot: i32, class_slot: HashMap<&'static str, i32>, next_pid: u64) -> Self`
- `pub fn with_doc(next_slot: i32, class_slot: HashMap<&'static str, i32>, next_pid: u64, doc: &BlankDocument, dim_font_payload: Vec<u8>) -> Self`
- `pub fn alloc_pid(&mut self) -> u64`
- `pub fn write_str(&mut self, s: &str) -> Result<(), SkpWriteError>`

  An MFC CString: `FF FE FF`, the UTF-16 code-unit length as `AfxWriteStringLength` writes it
  (`u8` below `0xFF`, `0xFF + u16` below `0xFFFE`, `0xFF + 0xFFFF + u32` otherwise), then
  UTF-16LE code units.

- `pub(super) fn prepare_dimension(p1: Point3, p2: Point3, offset: f64, offset_vector: Option<Point3>, text: &str) -> Result<(Point3, Point3, f64), SkpWriteError>`
- `pub fn write_dimension(&mut self, p1: Point3, p2: Point3, offset: f64, offset_vector: Option<Point3>, options: &DimensionOptions) -> Result<(), SkpWriteError>`

  A FREE linear dimension between two explicit points. The layout is the byte-exact one the
  real SDK writes for free dimensions (docs/dimension-record-notes.md): connection type 1
  with the point stored inline in each connection block and null object refs.

- `pub(super) fn prepare_text(text: &str, point: Point3, leader: Point3, options: &TextOptions) -> Result<Point3, SkpWriteError>`
- `pub fn write_text(&mut self, text: &str, point: Point3, leader: Point3, options: &TextOptions) -> Result<(), SkpWriteError>`

  A leader or screen text anchored at `point`, label at `point + leader`. Mirrors human-drawn
  leader texts from real files (the SDK's own create only makes SCREEN texts): screen slot
  zeroed unless `options.screen_position` is set, the free-connection block dimensions use,
  the label's world position in the placement tail, and leader type / arrow delimiter.

- `pub(super) fn resolve_construction_line(point: Point3, point2: Option<Point3>, direction: Option<Point3>) -> Result<(Point3, f64, f64), SkpWriteError>`

  A construction line: point + unit direction + signed start/end distance parameters along
  it (ground truth: SketchUp 2025, SDK/Ruby cross-checked). Exactly one of `point2` (bounded
  segment) or `direction` (unbounded, written with the real +/-1e30 sentinel) is required.

- `pub fn write_construction_line(&mut self, point: Point3, point2: Option<Point3>, direction: Option<Point3>, options: &GuideOptions, dicts: &[OrderedAttributeDict]) -> Result<(), SkpWriteError>`
- `pub fn write_construction_point(&mut self, position: Point3, options: &GuideOptions, dicts: &[OrderedAttributeDict]) -> Result<(), SkpWriteError>`

  A construction point. A second, always-zero 3-double block and a trailing zero byte follow
  the position - reserved, written as zero to match every real sample.

- `pub(super) fn prepare_section_plane(point: Point3, normal: Point3) -> Result<[f64; 4], SkpWriteError>`
- `pub fn write_section_plane(&mut self, point: Point3, normal: Point3, options: &SectionPlaneOptions) -> Result<(), SkpWriteError>`

  A section plane: preamble + drawbase + (a, b, c, d) with a*x + b*y + c*z + d = 0 (unit
  normal, d = -(normal . point)), the form `SectionPlane#get_plane` returns. The v18+
  name/label pair is omitted: this writer only produces v17 files.

- `pub fn write_material(&mut self, name: &str, rgba: Color4, opacity: Option<f64>, dicts: &[OrderedAttributeDict]) -> Result<i32, SkpWriteError>`

  A solid-color material. The stored f64 is TRANSPARENCY (0 = opaque), gated by the u8
  after it - see `write_textured_material`.

- `pub fn write_textured_material(&mut self, name: &str, image: &TextureSource<'_>, applied_height: Option<f64>, applied_width: Option<f64>, opacity: Option<f64>, dicts: &[OrderedAttributeDict]) -> Result<i32, SkpWriteError>`
- `pub fn write_layer(&mut self, name: &str, with_pids: bool, hidden: bool, rgba: Option<Color4>, dicts: &[OrderedAttributeDict]) -> Result<i32, SkpWriteError>`

  A CLayer record. Ground truth shows each top-level layer embeds a second pid after its
  name, so it consumes 2 pids. `with_pids = false` (only for the Layer0 copy a definition
  embeds) omits both.

- `pub fn write_scenes(&mut self, scenes: &[StoredScene], rendering: &[u8], shadow: &[u8], style_object: &[u8]) -> Result<(i32, i32, i32), SkpWriteError>`
- `pub fn write_definition_header(&mut self, attribute_dicts: &[OrderedAttributeDict]) -> Result<(i32, usize), SkpWriteError>`

  Begin a CComponentDefinition record, up to (not including) its entity list. Returns
  (definition slot, offset of the u32 entity count the caller patches on close).

- `pub fn write_definition_tail(&mut self, name: &str, guid: &[u8; 16], no_scale_mask: u32, always_faces_camera: bool, shadows_face_sun: bool, is_group: bool, ids: &mut IdSource) -> Result<usize, SkpWriteError>`

  Close a CComponentDefinition record: relationship count, GUID, name, timestamp, behavior
  flags and a default thumbnail. Returns the offset of the u32 group flag, so a definition
  first closed as a component can be flagged later when it is placed as a group.

- `pub fn write_instance(&mut self, placement: &Placement<'_>, ids: &mut IdSource) -> Result<(), SkpWriteError>`

  A component instance - which, unlike a group, always carries a real (if empty)
  attribute container.

- `pub fn write_group(&mut self, placement: &Placement<'_>, ids: &mut IdSource) -> Result<(), SkpWriteError>`

  A group: structurally a component instance except for its class/schema and attribute
  pointer - a group only gets a real container when it actually has attributes (a real
  SketchUp 2020 Group with attributes carries one at this exact schema; openskp#261).

- `pub fn write_image(&mut self, definition_slot: i32, translation: Point3, matrix3x3: Option<Matrix3x3>, layer: i32, hidden: bool, ids: &mut IdSource) -> Result<(), SkpWriteError>`

  A CImage, which the reader treats as instance-shaped: field-for-field the same as
  `write_instance` (13 f64s, name, GUID), with an always-empty source-path string as the
  name (real SketchUp writes it empty too) and no material - an Image's look comes entirely
  from its definition's textured face.

- `pub fn write_arc(&mut self, points: &[Point3], topo: &mut Topology, params: &ArcCurveParams, flags: EdgeFlags) -> i32`

  A partial (open) arc as a chain of straight edges - no face. Returns the number of new
  entity-list entries.

- `pub fn write_polyline(&mut self, points: &[Point3], topo: &mut Topology, closed: bool, flags: EdgeFlags, layer: i32) -> i32`

  A freeform polyline: straight edges sharing one CCurve, no face. Returns the number of new
  entity-list entries.

- `pub fn write_face(&mut self, points: &[Point3], topo: &mut Topology, spec: &FaceSpec<'_>) -> Result<i32, SkpWriteError>`

  One planar face. Returns the number of new entity-list entries (newly declared edges of
  the boundary and every hole, plus the face itself).


<a id="mod-cc_skp-create-blank_document"></a>

## `cc_skp::create::blank_document`

<sub>`crates/cc_skp/src/create/blank_document.rs`</sub>

Construct an empty classic-format (SketchUp 2017, v17) `.skp` document in code.
Every record of the empty MFC `CArchive` document is written field by field through named
builder methods and named constants — no bundled binary file, hex blob, or compressed template
is read or embedded. As each section is emitted, the builder tracks the 1-based MFC store-map
slots and byte offsets that `create` splices into or patches when writing geometry, materials,
layers, component definitions, scenes, and document options.

**Items:** [`BlankPoint3`](#cc_skp-create-blank_document-blankpoint3) · [`BlankColor4`](#cc_skp-create-blank_document-blankcolor4) · [`SCAFFOLD_SHA256`](#cc_skp-create-blank_document-scaffold_sha256) · [`DEFAULT_MODEL_GUID`](#cc_skp-create-blank_document-default_model_guid) · [`DEFAULT_SAVE_TIMESTAMP_UNIX`](#cc_skp-create-blank_document-default_save_timestamp_unix) · [`INITIAL_NEXT_PERSISTENT_ID`](#cc_skp-create-blank_document-initial_next_persistent_id) · [`DEFAULT_SAVED_STYLE_GUID`](#cc_skp-create-blank_document-default_saved_style_guid) · [`DEFAULT_WORKING_STYLE_GUID`](#cc_skp-create-blank_document-default_working_style_guid) · [`DEFAULT_STYLE_NAME`](#cc_skp-create-blank_document-default_style_name) · [`DEFAULT_STYLE_DESCRIPTION`](#cc_skp-create-blank_document-default_style_description) · [`DEFAULT_CAMERA_EYE`](#cc_skp-create-blank_document-default_camera_eye) · [`DEFAULT_CAMERA_TARGET`](#cc_skp-create-blank_document-default_camera_target) · [`DEFAULT_CAMERA_UP`](#cc_skp-create-blank_document-default_camera_up) · [`DEFAULT_CAMERA_CLIP_NEAR`](#cc_skp-create-blank_document-default_camera_clip_near) · [`DEFAULT_CAMERA_CLIP_FAR`](#cc_skp-create-blank_document-default_camera_clip_far) · [`DEFAULT_CAMERA_PERSPECTIVE`](#cc_skp-create-blank_document-default_camera_perspective) · [`DEFAULT_CAMERA_FOV`](#cc_skp-create-blank_document-default_camera_fov) · [`DEFAULT_CAMERA_ORTHO_HEIGHT`](#cc_skp-create-blank_document-default_camera_ortho_height) · [`DEFAULT_SHADOW_TIME_UNIX`](#cc_skp-create-blank_document-default_shadow_time_unix) · [`DEFAULT_CITY`](#cc_skp-create-blank_document-default_city) · [`DEFAULT_COUNTRY`](#cc_skp-create-blank_document-default_country) · [`DEFAULT_LONGITUDE`](#cc_skp-create-blank_document-default_longitude) · [`DEFAULT_LATITUDE`](#cc_skp-create-blank_document-default_latitude) · [`DEFAULT_TZ_OFFSET`](#cc_skp-create-blank_document-default_tz_offset) · [`DEFAULT_SHADOW_LIGHT`](#cc_skp-create-blank_document-default_shadow_light) · [`DEFAULT_SHADOW_DARK`](#cc_skp-create-blank_document-default_shadow_dark) · [`DEFAULT_FONT_NAME`](#cc_skp-create-blank_document-default_font_name) · [`DEFAULT_FONT_POINT_SIZE`](#cc_skp-create-blank_document-default_font_point_size) · [`DEFAULT_LAYER0_COLOR`](#cc_skp-create-blank_document-default_layer0_color) · [`VERSION_MAP_V17`](#cc_skp-create-blank_document-version_map_v17) · [`pack_abgr`](#cc_skp-create-blank_document-pack_abgr) · [`uuid_to_bytes_le`](#cc_skp-create-blank_document-uuid_to_bytes_le) · [`bytes_le_to_uuid`](#cc_skp-create-blank_document-bytes_le_to_uuid) · [`pack_skfont_body`](#cc_skp-create-blank_document-pack_skfont_body) · [`CameraBodyParams`](#cc_skp-create-blank_document-camerabodyparams) · [`pack_camera_body`](#cc_skp-create-blank_document-pack_camera_body) · [`ClassicAttrVal`](#cc_skp-create-blank_document-classicattrval) · [`ClassicDefaults`](#cc_skp-create-blank_document-classicdefaults) · [`BlankDocument`](#cc_skp-create-blank_document-blankdocument) · [`build_blank_v17_with_defaults`](#cc_skp-create-blank_document-build_blank_v17_with_defaults) · [`build_blank_v17`](#cc_skp-create-blank_document-build_blank_v17) · [`extract_classic_defaults`](#cc_skp-create-blank_document-extract_classic_defaults)

<a id="cc_skp-create-blank_document-blankpoint3"></a>

### type alias `BlankPoint3`

```rust
pub type BlankPoint3 = [f64; 3]
```

<a id="cc_skp-create-blank_document-blankcolor4"></a>

### type alias `BlankColor4`

```rust
pub type BlankColor4 = [u8; 4]
```

<a id="cc_skp-create-blank_document-scaffold_sha256"></a>

### const `SCAFFOLD_SHA256`

```rust
pub const SCAFFOLD_SHA256: &str
```

<a id="cc_skp-create-blank_document-default_model_guid"></a>

### const `DEFAULT_MODEL_GUID`

```rust
pub const DEFAULT_MODEL_GUID: &str
```

<a id="cc_skp-create-blank_document-default_save_timestamp_unix"></a>

### const `DEFAULT_SAVE_TIMESTAMP_UNIX`

```rust
pub const DEFAULT_SAVE_TIMESTAMP_UNIX: u32
```

<a id="cc_skp-create-blank_document-initial_next_persistent_id"></a>

### const `INITIAL_NEXT_PERSISTENT_ID`

```rust
pub const INITIAL_NEXT_PERSISTENT_ID: u64
```

<a id="cc_skp-create-blank_document-default_saved_style_guid"></a>

### const `DEFAULT_SAVED_STYLE_GUID`

```rust
pub const DEFAULT_SAVED_STYLE_GUID: &str
```

<a id="cc_skp-create-blank_document-default_working_style_guid"></a>

### const `DEFAULT_WORKING_STYLE_GUID`

```rust
pub const DEFAULT_WORKING_STYLE_GUID: &str
```

<a id="cc_skp-create-blank_document-default_style_name"></a>

### const `DEFAULT_STYLE_NAME`

```rust
pub const DEFAULT_STYLE_NAME: &str
```

<a id="cc_skp-create-blank_document-default_style_description"></a>

### const `DEFAULT_STYLE_DESCRIPTION`

```rust
pub const DEFAULT_STYLE_DESCRIPTION: &str
```

<a id="cc_skp-create-blank_document-default_camera_eye"></a>

### const `DEFAULT_CAMERA_EYE`

```rust
pub const DEFAULT_CAMERA_EYE: BlankPoint3
```

<a id="cc_skp-create-blank_document-default_camera_target"></a>

### const `DEFAULT_CAMERA_TARGET`

```rust
pub const DEFAULT_CAMERA_TARGET: BlankPoint3
```

<a id="cc_skp-create-blank_document-default_camera_up"></a>

### const `DEFAULT_CAMERA_UP`

```rust
pub const DEFAULT_CAMERA_UP: BlankPoint3
```

<a id="cc_skp-create-blank_document-default_camera_clip_near"></a>

### const `DEFAULT_CAMERA_CLIP_NEAR`

```rust
pub const DEFAULT_CAMERA_CLIP_NEAR: f64
```

<a id="cc_skp-create-blank_document-default_camera_clip_far"></a>

### const `DEFAULT_CAMERA_CLIP_FAR`

```rust
pub const DEFAULT_CAMERA_CLIP_FAR: f64
```

<a id="cc_skp-create-blank_document-default_camera_perspective"></a>

### const `DEFAULT_CAMERA_PERSPECTIVE`

```rust
pub const DEFAULT_CAMERA_PERSPECTIVE: bool
```

<a id="cc_skp-create-blank_document-default_camera_fov"></a>

### const `DEFAULT_CAMERA_FOV`

```rust
pub const DEFAULT_CAMERA_FOV: f64
```

<a id="cc_skp-create-blank_document-default_camera_ortho_height"></a>

### const `DEFAULT_CAMERA_ORTHO_HEIGHT`

```rust
pub const DEFAULT_CAMERA_ORTHO_HEIGHT: f64
```

<a id="cc_skp-create-blank_document-default_shadow_time_unix"></a>

### const `DEFAULT_SHADOW_TIME_UNIX`

```rust
pub const DEFAULT_SHADOW_TIME_UNIX: u32
```

<a id="cc_skp-create-blank_document-default_city"></a>

### const `DEFAULT_CITY`

```rust
pub const DEFAULT_CITY: &str
```

<a id="cc_skp-create-blank_document-default_country"></a>

### const `DEFAULT_COUNTRY`

```rust
pub const DEFAULT_COUNTRY: &str
```

<a id="cc_skp-create-blank_document-default_longitude"></a>

### const `DEFAULT_LONGITUDE`

```rust
pub const DEFAULT_LONGITUDE: f64
```

<a id="cc_skp-create-blank_document-default_latitude"></a>

### const `DEFAULT_LATITUDE`

```rust
pub const DEFAULT_LATITUDE: f64
```

<a id="cc_skp-create-blank_document-default_tz_offset"></a>

### const `DEFAULT_TZ_OFFSET`

```rust
pub const DEFAULT_TZ_OFFSET: f64
```

<a id="cc_skp-create-blank_document-default_shadow_light"></a>

### const `DEFAULT_SHADOW_LIGHT`

```rust
pub const DEFAULT_SHADOW_LIGHT: u32
```

<a id="cc_skp-create-blank_document-default_shadow_dark"></a>

### const `DEFAULT_SHADOW_DARK`

```rust
pub const DEFAULT_SHADOW_DARK: u32
```

<a id="cc_skp-create-blank_document-default_font_name"></a>

### const `DEFAULT_FONT_NAME`

```rust
pub const DEFAULT_FONT_NAME: &str
```

<a id="cc_skp-create-blank_document-default_font_point_size"></a>

### const `DEFAULT_FONT_POINT_SIZE`

```rust
pub const DEFAULT_FONT_POINT_SIZE: u32
```

<a id="cc_skp-create-blank_document-default_layer0_color"></a>

### const `DEFAULT_LAYER0_COLOR`

```rust
pub const DEFAULT_LAYER0_COLOR: BlankColor4
```

<a id="cc_skp-create-blank_document-version_map_v17"></a>

### const `VERSION_MAP_V17`

```rust
pub const VERSION_MAP_V17: [(&str, u32); 58]
```

SketchUp 2017 `CVersionMap` schema table (alphabetical class name -> schema version).

<a id="cc_skp-create-blank_document-pack_abgr"></a>

### fn `pack_abgr`

```rust
pub(crate) const fn pack_abgr(c: BlankColor4) -> u32
```

<a id="cc_skp-create-blank_document-uuid_to_bytes_le"></a>

### fn `uuid_to_bytes_le`

```rust
pub(crate) fn uuid_to_bytes_le(canonical_guid: &str) -> [u8; 16]
```

The 16 bytes of a GUID in file order. The GUIDs written here are constants
of this module or were formatted by `bytes_le_to_uuid`; anything that is
not a hex digit is skipped.

<a id="cc_skp-create-blank_document-bytes_le_to_uuid"></a>

### fn `bytes_le_to_uuid`

```rust
pub(crate) fn bytes_le_to_uuid(data: &[u8], pos: usize) -> String
```

<a id="cc_skp-create-blank_document-pack_skfont_body"></a>

### fn `pack_skfont_body`

```rust
pub(crate) fn pack_skfont_body(face_name: &str, point_size: u32, flags: u16, use_world_size: bool, world_size: f64) -> Vec<u8>
```

Serialize the body of an inline `CSkFont` (schema 1, pid 0) after its MFC tag.

<a id="cc_skp-create-blank_document-camerabodyparams"></a>

### struct `CameraBodyParams`

```rust
pub struct CameraBodyParams<'a>
```

Parameters for `pack_camera_body`.

**Traits:** `Clone`, `Debug`, `Default`

**Fields**

- `eye: BlankPoint3`
- `target: BlankPoint3`
- `up: BlankPoint3`
- `clip_near: f64`
- `clip_far: f64`
- `perspective: bool`
- `fov: f64`
- `ortho_height: f64`
- `window_params: BlankPoint3`
- `aspect_ratio: f64`
- `fov_is_height: bool`
- `camera_flag: u8`
- `description: &'a str`
- `image_width: f64`
- `is_2d: bool`
- `scale_2d: f64`
- `center_2d: [f64; 2]`

<a id="cc_skp-create-blank_document-pack_camera_body"></a>

### fn `pack_camera_body`

```rust
pub fn pack_camera_body(params: &CameraBodyParams<'_>) -> Vec<u8>
```

Serialize the body of a `CCamera` (schema 5) object after its MFC tag.
With an empty `description` string this body is 176 bytes.

<a id="cc_skp-create-blank_document-classicattrval"></a>

### enum `ClassicAttrVal`

```rust
pub enum ClassicAttrVal
```

Typed entry in a classic `CAttributeNamed` dictionary (`GeoReference`, `OptionsManager`, etc.).

**Traits:** `Clone`, `Debug`, `PartialEq`

**Variants**

- `Bool(bool)`
- `Int32(i32)`
- `Time(u32)`
- `Double(f64)`
- `String(String)`

<a id="cc_skp-create-blank_document-classicdefaults"></a>

### struct `ClassicDefaults`

```rust
pub struct ClassicDefaults
```

Document-level settings extracted from an opened classic `.skp` file so `open_existing`
preserves the source file's defaults.

**Traits:** `Clone`, `Debug`, `Default`

**Fields**

- `model_guid: String`
- `has_model_guid: bool`
- `save_timestamp: u32`
- `no_scale_mask: u32`
- `model_description: String`
- `show_transition: bool`
- `transition_time: f64`
- `loop_slideshow: bool`
- `slide_time: f64`
- `length_precision: i32`
- `length_format: i32`
- `length_unit: i32`
- `length_snap_enabled: bool`
- `length_snap_length: f64`
- `angle_precision: i32`
- `angle_snap_enabled: bool`
- `snap_angle: f64`
- `suppress_units_display: bool`
- `force_inch_display: bool`
- `area_unit: i32`
- `volume_unit: i32`
- `area_precision: i32`
- `volume_precision: i32`
- `camera_eye: BlankPoint3`
- `camera_target: BlankPoint3`
- `camera_up: BlankPoint3`
- `camera_clip_near: f64`
- `camera_clip_far: f64`
- `camera_perspective: bool`
- `camera_fov: f64`
- `camera_ortho_height: f64`
- `camera_window_params: BlankPoint3`
- `camera_aspect_ratio: f64`
- `camera_fov_is_height: bool`
- `camera_flag: u8`
- `camera_description: String`
- `camera_image_width: f64`
- `camera_is_2d: bool`
- `camera_scale_2d: f64`
- `camera_center_2d: [f64; 2]`
- `layer0_color: BlankColor4`
- `layer0_hidden: bool`
- `shadow_time: u32`
- `daylight_savings: bool`
- `city: String`
- `country: String`
- `longitude: f64`
- `latitude: f64`
- `tz_offset: f64`
- `north_angle: f64`
- `north_dir_x: f64`
- `north_dir_y: f64`
- `display_north: bool`
- `display_on_all_faces: bool`
- `display_on_ground_plane: bool`
- `edges_cast_shadows: bool`
- `shadow_light: u32`
- `shadow_dark: u32`
- `use_sun_for_all_shading: bool`
- `dim_font_name: String`
- `dim_font_flags: u16`
- `dim_font_point_size: u32`
- `dim_font_use_world_size: bool`
- `dim_font_world_size: f64`
- `text_font_name: String`
- `text_font_flags: u16`
- `text_font_point_size: u32`
- `text_font_use_world_size: bool`
- `text_font_world_size: f64`
- `saved_style_guid: String`
- `saved_style_name: String`
- `saved_style_description: String`
- `saved_style_items: HashMap<i32, f64>`
- `working_style_guid: String`
- `working_style_name: String`
- `working_style_description: String`
- `working_style_items: HashMap<i32, f64>`
- `active_style_changed: bool`
- `parsed_rendering_options: bool`
- `display_shadows: bool`
- `display_instance_axes: bool`
- `draw_profiles_only: bool`
- `inactive_fade: f64`
- `instance_fade: f64`
- `inactive_hidden: bool`
- `instance_hidden: bool`
- `display_fog: bool`
- `fog_color: BlankColor4`
- `fog_use_bk_color: bool`
- `fog_start_dist: f64`
- `fog_end_dist: f64`
- `display_text: bool`
- `display_dims: bool`
- `crease_angle_rad: f64`
- `show_view_name: bool`
- `geo_reference_entries: Vec<(String, ClassicAttrVal)>`
- `model_attribute_dicts: OrderedAttributeDictList`
- `layer0_attribute_dicts: OrderedAttributeDictList`

<a id="cc_skp-create-blank_document-blankdocument"></a>

### struct `BlankDocument`

```rust
pub struct BlankDocument
```

Serialized empty v17 `.skp` document together with every named splice position, field offset,
length, and MFC store-map slot `create` needs.

**Traits:** `Clone`, `Debug`

**Fields**

- `data: Vec<u8>`
- `model_guid_offset: usize`
- `pid_counter_offset: usize`
- `next_pid: u64`
- `no_scale_mask_offset: usize`
- `unit_option_offsets: HashMap<&'static str, usize>`
- `attr_container_slot: i32`
- `attribute_named_slot: i32`
- `ccamera_slot: i32`
- `camera_body_offset: usize`
- `camera_body_len: usize`
- `rendering_options_offset: usize`
- `rendering_options_len: usize`
- `rendering_option_fields: Vec<(i32, usize, bool)>`
- `material_count_pos: usize`
- `material_insert_pos: usize`
- `material_base_slot: i32`
- `layer_count_pos: usize`
- `orig_layer_count: usize`
- `layer_insert_pos: usize`
- `layer_writer_base_slot: i32`
- `active_layer_ref_pos: usize`
- `def_count_pos: usize`
- `orig_def_count: usize`
- `root_count_pos: usize`
- `orig_root_count: usize`
- `tail_pos: usize`
- `scaffold_next_slot: i32`
- `scaffold_class_slot: HashMap<&'static str, i32>`
- `shadow_info_tail_rel: usize`
- `shadow_info_len: usize`
- `page_list_tail_rel: usize`
- `font_tail_refs: Vec<usize>`
- `style_object_tail_rel: usize`
- `style_tail_refs: [usize; 2]`
- `tail_ref_positions: Vec<usize>`
- `saved_style_guid_tail_rel: usize`
- `working_style_guid_tail_rel: usize`
- `saved_style_items_tail_rel: usize`
- `working_style_items_tail_rel: usize`
- `style_item_count: usize`
- `dim_font_name: String`
- `dim_font_flags: u16`
- `dim_font_point_size: u32`
- `dim_font_use_world_size: bool`
- `dim_font_world_size: f64`

<a id="cc_skp-create-blank_document-build_blank_v17_with_defaults"></a>

### fn `build_blank_v17_with_defaults`

```rust
pub fn build_blank_v17_with_defaults(defaults: &ClassicDefaults) -> BlankDocument
```

Build the empty classic SketchUp 2017 (v17) document with `defaults` and return its serialized
bytes alongside every splice offset and slot index.

<a id="cc_skp-create-blank_document-build_blank_v17"></a>

### fn `build_blank_v17`

```rust
pub fn build_blank_v17() -> BlankDocument
```

Build the empty classic SketchUp 2017 (v17) document with OpenSKP's defaults.

<a id="cc_skp-create-blank_document-extract_classic_defaults"></a>

### fn `extract_classic_defaults`

```rust
pub fn extract_classic_defaults(raw: &[u8]) -> ClassicDefaults
```

Extract document-level classic `.skp` defaults from raw archive bytes.

<a id="mod-cc_skp-create-geometry"></a>

## `cc_skp::create::geometry`

<sub>`crates/cc_skp/src/create/geometry.rs`</sub>

Small geometry/linear-algebra helpers for the writer.
Every formula keeps the exact operation order of the C++ writer: these values are written
straight into the file as f64s, so any reassociation would change output bytes.

**Items:** [`cross3`](#cc_skp-create-geometry-cross3) · [`normalize3`](#cc_skp-create-geometry-normalize3) · [`resolve_matrix3x3`](#cc_skp-create-geometry-resolve_matrix3x3) · [`circle_basis`](#cc_skp-create-geometry-circle_basis) · [`circle_points`](#cc_skp-create-geometry-circle_points) · [`arc_points`](#cc_skp-create-geometry-arc_points) · [`uv_matrix_for_face`](#cc_skp-create-geometry-uv_matrix_for_face) · [`polygon_span`](#cc_skp-create-geometry-polygon_span) · [`plane_tolerance`](#cc_skp-create-geometry-plane_tolerance) · [`Plane`](#cc_skp-create-geometry-plane) · [`newell_plane`](#cc_skp-create-geometry-newell_plane) · [`plane_from_polygon`](#cc_skp-create-geometry-plane_from_polygon) · [`wound_opposite`](#cc_skp-create-geometry-wound_opposite) · [`is_coplanar`](#cc_skp-create-geometry-is_coplanar)

<a id="cc_skp-create-geometry-cross3"></a>

### fn `cross3`

```rust
pub(crate) fn cross3(a: Point3, b: Point3) -> Point3
```

<a id="cc_skp-create-geometry-normalize3"></a>

### fn `normalize3`

```rust
pub(crate) fn normalize3(v: Point3) -> Result<Point3, SkpWriteError>
```

<a id="cc_skp-create-geometry-resolve_matrix3x3"></a>

### fn `resolve_matrix3x3`

```rust
pub(crate) fn resolve_matrix3x3(matrix3x3: Option<Matrix3x3>, rotation: Option<Rotation>) -> Result<Option<Matrix3x3>, SkpWriteError>
```

`matrix3x3` and `rotation` are two spellings of the same transform field, so at most one may
be given (neither means identity).

<a id="cc_skp-create-geometry-circle_basis"></a>

### fn `circle_basis`

```rust
pub(crate) fn circle_basis(normal: Point3) -> Result<(Point3, Point3), SkpWriteError>
```

An arbitrary orthonormal in-plane basis (U, W) for a circle/arc plane: Gram-Schmidt whichever
of world +Z/+X is less parallel to `normal`, then W = normal x U.

<a id="cc_skp-create-geometry-circle_points"></a>

### fn `circle_points`

```rust
pub(crate) fn circle_points(center: Point3, radius: f64, num_segments: u32, u: Point3, w: Point3) -> Vec<Point3>
```

<a id="cc_skp-create-geometry-arc_points"></a>

### fn `arc_points`

```rust
pub(crate) fn arc_points(center: Point3, radius: f64, num_segments: u32, (u, w): (Point3, Point3), start_angle: f64, end_angle: f64) -> Vec<Point3>
```

The `num_segments + 1` points (both endpoints included) of a partial arc.

<a id="cc_skp-create-geometry-uv_matrix_for_face"></a>

### fn `uv_matrix_for_face`

```rust
pub(crate) fn uv_matrix_for_face(pairs: &[UvPoint], normal: Point3) -> Result<Matrix3x3, SkpWriteError>
```

Fit the 3x3 UV-to-world affine matrix real SketchUp stores for a positioned texture, from
exactly 3 (world point, (u, v)) correspondences, in the face's own UV basis.

<a id="cc_skp-create-geometry-polygon_span"></a>

### fn `polygon_span`

```rust
pub(crate) fn polygon_span(points: &[Point3]) -> f64
```

The largest axis-aligned extent of `points`.

<a id="cc_skp-create-geometry-plane_tolerance"></a>

### fn `plane_tolerance`

```rust
pub(crate) fn plane_tolerance(points: &[Point3]) -> f64
```

The coplanarity tolerance for a polygon: scales with the face's own size.

<a id="cc_skp-create-geometry-plane"></a>

### struct `Plane`

```rust
pub(crate) struct Plane
```

A plane `nx*x + ny*y + nz*z = d` with a unit normal.

**Traits:** `Clone`, `Copy`, `Debug`

**Fields**

- `nx: f64`
- `ny: f64`
- `nz: f64`
- `d: f64`

**Methods**

- `pub fn normal(&self) -> Point3`
- `pub fn distance(&self, p: Point3) -> f64`

<a id="cc_skp-create-geometry-newell_plane"></a>

### fn `newell_plane`

```rust
pub(crate) fn newell_plane(points: &[Point3]) -> Result<Plane, SkpWriteError>
```

Newell's method: sums a cross-product-like term over every edge rather than reading the
normal off the first 3 points - correct for concave polygons too, as long as the polygon is
planar and simple.

<a id="cc_skp-create-geometry-plane_from_polygon"></a>

### fn `plane_from_polygon`

```rust
pub(crate) fn plane_from_polygon(points: &[Point3]) -> Result<Plane, SkpWriteError>
```

The polygon's plane; every point must actually lie on it.

<a id="cc_skp-create-geometry-wound_opposite"></a>

### fn `wound_opposite`

```rust
pub(crate) fn wound_opposite(hole: &[Point3], normal: Point3) -> Cow<'_, [Point3]>
```

`hole` in the order SketchUp saves it: reversed when its Newell normal points the same way as
`normal`, the outer boundary's.

<a id="cc_skp-create-geometry-is_coplanar"></a>

### fn `is_coplanar`

```rust
pub(crate) fn is_coplanar(points: &[Point3]) -> Result<bool, SkpWriteError>
```

Same fit/tolerance as `plane_from_polygon`, but answers instead of failing on a non-planar
polygon (still fails on a degenerate one).

<a id="mod-cc_skp-create_vff"></a>

## `cc_skp::create_vff`

<sub>`crates/cc_skp/src/create_vff/mod.rs`</sub>

Native VFF (SketchUp 2021+) `.skp` writer.
The empty VFF document (69-byte file header, `meta/meta.dat`,
`material.xml`, `style.xml`, OpenSKP's own minimal placeholder PNG,
`model.dat`'s top-level TLV sections, and the deterministic ZIP archive) is
constructed in code field by field - no bundled `.skp`, rendered SketchUp
thumbnail, or byte blob is shipped or read at run time.
```rust
use cc_skp::create::FaceOptions;
use cc_skp::create_vff::{create_vff, VffCreateOptions};
let mut builder = create_vff(VffCreateOptions::default())?;
let red = builder.add_material("Red", &[255, 0, 0], None, &[])?;
builder.add_face(
    &[[0.0, 0.0, 0.0], [100.0, 0.0, 0.0], [100.0, 100.0, 0.0], [0.0, 100.0, 0.0]],
    &FaceOptions {
        material: Some(red),
        ..Default::default()
    },
)?;
builder.save("model.skp")?;
```

**Re-exports**

- `pub use blank::{BlankDocumentVff, build_blank_vff}`
- `pub use builder::{ ComponentDefinitionBuilder, CurveHandle, DefinitionHandle, NestedGroupBuilder, VffArcOptions, VffBuilder, VffCameraOptions, VffCircleOptions, VffComponentDefinitionBuilder, VffCreateOptions, VffCurveOptions, VffDimensionOptions, VffSceneOptions, VffSectionPlaneOptions, VffTemplate, VffTextureOptions, create_vff, create_vff_with_template, }`

**Items:** [`compute_integrity_word`](#cc_skp-create_vff-compute_integrity_word) · [`read_stored_integrity_word`](#cc_skp-create_vff-read_stored_integrity_word) · [`check_integrity`](#cc_skp-create_vff-check_integrity)

<a id="cc_skp-create_vff-compute_integrity_word"></a>

### fn `compute_integrity_word`

```rust
pub fn compute_integrity_word(data: &[u8]) -> Result<u32, SkpWriteError>
```

The 32-bit integrity word implied by the embedded ZIP archive in `data`.

<a id="cc_skp-create_vff-read_stored_integrity_word"></a>

### fn `read_stored_integrity_word`

```rust
pub fn read_stored_integrity_word(data: &[u8]) -> Result<u32, SkpWriteError>
```

The integrity word stored in `data`'s 13-byte VFF header block.

<a id="cc_skp-create_vff-check_integrity"></a>

### fn `check_integrity`

```rust
pub fn check_integrity(data: &[u8]) -> Result<bool, SkpWriteError>
```

Whether `data`'s stored header word matches the archive it describes.

<a id="mod-cc_skp-create_vff-archive"></a>

## `cc_skp::create_vff::archive`

<sub>`crates/cc_skp/src/create_vff/archive.rs`</sub>

The VFF container: the embedded ZIP archive and its header integrity word.
A SketchUp file starts with two UTF-16 header string records, then 13 bytes
whose last four are an integrity word, then the ZIP archive. SketchUp 2025
writes every entry as a local header with a 20-byte ZIP64
extended-information extra field (two zero u64s), DEFLATE for `.dat`/`.xml`
(ZIP flag `0x0006`) and stored DEFLATE for images (flag `0x0000`), no data
descriptor, a DOS date of `0x0020`, and a UTF-8 name. The central directory
repeats the fields without the extra field; XML entries carried with flags
`0x0006` have internal attributes 1.
The integrity word follows the SketchUp 2025/2026 rule: for the `n` archive
entries in archive order, take each entry's CRC-32, subtract 42 from the
odd-indexed ones, replace the value in the slot of `meta/meta.dat` with a
constant derived from `ceil(n/2)` and the last four bytes of `meta.dat`,
lay the values out evens-first, and CRC-32 the `meta.dat` bytes before its
last four followed by that table.

**Items:** [`ZIP_LOCAL`](#cc_skp-create_vff-archive-zip_local) · [`ZipEntry`](#cc_skp-create_vff-archive-zipentry) · [`decompress_entry`](#cc_skp-create_vff-archive-decompress_entry) · [`read_zip`](#cc_skp-create_vff-archive-read_zip) · [`build_zip`](#cc_skp-create_vff-archive-build_zip) · [`integrity_word`](#cc_skp-create_vff-archive-integrity_word) · [`header_offset`](#cc_skp-create_vff-archive-header_offset) · [`stored_integrity_word`](#cc_skp-create_vff-archive-stored_integrity_word) · [`verify_integrity`](#cc_skp-create_vff-archive-verify_integrity) · [`build_skp`](#cc_skp-create_vff-archive-build_skp)

<a id="cc_skp-create_vff-archive-zip_local"></a>

### const `ZIP_LOCAL`

```rust
pub const ZIP_LOCAL: &[u8; 4]
```

<a id="cc_skp-create_vff-archive-zipentry"></a>

### struct `ZipEntry`

```rust
pub struct ZipEntry
```

One archive member: name, uncompressed bytes and its ZIP flags.

**Traits:** `Clone`, `Debug`, `PartialEq`

**Fields**

- `name: String`
- `data: Vec<u8>`
- `flag: u16`
- `internal_attr: u16`

  `1` for an `.xml` entry carried with flags `0x0006`, else `0`.


**Methods**

- `pub fn new(name: impl Into<String>, data: impl Into<Vec<u8>>, flag: u16) -> Self`

  A new entry whose internal attribute follows the XML rule.

- `pub fn level(&self) -> u32`

  zlib level matching the flag word SketchUp uses.


<a id="cc_skp-create_vff-archive-decompress_entry"></a>

### fn `decompress_entry`

```rust
pub fn decompress_entry(raw: &[u8], method: u16, limit: usize) -> Result<Vec<u8>, String>
```

Decompress one entry payload.

<a id="cc_skp-create_vff-archive-read_zip"></a>

### fn `read_zip`

```rust
pub fn read_zip(data: &[u8], offset: usize) -> Result<Vec<ZipEntry>, String>
```

Read the local-header chain of the archive starting at `offset`.

<a id="cc_skp-create_vff-archive-build_zip"></a>

### fn `build_zip`

```rust
pub fn build_zip(entries: &[ZipEntry]) -> Vec<u8>
```

Encode `entries` in the layout SketchUp 2025 writes.

<a id="cc_skp-create_vff-archive-integrity_word"></a>

### fn `integrity_word`

```rust
pub fn integrity_word(entries: &[ZipEntry]) -> Result<u32, String>
```

The u32 integrity word for `entries`, in archive order.

<a id="cc_skp-create_vff-archive-header_offset"></a>

### fn `header_offset`

```rust
pub fn header_offset(data: &[u8]) -> Option<usize>
```

Offset of the VFF trailer header (just before the ZIP archive).

<a id="cc_skp-create_vff-archive-stored_integrity_word"></a>

### fn `stored_integrity_word`

```rust
pub fn stored_integrity_word(data: &[u8]) -> Result<u32, String>
```

The integrity word currently stored in the 13-byte VFF header block.

<a id="cc_skp-create_vff-archive-verify_integrity"></a>

### fn `verify_integrity`

```rust
pub fn verify_integrity(data: &[u8]) -> Result<bool, String>
```

Whether the stored header word matches the archive it describes.

<a id="cc_skp-create_vff-archive-build_skp"></a>

### fn `build_skp`

```rust
pub fn build_skp(header: &[u8], entries: &[ZipEntry]) -> Result<Vec<u8>, String>
```

Assemble a complete VFF file: `header` (through the revision) + ZIP.

<a id="mod-cc_skp-create_vff-blank"></a>

## `cc_skp::create_vff::blank`

<sub>`crates/cc_skp/src/create_vff/blank.rs`</sub>

Construct an empty VFF-format (SketchUp 2021+) `.skp` document in code.
Every component of the empty VFF container - the 69-byte file header,
`meta/meta.dat`, `materials/Layer_Layer0/material.xml`, the saved and
working `style.xml` entries, OpenSKP's own minimal placeholder thumbnail
PNG, `model.dat`'s top-level TLV sections, and the deterministic ZIP
archive - is written field by field through named builder methods, named
TLV tag constants and named setting tables. No bundled binary file,
rendered SketchUp thumbnail, raw XML template string, or hex/base64 blob is
read or embedded.

**Items:** [`Point3`](#cc_skp-create_vff-blank-point3) · [`Rgba`](#cc_skp-create_vff-blank-rgba) · [`DEFAULT_VERSION_STRING`](#cc_skp-create_vff-blank-default_version_string) · [`DEFAULT_MODEL_REVISION`](#cc_skp-create_vff-blank-default_model_revision) · [`DEFAULT_LAYER_NAME`](#cc_skp-create_vff-blank-default_layer_name) · [`DEFAULT_LAYER_PID`](#cc_skp-create_vff-blank-default_layer_pid) · [`DEFAULT_LAYER_MATERIAL_PID`](#cc_skp-create_vff-blank-default_layer_material_pid) · [`DEFAULT_NEW_LAYER_COLOR_RGB`](#cc_skp-create_vff-blank-default_new_layer_color_rgb) · [`DEFAULT_FONT_NAME`](#cc_skp-create_vff-blank-default_font_name) · [`DEFAULT_FONT_PID`](#cc_skp-create_vff-blank-default_font_pid) · [`DEFAULT_STYLE_NAME`](#cc_skp-create_vff-blank-default_style_name) · [`DEFAULT_STYLE_PID`](#cc_skp-create_vff-blank-default_style_pid) · [`INITIAL_NEXT_PERSISTENT_ID`](#cc_skp-create_vff-blank-initial_next_persistent_id) · [`MODEL_DAT_ENTRY`](#cc_skp-create_vff-blank-model_dat_entry) · [`DEFAULT_CAMERA_EYE`](#cc_skp-create_vff-blank-default_camera_eye) · [`DEFAULT_CAMERA_TARGET`](#cc_skp-create_vff-blank-default_camera_target) · [`DEFAULT_CAMERA_UP`](#cc_skp-create_vff-blank-default_camera_up) · [`DEFAULT_CAMERA_PERSPECTIVE`](#cc_skp-create_vff-blank-default_camera_perspective) · [`DEFAULT_CAMERA_FOV`](#cc_skp-create_vff-blank-default_camera_fov) · [`DEFAULT_CAMERA_ORTHO_HEIGHT`](#cc_skp-create_vff-blank-default_camera_ortho_height) · [`T_META`](#cc_skp-create_vff-blank-t_meta) · [`T_META_GUID`](#cc_skp-create_vff-blank-t_meta_guid) · [`T_META_MODEL_THUMBNAIL`](#cc_skp-create_vff-blank-t_meta_model_thumbnail) · [`T_META_PREVIEW_THUMBNAIL`](#cc_skp-create_vff-blank-t_meta_preview_thumbnail) · [`T_META_HAS_THUMBNAIL`](#cc_skp-create_vff-blank-t_meta_has_thumbnail) · [`T_META_MODEL_NAME`](#cc_skp-create_vff-blank-t_meta_model_name) · [`T_META_MODEL_DESC`](#cc_skp-create_vff-blank-t_meta_model_desc) · [`T_META_AUTHOR`](#cc_skp-create_vff-blank-t_meta_author) · [`T_META_UNITS`](#cc_skp-create_vff-blank-t_meta_units) · [`T_META_SOURCE`](#cc_skp-create_vff-blank-t_meta_source) · [`T_META_SAVED_PATH`](#cc_skp-create_vff-blank-t_meta_saved_path) · [`T_META_SHOW_UNITS`](#cc_skp-create_vff-blank-t_meta_show_units) · [`T_META_GEOREFERENCED`](#cc_skp-create_vff-blank-t_meta_georeferenced) · [`T_META_DYNAMIC_FLAG`](#cc_skp-create_vff-blank-t_meta_dynamic_flag) · [`T_META_CONTAINER_VER`](#cc_skp-create_vff-blank-t_meta_container_ver) · [`T_META_MODEL_REVISION`](#cc_skp-create_vff-blank-t_meta_model_revision) · [`T_META_APP_VERSION`](#cc_skp-create_vff-blank-t_meta_app_version) · [`T_META_RELEASE_YEAR`](#cc_skp-create_vff-blank-t_meta_release_year) · [`T_META_RELEASE_CHANNEL`](#cc_skp-create_vff-blank-t_meta_release_channel) · [`T_META_HISTORY`](#cc_skp-create_vff-blank-t_meta_history) · [`T_META_CLASSIFIED`](#cc_skp-create_vff-blank-t_meta_classified) · [`T_META_HISTORY_INNER`](#cc_skp-create_vff-blank-t_meta_history_inner) · [`T_META_HISTORY_ENTRY`](#cc_skp-create_vff-blank-t_meta_history_entry) · [`T_META_HISTORY_ITEM`](#cc_skp-create_vff-blank-t_meta_history_item) · [`T_META_HISTORY_APP`](#cc_skp-create_vff-blank-t_meta_history_app) · [`T_META_HISTORY_TIME`](#cc_skp-create_vff-blank-t_meta_history_time) · [`T_META_HISTORY_TOKEN`](#cc_skp-create_vff-blank-t_meta_history_token) · [`T_META_FILE_REF`](#cc_skp-create_vff-blank-t_meta_file_ref) · [`T_META_FILE_FORMAT`](#cc_skp-create_vff-blank-t_meta_file_format) · [`T_META_FILE_PATH`](#cc_skp-create_vff-blank-t_meta_file_path) · [`T_DOC_ZERO_WORD`](#cc_skp-create_vff-blank-t_doc_zero_word) · [`T_DOCUMENT`](#cc_skp-create_vff-blank-t_document) · [`T_NEXT_ID`](#cc_skp-create_vff-blank-t_next_id) · [`T_ENTITIES`](#cc_skp-create_vff-blank-t_entities) · [`T_MATERIALS`](#cc_skp-create_vff-blank-t_materials) · [`T_LAYERS`](#cc_skp-create_vff-blank-t_layers) · [`T_DEFINITIONS`](#cc_skp-create_vff-blank-t_definitions) · [`T_CAMERA_MODEL`](#cc_skp-create_vff-blank-t_camera_model) · [`T_RENDERING`](#cc_skp-create_vff-blank-t_rendering) · [`T_AXES`](#cc_skp-create_vff-blank-t_axes) · [`T_FONTS`](#cc_skp-create_vff-blank-t_fonts) · [`T_TEXT_STYLE`](#cc_skp-create_vff-blank-t_text_style) · [`T_DIMENSION_STYLE`](#cc_skp-create_vff-blank-t_dimension_style) · [`T_OPTIONS_MODEL`](#cc_skp-create_vff-blank-t_options_model) · [`T_PREVIEW_DIB`](#cc_skp-create_vff-blank-t_preview_dib) · [`T_CLASSIFICATIONS`](#cc_skp-create_vff-blank-t_classifications) · [`T_SHADOWS`](#cc_skp-create_vff-blank-t_shadows) · [`T_WATERMARKS`](#cc_skp-create_vff-blank-t_watermarks) · [`T_STYLES`](#cc_skp-create_vff-blank-t_styles) · [`T_PAGES_MODEL`](#cc_skp-create_vff-blank-t_pages_model) · [`T_LINE_STYLES`](#cc_skp-create_vff-blank-t_line_styles) · [`T_MODEL_PROPS`](#cc_skp-create_vff-blank-t_model_props) · [`T_META_PATH`](#cc_skp-create_vff-blank-t_meta_path) · [`T_MODEL_FLAG_BYTE`](#cc_skp-create_vff-blank-t_model_flag_byte) · [`T_MODEL_FEATURE_MASK`](#cc_skp-create_vff-blank-t_model_feature_mask) · [`T_MODEL_BEHAVIOUR`](#cc_skp-create_vff-blank-t_model_behaviour) · [`T_MODEL_TRAILER`](#cc_skp-create_vff-blank-t_model_trailer) · [`T_OVERLAYS`](#cc_skp-create_vff-blank-t_overlays) · [`T_NEXT_ID_WRAP`](#cc_skp-create_vff-blank-t_next_id_wrap) · [`T_NEXT_ID_VAL`](#cc_skp-create_vff-blank-t_next_id_val) · [`T_ENTITY_BASE`](#cc_skp-create_vff-blank-t_entity_base) · [`T_ENTITY_ID`](#cc_skp-create_vff-blank-t_entity_id) · [`T_DRAWING`](#cc_skp-create_vff-blank-t_drawing) · [`T_FLAGS`](#cc_skp-create_vff-blank-t_flags) · [`T_DEFINITION_CONTAINER`](#cc_skp-create_vff-blank-t_definition_container) · [`T_RELATIONSHIPS`](#cc_skp-create_vff-blank-t_relationships) · [`T_EMPTY`](#cc_skp-create_vff-blank-t_empty) · [`T_FLAGS_CONTAINER`](#cc_skp-create_vff-blank-t_flags_container) · [`T_DEFINITION_SECTION`](#cc_skp-create_vff-blank-t_definition_section) · [`T_DEFINITION_LIST`](#cc_skp-create_vff-blank-t_definition_list) · [`T_DEFINITION_BEHAVIOUR`](#cc_skp-create_vff-blank-t_definition_behaviour) · [`T_BEHAVIOUR_SNAP_TO`](#cc_skp-create_vff-blank-t_behaviour_snap_to) · [`T_BEHAVIOUR_NO_SCALE`](#cc_skp-create_vff-blank-t_behaviour_no_scale) · [`T_BEHAVIOUR_CUTS_OPENING`](#cc_skp-create_vff-blank-t_behaviour_cuts_opening) · [`T_BEHAVIOUR_IS_2D`](#cc_skp-create_vff-blank-t_behaviour_is_2d) · [`T_DEFINITION_ALWAYS_FACE_CAMERA`](#cc_skp-create_vff-blank-t_definition_always_face_camera) · [`T_DEFINITION_SHADOWS_FACE_SUN`](#cc_skp-create_vff-blank-t_definition_shadows_face_sun) · [`T_SCHEMA_MGR`](#cc_skp-create_vff-blank-t_schema_mgr) · [`T_SCHEMA_LIST`](#cc_skp-create_vff-blank-t_schema_list) · [`T_SCHEMA_FLAGS`](#cc_skp-create_vff-blank-t_schema_flags) · [`T_MATERIAL_SECTION`](#cc_skp-create_vff-blank-t_material_section) · [`T_MATERIAL_LIST`](#cc_skp-create_vff-blank-t_material_list) · [`T_MATERIAL`](#cc_skp-create_vff-blank-t_material) · [`T_MATERIAL_OWNER`](#cc_skp-create_vff-blank-t_material_owner) · [`T_MATERIAL_EMPTY`](#cc_skp-create_vff-blank-t_material_empty) · [`T_MATERIAL_NAME`](#cc_skp-create_vff-blank-t_material_name) · [`T_LAYER_SECTION`](#cc_skp-create_vff-blank-t_layer_section) · [`T_LAYER_LIST`](#cc_skp-create_vff-blank-t_layer_list) · [`T_LAYER_ACTIVE`](#cc_skp-create_vff-blank-t_layer_active) · [`T_LAYER_FOLDERS`](#cc_skp-create_vff-blank-t_layer_folders) · [`T_LAYER`](#cc_skp-create_vff-blank-t_layer) · [`T_LAYER_NAME`](#cc_skp-create_vff-blank-t_layer_name) · [`T_LAYER_HIDDEN`](#cc_skp-create_vff-blank-t_layer_hidden) · [`T_LAYER_MATERIAL`](#cc_skp-create_vff-blank-t_layer_material) · [`T_LAYER_TAIL`](#cc_skp-create_vff-blank-t_layer_tail) · [`T_LAYER_FOLDER_ROOT`](#cc_skp-create_vff-blank-t_layer_folder_root) · [`T_LAYER_FOLDER_NAME`](#cc_skp-create_vff-blank-t_layer_folder_name) · [`T_LAYER_FOLDER_VIS`](#cc_skp-create_vff-blank-t_layer_folder_vis) · [`T_LAYER_FOLDER_SUBS`](#cc_skp-create_vff-blank-t_layer_folder_subs) · [`T_LAYER_FOLDER_ITEMS`](#cc_skp-create_vff-blank-t_layer_folder_items) · [`T_LAYER_FOLDER_TAIL`](#cc_skp-create_vff-blank-t_layer_folder_tail) · [`T_ATTR_EMPTY`](#cc_skp-create_vff-blank-t_attr_empty) · [`T_ATTR_LIST`](#cc_skp-create_vff-blank-t_attr_list) · [`T_ATTR_SET`](#cc_skp-create_vff-blank-t_attr_set) · [`T_ATTR_DICT`](#cc_skp-create_vff-blank-t_attr_dict) · [`T_ATTR_NAME`](#cc_skp-create_vff-blank-t_attr_name) · [`T_ATTR_ENTRIES`](#cc_skp-create_vff-blank-t_attr_entries) · [`T_ATTR_KEY`](#cc_skp-create_vff-blank-t_attr_key) · [`T_ATTR_TRAILER`](#cc_skp-create_vff-blank-t_attr_trailer) · [`T_VALUE`](#cc_skp-create_vff-blank-t_value) · [`T_VALUE_INT`](#cc_skp-create_vff-blank-t_value_int) · [`T_VALUE_DOUBLE`](#cc_skp-create_vff-blank-t_value_double) · [`T_VALUE_BOOL`](#cc_skp-create_vff-blank-t_value_bool) · [`T_VALUE_STRING`](#cc_skp-create_vff-blank-t_value_string) · [`T_OPTIONS_MGR`](#cc_skp-create_vff-blank-t_options_mgr) · [`T_OPTIONS_PROVIDERS`](#cc_skp-create_vff-blank-t_options_providers) · [`T_OPTIONS_PROVIDER`](#cc_skp-create_vff-blank-t_options_provider) · [`T_OPTIONS_PROV_NAME`](#cc_skp-create_vff-blank-t_options_prov_name) · [`T_OPTIONS_PROV_ENTRIES`](#cc_skp-create_vff-blank-t_options_prov_entries) · [`T_OPTIONS_KEY`](#cc_skp-create_vff-blank-t_options_key) · [`T_CAMERA`](#cc_skp-create_vff-blank-t_camera) · [`T_CAMERA_EYE`](#cc_skp-create_vff-blank-t_camera_eye) · [`T_CAMERA_TARGET`](#cc_skp-create_vff-blank-t_camera_target) · [`T_CAMERA_UP`](#cc_skp-create_vff-blank-t_camera_up) · [`T_CAMERA_CLIP_NEAR`](#cc_skp-create_vff-blank-t_camera_clip_near) · [`T_CAMERA_CLIP_FAR`](#cc_skp-create_vff-blank-t_camera_clip_far) · [`T_CAMERA_PERSPECTIVE`](#cc_skp-create_vff-blank-t_camera_perspective) · [`T_CAMERA_HEIGHT`](#cc_skp-create_vff-blank-t_camera_height) · [`T_CAMERA_FOV`](#cc_skp-create_vff-blank-t_camera_fov) · [`T_CAMERA_ASPECT_RATIO`](#cc_skp-create_vff-blank-t_camera_aspect_ratio) · [`T_CAMERA_FOV_IS_HEIGHT`](#cc_skp-create_vff-blank-t_camera_fov_is_height) · [`T_CAMERA_WINDOW_FLAG`](#cc_skp-create_vff-blank-t_camera_window_flag) · [`T_CAMERA_DESCRIPTION`](#cc_skp-create_vff-blank-t_camera_description) · [`T_CAMERA_IMAGE_WIDTH`](#cc_skp-create_vff-blank-t_camera_image_width) · [`T_CAMERA_IS_2D`](#cc_skp-create_vff-blank-t_camera_is_2d) · [`T_CAMERA_SCALE_2D`](#cc_skp-create_vff-blank-t_camera_scale_2d) · [`T_CAMERA_CENTER_2D_X`](#cc_skp-create_vff-blank-t_camera_center_2d_x) · [`T_CAMERA_CENTER_2D_Y`](#cc_skp-create_vff-blank-t_camera_center_2d_y) · [`T_CAMERA_TAIL_FLAG`](#cc_skp-create_vff-blank-t_camera_tail_flag) · [`T_RO_CONTAINER`](#cc_skp-create_vff-blank-t_ro_container) · [`T_RO_RENDER_MODE`](#cc_skp-create_vff-blank-t_ro_render_mode) · [`T_RO_MODEL_TRANSPARENCY`](#cc_skp-create_vff-blank-t_ro_model_transparency) · [`T_RO_MATERIAL_TRANSPARENCY`](#cc_skp-create_vff-blank-t_ro_material_transparency) · [`T_RO_TEXTURE`](#cc_skp-create_vff-blank-t_ro_texture) · [`T_RO_EDGE_DISPLAY_MODE`](#cc_skp-create_vff-blank-t_ro_edge_display_mode) · [`T_RO_EDGE_TYPE`](#cc_skp-create_vff-blank-t_ro_edge_type) · [`T_RO_DISPLAY_SKETCH_AXES`](#cc_skp-create_vff-blank-t_ro_display_sketch_axes) · [`T_RO_DISPLAY_TEXT`](#cc_skp-create_vff-blank-t_ro_display_text) · [`T_RO_DISPLAY_DIMS`](#cc_skp-create_vff-blank-t_ro_display_dims) · [`T_RO_HIDE_CONSTRUCTION`](#cc_skp-create_vff-blank-t_ro_hide_construction) · [`T_RO_DISPLAY_COLOR_BY_LAYER`](#cc_skp-create_vff-blank-t_ro_display_color_by_layer) · [`T_RO_EDGE_COLOR_MODE`](#cc_skp-create_vff-blank-t_ro_edge_color_mode) · [`T_RO_DISPLAY_INSTANCE_AXES`](#cc_skp-create_vff-blank-t_ro_display_instance_axes) · [`T_RO_JITTER_EDGES`](#cc_skp-create_vff-blank-t_ro_jitter_edges) · [`T_RO_EDGE_HALO_FLAG`](#cc_skp-create_vff-blank-t_ro_edge_halo_flag) · [`T_RO_EXTEND_LINES`](#cc_skp-create_vff-blank-t_ro_extend_lines) · [`T_RO_LINE_EXTENSION`](#cc_skp-create_vff-blank-t_ro_line_extension) · [`T_RO_DRAW_SILHOUETTES`](#cc_skp-create_vff-blank-t_ro_draw_silhouettes) · [`T_RO_SILHOUETTE_WIDTH`](#cc_skp-create_vff-blank-t_ro_silhouette_width) · [`T_RO_DRAW_DEPTH_QUE`](#cc_skp-create_vff-blank-t_ro_draw_depth_que) · [`T_RO_DEPTH_QUE_WIDTH`](#cc_skp-create_vff-blank-t_ro_depth_que_width) · [`T_RO_DRAW_LINE_ENDS`](#cc_skp-create_vff-blank-t_ro_draw_line_ends) · [`T_RO_LINE_END_WIDTH`](#cc_skp-create_vff-blank-t_ro_line_end_width) · [`T_RO_DRAW_PROFILES_ONLY`](#cc_skp-create_vff-blank-t_ro_draw_profiles_only) · [`T_RO_DRAW_BACK_EDGES`](#cc_skp-create_vff-blank-t_ro_draw_back_edges) · [`T_RO_BACKGROUND_COLOR`](#cc_skp-create_vff-blank-t_ro_background_color) · [`T_RO_FOREGROUND_COLOR`](#cc_skp-create_vff-blank-t_ro_foreground_color) · [`T_RO_HIGHLIGHT_COLOR`](#cc_skp-create_vff-blank-t_ro_highlight_color) · [`T_RO_LOCKED_COLOR`](#cc_skp-create_vff-blank-t_ro_locked_color) · [`T_RO_CONSTRUCTION_COLOR`](#cc_skp-create_vff-blank-t_ro_construction_color) · [`T_RO_FACE_FRONT_COLOR`](#cc_skp-create_vff-blank-t_ro_face_front_color) · [`T_RO_FACE_BACK_COLOR`](#cc_skp-create_vff-blank-t_ro_face_back_color) · [`T_RO_DISPLAY_WATERMARKS`](#cc_skp-create_vff-blank-t_ro_display_watermarks) · [`T_RO_DISPLAY_FOG`](#cc_skp-create_vff-blank-t_ro_display_fog) · [`T_RO_FOG_COLOR`](#cc_skp-create_vff-blank-t_ro_fog_color) · [`T_RO_FOG_USE_BK_COLOR`](#cc_skp-create_vff-blank-t_ro_fog_use_bk_color) · [`T_RO_FOG_START_DIST`](#cc_skp-create_vff-blank-t_ro_fog_start_dist) · [`T_RO_FOG_END_DIST`](#cc_skp-create_vff-blank-t_ro_fog_end_dist) · [`T_RO_STROKE_MODE`](#cc_skp-create_vff-blank-t_ro_stroke_mode) · [`T_RO_SKY_COLOR`](#cc_skp-create_vff-blank-t_ro_sky_color) · [`T_RO_HORIZON_COLOR`](#cc_skp-create_vff-blank-t_ro_horizon_color) · [`T_RO_GROUND_COLOR`](#cc_skp-create_vff-blank-t_ro_ground_color) · [`T_RO_DRAW_HORIZON`](#cc_skp-create_vff-blank-t_ro_draw_horizon) · [`T_RO_DRAW_GROUND`](#cc_skp-create_vff-blank-t_ro_draw_ground) · [`T_RO_DRAW_UNDERGROUND`](#cc_skp-create_vff-blank-t_ro_draw_underground) · [`T_RO_GROUND_TRANSPARENCY`](#cc_skp-create_vff-blank-t_ro_ground_transparency) · [`T_RO_INACTIVE_FADE`](#cc_skp-create_vff-blank-t_ro_inactive_fade) · [`T_RO_INSTANCE_FADE`](#cc_skp-create_vff-blank-t_ro_instance_fade) · [`T_RO_INACTIVE_HIDDEN`](#cc_skp-create_vff-blank-t_ro_inactive_hidden) · [`T_RO_INSTANCE_HIDDEN`](#cc_skp-create_vff-blank-t_ro_instance_hidden) · [`T_RO_SECTION_ACTIVE_COLOR`](#cc_skp-create_vff-blank-t_ro_section_active_color) · [`T_RO_SECTION_INACTIVE_COLOR`](#cc_skp-create_vff-blank-t_ro_section_inactive_color) · [`T_RO_SECTION_DEFAULT_CUT_COLOR`](#cc_skp-create_vff-blank-t_ro_section_default_cut_color) · [`T_RO_SECTION_DEFAULT_FILL_COLOR`](#cc_skp-create_vff-blank-t_ro_section_default_fill_color) · [`T_RO_SECTION_CUT_WIDTH`](#cc_skp-create_vff-blank-t_ro_section_cut_width) · [`T_RO_SECTION_DISPLAY_MODE`](#cc_skp-create_vff-blank-t_ro_section_display_mode) · [`T_RO_SECTION_CUT_FILLED`](#cc_skp-create_vff-blank-t_ro_section_cut_filled) · [`T_RO_TRANSPARENCY_SORT`](#cc_skp-create_vff-blank-t_ro_transparency_sort) · [`T_RO_TRANSPARENCY_FACTOR`](#cc_skp-create_vff-blank-t_ro_transparency_factor) · [`T_RO_SECTION_CUT_DRAW_EDGES`](#cc_skp-create_vff-blank-t_ro_section_cut_draw_edges) · [`T_RO_CREASE_ANGLE_RAD`](#cc_skp-create_vff-blank-t_ro_crease_angle_rad) · [`T_RO_SHOW_VIEW_NAME`](#cc_skp-create_vff-blank-t_ro_show_view_name) · [`T_RO_MATCH_PHOTO_BG_ENABLE`](#cc_skp-create_vff-blank-t_ro_match_photo_bg_enable) · [`T_RO_MATCH_PHOTO_BG_OPACITY`](#cc_skp-create_vff-blank-t_ro_match_photo_bg_opacity) · [`T_RO_MATCH_PHOTO_FG_ENABLE`](#cc_skp-create_vff-blank-t_ro_match_photo_fg_enable) · [`T_RO_MATCH_PHOTO_FG_OPACITY`](#cc_skp-create_vff-blank-t_ro_match_photo_fg_opacity) · [`T_RO_DRAW_HIDDEN_GEOMETRY`](#cc_skp-create_vff-blank-t_ro_draw_hidden_geometry) · [`T_RO_DRAW_HIDDEN_OBJECTS`](#cc_skp-create_vff-blank-t_ro_draw_hidden_objects) · [`T_RO_AO_AUTO_DISTANCE`](#cc_skp-create_vff-blank-t_ro_ao_auto_distance) · [`T_RO_AMBIENT_OCCLUSION`](#cc_skp-create_vff-blank-t_ro_ambient_occlusion) · [`T_RO_AO_DISTANCE`](#cc_skp-create_vff-blank-t_ro_ao_distance) · [`T_RO_AO_INTENSITY`](#cc_skp-create_vff-blank-t_ro_ao_intensity) · [`T_SHADOW_CONTAINER`](#cc_skp-create_vff-blank-t_shadow_container) · [`T_SHADOW_TIME`](#cc_skp-create_vff-blank-t_shadow_time) · [`T_SHADOW_DAYLIGHT_SAVINGS`](#cc_skp-create_vff-blank-t_shadow_daylight_savings) · [`T_SHADOW_CITY`](#cc_skp-create_vff-blank-t_shadow_city) · [`T_SHADOW_COUNTRY`](#cc_skp-create_vff-blank-t_shadow_country) · [`T_SHADOW_LONGITUDE`](#cc_skp-create_vff-blank-t_shadow_longitude) · [`T_SHADOW_LATITUDE`](#cc_skp-create_vff-blank-t_shadow_latitude) · [`T_SHADOW_TZ_OFFSET`](#cc_skp-create_vff-blank-t_shadow_tz_offset) · [`T_SHADOW_NORTH_VEC`](#cc_skp-create_vff-blank-t_shadow_north_vec) · [`T_SHADOW_DISPLAY_SHADOWS`](#cc_skp-create_vff-blank-t_shadow_display_shadows) · [`T_SHADOW_DISPLAY_NORTH`](#cc_skp-create_vff-blank-t_shadow_display_north) · [`T_SHADOW_ON_ALL_FACES`](#cc_skp-create_vff-blank-t_shadow_on_all_faces) · [`T_SHADOW_ON_GROUND`](#cc_skp-create_vff-blank-t_shadow_on_ground) · [`T_SHADOW_EDGES_CAST`](#cc_skp-create_vff-blank-t_shadow_edges_cast) · [`T_SHADOW_LIGHT`](#cc_skp-create_vff-blank-t_shadow_light) · [`T_SHADOW_DARK`](#cc_skp-create_vff-blank-t_shadow_dark) · [`T_SHADOW_SUN_SHADING`](#cc_skp-create_vff-blank-t_shadow_sun_shading) · [`T_AXES_CONTAINER`](#cc_skp-create_vff-blank-t_axes_container) · [`T_AXES_ORIGIN`](#cc_skp-create_vff-blank-t_axes_origin) · [`T_AXES_X`](#cc_skp-create_vff-blank-t_axes_x) · [`T_AXES_Y`](#cc_skp-create_vff-blank-t_axes_y) · [`T_AXES_Z`](#cc_skp-create_vff-blank-t_axes_z) · [`T_LINESTYLE_MGR`](#cc_skp-create_vff-blank-t_linestyle_mgr) · [`T_LINESTYLE_LIST`](#cc_skp-create_vff-blank-t_linestyle_list) · [`T_LINESTYLE`](#cc_skp-create_vff-blank-t_linestyle) · [`T_LINESTYLE_NAME`](#cc_skp-create_vff-blank-t_linestyle_name) · [`T_LINESTYLE_PATTERN`](#cc_skp-create_vff-blank-t_linestyle_pattern) · [`T_LINESTYLE_WIDTH_SCALE`](#cc_skp-create_vff-blank-t_linestyle_width_scale) · [`T_LINESTYLE_LENGTH_SCALE`](#cc_skp-create_vff-blank-t_linestyle_length_scale) · [`T_LINESTYLE_TYPE`](#cc_skp-create_vff-blank-t_linestyle_type) · [`T_LINESTYLE_USER_FLAG`](#cc_skp-create_vff-blank-t_linestyle_user_flag) · [`T_FONT_MGR`](#cc_skp-create_vff-blank-t_font_mgr) · [`T_FONT_LIST`](#cc_skp-create_vff-blank-t_font_list) · [`T_FONT`](#cc_skp-create_vff-blank-t_font) · [`T_FONT_NAME`](#cc_skp-create_vff-blank-t_font_name) · [`T_FONT_ITALIC`](#cc_skp-create_vff-blank-t_font_italic) · [`T_FONT_BOLD`](#cc_skp-create_vff-blank-t_font_bold) · [`T_FONT_POINT_SIZE`](#cc_skp-create_vff-blank-t_font_point_size) · [`T_FONT_USE_WORLD_SIZE`](#cc_skp-create_vff-blank-t_font_use_world_size) · [`T_FONT_WORLD_SIZE`](#cc_skp-create_vff-blank-t_font_world_size) · [`T_TEXT_STYLE_CONTAINER`](#cc_skp-create_vff-blank-t_text_style_container) · [`T_TEXT_STYLE_FONT_A`](#cc_skp-create_vff-blank-t_text_style_font_a) · [`T_TEXT_STYLE_FONT_B`](#cc_skp-create_vff-blank-t_text_style_font_b) · [`T_TEXT_STYLE_ARROW`](#cc_skp-create_vff-blank-t_text_style_arrow) · [`T_TEXT_STYLE_ALIGN`](#cc_skp-create_vff-blank-t_text_style_align) · [`T_TEXT_STYLE_FLAG`](#cc_skp-create_vff-blank-t_text_style_flag) · [`T_TEXT_STYLE_LEADER_TYPE`](#cc_skp-create_vff-blank-t_text_style_leader_type) · [`T_TEXT_STYLE_DISPLAY_LEADER`](#cc_skp-create_vff-blank-t_text_style_display_leader) · [`T_TEXT_STYLE_COLOR`](#cc_skp-create_vff-blank-t_text_style_color) · [`T_TEXT_STYLE_LEADER_COLOR`](#cc_skp-create_vff-blank-t_text_style_leader_color) · [`T_DIM_STYLE_CONTAINER`](#cc_skp-create_vff-blank-t_dim_style_container) · [`T_DIM_STYLE_FONT`](#cc_skp-create_vff-blank-t_dim_style_font) · [`T_DIM_STYLE_HAS_3D`](#cc_skp-create_vff-blank-t_dim_style_has_3d) · [`T_DIM_STYLE_SHOW_UNITS`](#cc_skp-create_vff-blank-t_dim_style_show_units) · [`T_DIM_STYLE_EXT_OFFSET`](#cc_skp-create_vff-blank-t_dim_style_ext_offset) · [`T_DIM_STYLE_EXT_OVERSHOOT`](#cc_skp-create_vff-blank-t_dim_style_ext_overshoot) · [`T_DIM_STYLE_LINE_WEIGHT`](#cc_skp-create_vff-blank-t_dim_style_line_weight) · [`T_DIM_STYLE_ARROW_TYPE`](#cc_skp-create_vff-blank-t_dim_style_arrow_type) · [`T_DIM_STYLE_ARROW_SIZE`](#cc_skp-create_vff-blank-t_dim_style_arrow_size) · [`T_DIM_STYLE_HL_NONASSOC`](#cc_skp-create_vff-blank-t_dim_style_hl_nonassoc) · [`T_DIM_STYLE_HL_COLOR`](#cc_skp-create_vff-blank-t_dim_style_hl_color) · [`T_DIM_STYLE_RADIAL_PREFIX`](#cc_skp-create_vff-blank-t_dim_style_radial_prefix) · [`T_DIM_STYLE_HIDE_OUT_OF_PLANE`](#cc_skp-create_vff-blank-t_dim_style_hide_out_of_plane) · [`T_DIM_STYLE_HIDE_OOP_VAL`](#cc_skp-create_vff-blank-t_dim_style_hide_oop_val) · [`T_DIM_STYLE_HIDE_SMALL`](#cc_skp-create_vff-blank-t_dim_style_hide_small) · [`T_DIM_STYLE_HIDE_SMALL_VAL`](#cc_skp-create_vff-blank-t_dim_style_hide_small_val) · [`T_DIM_STYLE_COLOR`](#cc_skp-create_vff-blank-t_dim_style_color) · [`T_DIM_STYLE_TEXT_COLOR`](#cc_skp-create_vff-blank-t_dim_style_text_color) · [`T_DIM_STYLE_ALIGN_MODE`](#cc_skp-create_vff-blank-t_dim_style_align_mode) · [`T_RELATIONSHIP_GROUP`](#cc_skp-create_vff-blank-t_relationship_group) · [`T_RELATIONSHIP_LIST`](#cc_skp-create_vff-blank-t_relationship_list) · [`T_STYLE_MGR`](#cc_skp-create_vff-blank-t_style_mgr) · [`T_STYLE_LIST`](#cc_skp-create_vff-blank-t_style_list) · [`T_STYLE_SELECTED`](#cc_skp-create_vff-blank-t_style_selected) · [`T_STYLE_WORKING`](#cc_skp-create_vff-blank-t_style_working) · [`T_STYLE_CHANGED`](#cc_skp-create_vff-blank-t_style_changed) · [`T_STYLE`](#cc_skp-create_vff-blank-t_style) · [`T_STYLE_GUID`](#cc_skp-create_vff-blank-t_style_guid) · [`T_STYLE_PATH`](#cc_skp-create_vff-blank-t_style_path) · [`T_STYLE_NAME`](#cc_skp-create_vff-blank-t_style_name) · [`T_STYLE_DESC`](#cc_skp-create_vff-blank-t_style_desc) · [`T_PAGE_LIST`](#cc_skp-create_vff-blank-t_page_list) · [`T_PAGE_ITEMS`](#cc_skp-create_vff-blank-t_page_items) · [`T_OVERLAY_MGR`](#cc_skp-create_vff-blank-t_overlay_mgr) · [`T_OVERLAY_LIST`](#cc_skp-create_vff-blank-t_overlay_list) · [`encode_utf16_str`](#cc_skp-create_vff-blank-encode_utf16_str) · [`pack_rgba_u32`](#cc_skp-create_vff-blank-pack_rgba_u32) · [`pack_rgba_i32`](#cc_skp-create_vff-blank-pack_rgba_i32) · [`pack_rgba_bytes`](#cc_skp-create_vff-blank-pack_rgba_bytes) · [`f32_bytes`](#cc_skp-create_vff-blank-f32_bytes) · [`u16_bytes`](#cc_skp-create_vff-blank-u16_bytes) · [`u64_bytes`](#cc_skp-create_vff-blank-u64_bytes) · [`xml_attr`](#cc_skp-create_vff-blank-xml_attr) · [`sanitize_archive_folder`](#cc_skp-create_vff-blank-sanitize_archive_folder) · [`build_plain_png`](#cc_skp-create_vff-blank-build_plain_png) · [`Val`](#cc_skp-create_vff-blank-val) · [`Setting`](#cc_skp-create_vff-blank-setting) · [`TaggedSetting`](#cc_skp-create_vff-blank-taggedsetting) · [`StyleSetting`](#cc_skp-create_vff-blank-stylesetting) · [`Provider`](#cc_skp-create_vff-blank-provider) · [`DEFAULT_LINE_STYLES`](#cc_skp-create_vff-blank-default_line_styles) · [`format_g`](#cc_skp-create_vff-blank-format_g) · [`serialize_material_xml_from_table`](#cc_skp-create_vff-blank-serialize_material_xml_from_table) · [`serialize_style_xml_from_table`](#cc_skp-create_vff-blank-serialize_style_xml_from_table) · [`uuid_bytes_le`](#cc_skp-create_vff-blank-uuid_bytes_le) · [`BlankDocumentVff`](#cc_skp-create_vff-blank-blankdocumentvff) · [`build_blank_vff`](#cc_skp-create_vff-blank-build_blank_vff)

<a id="cc_skp-create_vff-blank-point3"></a>

### type alias `Point3`

```rust
pub type Point3 = [f64; 3]
```

<a id="cc_skp-create_vff-blank-rgba"></a>

### type alias `Rgba`

```rust
pub type Rgba = (u8, u8, u8, u8)
```

<a id="cc_skp-create_vff-blank-default_version_string"></a>

### const `DEFAULT_VERSION_STRING`

```rust
pub const DEFAULT_VERSION_STRING: &str
```

<a id="cc_skp-create_vff-blank-default_model_revision"></a>

### const `DEFAULT_MODEL_REVISION`

```rust
pub const DEFAULT_MODEL_REVISION: u16
```

<a id="cc_skp-create_vff-blank-default_layer_name"></a>

### const `DEFAULT_LAYER_NAME`

```rust
pub const DEFAULT_LAYER_NAME: &str
```

<a id="cc_skp-create_vff-blank-default_layer_pid"></a>

### const `DEFAULT_LAYER_PID`

```rust
pub const DEFAULT_LAYER_PID: u32
```

<a id="cc_skp-create_vff-blank-default_layer_material_pid"></a>

### const `DEFAULT_LAYER_MATERIAL_PID`

```rust
pub const DEFAULT_LAYER_MATERIAL_PID: u32
```

<a id="cc_skp-create_vff-blank-default_new_layer_color_rgb"></a>

### const `DEFAULT_NEW_LAYER_COLOR_RGB`

```rust
pub const DEFAULT_NEW_LAYER_COLOR_RGB: (u8, u8, u8)
```

<a id="cc_skp-create_vff-blank-default_font_name"></a>

### const `DEFAULT_FONT_NAME`

```rust
pub const DEFAULT_FONT_NAME: &str
```

<a id="cc_skp-create_vff-blank-default_font_pid"></a>

### const `DEFAULT_FONT_PID`

```rust
pub const DEFAULT_FONT_PID: u32
```

<a id="cc_skp-create_vff-blank-default_style_name"></a>

### const `DEFAULT_STYLE_NAME`

```rust
pub const DEFAULT_STYLE_NAME: &str
```

<a id="cc_skp-create_vff-blank-default_style_pid"></a>

### const `DEFAULT_STYLE_PID`

```rust
pub const DEFAULT_STYLE_PID: u32
```

<a id="cc_skp-create_vff-blank-initial_next_persistent_id"></a>

### const `INITIAL_NEXT_PERSISTENT_ID`

```rust
pub const INITIAL_NEXT_PERSISTENT_ID: u32
```

<a id="cc_skp-create_vff-blank-model_dat_entry"></a>

### const `MODEL_DAT_ENTRY`

```rust
pub const MODEL_DAT_ENTRY: &str
```

<a id="cc_skp-create_vff-blank-default_camera_eye"></a>

### const `DEFAULT_CAMERA_EYE`

```rust
pub const DEFAULT_CAMERA_EYE: Point3
```

<a id="cc_skp-create_vff-blank-default_camera_target"></a>

### const `DEFAULT_CAMERA_TARGET`

```rust
pub const DEFAULT_CAMERA_TARGET: Point3
```

<a id="cc_skp-create_vff-blank-default_camera_up"></a>

### const `DEFAULT_CAMERA_UP`

```rust
pub const DEFAULT_CAMERA_UP: Point3
```

<a id="cc_skp-create_vff-blank-default_camera_perspective"></a>

### const `DEFAULT_CAMERA_PERSPECTIVE`

```rust
pub(crate) const DEFAULT_CAMERA_PERSPECTIVE: bool
```

<a id="cc_skp-create_vff-blank-default_camera_fov"></a>

### const `DEFAULT_CAMERA_FOV`

```rust
pub const DEFAULT_CAMERA_FOV: f64
```

<a id="cc_skp-create_vff-blank-default_camera_ortho_height"></a>

### const `DEFAULT_CAMERA_ORTHO_HEIGHT`

```rust
pub const DEFAULT_CAMERA_ORTHO_HEIGHT: f64
```

<a id="cc_skp-create_vff-blank-t_meta"></a>

### const `T_META`

```rust
pub const T_META: u16
```

<a id="cc_skp-create_vff-blank-t_meta_guid"></a>

### const `T_META_GUID`

```rust
pub const T_META_GUID: u16
```

<a id="cc_skp-create_vff-blank-t_meta_model_thumbnail"></a>

### const `T_META_MODEL_THUMBNAIL`

```rust
pub const T_META_MODEL_THUMBNAIL: u16
```

<a id="cc_skp-create_vff-blank-t_meta_preview_thumbnail"></a>

### const `T_META_PREVIEW_THUMBNAIL`

```rust
pub const T_META_PREVIEW_THUMBNAIL: u16
```

<a id="cc_skp-create_vff-blank-t_meta_has_thumbnail"></a>

### const `T_META_HAS_THUMBNAIL`

```rust
pub const T_META_HAS_THUMBNAIL: u16
```

<a id="cc_skp-create_vff-blank-t_meta_model_name"></a>

### const `T_META_MODEL_NAME`

```rust
pub const T_META_MODEL_NAME: u16
```

<a id="cc_skp-create_vff-blank-t_meta_model_desc"></a>

### const `T_META_MODEL_DESC`

```rust
pub const T_META_MODEL_DESC: u16
```

<a id="cc_skp-create_vff-blank-t_meta_author"></a>

### const `T_META_AUTHOR`

```rust
pub const T_META_AUTHOR: u16
```

<a id="cc_skp-create_vff-blank-t_meta_units"></a>

### const `T_META_UNITS`

```rust
pub const T_META_UNITS: u16
```

<a id="cc_skp-create_vff-blank-t_meta_source"></a>

### const `T_META_SOURCE`

```rust
pub const T_META_SOURCE: u16
```

<a id="cc_skp-create_vff-blank-t_meta_saved_path"></a>

### const `T_META_SAVED_PATH`

```rust
pub const T_META_SAVED_PATH: u16
```

<a id="cc_skp-create_vff-blank-t_meta_show_units"></a>

### const `T_META_SHOW_UNITS`

```rust
pub const T_META_SHOW_UNITS: u16
```

<a id="cc_skp-create_vff-blank-t_meta_georeferenced"></a>

### const `T_META_GEOREFERENCED`

```rust
pub const T_META_GEOREFERENCED: u16
```

<a id="cc_skp-create_vff-blank-t_meta_dynamic_flag"></a>

### const `T_META_DYNAMIC_FLAG`

```rust
pub const T_META_DYNAMIC_FLAG: u16
```

<a id="cc_skp-create_vff-blank-t_meta_container_ver"></a>

### const `T_META_CONTAINER_VER`

```rust
pub const T_META_CONTAINER_VER: u16
```

<a id="cc_skp-create_vff-blank-t_meta_model_revision"></a>

### const `T_META_MODEL_REVISION`

```rust
pub const T_META_MODEL_REVISION: u16
```

<a id="cc_skp-create_vff-blank-t_meta_app_version"></a>

### const `T_META_APP_VERSION`

```rust
pub const T_META_APP_VERSION: u16
```

<a id="cc_skp-create_vff-blank-t_meta_release_year"></a>

### const `T_META_RELEASE_YEAR`

```rust
pub const T_META_RELEASE_YEAR: u16
```

<a id="cc_skp-create_vff-blank-t_meta_release_channel"></a>

### const `T_META_RELEASE_CHANNEL`

```rust
pub const T_META_RELEASE_CHANNEL: u16
```

<a id="cc_skp-create_vff-blank-t_meta_history"></a>

### const `T_META_HISTORY`

```rust
pub const T_META_HISTORY: u16
```

<a id="cc_skp-create_vff-blank-t_meta_classified"></a>

### const `T_META_CLASSIFIED`

```rust
pub const T_META_CLASSIFIED: u16
```

<a id="cc_skp-create_vff-blank-t_meta_history_inner"></a>

### const `T_META_HISTORY_INNER`

```rust
pub const T_META_HISTORY_INNER: u16
```

<a id="cc_skp-create_vff-blank-t_meta_history_entry"></a>

### const `T_META_HISTORY_ENTRY`

```rust
pub const T_META_HISTORY_ENTRY: u16
```

<a id="cc_skp-create_vff-blank-t_meta_history_item"></a>

### const `T_META_HISTORY_ITEM`

```rust
pub const T_META_HISTORY_ITEM: u16
```

<a id="cc_skp-create_vff-blank-t_meta_history_app"></a>

### const `T_META_HISTORY_APP`

```rust
pub const T_META_HISTORY_APP: u16
```

<a id="cc_skp-create_vff-blank-t_meta_history_time"></a>

### const `T_META_HISTORY_TIME`

```rust
pub const T_META_HISTORY_TIME: u16
```

<a id="cc_skp-create_vff-blank-t_meta_history_token"></a>

### const `T_META_HISTORY_TOKEN`

```rust
pub const T_META_HISTORY_TOKEN: u16
```

<a id="cc_skp-create_vff-blank-t_meta_file_ref"></a>

### const `T_META_FILE_REF`

```rust
pub const T_META_FILE_REF: u16
```

<a id="cc_skp-create_vff-blank-t_meta_file_format"></a>

### const `T_META_FILE_FORMAT`

```rust
pub const T_META_FILE_FORMAT: u16
```

<a id="cc_skp-create_vff-blank-t_meta_file_path"></a>

### const `T_META_FILE_PATH`

```rust
pub const T_META_FILE_PATH: u16
```

<a id="cc_skp-create_vff-blank-t_doc_zero_word"></a>

### const `T_DOC_ZERO_WORD`

```rust
pub const T_DOC_ZERO_WORD: u16
```

<a id="cc_skp-create_vff-blank-t_document"></a>

### const `T_DOCUMENT`

```rust
pub const T_DOCUMENT: u16
```

<a id="cc_skp-create_vff-blank-t_next_id"></a>

### const `T_NEXT_ID`

```rust
pub const T_NEXT_ID: u16
```

<a id="cc_skp-create_vff-blank-t_entities"></a>

### const `T_ENTITIES`

```rust
pub const T_ENTITIES: u16
```

<a id="cc_skp-create_vff-blank-t_materials"></a>

### const `T_MATERIALS`

```rust
pub const T_MATERIALS: u16
```

<a id="cc_skp-create_vff-blank-t_layers"></a>

### const `T_LAYERS`

```rust
pub const T_LAYERS: u16
```

<a id="cc_skp-create_vff-blank-t_definitions"></a>

### const `T_DEFINITIONS`

```rust
pub const T_DEFINITIONS: u16
```

<a id="cc_skp-create_vff-blank-t_camera_model"></a>

### const `T_CAMERA_MODEL`

```rust
pub const T_CAMERA_MODEL: u16
```

<a id="cc_skp-create_vff-blank-t_rendering"></a>

### const `T_RENDERING`

```rust
pub const T_RENDERING: u16
```

<a id="cc_skp-create_vff-blank-t_axes"></a>

### const `T_AXES`

```rust
pub const T_AXES: u16
```

<a id="cc_skp-create_vff-blank-t_fonts"></a>

### const `T_FONTS`

```rust
pub const T_FONTS: u16
```

<a id="cc_skp-create_vff-blank-t_text_style"></a>

### const `T_TEXT_STYLE`

```rust
pub const T_TEXT_STYLE: u16
```

<a id="cc_skp-create_vff-blank-t_dimension_style"></a>

### const `T_DIMENSION_STYLE`

```rust
pub const T_DIMENSION_STYLE: u16
```

<a id="cc_skp-create_vff-blank-t_options_model"></a>

### const `T_OPTIONS_MODEL`

```rust
pub const T_OPTIONS_MODEL: u16
```

<a id="cc_skp-create_vff-blank-t_preview_dib"></a>

### const `T_PREVIEW_DIB`

```rust
pub const T_PREVIEW_DIB: u16
```

<a id="cc_skp-create_vff-blank-t_classifications"></a>

### const `T_CLASSIFICATIONS`

```rust
pub const T_CLASSIFICATIONS: u16
```

<a id="cc_skp-create_vff-blank-t_shadows"></a>

### const `T_SHADOWS`

```rust
pub const T_SHADOWS: u16
```

<a id="cc_skp-create_vff-blank-t_watermarks"></a>

### const `T_WATERMARKS`

```rust
pub const T_WATERMARKS: u16
```

<a id="cc_skp-create_vff-blank-t_styles"></a>

### const `T_STYLES`

```rust
pub const T_STYLES: u16
```

<a id="cc_skp-create_vff-blank-t_pages_model"></a>

### const `T_PAGES_MODEL`

```rust
pub const T_PAGES_MODEL: u16
```

<a id="cc_skp-create_vff-blank-t_line_styles"></a>

### const `T_LINE_STYLES`

```rust
pub const T_LINE_STYLES: u16
```

<a id="cc_skp-create_vff-blank-t_model_props"></a>

### const `T_MODEL_PROPS`

```rust
pub const T_MODEL_PROPS: u16
```

<a id="cc_skp-create_vff-blank-t_meta_path"></a>

### const `T_META_PATH`

```rust
pub const T_META_PATH: u16
```

<a id="cc_skp-create_vff-blank-t_model_flag_byte"></a>

### const `T_MODEL_FLAG_BYTE`

```rust
pub const T_MODEL_FLAG_BYTE: u16
```

<a id="cc_skp-create_vff-blank-t_model_feature_mask"></a>

### const `T_MODEL_FEATURE_MASK`

```rust
pub const T_MODEL_FEATURE_MASK: u16
```

<a id="cc_skp-create_vff-blank-t_model_behaviour"></a>

### const `T_MODEL_BEHAVIOUR`

```rust
pub const T_MODEL_BEHAVIOUR: u16
```

<a id="cc_skp-create_vff-blank-t_model_trailer"></a>

### const `T_MODEL_TRAILER`

```rust
pub const T_MODEL_TRAILER: u16
```

<a id="cc_skp-create_vff-blank-t_overlays"></a>

### const `T_OVERLAYS`

```rust
pub const T_OVERLAYS: u16
```

<a id="cc_skp-create_vff-blank-t_next_id_wrap"></a>

### const `T_NEXT_ID_WRAP`

```rust
pub const T_NEXT_ID_WRAP: u16
```

<a id="cc_skp-create_vff-blank-t_next_id_val"></a>

### const `T_NEXT_ID_VAL`

```rust
pub const T_NEXT_ID_VAL: u16
```

<a id="cc_skp-create_vff-blank-t_entity_base"></a>

### const `T_ENTITY_BASE`

```rust
pub const T_ENTITY_BASE: u16
```

<a id="cc_skp-create_vff-blank-t_entity_id"></a>

### const `T_ENTITY_ID`

```rust
pub const T_ENTITY_ID: u16
```

<a id="cc_skp-create_vff-blank-t_drawing"></a>

### const `T_DRAWING`

```rust
pub const T_DRAWING: u16
```

<a id="cc_skp-create_vff-blank-t_flags"></a>

### const `T_FLAGS`

```rust
pub const T_FLAGS: u16
```

<a id="cc_skp-create_vff-blank-t_definition_container"></a>

### const `T_DEFINITION_CONTAINER`

```rust
pub const T_DEFINITION_CONTAINER: u16
```

<a id="cc_skp-create_vff-blank-t_relationships"></a>

### const `T_RELATIONSHIPS`

```rust
pub const T_RELATIONSHIPS: u16
```

<a id="cc_skp-create_vff-blank-t_empty"></a>

### const `T_EMPTY`

```rust
pub const T_EMPTY: u16
```

<a id="cc_skp-create_vff-blank-t_flags_container"></a>

### const `T_FLAGS_CONTAINER`

```rust
pub const T_FLAGS_CONTAINER: u16
```

<a id="cc_skp-create_vff-blank-t_definition_section"></a>

### const `T_DEFINITION_SECTION`

```rust
pub const T_DEFINITION_SECTION: u16
```

<a id="cc_skp-create_vff-blank-t_definition_list"></a>

### const `T_DEFINITION_LIST`

```rust
pub const T_DEFINITION_LIST: u16
```

<a id="cc_skp-create_vff-blank-t_definition_behaviour"></a>

### const `T_DEFINITION_BEHAVIOUR`

```rust
pub const T_DEFINITION_BEHAVIOUR: u16
```

<a id="cc_skp-create_vff-blank-t_behaviour_snap_to"></a>

### const `T_BEHAVIOUR_SNAP_TO`

```rust
pub const T_BEHAVIOUR_SNAP_TO: u16
```

<a id="cc_skp-create_vff-blank-t_behaviour_no_scale"></a>

### const `T_BEHAVIOUR_NO_SCALE`

```rust
pub const T_BEHAVIOUR_NO_SCALE: u16
```

<a id="cc_skp-create_vff-blank-t_behaviour_cuts_opening"></a>

### const `T_BEHAVIOUR_CUTS_OPENING`

```rust
pub const T_BEHAVIOUR_CUTS_OPENING: u16
```

<a id="cc_skp-create_vff-blank-t_behaviour_is_2d"></a>

### const `T_BEHAVIOUR_IS_2D`

```rust
pub const T_BEHAVIOUR_IS_2D: u16
```

<a id="cc_skp-create_vff-blank-t_definition_always_face_camera"></a>

### const `T_DEFINITION_ALWAYS_FACE_CAMERA`

```rust
pub const T_DEFINITION_ALWAYS_FACE_CAMERA: u16
```

<a id="cc_skp-create_vff-blank-t_definition_shadows_face_sun"></a>

### const `T_DEFINITION_SHADOWS_FACE_SUN`

```rust
pub const T_DEFINITION_SHADOWS_FACE_SUN: u16
```

<a id="cc_skp-create_vff-blank-t_schema_mgr"></a>

### const `T_SCHEMA_MGR`

```rust
pub const T_SCHEMA_MGR: u16
```

<a id="cc_skp-create_vff-blank-t_schema_list"></a>

### const `T_SCHEMA_LIST`

```rust
pub const T_SCHEMA_LIST: u16
```

<a id="cc_skp-create_vff-blank-t_schema_flags"></a>

### const `T_SCHEMA_FLAGS`

```rust
pub const T_SCHEMA_FLAGS: u16
```

<a id="cc_skp-create_vff-blank-t_material_section"></a>

### const `T_MATERIAL_SECTION`

```rust
pub const T_MATERIAL_SECTION: u16
```

<a id="cc_skp-create_vff-blank-t_material_list"></a>

### const `T_MATERIAL_LIST`

```rust
pub const T_MATERIAL_LIST: u16
```

<a id="cc_skp-create_vff-blank-t_material"></a>

### const `T_MATERIAL`

```rust
pub const T_MATERIAL: u16
```

<a id="cc_skp-create_vff-blank-t_material_owner"></a>

### const `T_MATERIAL_OWNER`

```rust
pub const T_MATERIAL_OWNER: u16
```

<a id="cc_skp-create_vff-blank-t_material_empty"></a>

### const `T_MATERIAL_EMPTY`

```rust
pub const T_MATERIAL_EMPTY: u16
```

<a id="cc_skp-create_vff-blank-t_material_name"></a>

### const `T_MATERIAL_NAME`

```rust
pub const T_MATERIAL_NAME: u16
```

<a id="cc_skp-create_vff-blank-t_layer_section"></a>

### const `T_LAYER_SECTION`

```rust
pub const T_LAYER_SECTION: u16
```

<a id="cc_skp-create_vff-blank-t_layer_list"></a>

### const `T_LAYER_LIST`

```rust
pub const T_LAYER_LIST: u16
```

<a id="cc_skp-create_vff-blank-t_layer_active"></a>

### const `T_LAYER_ACTIVE`

```rust
pub const T_LAYER_ACTIVE: u16
```

<a id="cc_skp-create_vff-blank-t_layer_folders"></a>

### const `T_LAYER_FOLDERS`

```rust
pub const T_LAYER_FOLDERS: u16
```

<a id="cc_skp-create_vff-blank-t_layer"></a>

### const `T_LAYER`

```rust
pub const T_LAYER: u16
```

<a id="cc_skp-create_vff-blank-t_layer_name"></a>

### const `T_LAYER_NAME`

```rust
pub const T_LAYER_NAME: u16
```

<a id="cc_skp-create_vff-blank-t_layer_hidden"></a>

### const `T_LAYER_HIDDEN`

```rust
pub const T_LAYER_HIDDEN: u16
```

<a id="cc_skp-create_vff-blank-t_layer_material"></a>

### const `T_LAYER_MATERIAL`

```rust
pub const T_LAYER_MATERIAL: u16
```

<a id="cc_skp-create_vff-blank-t_layer_tail"></a>

### const `T_LAYER_TAIL`

```rust
pub const T_LAYER_TAIL: u16
```

<a id="cc_skp-create_vff-blank-t_layer_folder_root"></a>

### const `T_LAYER_FOLDER_ROOT`

```rust
pub const T_LAYER_FOLDER_ROOT: u16
```

<a id="cc_skp-create_vff-blank-t_layer_folder_name"></a>

### const `T_LAYER_FOLDER_NAME`

```rust
pub const T_LAYER_FOLDER_NAME: u16
```

<a id="cc_skp-create_vff-blank-t_layer_folder_vis"></a>

### const `T_LAYER_FOLDER_VIS`

```rust
pub const T_LAYER_FOLDER_VIS: u16
```

<a id="cc_skp-create_vff-blank-t_layer_folder_subs"></a>

### const `T_LAYER_FOLDER_SUBS`

```rust
pub const T_LAYER_FOLDER_SUBS: u16
```

<a id="cc_skp-create_vff-blank-t_layer_folder_items"></a>

### const `T_LAYER_FOLDER_ITEMS`

```rust
pub const T_LAYER_FOLDER_ITEMS: u16
```

<a id="cc_skp-create_vff-blank-t_layer_folder_tail"></a>

### const `T_LAYER_FOLDER_TAIL`

```rust
pub const T_LAYER_FOLDER_TAIL: u16
```

<a id="cc_skp-create_vff-blank-t_attr_empty"></a>

### const `T_ATTR_EMPTY`

```rust
pub const T_ATTR_EMPTY: u16
```

<a id="cc_skp-create_vff-blank-t_attr_list"></a>

### const `T_ATTR_LIST`

```rust
pub const T_ATTR_LIST: u16
```

<a id="cc_skp-create_vff-blank-t_attr_set"></a>

### const `T_ATTR_SET`

```rust
pub const T_ATTR_SET: u16
```

<a id="cc_skp-create_vff-blank-t_attr_dict"></a>

### const `T_ATTR_DICT`

```rust
pub const T_ATTR_DICT: u16
```

<a id="cc_skp-create_vff-blank-t_attr_name"></a>

### const `T_ATTR_NAME`

```rust
pub const T_ATTR_NAME: u16
```

<a id="cc_skp-create_vff-blank-t_attr_entries"></a>

### const `T_ATTR_ENTRIES`

```rust
pub const T_ATTR_ENTRIES: u16
```

<a id="cc_skp-create_vff-blank-t_attr_key"></a>

### const `T_ATTR_KEY`

```rust
pub const T_ATTR_KEY: u16
```

<a id="cc_skp-create_vff-blank-t_attr_trailer"></a>

### const `T_ATTR_TRAILER`

```rust
pub const T_ATTR_TRAILER: u16
```

<a id="cc_skp-create_vff-blank-t_value"></a>

### const `T_VALUE`

```rust
pub const T_VALUE: u16
```

<a id="cc_skp-create_vff-blank-t_value_int"></a>

### const `T_VALUE_INT`

```rust
pub const T_VALUE_INT: u16
```

<a id="cc_skp-create_vff-blank-t_value_double"></a>

### const `T_VALUE_DOUBLE`

```rust
pub const T_VALUE_DOUBLE: u16
```

<a id="cc_skp-create_vff-blank-t_value_bool"></a>

### const `T_VALUE_BOOL`

```rust
pub const T_VALUE_BOOL: u16
```

<a id="cc_skp-create_vff-blank-t_value_string"></a>

### const `T_VALUE_STRING`

```rust
pub const T_VALUE_STRING: u16
```

<a id="cc_skp-create_vff-blank-t_options_mgr"></a>

### const `T_OPTIONS_MGR`

```rust
pub const T_OPTIONS_MGR: u16
```

<a id="cc_skp-create_vff-blank-t_options_providers"></a>

### const `T_OPTIONS_PROVIDERS`

```rust
pub const T_OPTIONS_PROVIDERS: u16
```

<a id="cc_skp-create_vff-blank-t_options_provider"></a>

### const `T_OPTIONS_PROVIDER`

```rust
pub const T_OPTIONS_PROVIDER: u16
```

<a id="cc_skp-create_vff-blank-t_options_prov_name"></a>

### const `T_OPTIONS_PROV_NAME`

```rust
pub const T_OPTIONS_PROV_NAME: u16
```

<a id="cc_skp-create_vff-blank-t_options_prov_entries"></a>

### const `T_OPTIONS_PROV_ENTRIES`

```rust
pub const T_OPTIONS_PROV_ENTRIES: u16
```

<a id="cc_skp-create_vff-blank-t_options_key"></a>

### const `T_OPTIONS_KEY`

```rust
pub const T_OPTIONS_KEY: u16
```

<a id="cc_skp-create_vff-blank-t_camera"></a>

### const `T_CAMERA`

```rust
pub const T_CAMERA: u16
```

<a id="cc_skp-create_vff-blank-t_camera_eye"></a>

### const `T_CAMERA_EYE`

```rust
pub const T_CAMERA_EYE: u16
```

<a id="cc_skp-create_vff-blank-t_camera_target"></a>

### const `T_CAMERA_TARGET`

```rust
pub const T_CAMERA_TARGET: u16
```

<a id="cc_skp-create_vff-blank-t_camera_up"></a>

### const `T_CAMERA_UP`

```rust
pub const T_CAMERA_UP: u16
```

<a id="cc_skp-create_vff-blank-t_camera_clip_near"></a>

### const `T_CAMERA_CLIP_NEAR`

```rust
pub const T_CAMERA_CLIP_NEAR: u16
```

<a id="cc_skp-create_vff-blank-t_camera_clip_far"></a>

### const `T_CAMERA_CLIP_FAR`

```rust
pub const T_CAMERA_CLIP_FAR: u16
```

<a id="cc_skp-create_vff-blank-t_camera_perspective"></a>

### const `T_CAMERA_PERSPECTIVE`

```rust
pub const T_CAMERA_PERSPECTIVE: u16
```

<a id="cc_skp-create_vff-blank-t_camera_height"></a>

### const `T_CAMERA_HEIGHT`

```rust
pub const T_CAMERA_HEIGHT: u16
```

<a id="cc_skp-create_vff-blank-t_camera_fov"></a>

### const `T_CAMERA_FOV`

```rust
pub const T_CAMERA_FOV: u16
```

<a id="cc_skp-create_vff-blank-t_camera_aspect_ratio"></a>

### const `T_CAMERA_ASPECT_RATIO`

```rust
pub const T_CAMERA_ASPECT_RATIO: u16
```

<a id="cc_skp-create_vff-blank-t_camera_fov_is_height"></a>

### const `T_CAMERA_FOV_IS_HEIGHT`

```rust
pub const T_CAMERA_FOV_IS_HEIGHT: u16
```

<a id="cc_skp-create_vff-blank-t_camera_window_flag"></a>

### const `T_CAMERA_WINDOW_FLAG`

```rust
pub const T_CAMERA_WINDOW_FLAG: u16
```

<a id="cc_skp-create_vff-blank-t_camera_description"></a>

### const `T_CAMERA_DESCRIPTION`

```rust
pub const T_CAMERA_DESCRIPTION: u16
```

<a id="cc_skp-create_vff-blank-t_camera_image_width"></a>

### const `T_CAMERA_IMAGE_WIDTH`

```rust
pub const T_CAMERA_IMAGE_WIDTH: u16
```

<a id="cc_skp-create_vff-blank-t_camera_is_2d"></a>

### const `T_CAMERA_IS_2D`

```rust
pub const T_CAMERA_IS_2D: u16
```

<a id="cc_skp-create_vff-blank-t_camera_scale_2d"></a>

### const `T_CAMERA_SCALE_2D`

```rust
pub const T_CAMERA_SCALE_2D: u16
```

<a id="cc_skp-create_vff-blank-t_camera_center_2d_x"></a>

### const `T_CAMERA_CENTER_2D_X`

```rust
pub const T_CAMERA_CENTER_2D_X: u16
```

<a id="cc_skp-create_vff-blank-t_camera_center_2d_y"></a>

### const `T_CAMERA_CENTER_2D_Y`

```rust
pub const T_CAMERA_CENTER_2D_Y: u16
```

<a id="cc_skp-create_vff-blank-t_camera_tail_flag"></a>

### const `T_CAMERA_TAIL_FLAG`

```rust
pub const T_CAMERA_TAIL_FLAG: u16
```

<a id="cc_skp-create_vff-blank-t_ro_container"></a>

### const `T_RO_CONTAINER`

```rust
pub const T_RO_CONTAINER: u16
```

<a id="cc_skp-create_vff-blank-t_ro_render_mode"></a>

### const `T_RO_RENDER_MODE`

```rust
pub const T_RO_RENDER_MODE: u16
```

<a id="cc_skp-create_vff-blank-t_ro_model_transparency"></a>

### const `T_RO_MODEL_TRANSPARENCY`

```rust
pub const T_RO_MODEL_TRANSPARENCY: u16
```

<a id="cc_skp-create_vff-blank-t_ro_material_transparency"></a>

### const `T_RO_MATERIAL_TRANSPARENCY`

```rust
pub const T_RO_MATERIAL_TRANSPARENCY: u16
```

<a id="cc_skp-create_vff-blank-t_ro_texture"></a>

### const `T_RO_TEXTURE`

```rust
pub const T_RO_TEXTURE: u16
```

<a id="cc_skp-create_vff-blank-t_ro_edge_display_mode"></a>

### const `T_RO_EDGE_DISPLAY_MODE`

```rust
pub const T_RO_EDGE_DISPLAY_MODE: u16
```

<a id="cc_skp-create_vff-blank-t_ro_edge_type"></a>

### const `T_RO_EDGE_TYPE`

```rust
pub const T_RO_EDGE_TYPE: u16
```

<a id="cc_skp-create_vff-blank-t_ro_display_sketch_axes"></a>

### const `T_RO_DISPLAY_SKETCH_AXES`

```rust
pub const T_RO_DISPLAY_SKETCH_AXES: u16
```

<a id="cc_skp-create_vff-blank-t_ro_display_text"></a>

### const `T_RO_DISPLAY_TEXT`

```rust
pub const T_RO_DISPLAY_TEXT: u16
```

<a id="cc_skp-create_vff-blank-t_ro_display_dims"></a>

### const `T_RO_DISPLAY_DIMS`

```rust
pub const T_RO_DISPLAY_DIMS: u16
```

<a id="cc_skp-create_vff-blank-t_ro_hide_construction"></a>

### const `T_RO_HIDE_CONSTRUCTION`

```rust
pub const T_RO_HIDE_CONSTRUCTION: u16
```

<a id="cc_skp-create_vff-blank-t_ro_display_color_by_layer"></a>

### const `T_RO_DISPLAY_COLOR_BY_LAYER`

```rust
pub const T_RO_DISPLAY_COLOR_BY_LAYER: u16
```

<a id="cc_skp-create_vff-blank-t_ro_edge_color_mode"></a>

### const `T_RO_EDGE_COLOR_MODE`

```rust
pub const T_RO_EDGE_COLOR_MODE: u16
```

<a id="cc_skp-create_vff-blank-t_ro_display_instance_axes"></a>

### const `T_RO_DISPLAY_INSTANCE_AXES`

```rust
pub const T_RO_DISPLAY_INSTANCE_AXES: u16
```

<a id="cc_skp-create_vff-blank-t_ro_jitter_edges"></a>

### const `T_RO_JITTER_EDGES`

```rust
pub const T_RO_JITTER_EDGES: u16
```

<a id="cc_skp-create_vff-blank-t_ro_edge_halo_flag"></a>

### const `T_RO_EDGE_HALO_FLAG`

```rust
pub const T_RO_EDGE_HALO_FLAG: u16
```

<a id="cc_skp-create_vff-blank-t_ro_extend_lines"></a>

### const `T_RO_EXTEND_LINES`

```rust
pub const T_RO_EXTEND_LINES: u16
```

<a id="cc_skp-create_vff-blank-t_ro_line_extension"></a>

### const `T_RO_LINE_EXTENSION`

```rust
pub const T_RO_LINE_EXTENSION: u16
```

<a id="cc_skp-create_vff-blank-t_ro_draw_silhouettes"></a>

### const `T_RO_DRAW_SILHOUETTES`

```rust
pub const T_RO_DRAW_SILHOUETTES: u16
```

<a id="cc_skp-create_vff-blank-t_ro_silhouette_width"></a>

### const `T_RO_SILHOUETTE_WIDTH`

```rust
pub const T_RO_SILHOUETTE_WIDTH: u16
```

<a id="cc_skp-create_vff-blank-t_ro_draw_depth_que"></a>

### const `T_RO_DRAW_DEPTH_QUE`

```rust
pub const T_RO_DRAW_DEPTH_QUE: u16
```

<a id="cc_skp-create_vff-blank-t_ro_depth_que_width"></a>

### const `T_RO_DEPTH_QUE_WIDTH`

```rust
pub const T_RO_DEPTH_QUE_WIDTH: u16
```

<a id="cc_skp-create_vff-blank-t_ro_draw_line_ends"></a>

### const `T_RO_DRAW_LINE_ENDS`

```rust
pub const T_RO_DRAW_LINE_ENDS: u16
```

<a id="cc_skp-create_vff-blank-t_ro_line_end_width"></a>

### const `T_RO_LINE_END_WIDTH`

```rust
pub const T_RO_LINE_END_WIDTH: u16
```

<a id="cc_skp-create_vff-blank-t_ro_draw_profiles_only"></a>

### const `T_RO_DRAW_PROFILES_ONLY`

```rust
pub const T_RO_DRAW_PROFILES_ONLY: u16
```

<a id="cc_skp-create_vff-blank-t_ro_draw_back_edges"></a>

### const `T_RO_DRAW_BACK_EDGES`

```rust
pub const T_RO_DRAW_BACK_EDGES: u16
```

<a id="cc_skp-create_vff-blank-t_ro_background_color"></a>

### const `T_RO_BACKGROUND_COLOR`

```rust
pub const T_RO_BACKGROUND_COLOR: u16
```

<a id="cc_skp-create_vff-blank-t_ro_foreground_color"></a>

### const `T_RO_FOREGROUND_COLOR`

```rust
pub const T_RO_FOREGROUND_COLOR: u16
```

<a id="cc_skp-create_vff-blank-t_ro_highlight_color"></a>

### const `T_RO_HIGHLIGHT_COLOR`

```rust
pub const T_RO_HIGHLIGHT_COLOR: u16
```

<a id="cc_skp-create_vff-blank-t_ro_locked_color"></a>

### const `T_RO_LOCKED_COLOR`

```rust
pub const T_RO_LOCKED_COLOR: u16
```

<a id="cc_skp-create_vff-blank-t_ro_construction_color"></a>

### const `T_RO_CONSTRUCTION_COLOR`

```rust
pub const T_RO_CONSTRUCTION_COLOR: u16
```

<a id="cc_skp-create_vff-blank-t_ro_face_front_color"></a>

### const `T_RO_FACE_FRONT_COLOR`

```rust
pub const T_RO_FACE_FRONT_COLOR: u16
```

<a id="cc_skp-create_vff-blank-t_ro_face_back_color"></a>

### const `T_RO_FACE_BACK_COLOR`

```rust
pub const T_RO_FACE_BACK_COLOR: u16
```

<a id="cc_skp-create_vff-blank-t_ro_display_watermarks"></a>

### const `T_RO_DISPLAY_WATERMARKS`

```rust
pub const T_RO_DISPLAY_WATERMARKS: u16
```

<a id="cc_skp-create_vff-blank-t_ro_display_fog"></a>

### const `T_RO_DISPLAY_FOG`

```rust
pub const T_RO_DISPLAY_FOG: u16
```

<a id="cc_skp-create_vff-blank-t_ro_fog_color"></a>

### const `T_RO_FOG_COLOR`

```rust
pub const T_RO_FOG_COLOR: u16
```

<a id="cc_skp-create_vff-blank-t_ro_fog_use_bk_color"></a>

### const `T_RO_FOG_USE_BK_COLOR`

```rust
pub const T_RO_FOG_USE_BK_COLOR: u16
```

<a id="cc_skp-create_vff-blank-t_ro_fog_start_dist"></a>

### const `T_RO_FOG_START_DIST`

```rust
pub const T_RO_FOG_START_DIST: u16
```

<a id="cc_skp-create_vff-blank-t_ro_fog_end_dist"></a>

### const `T_RO_FOG_END_DIST`

```rust
pub const T_RO_FOG_END_DIST: u16
```

<a id="cc_skp-create_vff-blank-t_ro_stroke_mode"></a>

### const `T_RO_STROKE_MODE`

```rust
pub const T_RO_STROKE_MODE: u16
```

<a id="cc_skp-create_vff-blank-t_ro_sky_color"></a>

### const `T_RO_SKY_COLOR`

```rust
pub const T_RO_SKY_COLOR: u16
```

<a id="cc_skp-create_vff-blank-t_ro_horizon_color"></a>

### const `T_RO_HORIZON_COLOR`

```rust
pub const T_RO_HORIZON_COLOR: u16
```

<a id="cc_skp-create_vff-blank-t_ro_ground_color"></a>

### const `T_RO_GROUND_COLOR`

```rust
pub const T_RO_GROUND_COLOR: u16
```

<a id="cc_skp-create_vff-blank-t_ro_draw_horizon"></a>

### const `T_RO_DRAW_HORIZON`

```rust
pub const T_RO_DRAW_HORIZON: u16
```

<a id="cc_skp-create_vff-blank-t_ro_draw_ground"></a>

### const `T_RO_DRAW_GROUND`

```rust
pub const T_RO_DRAW_GROUND: u16
```

<a id="cc_skp-create_vff-blank-t_ro_draw_underground"></a>

### const `T_RO_DRAW_UNDERGROUND`

```rust
pub const T_RO_DRAW_UNDERGROUND: u16
```

<a id="cc_skp-create_vff-blank-t_ro_ground_transparency"></a>

### const `T_RO_GROUND_TRANSPARENCY`

```rust
pub const T_RO_GROUND_TRANSPARENCY: u16
```

<a id="cc_skp-create_vff-blank-t_ro_inactive_fade"></a>

### const `T_RO_INACTIVE_FADE`

```rust
pub const T_RO_INACTIVE_FADE: u16
```

<a id="cc_skp-create_vff-blank-t_ro_instance_fade"></a>

### const `T_RO_INSTANCE_FADE`

```rust
pub const T_RO_INSTANCE_FADE: u16
```

<a id="cc_skp-create_vff-blank-t_ro_inactive_hidden"></a>

### const `T_RO_INACTIVE_HIDDEN`

```rust
pub const T_RO_INACTIVE_HIDDEN: u16
```

<a id="cc_skp-create_vff-blank-t_ro_instance_hidden"></a>

### const `T_RO_INSTANCE_HIDDEN`

```rust
pub const T_RO_INSTANCE_HIDDEN: u16
```

<a id="cc_skp-create_vff-blank-t_ro_section_active_color"></a>

### const `T_RO_SECTION_ACTIVE_COLOR`

```rust
pub const T_RO_SECTION_ACTIVE_COLOR: u16
```

<a id="cc_skp-create_vff-blank-t_ro_section_inactive_color"></a>

### const `T_RO_SECTION_INACTIVE_COLOR`

```rust
pub const T_RO_SECTION_INACTIVE_COLOR: u16
```

<a id="cc_skp-create_vff-blank-t_ro_section_default_cut_color"></a>

### const `T_RO_SECTION_DEFAULT_CUT_COLOR`

```rust
pub const T_RO_SECTION_DEFAULT_CUT_COLOR: u16
```

<a id="cc_skp-create_vff-blank-t_ro_section_default_fill_color"></a>

### const `T_RO_SECTION_DEFAULT_FILL_COLOR`

```rust
pub const T_RO_SECTION_DEFAULT_FILL_COLOR: u16
```

<a id="cc_skp-create_vff-blank-t_ro_section_cut_width"></a>

### const `T_RO_SECTION_CUT_WIDTH`

```rust
pub const T_RO_SECTION_CUT_WIDTH: u16
```

<a id="cc_skp-create_vff-blank-t_ro_section_display_mode"></a>

### const `T_RO_SECTION_DISPLAY_MODE`

```rust
pub const T_RO_SECTION_DISPLAY_MODE: u16
```

<a id="cc_skp-create_vff-blank-t_ro_section_cut_filled"></a>

### const `T_RO_SECTION_CUT_FILLED`

```rust
pub const T_RO_SECTION_CUT_FILLED: u16
```

<a id="cc_skp-create_vff-blank-t_ro_transparency_sort"></a>

### const `T_RO_TRANSPARENCY_SORT`

```rust
pub const T_RO_TRANSPARENCY_SORT: u16
```

<a id="cc_skp-create_vff-blank-t_ro_transparency_factor"></a>

### const `T_RO_TRANSPARENCY_FACTOR`

```rust
pub const T_RO_TRANSPARENCY_FACTOR: u16
```

<a id="cc_skp-create_vff-blank-t_ro_section_cut_draw_edges"></a>

### const `T_RO_SECTION_CUT_DRAW_EDGES`

```rust
pub const T_RO_SECTION_CUT_DRAW_EDGES: u16
```

<a id="cc_skp-create_vff-blank-t_ro_crease_angle_rad"></a>

### const `T_RO_CREASE_ANGLE_RAD`

```rust
pub const T_RO_CREASE_ANGLE_RAD: u16
```

<a id="cc_skp-create_vff-blank-t_ro_show_view_name"></a>

### const `T_RO_SHOW_VIEW_NAME`

```rust
pub const T_RO_SHOW_VIEW_NAME: u16
```

<a id="cc_skp-create_vff-blank-t_ro_match_photo_bg_enable"></a>

### const `T_RO_MATCH_PHOTO_BG_ENABLE`

```rust
pub const T_RO_MATCH_PHOTO_BG_ENABLE: u16
```

<a id="cc_skp-create_vff-blank-t_ro_match_photo_bg_opacity"></a>

### const `T_RO_MATCH_PHOTO_BG_OPACITY`

```rust
pub const T_RO_MATCH_PHOTO_BG_OPACITY: u16
```

<a id="cc_skp-create_vff-blank-t_ro_match_photo_fg_enable"></a>

### const `T_RO_MATCH_PHOTO_FG_ENABLE`

```rust
pub const T_RO_MATCH_PHOTO_FG_ENABLE: u16
```

<a id="cc_skp-create_vff-blank-t_ro_match_photo_fg_opacity"></a>

### const `T_RO_MATCH_PHOTO_FG_OPACITY`

```rust
pub const T_RO_MATCH_PHOTO_FG_OPACITY: u16
```

<a id="cc_skp-create_vff-blank-t_ro_draw_hidden_geometry"></a>

### const `T_RO_DRAW_HIDDEN_GEOMETRY`

```rust
pub const T_RO_DRAW_HIDDEN_GEOMETRY: u16
```

<a id="cc_skp-create_vff-blank-t_ro_draw_hidden_objects"></a>

### const `T_RO_DRAW_HIDDEN_OBJECTS`

```rust
pub const T_RO_DRAW_HIDDEN_OBJECTS: u16
```

<a id="cc_skp-create_vff-blank-t_ro_ao_auto_distance"></a>

### const `T_RO_AO_AUTO_DISTANCE`

```rust
pub const T_RO_AO_AUTO_DISTANCE: u16
```

<a id="cc_skp-create_vff-blank-t_ro_ambient_occlusion"></a>

### const `T_RO_AMBIENT_OCCLUSION`

```rust
pub const T_RO_AMBIENT_OCCLUSION: u16
```

<a id="cc_skp-create_vff-blank-t_ro_ao_distance"></a>

### const `T_RO_AO_DISTANCE`

```rust
pub const T_RO_AO_DISTANCE: u16
```

<a id="cc_skp-create_vff-blank-t_ro_ao_intensity"></a>

### const `T_RO_AO_INTENSITY`

```rust
pub const T_RO_AO_INTENSITY: u16
```

<a id="cc_skp-create_vff-blank-t_shadow_container"></a>

### const `T_SHADOW_CONTAINER`

```rust
pub const T_SHADOW_CONTAINER: u16
```

<a id="cc_skp-create_vff-blank-t_shadow_time"></a>

### const `T_SHADOW_TIME`

```rust
pub const T_SHADOW_TIME: u16
```

<a id="cc_skp-create_vff-blank-t_shadow_daylight_savings"></a>

### const `T_SHADOW_DAYLIGHT_SAVINGS`

```rust
pub const T_SHADOW_DAYLIGHT_SAVINGS: u16
```

<a id="cc_skp-create_vff-blank-t_shadow_city"></a>

### const `T_SHADOW_CITY`

```rust
pub const T_SHADOW_CITY: u16
```

<a id="cc_skp-create_vff-blank-t_shadow_country"></a>

### const `T_SHADOW_COUNTRY`

```rust
pub const T_SHADOW_COUNTRY: u16
```

<a id="cc_skp-create_vff-blank-t_shadow_longitude"></a>

### const `T_SHADOW_LONGITUDE`

```rust
pub const T_SHADOW_LONGITUDE: u16
```

<a id="cc_skp-create_vff-blank-t_shadow_latitude"></a>

### const `T_SHADOW_LATITUDE`

```rust
pub const T_SHADOW_LATITUDE: u16
```

<a id="cc_skp-create_vff-blank-t_shadow_tz_offset"></a>

### const `T_SHADOW_TZ_OFFSET`

```rust
pub const T_SHADOW_TZ_OFFSET: u16
```

<a id="cc_skp-create_vff-blank-t_shadow_north_vec"></a>

### const `T_SHADOW_NORTH_VEC`

```rust
pub const T_SHADOW_NORTH_VEC: u16
```

<a id="cc_skp-create_vff-blank-t_shadow_display_shadows"></a>

### const `T_SHADOW_DISPLAY_SHADOWS`

```rust
pub const T_SHADOW_DISPLAY_SHADOWS: u16
```

<a id="cc_skp-create_vff-blank-t_shadow_display_north"></a>

### const `T_SHADOW_DISPLAY_NORTH`

```rust
pub const T_SHADOW_DISPLAY_NORTH: u16
```

<a id="cc_skp-create_vff-blank-t_shadow_on_all_faces"></a>

### const `T_SHADOW_ON_ALL_FACES`

```rust
pub const T_SHADOW_ON_ALL_FACES: u16
```

<a id="cc_skp-create_vff-blank-t_shadow_on_ground"></a>

### const `T_SHADOW_ON_GROUND`

```rust
pub const T_SHADOW_ON_GROUND: u16
```

<a id="cc_skp-create_vff-blank-t_shadow_edges_cast"></a>

### const `T_SHADOW_EDGES_CAST`

```rust
pub const T_SHADOW_EDGES_CAST: u16
```

<a id="cc_skp-create_vff-blank-t_shadow_light"></a>

### const `T_SHADOW_LIGHT`

```rust
pub const T_SHADOW_LIGHT: u16
```

<a id="cc_skp-create_vff-blank-t_shadow_dark"></a>

### const `T_SHADOW_DARK`

```rust
pub const T_SHADOW_DARK: u16
```

<a id="cc_skp-create_vff-blank-t_shadow_sun_shading"></a>

### const `T_SHADOW_SUN_SHADING`

```rust
pub const T_SHADOW_SUN_SHADING: u16
```

<a id="cc_skp-create_vff-blank-t_axes_container"></a>

### const `T_AXES_CONTAINER`

```rust
pub const T_AXES_CONTAINER: u16
```

<a id="cc_skp-create_vff-blank-t_axes_origin"></a>

### const `T_AXES_ORIGIN`

```rust
pub const T_AXES_ORIGIN: u16
```

<a id="cc_skp-create_vff-blank-t_axes_x"></a>

### const `T_AXES_X`

```rust
pub const T_AXES_X: u16
```

<a id="cc_skp-create_vff-blank-t_axes_y"></a>

### const `T_AXES_Y`

```rust
pub const T_AXES_Y: u16
```

<a id="cc_skp-create_vff-blank-t_axes_z"></a>

### const `T_AXES_Z`

```rust
pub const T_AXES_Z: u16
```

<a id="cc_skp-create_vff-blank-t_linestyle_mgr"></a>

### const `T_LINESTYLE_MGR`

```rust
pub const T_LINESTYLE_MGR: u16
```

<a id="cc_skp-create_vff-blank-t_linestyle_list"></a>

### const `T_LINESTYLE_LIST`

```rust
pub const T_LINESTYLE_LIST: u16
```

<a id="cc_skp-create_vff-blank-t_linestyle"></a>

### const `T_LINESTYLE`

```rust
pub const T_LINESTYLE: u16
```

<a id="cc_skp-create_vff-blank-t_linestyle_name"></a>

### const `T_LINESTYLE_NAME`

```rust
pub const T_LINESTYLE_NAME: u16
```

<a id="cc_skp-create_vff-blank-t_linestyle_pattern"></a>

### const `T_LINESTYLE_PATTERN`

```rust
pub const T_LINESTYLE_PATTERN: u16
```

<a id="cc_skp-create_vff-blank-t_linestyle_width_scale"></a>

### const `T_LINESTYLE_WIDTH_SCALE`

```rust
pub const T_LINESTYLE_WIDTH_SCALE: u16
```

<a id="cc_skp-create_vff-blank-t_linestyle_length_scale"></a>

### const `T_LINESTYLE_LENGTH_SCALE`

```rust
pub const T_LINESTYLE_LENGTH_SCALE: u16
```

<a id="cc_skp-create_vff-blank-t_linestyle_type"></a>

### const `T_LINESTYLE_TYPE`

```rust
pub const T_LINESTYLE_TYPE: u16
```

<a id="cc_skp-create_vff-blank-t_linestyle_user_flag"></a>

### const `T_LINESTYLE_USER_FLAG`

```rust
pub const T_LINESTYLE_USER_FLAG: u16
```

<a id="cc_skp-create_vff-blank-t_font_mgr"></a>

### const `T_FONT_MGR`

```rust
pub const T_FONT_MGR: u16
```

<a id="cc_skp-create_vff-blank-t_font_list"></a>

### const `T_FONT_LIST`

```rust
pub const T_FONT_LIST: u16
```

<a id="cc_skp-create_vff-blank-t_font"></a>

### const `T_FONT`

```rust
pub const T_FONT: u16
```

<a id="cc_skp-create_vff-blank-t_font_name"></a>

### const `T_FONT_NAME`

```rust
pub const T_FONT_NAME: u16
```

<a id="cc_skp-create_vff-blank-t_font_italic"></a>

### const `T_FONT_ITALIC`

```rust
pub const T_FONT_ITALIC: u16
```

<a id="cc_skp-create_vff-blank-t_font_bold"></a>

### const `T_FONT_BOLD`

```rust
pub const T_FONT_BOLD: u16
```

<a id="cc_skp-create_vff-blank-t_font_point_size"></a>

### const `T_FONT_POINT_SIZE`

```rust
pub const T_FONT_POINT_SIZE: u16
```

<a id="cc_skp-create_vff-blank-t_font_use_world_size"></a>

### const `T_FONT_USE_WORLD_SIZE`

```rust
pub const T_FONT_USE_WORLD_SIZE: u16
```

<a id="cc_skp-create_vff-blank-t_font_world_size"></a>

### const `T_FONT_WORLD_SIZE`

```rust
pub const T_FONT_WORLD_SIZE: u16
```

<a id="cc_skp-create_vff-blank-t_text_style_container"></a>

### const `T_TEXT_STYLE_CONTAINER`

```rust
pub const T_TEXT_STYLE_CONTAINER: u16
```

<a id="cc_skp-create_vff-blank-t_text_style_font_a"></a>

### const `T_TEXT_STYLE_FONT_A`

```rust
pub const T_TEXT_STYLE_FONT_A: u16
```

<a id="cc_skp-create_vff-blank-t_text_style_font_b"></a>

### const `T_TEXT_STYLE_FONT_B`

```rust
pub const T_TEXT_STYLE_FONT_B: u16
```

<a id="cc_skp-create_vff-blank-t_text_style_arrow"></a>

### const `T_TEXT_STYLE_ARROW`

```rust
pub const T_TEXT_STYLE_ARROW: u16
```

<a id="cc_skp-create_vff-blank-t_text_style_align"></a>

### const `T_TEXT_STYLE_ALIGN`

```rust
pub const T_TEXT_STYLE_ALIGN: u16
```

<a id="cc_skp-create_vff-blank-t_text_style_flag"></a>

### const `T_TEXT_STYLE_FLAG`

```rust
pub const T_TEXT_STYLE_FLAG: u16
```

<a id="cc_skp-create_vff-blank-t_text_style_leader_type"></a>

### const `T_TEXT_STYLE_LEADER_TYPE`

```rust
pub const T_TEXT_STYLE_LEADER_TYPE: u16
```

<a id="cc_skp-create_vff-blank-t_text_style_display_leader"></a>

### const `T_TEXT_STYLE_DISPLAY_LEADER`

```rust
pub const T_TEXT_STYLE_DISPLAY_LEADER: u16
```

<a id="cc_skp-create_vff-blank-t_text_style_color"></a>

### const `T_TEXT_STYLE_COLOR`

```rust
pub const T_TEXT_STYLE_COLOR: u16
```

<a id="cc_skp-create_vff-blank-t_text_style_leader_color"></a>

### const `T_TEXT_STYLE_LEADER_COLOR`

```rust
pub const T_TEXT_STYLE_LEADER_COLOR: u16
```

<a id="cc_skp-create_vff-blank-t_dim_style_container"></a>

### const `T_DIM_STYLE_CONTAINER`

```rust
pub const T_DIM_STYLE_CONTAINER: u16
```

<a id="cc_skp-create_vff-blank-t_dim_style_font"></a>

### const `T_DIM_STYLE_FONT`

```rust
pub const T_DIM_STYLE_FONT: u16
```

<a id="cc_skp-create_vff-blank-t_dim_style_has_3d"></a>

### const `T_DIM_STYLE_HAS_3D`

```rust
pub const T_DIM_STYLE_HAS_3D: u16
```

<a id="cc_skp-create_vff-blank-t_dim_style_show_units"></a>

### const `T_DIM_STYLE_SHOW_UNITS`

```rust
pub const T_DIM_STYLE_SHOW_UNITS: u16
```

<a id="cc_skp-create_vff-blank-t_dim_style_ext_offset"></a>

### const `T_DIM_STYLE_EXT_OFFSET`

```rust
pub const T_DIM_STYLE_EXT_OFFSET: u16
```

<a id="cc_skp-create_vff-blank-t_dim_style_ext_overshoot"></a>

### const `T_DIM_STYLE_EXT_OVERSHOOT`

```rust
pub const T_DIM_STYLE_EXT_OVERSHOOT: u16
```

<a id="cc_skp-create_vff-blank-t_dim_style_line_weight"></a>

### const `T_DIM_STYLE_LINE_WEIGHT`

```rust
pub const T_DIM_STYLE_LINE_WEIGHT: u16
```

<a id="cc_skp-create_vff-blank-t_dim_style_arrow_type"></a>

### const `T_DIM_STYLE_ARROW_TYPE`

```rust
pub const T_DIM_STYLE_ARROW_TYPE: u16
```

<a id="cc_skp-create_vff-blank-t_dim_style_arrow_size"></a>

### const `T_DIM_STYLE_ARROW_SIZE`

```rust
pub const T_DIM_STYLE_ARROW_SIZE: u16
```

<a id="cc_skp-create_vff-blank-t_dim_style_hl_nonassoc"></a>

### const `T_DIM_STYLE_HL_NONASSOC`

```rust
pub const T_DIM_STYLE_HL_NONASSOC: u16
```

<a id="cc_skp-create_vff-blank-t_dim_style_hl_color"></a>

### const `T_DIM_STYLE_HL_COLOR`

```rust
pub const T_DIM_STYLE_HL_COLOR: u16
```

<a id="cc_skp-create_vff-blank-t_dim_style_radial_prefix"></a>

### const `T_DIM_STYLE_RADIAL_PREFIX`

```rust
pub const T_DIM_STYLE_RADIAL_PREFIX: u16
```

<a id="cc_skp-create_vff-blank-t_dim_style_hide_out_of_plane"></a>

### const `T_DIM_STYLE_HIDE_OUT_OF_PLANE`

```rust
pub const T_DIM_STYLE_HIDE_OUT_OF_PLANE: u16
```

<a id="cc_skp-create_vff-blank-t_dim_style_hide_oop_val"></a>

### const `T_DIM_STYLE_HIDE_OOP_VAL`

```rust
pub const T_DIM_STYLE_HIDE_OOP_VAL: u16
```

<a id="cc_skp-create_vff-blank-t_dim_style_hide_small"></a>

### const `T_DIM_STYLE_HIDE_SMALL`

```rust
pub const T_DIM_STYLE_HIDE_SMALL: u16
```

<a id="cc_skp-create_vff-blank-t_dim_style_hide_small_val"></a>

### const `T_DIM_STYLE_HIDE_SMALL_VAL`

```rust
pub const T_DIM_STYLE_HIDE_SMALL_VAL: u16
```

<a id="cc_skp-create_vff-blank-t_dim_style_color"></a>

### const `T_DIM_STYLE_COLOR`

```rust
pub const T_DIM_STYLE_COLOR: u16
```

<a id="cc_skp-create_vff-blank-t_dim_style_text_color"></a>

### const `T_DIM_STYLE_TEXT_COLOR`

```rust
pub const T_DIM_STYLE_TEXT_COLOR: u16
```

<a id="cc_skp-create_vff-blank-t_dim_style_align_mode"></a>

### const `T_DIM_STYLE_ALIGN_MODE`

```rust
pub const T_DIM_STYLE_ALIGN_MODE: u16
```

<a id="cc_skp-create_vff-blank-t_relationship_group"></a>

### const `T_RELATIONSHIP_GROUP`

```rust
pub const T_RELATIONSHIP_GROUP: u16
```

<a id="cc_skp-create_vff-blank-t_relationship_list"></a>

### const `T_RELATIONSHIP_LIST`

```rust
pub const T_RELATIONSHIP_LIST: u16
```

<a id="cc_skp-create_vff-blank-t_style_mgr"></a>

### const `T_STYLE_MGR`

```rust
pub const T_STYLE_MGR: u16
```

<a id="cc_skp-create_vff-blank-t_style_list"></a>

### const `T_STYLE_LIST`

```rust
pub const T_STYLE_LIST: u16
```

<a id="cc_skp-create_vff-blank-t_style_selected"></a>

### const `T_STYLE_SELECTED`

```rust
pub const T_STYLE_SELECTED: u16
```

<a id="cc_skp-create_vff-blank-t_style_working"></a>

### const `T_STYLE_WORKING`

```rust
pub const T_STYLE_WORKING: u16
```

<a id="cc_skp-create_vff-blank-t_style_changed"></a>

### const `T_STYLE_CHANGED`

```rust
pub const T_STYLE_CHANGED: u16
```

<a id="cc_skp-create_vff-blank-t_style"></a>

### const `T_STYLE`

```rust
pub const T_STYLE: u16
```

<a id="cc_skp-create_vff-blank-t_style_guid"></a>

### const `T_STYLE_GUID`

```rust
pub const T_STYLE_GUID: u16
```

<a id="cc_skp-create_vff-blank-t_style_path"></a>

### const `T_STYLE_PATH`

```rust
pub const T_STYLE_PATH: u16
```

<a id="cc_skp-create_vff-blank-t_style_name"></a>

### const `T_STYLE_NAME`

```rust
pub const T_STYLE_NAME: u16
```

<a id="cc_skp-create_vff-blank-t_style_desc"></a>

### const `T_STYLE_DESC`

```rust
pub const T_STYLE_DESC: u16
```

<a id="cc_skp-create_vff-blank-t_page_list"></a>

### const `T_PAGE_LIST`

```rust
pub const T_PAGE_LIST: u16
```

<a id="cc_skp-create_vff-blank-t_page_items"></a>

### const `T_PAGE_ITEMS`

```rust
pub const T_PAGE_ITEMS: u16
```

<a id="cc_skp-create_vff-blank-t_overlay_mgr"></a>

### const `T_OVERLAY_MGR`

```rust
pub const T_OVERLAY_MGR: u16
```

<a id="cc_skp-create_vff-blank-t_overlay_list"></a>

### const `T_OVERLAY_LIST`

```rust
pub const T_OVERLAY_LIST: u16
```

<a id="cc_skp-create_vff-blank-encode_utf16_str"></a>

### fn `encode_utf16_str`

```rust
pub(crate) fn encode_utf16_str(text: &str) -> Vec<u8>
```

Encode `text` with SketchUp's `FF FE FF` UTF-16LE header framing.

<a id="cc_skp-create_vff-blank-pack_rgba_u32"></a>

### fn `pack_rgba_u32`

```rust
pub(crate) const fn pack_rgba_u32(r: u8, g: u8, b: u8, a: u8) -> u32
```

Pack `(r, g, b, a)` into an unsigned 32-bit ABGR word `0xAABBGGRR`.

<a id="cc_skp-create_vff-blank-pack_rgba_i32"></a>

### fn `pack_rgba_i32`

```rust
pub(crate) fn pack_rgba_i32(rgba: Rgba) -> i32
```

Pack `(r, g, b, a)` into the signed 32-bit ABGR integer `style.xml` stores.

<a id="cc_skp-create_vff-blank-pack_rgba_bytes"></a>

### fn `pack_rgba_bytes`

```rust
pub(crate) fn pack_rgba_bytes(rgba: Rgba) -> Vec<u8>
```

<a id="cc_skp-create_vff-blank-f32_bytes"></a>

### fn `f32_bytes`

```rust
pub(crate) fn f32_bytes(value: f32) -> Vec<u8>
```

<a id="cc_skp-create_vff-blank-u16_bytes"></a>

### fn `u16_bytes`

```rust
pub(crate) fn u16_bytes(value: u16) -> Vec<u8>
```

<a id="cc_skp-create_vff-blank-u64_bytes"></a>

### fn `u64_bytes`

```rust
pub(crate) fn u64_bytes(value: u64) -> Vec<u8>
```

<a id="cc_skp-create_vff-blank-xml_attr"></a>

### fn `xml_attr`

```rust
pub(crate) fn xml_attr(value: &str) -> String
```

<a id="cc_skp-create_vff-blank-sanitize_archive_folder"></a>

### fn `sanitize_archive_folder`

```rust
pub(crate) fn sanitize_archive_folder(name: &str) -> String
```

<a id="cc_skp-create_vff-blank-build_plain_png"></a>

### fn `build_plain_png`

```rust
pub fn build_plain_png(width: u32, height: u32, rgba: Rgba) -> Vec<u8>
```

Build OpenSKP's own minimal valid RGBA PNG image in code.

<a id="cc_skp-create_vff-blank-val"></a>

### enum `Val`

```rust
pub(crate) enum Val
```

**Traits:** `Clone`, `Copy`, `Debug`

**Variants**

- `Bool(bool)`
- `I32(i32)`
- `U32(u32)`
- `F32(f32)`
- `F64(f64)`
- `Str(&'static str)`
- `Rgba(Rgba)`

<a id="cc_skp-create_vff-blank-setting"></a>

### struct `Setting`

```rust
pub(crate) struct Setting
```

**Fields**

- `name: &'static str`
- `value: Val`

<a id="cc_skp-create_vff-blank-taggedsetting"></a>

### struct `TaggedSetting`

```rust
pub(crate) struct TaggedSetting
```

**Fields**

- `tag: u16`
- `value: Val`

<a id="cc_skp-create_vff-blank-stylesetting"></a>

### struct `StyleSetting`

```rust
pub(crate) struct StyleSetting
```

**Fields**

- `id: u16`
- `var_type: u8`
- `value: Val`

<a id="cc_skp-create_vff-blank-provider"></a>

### struct `Provider`

```rust
pub(crate) struct Provider
```

**Fields**

- `name: &'static str`
- `entries: &'static [Setting]`

<a id="cc_skp-create_vff-blank-default_line_styles"></a>

### const `DEFAULT_LINE_STYLES`

```rust
pub(crate) const DEFAULT_LINE_STYLES: &[(u32, &str, &str)]
```

<a id="cc_skp-create_vff-blank-format_g"></a>

### fn `format_g`

```rust
pub(crate) fn format_g(value: f64, precision: usize) -> String
```

Python `%.*g` formatting: `precision` significant digits, fixed or
scientific notation, trailing zeros removed.

<a id="cc_skp-create_vff-blank-serialize_material_xml_from_table"></a>

### fn `serialize_material_xml_from_table`

```rust
pub fn serialize_material_xml_from_table(material_name: &str) -> Vec<u8>
```

Serialize `material.xml` from named setting tables.

<a id="cc_skp-create_vff-blank-serialize_style_xml_from_table"></a>

### fn `serialize_style_xml_from_table`

```rust
pub fn serialize_style_xml_from_table(style_name: &str, style_description: &str) -> Vec<u8>
```

Serialize `style.xml` from a named setting table.

<a id="cc_skp-create_vff-blank-uuid_bytes_le"></a>

### fn `uuid_bytes_le`

```rust
pub(crate) fn uuid_bytes_le(text: &str) -> Result<[u8; 16], String>
```

Decode a canonical UUID into the little-endian 16-byte layout VFF stores.

<a id="cc_skp-create_vff-blank-blankdocumentvff"></a>

### struct `BlankDocumentVff`

```rust
pub struct BlankDocumentVff
```

The serialized empty 2021+ VFF `.skp` document and everything
`super::VffBuilder` needs from it.

**Traits:** `Clone`, `Debug`

**Fields**

- `data: Vec<u8>`
- `header: Vec<u8>`
- `header_vff_offset: usize`
- `integrity_word_offset: usize`
- `zip_offset: usize`
- `version_string: String`
- `model_revision: u16`
- `initial_next_id: u32`
- `default_layer_name: String`
- `default_layer_id: u32`
- `default_layer_material_id: u32`
- `default_layer_material_folder: String`
- `default_new_layer_rgb: (u8, u8, u8)`
- `default_font_name: String`
- `default_font_id: u32`
- `default_style_name: String`
- `default_style_id: u32`
- `saved_style_folder: String`
- `working_style_folder: String`
- `line_style_ids: Vec<(String, u32)>`
- `default_camera_eye: Point3`
- `default_camera_target: Point3`
- `default_camera_up: Point3`
- `default_camera_perspective: bool`
- `default_camera_fov: f64`
- `default_camera_ortho_height: f64`
- `meta_dat: Vec<u8>`
- `layer0_material_xml: Vec<u8>`
- `style_xml: Vec<u8>`
- `thumbnail_png: Vec<u8>`
- `model_dat: Vec<u8>`
- `entries: Vec<ZipEntry>`

<a id="cc_skp-create_vff-blank-build_blank_vff"></a>

### fn `build_blank_vff`

```rust
pub fn build_blank_vff() -> Result<BlankDocumentVff, SkpWriteError>
```

Construct the empty 2021+ VFF `.skp` document and return its bytes and metadata.
# Errors
Returns `SkpWriteError` when a generated section cannot be encoded.

<a id="mod-cc_skp-create_vff-builder"></a>

## `cc_skp::create_vff::builder`

<sub>`crates/cc_skp/src/create_vff/builder.rs`</sub>

The VFF (SketchUp 2021+) writer builder.
The public entry point is `create_vff`, which builds an empty document in
code and edits that record tree in memory. Extending an existing document
from a template, plus the integrity helpers, ships in the follow-up PR.

**Items:** [`VffCreateOptions`](#cc_skp-create_vff-builder-vffcreateoptions) · [`VffTemplate`](#cc_skp-create_vff-builder-vfftemplate) · [`VffTextureOptions`](#cc_skp-create_vff-builder-vfftextureoptions) · [`VffCircleOptions`](#cc_skp-create_vff-builder-vffcircleoptions) · [`VffArcOptions`](#cc_skp-create_vff-builder-vffarcoptions) · [`VffDimensionOptions`](#cc_skp-create_vff-builder-vffdimensionoptions) · [`VffSectionPlaneOptions`](#cc_skp-create_vff-builder-vffsectionplaneoptions) · [`VffCurveOptions`](#cc_skp-create_vff-builder-vffcurveoptions) · [`VffCameraOptions`](#cc_skp-create_vff-builder-vffcameraoptions) · [`VffSceneOptions`](#cc_skp-create_vff-builder-vffsceneoptions) · [`DefinitionHandle`](#cc_skp-create_vff-builder-definitionhandle) · [`CurveHandle`](#cc_skp-create_vff-builder-curvehandle) · [`VffBuilder`](#cc_skp-create_vff-builder-vffbuilder) · [`create_vff`](#cc_skp-create_vff-builder-create_vff) · [`create_vff_with_template`](#cc_skp-create_vff-builder-create_vff_with_template) · [`ComponentDefinitionBuilder`](#cc_skp-create_vff-builder-componentdefinitionbuilder) · [`NestedGroupBuilder`](#cc_skp-create_vff-builder-nestedgroupbuilder) · [`VffComponentDefinitionBuilder`](#cc_skp-create_vff-builder-vffcomponentdefinitionbuilder)

<a id="cc_skp-create_vff-builder-vffcreateoptions"></a>

### struct `VffCreateOptions`

```rust
pub struct VffCreateOptions
```

Options for a new VFF document. The three seed fields exist so the writer
output is reproducible for byte-parity tests; unseeded output uses fresh
UUIDv4 values and the current wall-clock time.

**Traits:** `Clone`, `Debug`, `Default`

**Fields**

- `guid_seed: Option<u32>`
- `save_time: Option<u32>`
- `definition_time: Option<u32>`
- `model_guid: Option<Vec<u8>>`

  A model UUID in Windows-order bytes (see `VffBuilder::set_guid`).


<a id="cc_skp-create_vff-builder-vfftemplate"></a>

### enum `VffTemplate`

```rust
pub enum VffTemplate
```

A source VFF document to extend instead of the code-built blank document.

**Traits:** `Clone`, `Debug`, `From<PathBuf>`, `From<&Path>`, `From<&PathBuf>`, `From<&str>`, `From<String>`, `From<Vec<u8>>`, `From<&[u8]>`

**Variants**

- `Path(PathBuf)`

  Read the document from a `.skp` file.

- `Bytes(Vec<u8>)`

  Use these bytes as the document.


<a id="cc_skp-create_vff-builder-vfftextureoptions"></a>

### struct `VffTextureOptions`

```rust
pub struct VffTextureOptions
```

Options for `VffBuilder::add_texture_material` and
`VffBuilder::add_texture_material_bytes`.

**Traits:** `Clone`, `Debug`, `Default`

**Fields**

- `applied_width: Option<f64>`

  Texture width in model units; `None` uses SketchUp's default.

- `applied_height: Option<f64>`
- `opacity: Option<f64>`

  Material opacity in `0.0..=1.0`; `None` = opaque.

- `filename: Option<String>`

  Path stored in the material XML; `None` = the source file name without its folder.

- `image_name: Option<String>`

  Archive image name; `None` = the source file name.

- `average_color: Option<[u8; 3]>`

  Explicit average RGB, skipping the image decode.

- `attribute_dicts: Vec<OrderedAttributeDict>`

  Ordered attribute dictionaries written on the material.


<a id="cc_skp-create_vff-builder-vffcircleoptions"></a>

### struct `VffCircleOptions`

```rust
pub struct VffCircleOptions
```

Options for `VffBuilder::add_circle` and the definition/group equivalents:
the circle's drawing properties plus its holes.

**Traits:** `Clone`, `Debug`, `Default`

**Fields**

- `circle: CircleOptions`
- `holes: Vec<Vec<[f64; 3]>>`

  Closed polygons cut out of the circular face.


<a id="cc_skp-create_vff-builder-vffarcoptions"></a>

### struct `VffArcOptions`

```rust
pub struct VffArcOptions
```

Options for `VffBuilder::add_arc` and the definition/group equivalents.

**Traits:** `Clone`, `Debug`, `Default`

**Fields**

- `start_angle: f64`
- `end_angle: f64`
- `arc: ArcOptions`

<a id="cc_skp-create_vff-builder-vffdimensionoptions"></a>

### struct `VffDimensionOptions`

```rust
pub struct VffDimensionOptions
```

Options for `VffBuilder::add_dimension` and the definition/group equivalents.

**Traits:** `Clone`, `Debug`, `Default`

**Fields**

- `offset: f64`

  Offset from the measured segment, or `offset_vector` when that is set.

- `offset_vector: Option<[f64; 3]>`
- `dimension: DimensionOptions`

<a id="cc_skp-create_vff-builder-vffsectionplaneoptions"></a>

### struct `VffSectionPlaneOptions`

```rust
pub struct VffSectionPlaneOptions
```

Options for `VffBuilder::add_section_plane` and the definition/group equivalents.

**Traits:** `Clone`, `Debug`, `Default`

**Fields**

- `name: String`
- `symbol: String`
- `section: SectionPlaneOptions`

<a id="cc_skp-create_vff-builder-vffcurveoptions"></a>

### struct `VffCurveOptions`

```rust
pub struct VffCurveOptions
```

Options for `VffBuilder::add_circle_curve`.

**Traits:** `Clone`, `Debug`, `Default`

**Fields**

- `num_segments: u32`

  Tessellation segment count, 3-255.

- `hidden_edges: bool`
- `soft_edges: bool`
- `smooth_edges: bool`

<a id="cc_skp-create_vff-builder-vffcameraoptions"></a>

### struct `VffCameraOptions`

```rust
pub struct VffCameraOptions
```

Camera placement for `VffBuilder::set_camera` and `VffBuilder::add_scene`.

**Traits:** `Clone`, `Debug`, `Default`

**Fields**

- `up: Option<[f64; 3]>`

  Up vector; `None` = SketchUp's +Z.

- `perspective: bool`
- `fov: f64`

  Field of view in degrees, used when `perspective`.

- `ortho_height: f64`

<a id="cc_skp-create_vff-builder-vffsceneoptions"></a>

### struct `VffSceneOptions`

```rust
pub struct VffSceneOptions
```

Options for `VffBuilder::add_scene`.

**Traits:** `Clone`, `Debug`, `Default`

**Fields**

- `camera: VffCameraOptions`

  The camera the scene restores.

- `hidden_layers: Vec<i32>`

  Layer handles hidden in the scene.


<a id="cc_skp-create_vff-builder-definitionhandle"></a>

### struct `DefinitionHandle`

```rust
pub struct DefinitionHandle
```

A closed component definition, ready to be placed.

**Traits:** `Clone`, `Debug`

*Some fields are private.*

**Methods**

- `pub fn id(&self) -> u32`

  The definition container's persistent id.

- `pub fn name(&self) -> &str`

  The definition name (already made unique).

- `pub fn bounds(&self) -> Option<[f64; 6]>`

  The definition's model-space bounds, when it has geometry.


<a id="cc_skp-create_vff-builder-curvehandle"></a>

### struct `CurveHandle`

```rust
pub struct CurveHandle
```

A circle written by `VffBuilder::add_circle_curve`.

**Traits:** `Clone`, `Debug`

**Fields**

- `points: Vec<[f64; 3]>`
- `curve_id: u32`
- `edge_ids: Vec<u32>`

<a id="cc_skp-create_vff-builder-vffbuilder"></a>

### struct `VffBuilder`

```rust
pub struct VffBuilder
```

The VFF writer. Use `create_vff` to construct one.

*Some fields are private.*

**Methods**

- `pub fn add_material(&mut self, name: &str, rgba: &[u8], opacity: Option<f64>, attribute_dicts: &[OrderedAttributeDict]) -> Result<i32, SkpWriteError>`

  Register a solid-colour material and return a handle for `add_face`.

- `pub fn add_texture_material(&mut self, name: &str, image_path: &str, options: &VffTextureOptions) -> Result<i32, SkpWriteError>`

  Register a PNG/JPEG-textured material from a file path.

- `pub fn add_texture_material_bytes(&mut self, name: &str, image: &[u8], options: &VffTextureOptions) -> Result<i32, SkpWriteError>`

  Register a PNG/JPEG-textured material from bytes in memory.

- `pub fn add_layer(&mut self, name: &str, color: Option<&[u8]>, hidden: bool, attribute_dicts: &[OrderedAttributeDict]) -> Result<i32, SkpWriteError>`

  Register a tag and return a handle for faces and placements.

- `pub fn add_face(&mut self, points: &[[f64; 3]], options: &FaceOptions) -> Result<(), SkpWriteError>`

  Add one planar face to the model root.

- `pub fn add_circle_curve(&mut self, center: [f64; 3], normal: [f64; 3], radius: f64, options: &VffCurveOptions) -> Result<CurveHandle, SkpWriteError>`

  Add only a circle's curve and edges.

- `pub fn add_circle(&mut self, center: [f64; 3], normal: [f64; 3], radius: f64, options: &VffCircleOptions) -> Result<(), SkpWriteError>`

  Add one circular face to the model root.

- `pub fn add_arc(&mut self, center: [f64; 3], normal: [f64; 3], radius: f64, options: &VffArcOptions) -> Result<(), SkpWriteError>`

  Add one open arc to the model root.

- `pub fn add_polyline(&mut self, points: &[[f64; 3]], options: &PolylineOptions) -> Result<(), SkpWriteError>`

  Add one freeform polyline curve to the model root.

- `pub fn add_component_definition(&mut self, name: &str, options: &DefinitionOptions) -> Result<ComponentDefinitionBuilder<'_>, SkpWriteError>`

  Start a component definition; add geometry, then call `close`.

- `pub fn add_group(&mut self, options: &GroupOptions) -> Result<ComponentDefinitionBuilder<'_>, SkpWriteError>`

  Start a root-level group (definition kind 1, placed when closed).

- `pub fn add_instance(&mut self, definition: &DefinitionHandle, options: &InstanceOptions) -> Result<(), SkpWriteError>`

  Place one instance of a closed definition in the model root.

- `pub fn add_group_instance(&mut self, definition: &DefinitionHandle, options: &GroupInstanceOptions) -> Result<(), SkpWriteError>`

  Place one group instance (the file's group wrapper) in the model root.

- `pub fn add_text(&mut self, text: &str, point: [f64; 3], leader: [f64; 3], options: &TextOptions) -> Result<(), SkpWriteError>`

  Add a leader or screen text to the model root.

- `pub fn add_dimension(&mut self, p1: [f64; 3], p2: [f64; 3], options: &VffDimensionOptions) -> Result<(), SkpWriteError>`

  Add a free linear dimension to the model root.

- `pub fn add_construction_line(&mut self, point: [f64; 3], point2: Option<[f64; 3]>, direction: Option<[f64; 3]>, options: &crate::create::GuideOptions) -> Result<(), SkpWriteError>`

  Add a bounded or unbounded construction line to the model root.

- `pub fn add_construction_point(&mut self, position: [f64; 3], options: &crate::create::GuideOptions) -> Result<(), SkpWriteError>`

  Add a construction point to the model root.

- `pub fn add_section_plane(&mut self, point: [f64; 3], normal: [f64; 3], active: bool, options: &VffSectionPlaneOptions) -> Result<(), SkpWriteError>`

  Add a section plane to the model root.

- `pub fn add_scene(&mut self, name: &str, eye: [f64; 3], target: [f64; 3], options: &VffSceneOptions) -> Result<(), SkpWriteError>`

  Add a scene (camera plus hidden tags) without changing the model camera.

- `pub fn set_camera(&mut self, eye: [f64; 3], target: [f64; 3], options: &VffCameraOptions) -> Result<(), SkpWriteError>`

  Set the model's start camera.

- `pub fn set_guid(&mut self, guid: &str) -> Result<(), SkpWriteError>`

  Set the file/model UUID (canonical 32 hex digits or 8-4-4-4-12).

- `pub fn set_document_options(&mut self, options: Option<&crate::create::DocumentOptions>, length_unit: i32, length_precision: i32, style_items: &BTreeMap<i32, f64>) -> Result<(), SkpWriteError>`

  Accept the default document settings; other values are not encoded yet.

- `pub fn set_model_attributes(&mut self, ordered_attribute_dicts: &[OrderedAttributeDict]) -> Result<(), SkpWriteError>`

  Attach custom dictionaries to the model itself.

- `pub fn to_bytes(mut self) -> Result<Vec<u8>, SkpWriteError>`

  Finish the model and return the complete `.skp` bytes.

- `pub fn save(self, path: &str) -> Result<(), SkpWriteError>`

  Write the finished file to `path`.


<a id="cc_skp-create_vff-builder-create_vff"></a>

### fn `create_vff`

```rust
pub fn create_vff(options: VffCreateOptions) -> Result<VffBuilder, SkpWriteError>
```

Start a new VFF model from an empty document built in code.

<a id="cc_skp-create_vff-builder-create_vff_with_template"></a>

### fn `create_vff_with_template`

```rust
pub fn create_vff_with_template(template: impl Into<VffTemplate>, options: VffCreateOptions) -> Result<VffBuilder, SkpWriteError>
```

Start a new VFF model by extending an existing VFF document.

<a id="cc_skp-create_vff-builder-componentdefinitionbuilder"></a>

### struct `ComponentDefinitionBuilder`

```rust
pub struct ComponentDefinitionBuilder<'a>
```

A component definition under construction.

*Some fields are private.*

**Methods**

- `pub fn name(&self) -> &str`

  The definition name (already made unique).

- `pub fn id(&self) -> Result<u32, SkpWriteError>`

  The definition container's persistent id.

- `pub fn bounds(&self) -> Option<[f64; 6]>`

  The definition's current bounds.

- `pub fn add_face(&mut self, points: &[[f64; 3]], options: &FaceOptions) -> Result<(), SkpWriteError>`

  Add one planar face inside this definition.

- `pub fn add_circle_curve(&mut self, center: [f64; 3], normal: [f64; 3], radius: f64, options: &VffCurveOptions) -> Result<CurveHandle, SkpWriteError>`

  Add only a circle's curve and edges inside this definition.

- `pub fn add_circle(&mut self, center: [f64; 3], normal: [f64; 3], radius: f64, options: &VffCircleOptions) -> Result<(), SkpWriteError>`

  Add one circular face inside this definition.

- `pub fn add_arc(&mut self, center: [f64; 3], normal: [f64; 3], radius: f64, options: &VffArcOptions) -> Result<(), SkpWriteError>`

  Add one open arc inside this definition.

- `pub fn add_polyline(&mut self, points: &[[f64; 3]], options: &PolylineOptions) -> Result<(), SkpWriteError>`

  Add one freeform polyline curve inside this definition.

- `pub fn add_text(&mut self, text: &str, point: [f64; 3], leader: [f64; 3], options: &TextOptions) -> Result<(), SkpWriteError>`

  Add a text entity inside this definition.

- `pub fn add_dimension(&mut self, p1: [f64; 3], p2: [f64; 3], options: &VffDimensionOptions) -> Result<(), SkpWriteError>`

  Add a free linear dimension inside this definition.

- `pub fn add_construction_line(&mut self, point: [f64; 3], point2: Option<[f64; 3]>, direction: Option<[f64; 3]>, options: &crate::create::GuideOptions) -> Result<(), SkpWriteError>`

  Add a construction line inside this definition.

- `pub fn add_construction_point(&mut self, position: [f64; 3], options: &crate::create::GuideOptions) -> Result<(), SkpWriteError>`

  Add a construction point inside this definition.

- `pub fn add_section_plane(&mut self, point: [f64; 3], normal: [f64; 3], options: &VffSectionPlaneOptions) -> Result<(), SkpWriteError>`

  Add a section plane inside this definition.

- `pub fn add_instance(&mut self, definition: &DefinitionHandle, options: &InstanceOptions) -> Result<(), SkpWriteError>`

  Place one instance of a closed definition inside this definition.

- `pub fn add_group_instance(&mut self, definition: &DefinitionHandle, options: &GroupInstanceOptions) -> Result<(), SkpWriteError>`

  Place one group instance (the file's group wrapper) inside this definition.

- `pub fn add_group(&mut self, options: &GroupOptions) -> Result<NestedGroupBuilder<'_, 'a>, SkpWriteError>`

  Start a group placed inside this definition.

- `pub fn close(mut self) -> Result<DefinitionHandle, SkpWriteError>`

  Close this definition and return a placement handle.


<a id="cc_skp-create_vff-builder-nestedgroupbuilder"></a>

### struct `NestedGroupBuilder`

```rust
pub struct NestedGroupBuilder<'p, 'a>
```

A group being built inside a component definition.

*Some fields are private.*

**Methods**

- `pub fn add_face(&mut self, points: &[[f64; 3]], options: &FaceOptions) -> Result<(), SkpWriteError>`

  Add one planar face inside this group.

- `pub fn add_circle_curve(&mut self, center: [f64; 3], normal: [f64; 3], radius: f64, options: &VffCurveOptions) -> Result<CurveHandle, SkpWriteError>`

  Add only a circle's curve and edges inside this group.

- `pub fn add_text(&mut self, text: &str, point: [f64; 3], leader: [f64; 3], options: &TextOptions) -> Result<(), SkpWriteError>`

  Add a text entity inside this group.

- `pub fn add_dimension(&mut self, p1: [f64; 3], p2: [f64; 3], options: &VffDimensionOptions) -> Result<(), SkpWriteError>`

  Add a free linear dimension inside this group.

- `pub fn add_construction_line(&mut self, point: [f64; 3], point2: Option<[f64; 3]>, direction: Option<[f64; 3]>, options: &crate::create::GuideOptions) -> Result<(), SkpWriteError>`

  Add a construction line inside this group.

- `pub fn add_construction_point(&mut self, position: [f64; 3], options: &crate::create::GuideOptions) -> Result<(), SkpWriteError>`

  Add a construction point inside this group.

- `pub fn add_section_plane(&mut self, point: [f64; 3], normal: [f64; 3], options: &VffSectionPlaneOptions) -> Result<(), SkpWriteError>`

  Add a section plane inside this group.

- `pub fn close(mut self) -> Result<DefinitionHandle, SkpWriteError>`

  Close this group and place it in the parent definition.


<a id="cc_skp-create_vff-builder-vffcomponentdefinitionbuilder"></a>

### type alias `VffComponentDefinitionBuilder`

```rust
pub type VffComponentDefinitionBuilder<'a> = ComponentDefinitionBuilder<'a>
```

Alias matching the Python/TypeScript/.NET name.

<a id="mod-cc_skp-create_vff-jpeg"></a>

## `cc_skp::create_vff::jpeg`

<sub>`crates/cc_skp/src/create_vff/jpeg.rs`</sub>

PNG and 8-bit JPEG average RGB decoding for VFF textured materials.
Mirrors `openskp.create_vff._average_color` (Pillow): PNGs go through
`crate::glb_textures::decode_png_rgba`, with Pillow's 16-bit greyscale
high-byte rule handled up front. Baseline (`SOF0`), extended (`SOF1`), and
progressive (`SOF2`) JPEGs use libjpeg's integer ISLOW 2D IDCT, triangle
chroma upsampling, and fixed-point YCbCr-to-RGB conversion so the average
matches SketchUp and the other OpenSKP writers.

**Items:** [`average_texture_rgb`](#cc_skp-create_vff-jpeg-average_texture_rgb)

<a id="cc_skp-create_vff-jpeg-average_texture_rgb"></a>

### fn `average_texture_rgb`

```rust
pub(crate) fn average_texture_rgb(image: &[u8]) -> [u8; 3]
```

Average RGB `(r, g, b)` of a PNG or JPEG image, `[128, 128, 128]` when the
stream is corrupt or unsupported.

<a id="mod-cc_skp-create_vff-template"></a>

## `cc_skp::create_vff::template`

<sub>`crates/cc_skp/src/create_vff/template.rs`</sub>

Template document model for the VFF writer.
The writer never splices at fixed byte offsets. It parses the template's
`model.dat` into a record tree, edits the sections it cares about
(materials, layers, definitions, the root entity container, the next-id
record), and re-encodes the tree, so any SketchUp-written VFF document with
the standard section set can serve as the template.

**Items:** [`T_DOCUMENT`](#cc_skp-create_vff-template-t_document) · [`T_NEXT_ID`](#cc_skp-create_vff-template-t_next_id) · [`T_ENTITIES`](#cc_skp-create_vff-template-t_entities) · [`T_MATERIALS`](#cc_skp-create_vff-template-t_materials) · [`T_LAYERS`](#cc_skp-create_vff-template-t_layers) · [`T_DEFINITIONS`](#cc_skp-create_vff-template-t_definitions) · [`T_ENTITY_BASE`](#cc_skp-create_vff-template-t_entity_base) · [`T_ENTITY_ID`](#cc_skp-create_vff-template-t_entity_id) · [`T_DRAWING`](#cc_skp-create_vff-template-t_drawing) · [`T_FRONT_MATERIAL`](#cc_skp-create_vff-template-t_front_material) · [`T_LAYER_REF`](#cc_skp-create_vff-template-t_layer_ref) · [`T_FLAGS`](#cc_skp-create_vff-template-t_flags) · [`T_VERTICES`](#cc_skp-create_vff-template-t_vertices) · [`T_EDGES`](#cc_skp-create_vff-template-t_edges) · [`T_FACES`](#cc_skp-create_vff-template-t_faces) · [`T_COMPONENTS`](#cc_skp-create_vff-template-t_components) · [`T_GROUPS`](#cc_skp-create_vff-template-t_groups) · [`T_CURVES`](#cc_skp-create_vff-template-t_curves) · [`T_ARC_CURVES`](#cc_skp-create_vff-template-t_arc_curves) · [`T_TEXTS`](#cc_skp-create_vff-template-t_texts) · [`T_DIMENSIONS`](#cc_skp-create_vff-template-t_dimensions) · [`T_SECTION_PLANES`](#cc_skp-create_vff-template-t_section_planes) · [`T_GUIDE_LINES`](#cc_skp-create_vff-template-t_guide_lines) · [`T_GUIDE_POINTS`](#cc_skp-create_vff-template-t_guide_points) · [`T_ACTIVE_SECTION`](#cc_skp-create_vff-template-t_active_section) · [`T_ORDER`](#cc_skp-create_vff-template-t_order) · [`T_RELATIONSHIPS`](#cc_skp-create_vff-template-t_relationships) · [`T_FLAGS_CONTAINER`](#cc_skp-create_vff-template-t_flags_container) · [`T_BOUNDS`](#cc_skp-create_vff-template-t_bounds) · [`T_EMPTY`](#cc_skp-create_vff-template-t_empty) · [`T_VERTEX`](#cc_skp-create_vff-template-t_vertex) · [`T_POINT`](#cc_skp-create_vff-template-t_point) · [`T_EDGE`](#cc_skp-create_vff-template-t_edge) · [`T_EDGE_START`](#cc_skp-create_vff-template-t_edge_start) · [`T_EDGE_END`](#cc_skp-create_vff-template-t_edge_end) · [`T_EDGE_CURVE`](#cc_skp-create_vff-template-t_edge_curve) · [`T_FACE`](#cc_skp-create_vff-template-t_face) · [`T_PLANE`](#cc_skp-create_vff-template-t_plane) · [`T_LOOPS`](#cc_skp-create_vff-template-t_loops) · [`T_BACK_MATERIAL`](#cc_skp-create_vff-template-t_back_material) · [`T_LOOP`](#cc_skp-create_vff-template-t_loop) · [`T_LOOP_EDGES`](#cc_skp-create_vff-template-t_loop_edges) · [`T_EDGE_USE`](#cc_skp-create_vff-template-t_edge_use) · [`T_EDGE_USE_ID`](#cc_skp-create_vff-template-t_edge_use_id) · [`T_EDGE_USE_FORWARD`](#cc_skp-create_vff-template-t_edge_use_forward) · [`T_MATERIAL`](#cc_skp-create_vff-template-t_material) · [`T_MATERIAL_OWNER`](#cc_skp-create_vff-template-t_material_owner) · [`T_MATERIAL_EMPTY`](#cc_skp-create_vff-template-t_material_empty) · [`T_MATERIAL_NAME`](#cc_skp-create_vff-template-t_material_name) · [`T_MATERIAL_LIST`](#cc_skp-create_vff-template-t_material_list) · [`T_MATERIAL_SECTION`](#cc_skp-create_vff-template-t_material_section) · [`T_LAYER`](#cc_skp-create_vff-template-t_layer) · [`T_LAYER_NAME`](#cc_skp-create_vff-template-t_layer_name) · [`T_LAYER_HIDDEN`](#cc_skp-create_vff-template-t_layer_hidden) · [`T_LAYER_MATERIAL`](#cc_skp-create_vff-template-t_layer_material) · [`T_LAYER_TAIL`](#cc_skp-create_vff-template-t_layer_tail) · [`T_LAYER_LIST`](#cc_skp-create_vff-template-t_layer_list) · [`T_LAYER_SECTION`](#cc_skp-create_vff-template-t_layer_section) · [`T_GROUP`](#cc_skp-create_vff-template-t_group) · [`T_CURVE`](#cc_skp-create_vff-template-t_curve) · [`T_CURVE_COUNT`](#cc_skp-create_vff-template-t_curve_count) · [`T_CURVE_FLAG`](#cc_skp-create_vff-template-t_curve_flag) · [`T_CURVE_FIRST`](#cc_skp-create_vff-template-t_curve_first) · [`T_CURVE_LAST`](#cc_skp-create_vff-template-t_curve_last) · [`T_ARC_CURVE`](#cc_skp-create_vff-template-t_arc_curve) · [`T_ARC_FRAME`](#cc_skp-create_vff-template-t_arc_frame) · [`T_TEXT`](#cc_skp-create_vff-template-t_text) · [`T_TEXT_STRING`](#cc_skp-create_vff-template-t_text_string) · [`T_TEXT_EMPTY`](#cc_skp-create_vff-template-t_text_empty) · [`T_TEXT_ZERO_A`](#cc_skp-create_vff-template-t_text_zero_a) · [`T_TEXT_ZERO_B`](#cc_skp-create_vff-template-t_text_zero_b) · [`T_TEXT_ANCHOR`](#cc_skp-create_vff-template-t_text_anchor) · [`T_TEXT_VECTOR`](#cc_skp-create_vff-template-t_text_vector) · [`T_TEXT_ONE`](#cc_skp-create_vff-template-t_text_one) · [`T_TEXT_UP`](#cc_skp-create_vff-template-t_text_up) · [`T_TEXT_ZERO`](#cc_skp-create_vff-template-t_text_zero) · [`T_TEXT_FONT`](#cc_skp-create_vff-template-t_text_font) · [`T_TEXT_ARROW`](#cc_skp-create_vff-template-t_text_arrow) · [`T_TEXT_LEADER_FLAG_A`](#cc_skp-create_vff-template-t_text_leader_flag_a) · [`T_TEXT_LEADER_FLAG`](#cc_skp-create_vff-template-t_text_leader_flag) · [`T_TEXT_LEADER_TYPE`](#cc_skp-create_vff-template-t_text_leader_type) · [`T_TEXT_SCREEN`](#cc_skp-create_vff-template-t_text_screen) · [`T_DIMENSION`](#cc_skp-create_vff-template-t_dimension) · [`T_DIMENSION_HEAD`](#cc_skp-create_vff-template-t_dimension_head) · [`T_DIMENSION_HEAD_EMPTY`](#cc_skp-create_vff-template-t_dimension_head_empty) · [`T_DIMENSION_FONT`](#cc_skp-create_vff-template-t_dimension_font) · [`T_DIMENSION_HEAD_FLAG`](#cc_skp-create_vff-template-t_dimension_head_flag) · [`T_DIMENSION_HEAD_ARROW`](#cc_skp-create_vff-template-t_dimension_head_arrow) · [`T_DIM_START`](#cc_skp-create_vff-template-t_dim_start) · [`T_DIM_END`](#cc_skp-create_vff-template-t_dim_end) · [`T_DIM_NORMAL`](#cc_skp-create_vff-template-t_dim_normal) · [`T_DIM_XAXIS`](#cc_skp-create_vff-template-t_dim_xaxis) · [`T_DIM_AXIS`](#cc_skp-create_vff-template-t_dim_axis) · [`T_DIM_OFFSET`](#cc_skp-create_vff-template-t_dim_offset) · [`T_DIM_ZERO`](#cc_skp-create_vff-template-t_dim_zero) · [`T_DIM_ARROW`](#cc_skp-create_vff-template-t_dim_arrow) · [`T_CONNECTION`](#cc_skp-create_vff-template-t_connection) · [`T_CONNECTION_TYPE`](#cc_skp-create_vff-template-t_connection_type) · [`T_CONNECTION_POINT`](#cc_skp-create_vff-template-t_connection_point) · [`T_CONNECTION_REF_A`](#cc_skp-create_vff-template-t_connection_ref_a) · [`T_CONNECTION_REF_B`](#cc_skp-create_vff-template-t_connection_ref_b) · [`T_CONNECTION_REF`](#cc_skp-create_vff-template-t_connection_ref) · [`T_CONNECTION_VERTEX`](#cc_skp-create_vff-template-t_connection_vertex) · [`T_CONNECTION_PATH`](#cc_skp-create_vff-template-t_connection_path) · [`T_SECTION`](#cc_skp-create_vff-template-t_section) · [`T_SECTION_PLANE`](#cc_skp-create_vff-template-t_section_plane) · [`T_SECTION_NAME`](#cc_skp-create_vff-template-t_section_name) · [`T_SECTION_SYMBOL`](#cc_skp-create_vff-template-t_section_symbol) · [`T_ANNOTATION_BASE`](#cc_skp-create_vff-template-t_annotation_base) · [`T_GUIDE_LINE`](#cc_skp-create_vff-template-t_guide_line) · [`T_GUIDE_BODY`](#cc_skp-create_vff-template-t_guide_body) · [`T_GUIDE_STIPPLE`](#cc_skp-create_vff-template-t_guide_stipple) · [`T_GUIDE_POINT`](#cc_skp-create_vff-template-t_guide_point) · [`T_GUIDE_POSITION`](#cc_skp-create_vff-template-t_guide_position) · [`T_GUIDE_ANCHOR`](#cc_skp-create_vff-template-t_guide_anchor) · [`T_GUIDE_TAIL`](#cc_skp-create_vff-template-t_guide_tail) · [`T_STYLES`](#cc_skp-create_vff-template-t_styles) · [`T_RENDERING`](#cc_skp-create_vff-template-t_rendering) · [`T_SHADOWS`](#cc_skp-create_vff-template-t_shadows) · [`T_AXES`](#cc_skp-create_vff-template-t_axes) · [`T_CAMERA_EYE`](#cc_skp-create_vff-template-t_camera_eye) · [`T_CAMERA_TARGET`](#cc_skp-create_vff-template-t_camera_target) · [`T_CAMERA_UP`](#cc_skp-create_vff-template-t_camera_up) · [`T_CAMERA_CLIP_NEAR`](#cc_skp-create_vff-template-t_camera_clip_near) · [`T_CAMERA_CLIP_FAR`](#cc_skp-create_vff-template-t_camera_clip_far) · [`T_CAMERA_PERSPECTIVE`](#cc_skp-create_vff-template-t_camera_perspective) · [`T_CAMERA_HEIGHT`](#cc_skp-create_vff-template-t_camera_height) · [`T_CAMERA_FOV`](#cc_skp-create_vff-template-t_camera_fov) · [`T_CAMERA_ASPECT_RATIO`](#cc_skp-create_vff-template-t_camera_aspect_ratio) · [`T_CAMERA_FOV_IS_HEIGHT`](#cc_skp-create_vff-template-t_camera_fov_is_height) · [`T_CAMERA_WINDOW_FLAG`](#cc_skp-create_vff-template-t_camera_window_flag) · [`T_CAMERA_DESCRIPTION`](#cc_skp-create_vff-template-t_camera_description) · [`T_CAMERA_IMAGE_WIDTH`](#cc_skp-create_vff-template-t_camera_image_width) · [`T_CAMERA_IS_2D`](#cc_skp-create_vff-template-t_camera_is_2d) · [`T_CAMERA_SCALE_2D`](#cc_skp-create_vff-template-t_camera_scale_2d) · [`T_CAMERA_CENTER_2D_X`](#cc_skp-create_vff-template-t_camera_center_2d_x) · [`T_CAMERA_CENTER_2D_Y`](#cc_skp-create_vff-template-t_camera_center_2d_y) · [`T_CAMERA_TAIL_FLAG`](#cc_skp-create_vff-template-t_camera_tail_flag) · [`T_PAGE_SELECTED`](#cc_skp-create_vff-template-t_page_selected) · [`T_PAGE_NAME`](#cc_skp-create_vff-template-t_page_name) · [`T_PAGE_PROPERTIES`](#cc_skp-create_vff-template-t_page_properties) · [`T_PAGE_CAMERA`](#cc_skp-create_vff-template-t_page_camera) · [`T_PAGE_STYLE`](#cc_skp-create_vff-template-t_page_style) · [`T_PAGE_RENDERING`](#cc_skp-create_vff-template-t_page_rendering) · [`T_PAGE_SHADOWS`](#cc_skp-create_vff-template-t_page_shadows) · [`T_PAGE_AXES`](#cc_skp-create_vff-template-t_page_axes) · [`T_PAGE_HIDDEN_LAYERS`](#cc_skp-create_vff-template-t_page_hidden_layers) · [`T_PAGE_ANIMATION`](#cc_skp-create_vff-template-t_page_animation) · [`T_PAGE_DISPLAY_NAME`](#cc_skp-create_vff-template-t_page_display_name) · [`T_PAGE_TRANSITION`](#cc_skp-create_vff-template-t_page_transition) · [`T_PAGE_DELAY`](#cc_skp-create_vff-template-t_page_delay) · [`T_PAGE_THUMBNAIL_FLAG`](#cc_skp-create_vff-template-t_page_thumbnail_flag) · [`T_PAGE_FLAGS_EMPTY`](#cc_skp-create_vff-template-t_page_flags_empty) · [`T_PAGE_STYLE_FLAGS`](#cc_skp-create_vff-template-t_page_style_flags) · [`T_PAGE_EMPTY_A`](#cc_skp-create_vff-template-t_page_empty_a) · [`T_PAGE_EMPTY_B`](#cc_skp-create_vff-template-t_page_empty_b) · [`T_PAGE_ENV_IBL`](#cc_skp-create_vff-template-t_page_env_ibl) · [`T_PAGE_ENV_DRAW`](#cc_skp-create_vff-template-t_page_env_draw) · [`T_PAGE_ENV_ROTATION`](#cc_skp-create_vff-template-t_page_env_rotation) · [`T_PAGE_ENV_REFLECTION`](#cc_skp-create_vff-template-t_page_env_reflection) · [`T_PAGE_ENV_SKY_EXPOSURE`](#cc_skp-create_vff-template-t_page_env_sky_exposure) · [`T_PAGE_ENV_AO_ENABLE`](#cc_skp-create_vff-template-t_page_env_ao_enable) · [`T_PAGE_ENV_AO_DISTANCE`](#cc_skp-create_vff-template-t_page_env_ao_distance) · [`T_PAGE_ENV_AO_INTENSITY`](#cc_skp-create_vff-template-t_page_env_ao_intensity) · [`T_VALUE`](#cc_skp-create_vff-template-t_value) · [`T_VALUE_INT`](#cc_skp-create_vff-template-t_value_int) · [`T_VALUE_DOUBLE`](#cc_skp-create_vff-template-t_value_double) · [`T_VALUE_BOOL`](#cc_skp-create_vff-template-t_value_bool) · [`T_VALUE_TIME`](#cc_skp-create_vff-template-t_value_time) · [`T_VALUE_STRING`](#cc_skp-create_vff-template-t_value_string) · [`T_VALUE_ARRAY`](#cc_skp-create_vff-template-t_value_array) · [`T_VALUE_LENGTH`](#cc_skp-create_vff-template-t_value_length) · [`T_VALUE_POINT3D`](#cc_skp-create_vff-template-t_value_point3d) · [`T_VALUE_VECTOR3D`](#cc_skp-create_vff-template-t_value_vector3d) · [`T_CAMERA_MODEL`](#cc_skp-create_vff-template-t_camera_model) · [`T_PAGES_MODEL`](#cc_skp-create_vff-template-t_pages_model) · [`T_CAMERA`](#cc_skp-create_vff-template-t_camera) · [`T_PAGE_LIST`](#cc_skp-create_vff-template-t_page_list) · [`T_PAGE_ITEMS`](#cc_skp-create_vff-template-t_page_items) · [`T_PAGE`](#cc_skp-create_vff-template-t_page) · [`T_PAGE_BASE`](#cc_skp-create_vff-template-t_page_base) · [`T_DEFINITION`](#cc_skp-create_vff-template-t_definition) · [`T_DEFINITION_CONTAINER`](#cc_skp-create_vff-template-t_definition_container) · [`T_DEFINITION_GUID`](#cc_skp-create_vff-template-t_definition_guid) · [`T_DEFINITION_NAME`](#cc_skp-create_vff-template-t_definition_name) · [`T_DEFINITION_DESCRIPTION`](#cc_skp-create_vff-template-t_definition_description) · [`T_DEFINITION_SOURCE`](#cc_skp-create_vff-template-t_definition_source) · [`T_DEFINITION_TIMESTAMP`](#cc_skp-create_vff-template-t_definition_timestamp) · [`T_DEFINITION_FLAG`](#cc_skp-create_vff-template-t_definition_flag) · [`T_DEFINITION_KIND`](#cc_skp-create_vff-template-t_definition_kind) · [`T_DEFINITION_THUMBNAIL`](#cc_skp-create_vff-template-t_definition_thumbnail) · [`T_DEFINITION_BEHAVIOUR`](#cc_skp-create_vff-template-t_definition_behaviour) · [`T_DEFINITION_ALWAYS_FACE_CAMERA`](#cc_skp-create_vff-template-t_definition_always_face_camera) · [`T_DEFINITION_SHADOWS_FACE_SUN`](#cc_skp-create_vff-template-t_definition_shadows_face_sun) · [`T_DEFINITION_LIST`](#cc_skp-create_vff-template-t_definition_list) · [`T_DEFINITION_SECTION`](#cc_skp-create_vff-template-t_definition_section) · [`T_THUMBNAIL`](#cc_skp-create_vff-template-t_thumbnail) · [`T_THUMBNAIL_CAMERA`](#cc_skp-create_vff-template-t_thumbnail_camera) · [`T_INSTANCE`](#cc_skp-create_vff-template-t_instance) · [`T_INSTANCE_NAME`](#cc_skp-create_vff-template-t_instance_name) · [`T_INSTANCE_TRANSFORM`](#cc_skp-create_vff-template-t_instance_transform) · [`T_INSTANCE_DEFINITION`](#cc_skp-create_vff-template-t_instance_definition) · [`T_INSTANCE_GUID`](#cc_skp-create_vff-template-t_instance_guid) · [`T_RELATIONSHIP_GROUP`](#cc_skp-create_vff-template-t_relationship_group) · [`T_RELATIONSHIP_LIST`](#cc_skp-create_vff-template-t_relationship_list) · [`T_META`](#cc_skp-create_vff-template-t_meta) · [`T_META_GUID`](#cc_skp-create_vff-template-t_meta_guid) · [`T_META_HISTORY`](#cc_skp-create_vff-template-t_meta_history) · [`T_META_HISTORY_INNER`](#cc_skp-create_vff-template-t_meta_history_inner) · [`T_META_HISTORY_ENTRY`](#cc_skp-create_vff-template-t_meta_history_entry) · [`T_META_HISTORY_ITEM`](#cc_skp-create_vff-template-t_meta_history_item) · [`T_META_HISTORY_TIME`](#cc_skp-create_vff-template-t_meta_history_time) · [`MODEL_CONTAINERS`](#cc_skp-create_vff-template-model_containers) · [`META_CONTAINERS`](#cc_skp-create_vff-template-meta_containers) · [`POOL_TAGS`](#cc_skp-create_vff-template-pool_tags) · [`material_xml`](#cc_skp-create_vff-template-material_xml) · [`sanitize_folder`](#cc_skp-create_vff-template-sanitize_folder) · [`TemplateOptions`](#cc_skp-create_vff-template-templateoptions) · [`Scene`](#cc_skp-create_vff-template-scene) · [`Camera`](#cc_skp-create_vff-template-camera) · [`DefinitionInfo`](#cc_skp-create_vff-template-definitioninfo) · [`Template`](#cc_skp-create_vff-template-template) · [`EntityEditor`](#cc_skp-create_vff-template-entityeditor)

<a id="cc_skp-create_vff-template-t_document"></a>

### const `T_DOCUMENT`

```rust
pub const T_DOCUMENT: u16
```

<a id="cc_skp-create_vff-template-t_next_id"></a>

### const `T_NEXT_ID`

```rust
pub const T_NEXT_ID: u16
```

<a id="cc_skp-create_vff-template-t_entities"></a>

### const `T_ENTITIES`

```rust
pub const T_ENTITIES: u16
```

<a id="cc_skp-create_vff-template-t_materials"></a>

### const `T_MATERIALS`

```rust
pub const T_MATERIALS: u16
```

<a id="cc_skp-create_vff-template-t_layers"></a>

### const `T_LAYERS`

```rust
pub const T_LAYERS: u16
```

<a id="cc_skp-create_vff-template-t_definitions"></a>

### const `T_DEFINITIONS`

```rust
pub const T_DEFINITIONS: u16
```

<a id="cc_skp-create_vff-template-t_entity_base"></a>

### const `T_ENTITY_BASE`

```rust
pub const T_ENTITY_BASE: u16
```

<a id="cc_skp-create_vff-template-t_entity_id"></a>

### const `T_ENTITY_ID`

```rust
pub const T_ENTITY_ID: u16
```

<a id="cc_skp-create_vff-template-t_drawing"></a>

### const `T_DRAWING`

```rust
pub const T_DRAWING: u16
```

<a id="cc_skp-create_vff-template-t_front_material"></a>

### const `T_FRONT_MATERIAL`

```rust
pub const T_FRONT_MATERIAL: u16
```

<a id="cc_skp-create_vff-template-t_layer_ref"></a>

### const `T_LAYER_REF`

```rust
pub const T_LAYER_REF: u16
```

<a id="cc_skp-create_vff-template-t_flags"></a>

### const `T_FLAGS`

```rust
pub const T_FLAGS: u16
```

<a id="cc_skp-create_vff-template-t_vertices"></a>

### const `T_VERTICES`

```rust
pub const T_VERTICES: u16
```

<a id="cc_skp-create_vff-template-t_edges"></a>

### const `T_EDGES`

```rust
pub const T_EDGES: u16
```

<a id="cc_skp-create_vff-template-t_faces"></a>

### const `T_FACES`

```rust
pub const T_FACES: u16
```

<a id="cc_skp-create_vff-template-t_components"></a>

### const `T_COMPONENTS`

```rust
pub const T_COMPONENTS: u16
```

<a id="cc_skp-create_vff-template-t_groups"></a>

### const `T_GROUPS`

```rust
pub const T_GROUPS: u16
```

<a id="cc_skp-create_vff-template-t_curves"></a>

### const `T_CURVES`

```rust
pub const T_CURVES: u16
```

<a id="cc_skp-create_vff-template-t_arc_curves"></a>

### const `T_ARC_CURVES`

```rust
pub const T_ARC_CURVES: u16
```

<a id="cc_skp-create_vff-template-t_texts"></a>

### const `T_TEXTS`

```rust
pub const T_TEXTS: u16
```

<a id="cc_skp-create_vff-template-t_dimensions"></a>

### const `T_DIMENSIONS`

```rust
pub const T_DIMENSIONS: u16
```

<a id="cc_skp-create_vff-template-t_section_planes"></a>

### const `T_SECTION_PLANES`

```rust
pub const T_SECTION_PLANES: u16
```

<a id="cc_skp-create_vff-template-t_guide_lines"></a>

### const `T_GUIDE_LINES`

```rust
pub const T_GUIDE_LINES: u16
```

<a id="cc_skp-create_vff-template-t_guide_points"></a>

### const `T_GUIDE_POINTS`

```rust
pub const T_GUIDE_POINTS: u16
```

<a id="cc_skp-create_vff-template-t_active_section"></a>

### const `T_ACTIVE_SECTION`

```rust
pub const T_ACTIVE_SECTION: u16
```

<a id="cc_skp-create_vff-template-t_order"></a>

### const `T_ORDER`

```rust
pub const T_ORDER: u16
```

<a id="cc_skp-create_vff-template-t_relationships"></a>

### const `T_RELATIONSHIPS`

```rust
pub const T_RELATIONSHIPS: u16
```

<a id="cc_skp-create_vff-template-t_flags_container"></a>

### const `T_FLAGS_CONTAINER`

```rust
pub const T_FLAGS_CONTAINER: u16
```

<a id="cc_skp-create_vff-template-t_bounds"></a>

### const `T_BOUNDS`

```rust
pub const T_BOUNDS: u16
```

<a id="cc_skp-create_vff-template-t_empty"></a>

### const `T_EMPTY`

```rust
pub const T_EMPTY: u16
```

<a id="cc_skp-create_vff-template-t_vertex"></a>

### const `T_VERTEX`

```rust
pub const T_VERTEX: u16
```

<a id="cc_skp-create_vff-template-t_point"></a>

### const `T_POINT`

```rust
pub const T_POINT: u16
```

<a id="cc_skp-create_vff-template-t_edge"></a>

### const `T_EDGE`

```rust
pub const T_EDGE: u16
```

<a id="cc_skp-create_vff-template-t_edge_start"></a>

### const `T_EDGE_START`

```rust
pub const T_EDGE_START: u16
```

<a id="cc_skp-create_vff-template-t_edge_end"></a>

### const `T_EDGE_END`

```rust
pub const T_EDGE_END: u16
```

<a id="cc_skp-create_vff-template-t_edge_curve"></a>

### const `T_EDGE_CURVE`

```rust
pub const T_EDGE_CURVE: u16
```

<a id="cc_skp-create_vff-template-t_face"></a>

### const `T_FACE`

```rust
pub const T_FACE: u16
```

<a id="cc_skp-create_vff-template-t_plane"></a>

### const `T_PLANE`

```rust
pub const T_PLANE: u16
```

<a id="cc_skp-create_vff-template-t_loops"></a>

### const `T_LOOPS`

```rust
pub const T_LOOPS: u16
```

<a id="cc_skp-create_vff-template-t_back_material"></a>

### const `T_BACK_MATERIAL`

```rust
pub const T_BACK_MATERIAL: u16
```

<a id="cc_skp-create_vff-template-t_loop"></a>

### const `T_LOOP`

```rust
pub const T_LOOP: u16
```

<a id="cc_skp-create_vff-template-t_loop_edges"></a>

### const `T_LOOP_EDGES`

```rust
pub const T_LOOP_EDGES: u16
```

<a id="cc_skp-create_vff-template-t_edge_use"></a>

### const `T_EDGE_USE`

```rust
pub const T_EDGE_USE: u16
```

<a id="cc_skp-create_vff-template-t_edge_use_id"></a>

### const `T_EDGE_USE_ID`

```rust
pub const T_EDGE_USE_ID: u16
```

<a id="cc_skp-create_vff-template-t_edge_use_forward"></a>

### const `T_EDGE_USE_FORWARD`

```rust
pub const T_EDGE_USE_FORWARD: u16
```

<a id="cc_skp-create_vff-template-t_material"></a>

### const `T_MATERIAL`

```rust
pub const T_MATERIAL: u16
```

<a id="cc_skp-create_vff-template-t_material_owner"></a>

### const `T_MATERIAL_OWNER`

```rust
pub const T_MATERIAL_OWNER: u16
```

<a id="cc_skp-create_vff-template-t_material_empty"></a>

### const `T_MATERIAL_EMPTY`

```rust
pub const T_MATERIAL_EMPTY: u16
```

<a id="cc_skp-create_vff-template-t_material_name"></a>

### const `T_MATERIAL_NAME`

```rust
pub const T_MATERIAL_NAME: u16
```

<a id="cc_skp-create_vff-template-t_material_list"></a>

### const `T_MATERIAL_LIST`

```rust
pub const T_MATERIAL_LIST: u16
```

<a id="cc_skp-create_vff-template-t_material_section"></a>

### const `T_MATERIAL_SECTION`

```rust
pub const T_MATERIAL_SECTION: u16
```

<a id="cc_skp-create_vff-template-t_layer"></a>

### const `T_LAYER`

```rust
pub const T_LAYER: u16
```

<a id="cc_skp-create_vff-template-t_layer_name"></a>

### const `T_LAYER_NAME`

```rust
pub const T_LAYER_NAME: u16
```

<a id="cc_skp-create_vff-template-t_layer_hidden"></a>

### const `T_LAYER_HIDDEN`

```rust
pub const T_LAYER_HIDDEN: u16
```

<a id="cc_skp-create_vff-template-t_layer_material"></a>

### const `T_LAYER_MATERIAL`

```rust
pub const T_LAYER_MATERIAL: u16
```

<a id="cc_skp-create_vff-template-t_layer_tail"></a>

### const `T_LAYER_TAIL`

```rust
pub const T_LAYER_TAIL: u16
```

<a id="cc_skp-create_vff-template-t_layer_list"></a>

### const `T_LAYER_LIST`

```rust
pub const T_LAYER_LIST: u16
```

<a id="cc_skp-create_vff-template-t_layer_section"></a>

### const `T_LAYER_SECTION`

```rust
pub const T_LAYER_SECTION: u16
```

<a id="cc_skp-create_vff-template-t_group"></a>

### const `T_GROUP`

```rust
pub const T_GROUP: u16
```

<a id="cc_skp-create_vff-template-t_curve"></a>

### const `T_CURVE`

```rust
pub const T_CURVE: u16
```

<a id="cc_skp-create_vff-template-t_curve_count"></a>

### const `T_CURVE_COUNT`

```rust
pub const T_CURVE_COUNT: u16
```

<a id="cc_skp-create_vff-template-t_curve_flag"></a>

### const `T_CURVE_FLAG`

```rust
pub const T_CURVE_FLAG: u16
```

<a id="cc_skp-create_vff-template-t_curve_first"></a>

### const `T_CURVE_FIRST`

```rust
pub const T_CURVE_FIRST: u16
```

<a id="cc_skp-create_vff-template-t_curve_last"></a>

### const `T_CURVE_LAST`

```rust
pub const T_CURVE_LAST: u16
```

<a id="cc_skp-create_vff-template-t_arc_curve"></a>

### const `T_ARC_CURVE`

```rust
pub const T_ARC_CURVE: u16
```

<a id="cc_skp-create_vff-template-t_arc_frame"></a>

### const `T_ARC_FRAME`

```rust
pub const T_ARC_FRAME: u16
```

<a id="cc_skp-create_vff-template-t_text"></a>

### const `T_TEXT`

```rust
pub const T_TEXT: u16
```

<a id="cc_skp-create_vff-template-t_text_string"></a>

### const `T_TEXT_STRING`

```rust
pub const T_TEXT_STRING: u16
```

<a id="cc_skp-create_vff-template-t_text_empty"></a>

### const `T_TEXT_EMPTY`

```rust
pub const T_TEXT_EMPTY: u16
```

<a id="cc_skp-create_vff-template-t_text_zero_a"></a>

### const `T_TEXT_ZERO_A`

```rust
pub const T_TEXT_ZERO_A: u16
```

<a id="cc_skp-create_vff-template-t_text_zero_b"></a>

### const `T_TEXT_ZERO_B`

```rust
pub const T_TEXT_ZERO_B: u16
```

<a id="cc_skp-create_vff-template-t_text_anchor"></a>

### const `T_TEXT_ANCHOR`

```rust
pub const T_TEXT_ANCHOR: u16
```

<a id="cc_skp-create_vff-template-t_text_vector"></a>

### const `T_TEXT_VECTOR`

```rust
pub const T_TEXT_VECTOR: u16
```

<a id="cc_skp-create_vff-template-t_text_one"></a>

### const `T_TEXT_ONE`

```rust
pub const T_TEXT_ONE: u16
```

<a id="cc_skp-create_vff-template-t_text_up"></a>

### const `T_TEXT_UP`

```rust
pub const T_TEXT_UP: u16
```

<a id="cc_skp-create_vff-template-t_text_zero"></a>

### const `T_TEXT_ZERO`

```rust
pub const T_TEXT_ZERO: u16
```

<a id="cc_skp-create_vff-template-t_text_font"></a>

### const `T_TEXT_FONT`

```rust
pub const T_TEXT_FONT: u16
```

<a id="cc_skp-create_vff-template-t_text_arrow"></a>

### const `T_TEXT_ARROW`

```rust
pub const T_TEXT_ARROW: u16
```

<a id="cc_skp-create_vff-template-t_text_leader_flag_a"></a>

### const `T_TEXT_LEADER_FLAG_A`

```rust
pub const T_TEXT_LEADER_FLAG_A: u16
```

<a id="cc_skp-create_vff-template-t_text_leader_flag"></a>

### const `T_TEXT_LEADER_FLAG`

```rust
pub const T_TEXT_LEADER_FLAG: u16
```

<a id="cc_skp-create_vff-template-t_text_leader_type"></a>

### const `T_TEXT_LEADER_TYPE`

```rust
pub const T_TEXT_LEADER_TYPE: u16
```

<a id="cc_skp-create_vff-template-t_text_screen"></a>

### const `T_TEXT_SCREEN`

```rust
pub const T_TEXT_SCREEN: u16
```

<a id="cc_skp-create_vff-template-t_dimension"></a>

### const `T_DIMENSION`

```rust
pub const T_DIMENSION: u16
```

<a id="cc_skp-create_vff-template-t_dimension_head"></a>

### const `T_DIMENSION_HEAD`

```rust
pub const T_DIMENSION_HEAD: u16
```

<a id="cc_skp-create_vff-template-t_dimension_head_empty"></a>

### const `T_DIMENSION_HEAD_EMPTY`

```rust
pub const T_DIMENSION_HEAD_EMPTY: u16
```

<a id="cc_skp-create_vff-template-t_dimension_font"></a>

### const `T_DIMENSION_FONT`

```rust
pub const T_DIMENSION_FONT: u16
```

<a id="cc_skp-create_vff-template-t_dimension_head_flag"></a>

### const `T_DIMENSION_HEAD_FLAG`

```rust
pub const T_DIMENSION_HEAD_FLAG: u16
```

<a id="cc_skp-create_vff-template-t_dimension_head_arrow"></a>

### const `T_DIMENSION_HEAD_ARROW`

```rust
pub const T_DIMENSION_HEAD_ARROW: u16
```

<a id="cc_skp-create_vff-template-t_dim_start"></a>

### const `T_DIM_START`

```rust
pub const T_DIM_START: u16
```

<a id="cc_skp-create_vff-template-t_dim_end"></a>

### const `T_DIM_END`

```rust
pub const T_DIM_END: u16
```

<a id="cc_skp-create_vff-template-t_dim_normal"></a>

### const `T_DIM_NORMAL`

```rust
pub const T_DIM_NORMAL: u16
```

<a id="cc_skp-create_vff-template-t_dim_xaxis"></a>

### const `T_DIM_XAXIS`

```rust
pub const T_DIM_XAXIS: u16
```

<a id="cc_skp-create_vff-template-t_dim_axis"></a>

### const `T_DIM_AXIS`

```rust
pub const T_DIM_AXIS: u16
```

<a id="cc_skp-create_vff-template-t_dim_offset"></a>

### const `T_DIM_OFFSET`

```rust
pub const T_DIM_OFFSET: u16
```

<a id="cc_skp-create_vff-template-t_dim_zero"></a>

### const `T_DIM_ZERO`

```rust
pub const T_DIM_ZERO: u16
```

<a id="cc_skp-create_vff-template-t_dim_arrow"></a>

### const `T_DIM_ARROW`

```rust
pub const T_DIM_ARROW: u16
```

<a id="cc_skp-create_vff-template-t_connection"></a>

### const `T_CONNECTION`

```rust
pub const T_CONNECTION: u16
```

<a id="cc_skp-create_vff-template-t_connection_type"></a>

### const `T_CONNECTION_TYPE`

```rust
pub const T_CONNECTION_TYPE: u16
```

<a id="cc_skp-create_vff-template-t_connection_point"></a>

### const `T_CONNECTION_POINT`

```rust
pub const T_CONNECTION_POINT: u16
```

<a id="cc_skp-create_vff-template-t_connection_ref_a"></a>

### const `T_CONNECTION_REF_A`

```rust
pub const T_CONNECTION_REF_A: u16
```

<a id="cc_skp-create_vff-template-t_connection_ref_b"></a>

### const `T_CONNECTION_REF_B`

```rust
pub const T_CONNECTION_REF_B: u16
```

<a id="cc_skp-create_vff-template-t_connection_ref"></a>

### const `T_CONNECTION_REF`

```rust
pub const T_CONNECTION_REF: u16
```

<a id="cc_skp-create_vff-template-t_connection_vertex"></a>

### const `T_CONNECTION_VERTEX`

```rust
pub const T_CONNECTION_VERTEX: u16
```

<a id="cc_skp-create_vff-template-t_connection_path"></a>

### const `T_CONNECTION_PATH`

```rust
pub const T_CONNECTION_PATH: u16
```

<a id="cc_skp-create_vff-template-t_section"></a>

### const `T_SECTION`

```rust
pub const T_SECTION: u16
```

<a id="cc_skp-create_vff-template-t_section_plane"></a>

### const `T_SECTION_PLANE`

```rust
pub const T_SECTION_PLANE: u16
```

<a id="cc_skp-create_vff-template-t_section_name"></a>

### const `T_SECTION_NAME`

```rust
pub const T_SECTION_NAME: u16
```

<a id="cc_skp-create_vff-template-t_section_symbol"></a>

### const `T_SECTION_SYMBOL`

```rust
pub const T_SECTION_SYMBOL: u16
```

<a id="cc_skp-create_vff-template-t_annotation_base"></a>

### const `T_ANNOTATION_BASE`

```rust
pub const T_ANNOTATION_BASE: u16
```

<a id="cc_skp-create_vff-template-t_guide_line"></a>

### const `T_GUIDE_LINE`

```rust
pub const T_GUIDE_LINE: u16
```

<a id="cc_skp-create_vff-template-t_guide_body"></a>

### const `T_GUIDE_BODY`

```rust
pub const T_GUIDE_BODY: u16
```

<a id="cc_skp-create_vff-template-t_guide_stipple"></a>

### const `T_GUIDE_STIPPLE`

```rust
pub const T_GUIDE_STIPPLE: u16
```

<a id="cc_skp-create_vff-template-t_guide_point"></a>

### const `T_GUIDE_POINT`

```rust
pub const T_GUIDE_POINT: u16
```

<a id="cc_skp-create_vff-template-t_guide_position"></a>

### const `T_GUIDE_POSITION`

```rust
pub const T_GUIDE_POSITION: u16
```

<a id="cc_skp-create_vff-template-t_guide_anchor"></a>

### const `T_GUIDE_ANCHOR`

```rust
pub const T_GUIDE_ANCHOR: u16
```

<a id="cc_skp-create_vff-template-t_guide_tail"></a>

### const `T_GUIDE_TAIL`

```rust
pub const T_GUIDE_TAIL: u16
```

<a id="cc_skp-create_vff-template-t_styles"></a>

### const `T_STYLES`

```rust
pub const T_STYLES: u16
```

<a id="cc_skp-create_vff-template-t_rendering"></a>

### const `T_RENDERING`

```rust
pub const T_RENDERING: u16
```

<a id="cc_skp-create_vff-template-t_shadows"></a>

### const `T_SHADOWS`

```rust
pub const T_SHADOWS: u16
```

<a id="cc_skp-create_vff-template-t_axes"></a>

### const `T_AXES`

```rust
pub const T_AXES: u16
```

<a id="cc_skp-create_vff-template-t_camera_eye"></a>

### const `T_CAMERA_EYE`

```rust
pub const T_CAMERA_EYE: u16
```

<a id="cc_skp-create_vff-template-t_camera_target"></a>

### const `T_CAMERA_TARGET`

```rust
pub const T_CAMERA_TARGET: u16
```

<a id="cc_skp-create_vff-template-t_camera_up"></a>

### const `T_CAMERA_UP`

```rust
pub const T_CAMERA_UP: u16
```

<a id="cc_skp-create_vff-template-t_camera_clip_near"></a>

### const `T_CAMERA_CLIP_NEAR`

```rust
pub const T_CAMERA_CLIP_NEAR: u16
```

<a id="cc_skp-create_vff-template-t_camera_clip_far"></a>

### const `T_CAMERA_CLIP_FAR`

```rust
pub const T_CAMERA_CLIP_FAR: u16
```

<a id="cc_skp-create_vff-template-t_camera_perspective"></a>

### const `T_CAMERA_PERSPECTIVE`

```rust
pub const T_CAMERA_PERSPECTIVE: u16
```

<a id="cc_skp-create_vff-template-t_camera_height"></a>

### const `T_CAMERA_HEIGHT`

```rust
pub const T_CAMERA_HEIGHT: u16
```

<a id="cc_skp-create_vff-template-t_camera_fov"></a>

### const `T_CAMERA_FOV`

```rust
pub const T_CAMERA_FOV: u16
```

<a id="cc_skp-create_vff-template-t_camera_aspect_ratio"></a>

### const `T_CAMERA_ASPECT_RATIO`

```rust
pub const T_CAMERA_ASPECT_RATIO: u16
```

<a id="cc_skp-create_vff-template-t_camera_fov_is_height"></a>

### const `T_CAMERA_FOV_IS_HEIGHT`

```rust
pub const T_CAMERA_FOV_IS_HEIGHT: u16
```

<a id="cc_skp-create_vff-template-t_camera_window_flag"></a>

### const `T_CAMERA_WINDOW_FLAG`

```rust
pub const T_CAMERA_WINDOW_FLAG: u16
```

<a id="cc_skp-create_vff-template-t_camera_description"></a>

### const `T_CAMERA_DESCRIPTION`

```rust
pub const T_CAMERA_DESCRIPTION: u16
```

<a id="cc_skp-create_vff-template-t_camera_image_width"></a>

### const `T_CAMERA_IMAGE_WIDTH`

```rust
pub const T_CAMERA_IMAGE_WIDTH: u16
```

<a id="cc_skp-create_vff-template-t_camera_is_2d"></a>

### const `T_CAMERA_IS_2D`

```rust
pub const T_CAMERA_IS_2D: u16
```

<a id="cc_skp-create_vff-template-t_camera_scale_2d"></a>

### const `T_CAMERA_SCALE_2D`

```rust
pub const T_CAMERA_SCALE_2D: u16
```

<a id="cc_skp-create_vff-template-t_camera_center_2d_x"></a>

### const `T_CAMERA_CENTER_2D_X`

```rust
pub const T_CAMERA_CENTER_2D_X: u16
```

<a id="cc_skp-create_vff-template-t_camera_center_2d_y"></a>

### const `T_CAMERA_CENTER_2D_Y`

```rust
pub const T_CAMERA_CENTER_2D_Y: u16
```

<a id="cc_skp-create_vff-template-t_camera_tail_flag"></a>

### const `T_CAMERA_TAIL_FLAG`

```rust
pub const T_CAMERA_TAIL_FLAG: u16
```

<a id="cc_skp-create_vff-template-t_page_selected"></a>

### const `T_PAGE_SELECTED`

```rust
pub const T_PAGE_SELECTED: u16
```

<a id="cc_skp-create_vff-template-t_page_name"></a>

### const `T_PAGE_NAME`

```rust
pub const T_PAGE_NAME: u16
```

<a id="cc_skp-create_vff-template-t_page_properties"></a>

### const `T_PAGE_PROPERTIES`

```rust
pub const T_PAGE_PROPERTIES: u16
```

<a id="cc_skp-create_vff-template-t_page_camera"></a>

### const `T_PAGE_CAMERA`

```rust
pub const T_PAGE_CAMERA: u16
```

<a id="cc_skp-create_vff-template-t_page_style"></a>

### const `T_PAGE_STYLE`

```rust
pub const T_PAGE_STYLE: u16
```

<a id="cc_skp-create_vff-template-t_page_rendering"></a>

### const `T_PAGE_RENDERING`

```rust
pub const T_PAGE_RENDERING: u16
```

<a id="cc_skp-create_vff-template-t_page_shadows"></a>

### const `T_PAGE_SHADOWS`

```rust
pub const T_PAGE_SHADOWS: u16
```

<a id="cc_skp-create_vff-template-t_page_axes"></a>

### const `T_PAGE_AXES`

```rust
pub const T_PAGE_AXES: u16
```

<a id="cc_skp-create_vff-template-t_page_hidden_layers"></a>

### const `T_PAGE_HIDDEN_LAYERS`

```rust
pub const T_PAGE_HIDDEN_LAYERS: u16
```

<a id="cc_skp-create_vff-template-t_page_animation"></a>

### const `T_PAGE_ANIMATION`

```rust
pub const T_PAGE_ANIMATION: u16
```

<a id="cc_skp-create_vff-template-t_page_display_name"></a>

### const `T_PAGE_DISPLAY_NAME`

```rust
pub const T_PAGE_DISPLAY_NAME: u16
```

<a id="cc_skp-create_vff-template-t_page_transition"></a>

### const `T_PAGE_TRANSITION`

```rust
pub const T_PAGE_TRANSITION: u16
```

<a id="cc_skp-create_vff-template-t_page_delay"></a>

### const `T_PAGE_DELAY`

```rust
pub const T_PAGE_DELAY: u16
```

<a id="cc_skp-create_vff-template-t_page_thumbnail_flag"></a>

### const `T_PAGE_THUMBNAIL_FLAG`

```rust
pub const T_PAGE_THUMBNAIL_FLAG: u16
```

<a id="cc_skp-create_vff-template-t_page_flags_empty"></a>

### const `T_PAGE_FLAGS_EMPTY`

```rust
pub const T_PAGE_FLAGS_EMPTY: u16
```

<a id="cc_skp-create_vff-template-t_page_style_flags"></a>

### const `T_PAGE_STYLE_FLAGS`

```rust
pub const T_PAGE_STYLE_FLAGS: u16
```

<a id="cc_skp-create_vff-template-t_page_empty_a"></a>

### const `T_PAGE_EMPTY_A`

```rust
pub const T_PAGE_EMPTY_A: u16
```

<a id="cc_skp-create_vff-template-t_page_empty_b"></a>

### const `T_PAGE_EMPTY_B`

```rust
pub const T_PAGE_EMPTY_B: u16
```

<a id="cc_skp-create_vff-template-t_page_env_ibl"></a>

### const `T_PAGE_ENV_IBL`

```rust
pub const T_PAGE_ENV_IBL: u16
```

<a id="cc_skp-create_vff-template-t_page_env_draw"></a>

### const `T_PAGE_ENV_DRAW`

```rust
pub const T_PAGE_ENV_DRAW: u16
```

<a id="cc_skp-create_vff-template-t_page_env_rotation"></a>

### const `T_PAGE_ENV_ROTATION`

```rust
pub const T_PAGE_ENV_ROTATION: u16
```

<a id="cc_skp-create_vff-template-t_page_env_reflection"></a>

### const `T_PAGE_ENV_REFLECTION`

```rust
pub const T_PAGE_ENV_REFLECTION: u16
```

<a id="cc_skp-create_vff-template-t_page_env_sky_exposure"></a>

### const `T_PAGE_ENV_SKY_EXPOSURE`

```rust
pub const T_PAGE_ENV_SKY_EXPOSURE: u16
```

<a id="cc_skp-create_vff-template-t_page_env_ao_enable"></a>

### const `T_PAGE_ENV_AO_ENABLE`

```rust
pub const T_PAGE_ENV_AO_ENABLE: u16
```

<a id="cc_skp-create_vff-template-t_page_env_ao_distance"></a>

### const `T_PAGE_ENV_AO_DISTANCE`

```rust
pub const T_PAGE_ENV_AO_DISTANCE: u16
```

<a id="cc_skp-create_vff-template-t_page_env_ao_intensity"></a>

### const `T_PAGE_ENV_AO_INTENSITY`

```rust
pub const T_PAGE_ENV_AO_INTENSITY: u16
```

<a id="cc_skp-create_vff-template-t_value"></a>

### const `T_VALUE`

```rust
pub const T_VALUE: u16
```

<a id="cc_skp-create_vff-template-t_value_int"></a>

### const `T_VALUE_INT`

```rust
pub const T_VALUE_INT: u16
```

<a id="cc_skp-create_vff-template-t_value_double"></a>

### const `T_VALUE_DOUBLE`

```rust
pub const T_VALUE_DOUBLE: u16
```

<a id="cc_skp-create_vff-template-t_value_bool"></a>

### const `T_VALUE_BOOL`

```rust
pub const T_VALUE_BOOL: u16
```

<a id="cc_skp-create_vff-template-t_value_time"></a>

### const `T_VALUE_TIME`

```rust
pub const T_VALUE_TIME: u16
```

<a id="cc_skp-create_vff-template-t_value_string"></a>

### const `T_VALUE_STRING`

```rust
pub const T_VALUE_STRING: u16
```

<a id="cc_skp-create_vff-template-t_value_array"></a>

### const `T_VALUE_ARRAY`

```rust
pub const T_VALUE_ARRAY: u16
```

<a id="cc_skp-create_vff-template-t_value_length"></a>

### const `T_VALUE_LENGTH`

```rust
pub const T_VALUE_LENGTH: u16
```

<a id="cc_skp-create_vff-template-t_value_point3d"></a>

### const `T_VALUE_POINT3D`

```rust
pub const T_VALUE_POINT3D: u16
```

<a id="cc_skp-create_vff-template-t_value_vector3d"></a>

### const `T_VALUE_VECTOR3D`

```rust
pub const T_VALUE_VECTOR3D: u16
```

<a id="cc_skp-create_vff-template-t_camera_model"></a>

### const `T_CAMERA_MODEL`

```rust
pub const T_CAMERA_MODEL: u16
```

<a id="cc_skp-create_vff-template-t_pages_model"></a>

### const `T_PAGES_MODEL`

```rust
pub const T_PAGES_MODEL: u16
```

<a id="cc_skp-create_vff-template-t_camera"></a>

### const `T_CAMERA`

```rust
pub const T_CAMERA: u16
```

<a id="cc_skp-create_vff-template-t_page_list"></a>

### const `T_PAGE_LIST`

```rust
pub const T_PAGE_LIST: u16
```

<a id="cc_skp-create_vff-template-t_page_items"></a>

### const `T_PAGE_ITEMS`

```rust
pub const T_PAGE_ITEMS: u16
```

<a id="cc_skp-create_vff-template-t_page"></a>

### const `T_PAGE`

```rust
pub const T_PAGE: u16
```

<a id="cc_skp-create_vff-template-t_page_base"></a>

### const `T_PAGE_BASE`

```rust
pub const T_PAGE_BASE: u16
```

<a id="cc_skp-create_vff-template-t_definition"></a>

### const `T_DEFINITION`

```rust
pub const T_DEFINITION: u16
```

<a id="cc_skp-create_vff-template-t_definition_container"></a>

### const `T_DEFINITION_CONTAINER`

```rust
pub const T_DEFINITION_CONTAINER: u16
```

<a id="cc_skp-create_vff-template-t_definition_guid"></a>

### const `T_DEFINITION_GUID`

```rust
pub const T_DEFINITION_GUID: u16
```

<a id="cc_skp-create_vff-template-t_definition_name"></a>

### const `T_DEFINITION_NAME`

```rust
pub const T_DEFINITION_NAME: u16
```

<a id="cc_skp-create_vff-template-t_definition_description"></a>

### const `T_DEFINITION_DESCRIPTION`

```rust
pub const T_DEFINITION_DESCRIPTION: u16
```

<a id="cc_skp-create_vff-template-t_definition_source"></a>

### const `T_DEFINITION_SOURCE`

```rust
pub const T_DEFINITION_SOURCE: u16
```

<a id="cc_skp-create_vff-template-t_definition_timestamp"></a>

### const `T_DEFINITION_TIMESTAMP`

```rust
pub const T_DEFINITION_TIMESTAMP: u16
```

<a id="cc_skp-create_vff-template-t_definition_flag"></a>

### const `T_DEFINITION_FLAG`

```rust
pub const T_DEFINITION_FLAG: u16
```

<a id="cc_skp-create_vff-template-t_definition_kind"></a>

### const `T_DEFINITION_KIND`

```rust
pub const T_DEFINITION_KIND: u16
```

<a id="cc_skp-create_vff-template-t_definition_thumbnail"></a>

### const `T_DEFINITION_THUMBNAIL`

```rust
pub const T_DEFINITION_THUMBNAIL: u16
```

<a id="cc_skp-create_vff-template-t_definition_behaviour"></a>

### const `T_DEFINITION_BEHAVIOUR`

```rust
pub const T_DEFINITION_BEHAVIOUR: u16
```

<a id="cc_skp-create_vff-template-t_definition_always_face_camera"></a>

### const `T_DEFINITION_ALWAYS_FACE_CAMERA`

```rust
pub const T_DEFINITION_ALWAYS_FACE_CAMERA: u16
```

<a id="cc_skp-create_vff-template-t_definition_shadows_face_sun"></a>

### const `T_DEFINITION_SHADOWS_FACE_SUN`

```rust
pub const T_DEFINITION_SHADOWS_FACE_SUN: u16
```

<a id="cc_skp-create_vff-template-t_definition_list"></a>

### const `T_DEFINITION_LIST`

```rust
pub const T_DEFINITION_LIST: u16
```

<a id="cc_skp-create_vff-template-t_definition_section"></a>

### const `T_DEFINITION_SECTION`

```rust
pub const T_DEFINITION_SECTION: u16
```

<a id="cc_skp-create_vff-template-t_thumbnail"></a>

### const `T_THUMBNAIL`

```rust
pub const T_THUMBNAIL: u16
```

<a id="cc_skp-create_vff-template-t_thumbnail_camera"></a>

### const `T_THUMBNAIL_CAMERA`

```rust
pub const T_THUMBNAIL_CAMERA: u16
```

<a id="cc_skp-create_vff-template-t_instance"></a>

### const `T_INSTANCE`

```rust
pub const T_INSTANCE: u16
```

<a id="cc_skp-create_vff-template-t_instance_name"></a>

### const `T_INSTANCE_NAME`

```rust
pub const T_INSTANCE_NAME: u16
```

<a id="cc_skp-create_vff-template-t_instance_transform"></a>

### const `T_INSTANCE_TRANSFORM`

```rust
pub const T_INSTANCE_TRANSFORM: u16
```

<a id="cc_skp-create_vff-template-t_instance_definition"></a>

### const `T_INSTANCE_DEFINITION`

```rust
pub const T_INSTANCE_DEFINITION: u16
```

<a id="cc_skp-create_vff-template-t_instance_guid"></a>

### const `T_INSTANCE_GUID`

```rust
pub const T_INSTANCE_GUID: u16
```

<a id="cc_skp-create_vff-template-t_relationship_group"></a>

### const `T_RELATIONSHIP_GROUP`

```rust
pub const T_RELATIONSHIP_GROUP: u16
```

<a id="cc_skp-create_vff-template-t_relationship_list"></a>

### const `T_RELATIONSHIP_LIST`

```rust
pub const T_RELATIONSHIP_LIST: u16
```

<a id="cc_skp-create_vff-template-t_meta"></a>

### const `T_META`

```rust
pub const T_META: u16
```

<a id="cc_skp-create_vff-template-t_meta_guid"></a>

### const `T_META_GUID`

```rust
pub const T_META_GUID: u16
```

<a id="cc_skp-create_vff-template-t_meta_history"></a>

### const `T_META_HISTORY`

```rust
pub const T_META_HISTORY: u16
```

<a id="cc_skp-create_vff-template-t_meta_history_inner"></a>

### const `T_META_HISTORY_INNER`

```rust
pub const T_META_HISTORY_INNER: u16
```

<a id="cc_skp-create_vff-template-t_meta_history_entry"></a>

### const `T_META_HISTORY_ENTRY`

```rust
pub const T_META_HISTORY_ENTRY: u16
```

<a id="cc_skp-create_vff-template-t_meta_history_item"></a>

### const `T_META_HISTORY_ITEM`

```rust
pub const T_META_HISTORY_ITEM: u16
```

<a id="cc_skp-create_vff-template-t_meta_history_time"></a>

### const `T_META_HISTORY_TIME`

```rust
pub const T_META_HISTORY_TIME: u16
```

<a id="cc_skp-create_vff-template-model_containers"></a>

### const `MODEL_CONTAINERS`

```rust
pub const MODEL_CONTAINERS: &[u16]
```

<a id="cc_skp-create_vff-template-meta_containers"></a>

### const `META_CONTAINERS`

```rust
pub const META_CONTAINERS: &[u16]
```

<a id="cc_skp-create_vff-template-pool_tags"></a>

### const `POOL_TAGS`

```rust
pub const POOL_TAGS: &[u16]
```

<a id="cc_skp-create_vff-template-material_xml"></a>

### fn `material_xml`

```rust
pub fn material_xml(name: &str, rgb: (u8, u8, u8), layer_color: bool, opacity: f64, texture: Option<(&str, &str, f64, f64)>, attribute_dicts: &[OrderedAttributeDict]) -> Result<Vec<u8>, SkpWriteError>
```

<a id="cc_skp-create_vff-template-sanitize_folder"></a>

### fn `sanitize_folder`

```rust
pub fn sanitize_folder(name: &str) -> String
```

<a id="cc_skp-create_vff-template-templateoptions"></a>

### struct `TemplateOptions`

```rust
pub struct TemplateOptions
```

**Traits:** `Clone`, `Debug`, `Default`

**Fields**

- `guid_seed: Option<u32>`
- `model_guid: Option<Vec<u8>>`
- `save_time: Option<u32>`
- `definition_time: Option<u32>`

<a id="cc_skp-create_vff-template-scene"></a>

### struct `Scene`

```rust
pub struct Scene
```

**Traits:** `Clone`, `Debug`

**Fields**

- `name: String`
- `eye: Point3`
- `target: Point3`
- `up: Point3`
- `perspective: bool`
- `fov: f64`
- `ortho_height: f64`
- `hidden_layers: Vec<u32>`

<a id="cc_skp-create_vff-template-camera"></a>

### struct `Camera`

```rust
pub struct Camera
```

**Traits:** `Clone`, `Debug`

**Fields**

- `eye: Point3`
- `target: Point3`
- `up: Point3`
- `perspective: bool`
- `fov: f64`
- `ortho_height: f64`

<a id="cc_skp-create_vff-template-definitioninfo"></a>

### struct `DefinitionInfo`

```rust
pub struct DefinitionInfo
```

**Traits:** `Clone`, `Debug`

**Fields**

- `name: String`

<a id="cc_skp-create_vff-template-template"></a>

### struct `Template`

```rust
pub struct Template
```

**Fields**

- `options: TemplateOptions`
- `header: Vec<u8>`
- `entries: Vec<ZipEntry>`
- `document: Record`
- `next_id: u32`
- `layers: BTreeMap<String, u32>`
- `layer_ids: BTreeMap<u32, String>`
- `materials: BTreeMap<String, u32>`
- `material_ids: BTreeMap<u32, String>`
- `texture_sizes: BTreeMap<u32, (f64, f64)>`
- `font_id: Option<u32>`
- `style_id: Option<u32>`
- `scenes: Vec<Scene>`
- `camera: Option<Camera>`
- `definitions: Vec<DefinitionInfo>`

*Some fields are private.*

**Methods**

- `pub fn from_blank(doc: BlankDocumentVff, options: TemplateOptions) -> Result<Self, SkpWriteError>`
- `pub fn from_bytes(data: &[u8], options: TemplateOptions) -> Result<Self, SkpWriteError>`
- `pub fn guid_bytes(&mut self) -> [u8; 16]`
- `pub fn model_guid_bytes(&mut self) -> [u8; 16]`
- `pub fn save_time(&self) -> u32`
- `pub fn definition_time(&self) -> u32`
- `pub fn alloc_id(&mut self) -> u32`
- `pub fn add_material(&mut self, name: &str, rgb: (u8, u8, u8), opacity: f64, attribute_dicts: &[OrderedAttributeDict]) -> Result<u32, SkpWriteError>`
- `pub fn add_texture_material(&mut self, name: &str, image: &[u8], image_name: &str, width: f64, height: f64, opacity: f64, average_rgb: (u8, u8, u8), texture_filename: &str, attribute_dicts: &[OrderedAttributeDict]) -> Result<u32, SkpWriteError>`
- `pub fn add_layer(&mut self, name: &str, color: Option<(u8, u8, u8)>, hidden: bool, attribute_dicts: &[OrderedAttributeDict]) -> Result<u32, SkpWriteError>`
- `pub fn add_definition(&mut self, container: Record, name: &str, _container_id: u32, kind: u32, guid: Option<[u8; 16]>, always_faces_camera: bool, shadows_face_sun: bool) -> Result<u32, SkpWriteError>`
- `pub fn root_container(&self) -> Result<&Record, SkpWriteError>`
- `pub fn root_container_clone(&self) -> Result<Record, SkpWriteError>`
- `pub fn add_scene(&mut self, mut scene: Scene) -> Result<(), SkpWriteError>`
- `pub fn set_camera(&mut self, mut camera: Camera) -> Result<(), SkpWriteError>`
- `pub fn orthogonal_up(up: Point3, direction: Point3) -> Result<Point3, SkpWriteError>`
- `pub fn build(&mut self) -> Result<Vec<u8>, SkpWriteError>`

<a id="cc_skp-create_vff-template-entityeditor"></a>

### struct `EntityEditor`

```rust
pub struct EntityEditor
```

**Fields**

- `container: Record`
- `bounds: Option<[f64; 6]>`

*Some fields are private.*

**Methods**

- `pub fn new(template: &Template, container: Option<Record>, container_id: Option<u32>, attributes: &[OrderedAttributeDict]) -> Result<Self, SkpWriteError>`
- `pub fn add_vertex(&mut self, template: &mut Template, point: Point3) -> Result<u32, SkpWriteError>`
- `pub fn add_edge(&mut self, template: &mut Template, start: u32, end: u32, layer: Option<i32>, flags: u8, curve: Option<u32>) -> Result<(u32, bool), SkpWriteError>`
- `pub fn add_face(&mut self, template: &mut Template, points: &[Point3], material: Option<i32>, layer: Option<i32>, back_material: Option<i32>, hidden: bool, holes: &[Vec<Point3>], edge_flags: u8, front_uv: Option<&[([f64; 3], [f64; 2])]>, back_uv: Option<&[([f64; 3], [f64; 2])]>, attributes: &[OrderedAttributeDict]) -> Result<u32, SkpWriteError>`
- `pub fn add_instance(&mut self, template: &mut Template, definition_container_id: u32, matrix13: &[f64; 13], definition_bounds: Option<[f64; 6]>, name: &str, material: Option<i32>, layer: Option<i32>, hidden: bool, attributes: &[OrderedAttributeDict], group: bool) -> Result<u32, SkpWriteError>`
- `pub fn add_text(&mut self, template: &mut Template, text: &str, point: Point3, label_point: Point3, leader_type: i32, arrow_type: i32, screen_position: Option<[f64; 2]>, display_leader: bool, layer: Option<i32>, hidden: bool) -> Result<u32, SkpWriteError>`
- `pub fn add_dimension(&mut self, template: &mut Template, p1: Point3, p2: Point3, normal: Point3, xaxis: Point3, offset: f64, axis: u32, layer: Option<i32>, hidden: bool, text: &str) -> Result<u32, SkpWriteError>`
- `pub fn add_guide_line(&mut self, template: &mut Template, point: Point3, direction: Point3, start_param: f64, end_param: f64, layer: Option<i32>, hidden: bool, attributes: &[OrderedAttributeDict]) -> Result<u32, SkpWriteError>`
- `pub fn add_guide_point(&mut self, template: &mut Template, position: Point3, layer: Option<i32>, hidden: bool, attributes: &[OrderedAttributeDict]) -> Result<u32, SkpWriteError>`
- `pub fn add_section_plane(&mut self, template: &mut Template, point: Point3, normal: Point3, name: &str, symbol: &str, active: bool, layer: Option<i32>, hidden: bool, locked: bool) -> Result<u32, SkpWriteError>`
- `pub fn add_curve_edges(&mut self, template: &mut Template, points: &[Point3], closed: bool, arc_frame: Option<&[f64; 16]>, layer: Option<i32>, flags: u8) -> Result<(u32, Vec<u32>), SkpWriteError>`
- `pub fn add_model_attributes(&mut self, attribute_dicts: &[OrderedAttributeDict]) -> Result<(), SkpWriteError>`
- `pub fn finalize(mut self) -> Record`

<a id="mod-cc_skp-create_vff-tlv"></a>

## `cc_skp::create_vff::tlv`

<sub>`crates/cc_skp/src/create_vff/tlv.rs`</sub>

Minimal record-tree primitives for the SketchUp VFF `model.dat` format.
A VFF `model.dat` is a single record tree: every record is a 16-bit tag, a
32-bit payload length, and the payload; a container's payload is exactly a
sequence of child records. Tags are stored little-endian, so the two bytes
`f4 01` are the tag written here as `0x01f4`.
Nothing here is specific to one template: a record keeps opaque bytes
unless its tag is one of the container tags the caller asks to walk into,
so an existing tree re-encodes byte-for-byte when it is not edited.

**Items:** [`RecordData`](#cc_skp-create_vff-tlv-recorddata) · [`Record`](#cc_skp-create_vff-tlv-record) · [`parse_records`](#cc_skp-create_vff-tlv-parse_records) · [`encode_records`](#cc_skp-create_vff-tlv-encode_records) · [`u32_bytes`](#cc_skp-create_vff-tlv-u32_bytes) · [`f64s`](#cc_skp-create_vff-tlv-f64s) · [`varint`](#cc_skp-create_vff-tlv-varint) · [`read_varint`](#cc_skp-create_vff-tlv-read_varint) · [`id_list`](#cc_skp-create_vff-tlv-id_list) · [`decode_id_list`](#cc_skp-create_vff-tlv-decode_id_list) · [`newell_normal`](#cc_skp-create_vff-tlv-newell_normal)

<a id="cc_skp-create_vff-tlv-recorddata"></a>

### enum `RecordData`

```rust
pub enum RecordData
```

One TLV record: either a leaf with `payload`, or a container with `children`.

**Traits:** `Clone`, `Debug`, `PartialEq`

**Variants**

- `Leaf(Vec<u8>)`
- `Container(Vec<Record>)`

<a id="cc_skp-create_vff-tlv-record"></a>

### struct `Record`

```rust
pub struct Record
```

One TLV record.

**Traits:** `Clone`, `Debug`, `PartialEq`

**Fields**

- `tag: u16`
- `data: RecordData`

**Methods**

- `pub fn leaf(tag: u16, payload: impl Into<Vec<u8>>) -> Self`

  A leaf record with an opaque payload.

- `pub fn container(tag: u16, children: Vec<Record>) -> Self`

  A container record whose payload is the encoded children.

- `pub fn value(&self) -> Vec<u8>`

  The encoded payload (children encoded first, when any).

- `pub fn encode(&self) -> Vec<u8>`

  Encode this record (tag, payload length, payload).

- `pub fn child(&self, tag: u16) -> Option<&Record>`

  First direct child with `tag`.

- `pub fn child_mut(&mut self, tag: u16) -> Option<&mut Record>`

  First direct child with `tag`, mutably.

- `pub fn children_mut(&mut self) -> Option<&mut Vec<Record>>`

  Mutable access to the child vector, when this is a container.

- `pub fn children(&self) -> Option<&Vec<Record>>`

  Read-only access to the child vector, when this is a container.

- `pub fn children_with(&self, tag: u16) -> Vec<&Record>`

  Every direct child with `tag`.

- `pub fn payload(&self) -> Option<&[u8]>`

  The leaf payload, if this is a leaf.


<a id="cc_skp-create_vff-tlv-parse_records"></a>

### fn `parse_records`

```rust
pub fn parse_records(data: &[u8], containers: &[u16], strict: bool) -> Result<Vec<Record>, String>
```

Parse `data` as a sequence of VFF records.
`containers` names the tags whose payload should be walked into; every
other tag is kept as opaque bytes. With `strict` the whole buffer has to
decode as records; a container whose payload does not decode exactly is
kept as a leaf instead of failing, which lets an unknown newer layout
survive a round trip.

<a id="cc_skp-create_vff-tlv-encode_records"></a>

### fn `encode_records`

```rust
pub fn encode_records(records: &[Record]) -> Vec<u8>
```

Encode a record sequence.

<a id="cc_skp-create_vff-tlv-u32_bytes"></a>

### fn `u32_bytes`

```rust
pub fn u32_bytes(value: u32) -> Vec<u8>
```

A little-endian 32-bit unsigned integer.

<a id="cc_skp-create_vff-tlv-f64s"></a>

### fn `f64s`

```rust
pub fn f64s(values: &[f64]) -> Vec<u8>
```

A little-endian sequence of `f64`s.

<a id="cc_skp-create_vff-tlv-varint"></a>

### fn `varint`

```rust
pub fn varint(value: u64) -> Vec<u8>
```

Little-endian integer, exactly as wide as the value needs (1-8 bytes).

<a id="cc_skp-create_vff-tlv-read_varint"></a>

### fn `read_varint`

```rust
pub fn read_varint(payload: &[u8]) -> u64
```

Decode a little-endian variable-width integer.

<a id="cc_skp-create_vff-tlv-id_list"></a>

### fn `id_list`

```rust
pub fn id_list(ids: &[u64]) -> Vec<u8>
```

Encode the `<width: u8> <id>` list layout of a `0x138e` record.

<a id="cc_skp-create_vff-tlv-decode_id_list"></a>

### fn `decode_id_list`

```rust
pub fn decode_id_list(payload: &[u8]) -> Vec<u64>
```

Decode the `<width: u8> <id>` list layout.

<a id="cc_skp-create_vff-tlv-newell_normal"></a>

### fn `newell_normal`

```rust
pub fn newell_normal(points: &[[f64; 3]]) -> [f64; 3]
```

Polygon normal from the vertex order (Newell's method).

<a id="mod-cc_skp-create_vff-uv"></a>

## `cc_skp::create_vff::uv`

<sub>`crates/cc_skp/src/create_vff/uv.rs`</sub>

Per-face texture placement for the VFF writer.
SketchUp stores a positioned texture as a projective 3x3 matrix in the
face's attribute block (`0x05dd > 0x36b1 > 0x36b2 > 0x2710 > 0x2711`
front / `0x2712` back -> `0x2713 > 0x2715`). This module turns the
caller-facing "pin" form (three model points and the tile-space UV each
one lands on) into the matrix SketchUp 2025 writes, and wraps it in the
record tree.

**Items:** [`IDENTITY_MATRIX`](#cc_skp-create_vff-uv-identity_matrix) · [`T_UV_COORDS`](#cc_skp-create_vff-uv-t_uv_coords) · [`T_UV_EMPTY`](#cc_skp-create_vff-uv-t_uv_empty) · [`T_UV_FRONT`](#cc_skp-create_vff-uv-t_uv_front) · [`T_UV_BACK`](#cc_skp-create_vff-uv-t_uv_back) · [`T_UV_SIDE`](#cc_skp-create_vff-uv-t_uv_side) · [`T_UV_FLAGS`](#cc_skp-create_vff-uv-t_uv_flags) · [`T_UV_MATRIX`](#cc_skp-create_vff-uv-t_uv_matrix) · [`T_UV_OFFSET`](#cc_skp-create_vff-uv-t_uv_offset) · [`T_UV_PINS`](#cc_skp-create_vff-uv-t_uv_pins) · [`face_uv_basis`](#cc_skp-create_vff-uv-face_uv_basis) · [`invert3`](#cc_skp-create_vff-uv-invert3) · [`uv_matrix_from_pins`](#cc_skp-create_vff-uv-uv_matrix_from_pins) · [`uv_attribute`](#cc_skp-create_vff-uv-uv_attribute)

<a id="cc_skp-create_vff-uv-identity_matrix"></a>

### const `IDENTITY_MATRIX`

```rust
pub const IDENTITY_MATRIX: [f64; 9]
```

<a id="cc_skp-create_vff-uv-t_uv_coords"></a>

### const `T_UV_COORDS`

```rust
pub const T_UV_COORDS: u16
```

<a id="cc_skp-create_vff-uv-t_uv_empty"></a>

### const `T_UV_EMPTY`

```rust
pub const T_UV_EMPTY: u16
```

<a id="cc_skp-create_vff-uv-t_uv_front"></a>

### const `T_UV_FRONT`

```rust
pub const T_UV_FRONT: u16
```

<a id="cc_skp-create_vff-uv-t_uv_back"></a>

### const `T_UV_BACK`

```rust
pub const T_UV_BACK: u16
```

<a id="cc_skp-create_vff-uv-t_uv_side"></a>

### const `T_UV_SIDE`

```rust
pub const T_UV_SIDE: u16
```

<a id="cc_skp-create_vff-uv-t_uv_flags"></a>

### const `T_UV_FLAGS`

```rust
pub const T_UV_FLAGS: u16
```

<a id="cc_skp-create_vff-uv-t_uv_matrix"></a>

### const `T_UV_MATRIX`

```rust
pub const T_UV_MATRIX: u16
```

<a id="cc_skp-create_vff-uv-t_uv_offset"></a>

### const `T_UV_OFFSET`

```rust
pub const T_UV_OFFSET: u16
```

<a id="cc_skp-create_vff-uv-t_uv_pins"></a>

### const `T_UV_PINS`

```rust
pub const T_UV_PINS: u16
```

<a id="cc_skp-create_vff-uv-face_uv_basis"></a>

### fn `face_uv_basis`

```rust
pub fn face_uv_basis(normal: [f64; 3]) -> ([f64; 3], [f64; 3])
```

The (xr, yr) plane basis SketchUp projects textures with.

<a id="cc_skp-create_vff-uv-invert3"></a>

### fn `invert3`

```rust
pub fn invert3(matrix: &[f64; 9]) -> Result<[f64; 9], String>
```

Inverse of a row-major 3x3; fails on a singular matrix.

<a id="cc_skp-create_vff-uv-uv_matrix_from_pins"></a>

### fn `uv_matrix_from_pins`

```rust
pub fn uv_matrix_from_pins(pins: &[([f64; 3], [f64; 2])], normal: [f64; 3], tile_width: f64, tile_height: f64) -> Result<[f64; 9], String>
```

The stored 9-double matrix for three model-point/UV pins (UV in tiles).

<a id="cc_skp-create_vff-uv-uv_attribute"></a>

### fn `uv_attribute`

```rust
pub fn uv_attribute(front: Option<&[f64; 9]>, back: Option<&[f64; 9]>) -> Record
```

The `0x2710` coordinates record holding a face's texture placement.

<a id="mod-cc_skp-curves"></a>

## `cc_skp::curves`

<sub>`crates/cc_skp/src/curves.rs`</sub>

Loose-edge chaining and analytic-arc recovery, shared by the baked and the
instanced scene builders (Python port extension: `openskp/_curves.py`; the
C++ port has no equivalent).
Loose edges - edges no face uses - are how SketchUp stores drawing
geometry (a facade elevation, a section outline). Edges bounding a face are
already represented by that face's mesh and are not emitted again.
The run order follows the Python reference exactly, including the
iteration order of the CPython `set` it walks a curve's edges from (see
`py_set_order`), so a run comes out in the same direction there and here.

**Items:** [`INCHES_TO_M`](#cc_skp-curves-inches_to_m) · [`LooseRun`](#cc_skp-curves-looserun) · [`PreparedCurveRun`](#cc_skp-curves-preparedcurverun) · [`PreparedDefCurves`](#cc_skp-curves-prepareddefcurves) · [`round6`](#cc_skp-curves-round6) · [`py_set_order`](#cc_skp-curves-py_set_order) · [`majority_layer`](#cc_skp-curves-majority_layer) · [`chain_loose_edges_with_hidden`](#cc_skp-curves-chain_loose_edges_with_hidden) · [`index_edge_curves`](#cc_skp-curves-index_edge_curves) · [`prepare_def_curves`](#cc_skp-curves-prepare_def_curves) · [`solve_run_arc_indexed`](#cc_skp-curves-solve_run_arc_indexed)

<a id="cc_skp-curves-inches_to_m"></a>

### const `INCHES_TO_M`

```rust
pub const INCHES_TO_M: f64
```

Inches to metres.

<a id="cc_skp-curves-looserun"></a>

### struct `LooseRun`

```rust
pub struct LooseRun
```

One chained run of loose edges: its edges in walk order, the vertex ids
along it, and whether it returns to its first vertex (which is then NOT
repeated at the end).

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`, `Default`

**Fields**

- `edge_ids: Vec<EntityId>`
- `vertex_ids: Vec<EntityId>`
- `closed: bool`

<a id="cc_skp-curves-preparedcurverun"></a>

### struct `PreparedCurveRun`

```rust
pub(crate) struct PreparedCurveRun
```

**Traits:** `Clone`

**Fields**

- `edge_ids: Vec<EntityId>`
- `local_verts: Vec<Vec3>`
- `closed: bool`
- `explicit_layer: Option<String>`

<a id="cc_skp-curves-prepareddefcurves"></a>

### struct `PreparedDefCurves`

```rust
pub(crate) struct PreparedDefCurves
```

**Traits:** `Clone`, `Default`

**Fields**

- `runs: Vec<PreparedCurveRun>`
- `curve_edge_counts: HashMap<EntityId, usize>`

<a id="cc_skp-curves-round6"></a>

### fn `round6`

```rust
pub fn round6(x: f64) -> f64
```

Python's `round(x, 6)`: the double nearest the decimal rounding of `x`'s
exact value to 6 places, ties to even.

<a id="cc_skp-curves-py_set_order"></a>

### fn `py_set_order`

```rust
pub fn py_set_order(keys: &[EntityId]) -> Vec<EntityId>
```

The iteration order of CPython's `set(keys)` for integer keys
(`Objects/setobject.c`: open addressing with 9 linear probes, then
perturbed probing; the table grows 4x once 3/5 full). Duplicates keep their
first occurrence.

<a id="cc_skp-curves-majority_layer"></a>

### fn `majority_layer`

```rust
pub(crate) fn majority_layer(ids: impl Iterator<Item = Option<EntityId>>) -> Option<EntityId>
```

The majority layer id (first wins a tie) among `ids`, ignoring absent and
zero ids; `None` when there is none.

<a id="cc_skp-curves-chain_loose_edges_with_hidden"></a>

### fn `chain_loose_edges_with_hidden`

```rust
pub(crate) fn chain_loose_edges_with_hidden(b: &GeometryBuilder, include_hidden: bool) -> Vec<LooseRun>
```

Turns a definition's *loose* edges into polyline runs, optionally including
edges carrying SketchUp's own "Hide" flag.

<a id="cc_skp-curves-index_edge_curves"></a>

### fn `index_edge_curves`

```rust
pub(crate) fn index_edge_curves(b: &GeometryBuilder) -> HashMap<EntityId, usize>
```

<a id="cc_skp-curves-prepare_def_curves"></a>

### fn `prepare_def_curves`

```rust
pub(crate) fn prepare_def_curves(p: &RawParsed, b: &GeometryBuilder, include_hidden: bool) -> PreparedDefCurves
```

<a id="cc_skp-curves-solve_run_arc_indexed"></a>

### fn `solve_run_arc_indexed`

```rust
pub(crate) fn solve_run_arc_indexed(b: &GeometryBuilder, eids: &[EntityId], matrix: Option<&[f64]>, pts: &[Vec3], closed: bool, curve_edge_counts: Option<&HashMap<EntityId, usize>>) -> Option<CurveArc>
```

<a id="mod-cc_skp-deflate"></a>

## `cc_skp::deflate`

<sub>`crates/cc_skp/src/deflate.rs`</sub>

A small pure-Rust DEFLATE (RFC 1951) / zlib (RFC 1950) compressor:
hash-chain LZ77 with optional one-step lazy matching, and per block the
cheapest of stored / fixed-Huffman / dynamic-Huffman coding.
Output is valid DEFLATE but not byte-identical to miniz's `tdefl`.

**Items:** [`deflate_raw`](#cc_skp-deflate-deflate_raw) · [`zlib_compress`](#cc_skp-deflate-zlib_compress)

<a id="cc_skp-deflate-deflate_raw"></a>

### fn `deflate_raw`

```rust
pub fn deflate_raw(data: &[u8], level: u32) -> Vec<u8>
```

Compresses `data` into a raw DEFLATE stream. `level` 0 stores; 1-10 trade
speed for ratio (longer hash chains, lazy matching from 4).

<a id="cc_skp-deflate-zlib_compress"></a>

### fn `zlib_compress`

```rust
pub fn zlib_compress(data: &[u8], level: u32) -> Vec<u8>
```

Compresses `data` into a zlib stream (2-byte header, DEFLATE, Adler-32).

<a id="mod-cc_skp-earcut"></a>

## `cc_skp::earcut`

<sub>`crates/cc_skp/src/earcut.rs`</sub>

2D ear-clipping polygon triangulation with hole support, ported from
Mapbox's "earcut" (https://github.com/mapbox/earcut) — the same algorithm
used by the Python, TypeScript, .NET, Dart, and C++ ports.
Arena-indexed (zero `unsafe`, zero heap pointer cycles), O(n log n) with
Z-order spatial hashing for large polygons, and proper Eberly hole
bridging (sorted left-to-right with ray-cast visibility checks). When two
or more hole loops genuinely overlap, falls back to triangulating the outer
boundary alone and discarding triangles whose centroid lies inside any
hole (openskp#285).
ISC License
Copyright (c) 2026, Mapbox
Permission to use, copy, modify, and/or distribute this software for any purpose
with or without fee is hereby granted, provided that the above copyright notice
and this permission notice appear in all copies.
THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES WITH
REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND
FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT,
INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS
OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER
TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF
THIS SOFTWARE.

**Items:** [`EarPoint`](#cc_skp-earcut-earpoint) · [`MAX_EAR_VERTICES`](#cc_skp-earcut-max_ear_vertices) · [`MAX_CLIP_WORK`](#cc_skp-earcut-max_clip_work) · [`earcut_2d`](#cc_skp-earcut-earcut_2d)

<a id="cc_skp-earcut-earpoint"></a>

### struct `EarPoint`

```rust
pub struct EarPoint
```

One projected 2D vertex, tagged with the source vertex id.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Default`

**Fields**

- `x: f64`
- `y: f64`
- `id: EntityId`

<a id="cc_skp-earcut-max_ear_vertices"></a>

### const `MAX_EAR_VERTICES`

```rust
pub const MAX_EAR_VERTICES: usize
```

Most vertices (all loops of a face) ear clipped; a larger face is fanned
from the first vertex of its outer loop instead, its holes left out
(exact for convex outlines, and bounded for any): checking holes for
overlaps and bridging them cost the square of the vertices.

<a id="cc_skp-earcut-max_clip_work"></a>

### const `MAX_CLIP_WORK`

```rust
pub const MAX_CLIP_WORK: usize
```

Most steps (vertices looked at) one face is clipped with; what is left of
it past them is fanned. Looking for a diagonal to split a ring that has no
ear costs the cube of its vertices.

<a id="cc_skp-earcut-earcut_2d"></a>

### fn `earcut_2d`

```rust
pub fn earcut_2d(loops: Vec<Vec<EarPoint>>) -> Vec<[EntityId; 3]>
```

Triangulates `loops[0]` (outer boundary) minus `loops[1..]` (holes),
returning vertex-id triples.

<a id="mod-cc_skp-edit"></a>

## `cc_skp::edit`

<sub>`crates/cc_skp/src/edit.rs`</sub>

Load an existing legacy-format `.skp` file and rebuild it as a new, independent
`SkpBuilder` (`edit.hpp` / `edit.cpp`, itself a port of Python's `openskp.edit`).
[`create`](mod@crate::create) only ever builds a brand-new file starting from the empty classic
v17 document built in code by `create::blank_document` - there is no way to append to or patch
an arbitrary existing file's bytes in place, because real SketchUp itself doesn't do that
either: it fully re-serializes the whole document on every save, so there is no stable
"original bytes + appended bytes" structure to target for a file this project didn't create.
This module takes the other viable approach instead: fully parse the existing file with this
crate's own reader, then *replay* everything it understood back through the
[`create`](mod@crate::create) public API (materials, layers, every component definition, every
face/instance, construction points and lines) to produce a brand-new file - not a byte-patched
copy of the original, but a freshly-built one with equivalent content, to which the caller can
add more geometry before saving.
**Adding more geometry after the fact.** The returned builder can take more `add_face`/
`add_circle`/`add_instance`/etc. calls, and every material/layer the source had is already
reachable via `SkpBuilder::materials_by_name`/`SkpBuilder::layers_by_name`;
`OpenExistingResult::definitions` maps each component definition's name to its handle, for
placing more instances of something the source already defined. What the returned builder can
no longer do is register a genuinely NEW material, layer, or component definition/group - the
writer's own file-format ordering requirement (materials/layers/definitions must all be
finalized before any geometry is written) is already satisfied by the time replay finishes
writing the source's own root-level geometry (which happens for any source file with root-level
content - in practice, almost always), so `add_material`/`add_layer`/
`add_component_definition`/`add_group` all fail with `SkpWriteError` on the returned builder
in that case. Build anything new into a separate [`create()`](crate::create::create) call
instead.
**Scope and known fidelity gaps** (every gap here is a genuine, deliberately-scoped limitation
carried over from the Python port, not an oversight):

* Only a **legacy-format** (SketchUp 3 to 2020) source file is accepted - the writer never
  writes any other format, so a modern VFF (2021+) source can't be faithfully round-tripped
  through it.
* Per-edge `hidden`/`soft`/`smooth` flags are applied per-FACE, not per-edge (an "any edge in
  this boundary has the flag" approximation) - `add_face` can only set these uniformly for
  every edge it newly declares in one call, the same limitation any user of that API has.
* A positioned texture is replayed via 3 sample-point correspondences fitted to an affine map
  (see `FaceOptions::front_uv`/`FaceOptions::back_uv`) - exact at those 3 points, but a
  genuinely projective (4-pin/distorted) source mapping won't interpolate identically between
  them. A *projected* (draped) texture has no equivalent at all and falls back to the default
  projection.
* A colorized (tinted) material variant is replayed as its plain source texture, losing the
  tint.
* Section planes, text entities, and dimensions aren't carried over at all.
* A circle/arc/polyline's original `CArcCurve`/`CCurve` grouping is lost - a round-tripped
  circle becomes an ordinary straight-edged face.
* Standalone per-edge custom attributes aren't reproduced (edges are emitted implicitly from
  face boundaries); model, definition, instance, group, face, material, and layer (including
  `Layer0`) attribute dictionaries are preserved across all 13 classic value types.
Every one of these gaps is surfaced in the returned `warnings` list wherever it actually
affected the specific source file being replayed, not just documented here.

**Items:** [`OpenExistingResult`](#cc_skp-edit-openexistingresult) · [`OpenExistingError`](#cc_skp-edit-openexistingerror) · [`EdgeMap`](#cc_skp-edit-edgemap) · [`build_edge_map`](#cc_skp-edit-build_edge_map) · [`reconstruct_loop_vertices`](#cc_skp-edit-reconstruct_loop_vertices) · [`face_uv_basis`](#cc_skp-edit-face_uv_basis) · [`non_collinear_triple`](#cc_skp-edit-non_collinear_triple) · [`open_existing`](#cc_skp-edit-open_existing)

<a id="cc_skp-edit-openexistingresult"></a>

### struct `OpenExistingResult`

```rust
pub struct OpenExistingResult
```

Result of `open_existing`.

**Traits:** `Debug`

**Fields**

- `builder: SkpBuilder`

  Ready for more `add_face`/`add_circle`/`add_instance`/etc. calls before
  `SkpBuilder::save`. Every material and layer the source file had is already reachable via
  `SkpBuilder::materials_by_name`/`SkpBuilder::layers_by_name`.

- `warnings: Vec<String>`

  Anything from the source file that couldn't be faithfully reproduced - see the module docs
  for the exact, deliberately-scoped gaps this draws from.

- `definitions: BTreeMap<String, DefinitionHandle>`

  Maps each replayed component definition's own name to its (already-closed) definition, so
  the caller can place additional instances of something the source file already defined via
  `builder.add_instance(definitions["Wheel"], &options)`. If two source definitions share a
  name, the later one (by entity id) wins - real SketchUp allows duplicate component names;
  only this convenience lookup needs them unique. Definitions with an empty name are not
  reachable through this map (but are still replayed and instantiable through their
  instances).


<a id="cc_skp-edit-openexistingerror"></a>

### enum `OpenExistingError`

```rust
pub enum OpenExistingError
```

Why `open_existing` failed. The C++ port throws one of two exception types; this keeps them
apart.

**Traits:** `Debug`, `fmt::Display`, `Error`, `From<SkpWriteError>`, `From<SkpParseError>`

**Variants**

- `Write(SkpWriteError)`

  The file can't be read, isn't a legacy-format file, or replaying it through the writer
  failed (C++ `SkpWriteError`).

- `Parse(SkpParseError)`

  The reader rejected the file (C++ `SkpParseError`).


<a id="cc_skp-edit-edgemap"></a>

### type alias `EdgeMap`

```rust
pub(crate) type EdgeMap = BTreeMap<EntityId, (EntityId, EntityId)>
```

<a id="cc_skp-edit-build_edge_map"></a>

### fn `build_edge_map`

```rust
pub(crate) fn build_edge_map(defn: &Definition) -> EdgeMap
```

<a id="cc_skp-edit-reconstruct_loop_vertices"></a>

### fn `reconstruct_loop_vertices`

```rust
pub(crate) fn reconstruct_loop_vertices(lp: &[CoEdge], edges: &EdgeMap) -> Vec<EntityId>
```

<a id="cc_skp-edit-face_uv_basis"></a>

### fn `face_uv_basis`

```rust
pub(crate) fn face_uv_basis(n: Point3) -> (Point3, Point3)
```

<a id="cc_skp-edit-non_collinear_triple"></a>

### fn `non_collinear_triple`

```rust
pub(crate) fn non_collinear_triple(points: &[Point3]) -> Option<[Point3; 3]>
```

`front_uv`/`back_uv` need exactly 3 correspondences whose (u, v) values are NOT collinear (an
affine fit is impossible otherwise) - real faces can have a "flat" vertex (three consecutive
vertices genuinely collinear in 3D), which `points[0..2]` alone isn't guaranteed to avoid.
Search for the first non-collinear triple - an affine map preserves collinearity, so a
non-collinear triple in 3D is also non-collinear in (u, v).

<a id="cc_skp-edit-open_existing"></a>

### fn `open_existing`

```rust
pub fn open_existing(path: impl AsRef<Path>) -> Result<OpenExistingResult, OpenExistingError>
```

Parse `path` (a legacy-format `.skp` file) and rebuild it as a new `SkpBuilder`, replaying
materials, layers, every component definition, and all root-level geometry/instances. See the
module docs for exactly what is and isn't reproduced.
Fails with `OpenExistingError::Write` if `path` can't be read or isn't a legacy-format file
(or replay fails), and with `OpenExistingError::Parse` if the reader rejects it.

<a id="mod-cc_skp-errors"></a>

## `cc_skp::errors`

<sub>`crates/cc_skp/src/errors.rs`</sub>

Structured parse errors (`errors.hpp` / `errors.cpp`).

**Items:** [`ErrorCause`](#cc_skp-errors-errorcause) · [`SkpParseError`](#cc_skp-errors-skpparseerror) · [`Result`](#cc_skp-errors-result)

<a id="cc_skp-errors-errorcause"></a>

### type alias `ErrorCause`

```rust
pub type ErrorCause = Arc<dyn Error + Send + Sync + 'static>
```

The underlying error an `SkpParseError` wraps (C++'s `std::exception_ptr`).

<a id="cc_skp-errors-skpparseerror"></a>

### struct `SkpParseError`

```rust
pub struct SkpParseError(Box<Inner>)
```

A parse failure with optional context: the pipeline stage, the record being
processed, its tag/offset, the definition, and the underlying cause.
`Display` renders the same text as the C++ `what()`:
`message | stage=... | record=r/t | tag=... | offset=0x... | definitionId=...`.

**Traits:** `Clone`, `fmt::Display`, `fmt::Debug`, `Error`

**Methods**

- `pub fn new(message: impl Into<String>) -> Self`

  An error with just a message.

- `pub fn at_stage(message: impl Into<String>, stage: ParseStage) -> Self`

  An error with a message and the stage it happened in.

- `pub fn with_context(message: impl Into<String>, stage: Option<ParseStage>, record_index: Option<u64>, total_records: Option<u64>, tag: Option<String>, offset: Option<u64>, definition_id: Option<i64>, cause: Option<ErrorCause>) -> Self`

  Every field at once, in the C++ constructor's order.

- `pub fn with_stage(mut self, stage: ParseStage) -> Self`
- `pub fn with_record(mut self, index: u64, total: u64) -> Self`
- `pub fn with_tag(mut self, tag: impl Into<String>) -> Self`
- `pub fn with_offset(mut self, offset: u64) -> Self`
- `pub fn with_definition_id(mut self, id: i64) -> Self`
- `pub fn with_cause<E: Error + Send + Sync + 'static>(mut self, cause: E) -> Self`
- `pub fn with_cause_arc(mut self, cause: ErrorCause) -> Self`
- `pub fn message(&self) -> &str`

  The bare message, without the formatted context.

- `pub fn stage(&self) -> Option<ParseStage>`
- `pub fn record_index(&self) -> Option<u64>`
- `pub fn total_records(&self) -> Option<u64>`
- `pub fn tag(&self) -> Option<&str>`
- `pub fn offset(&self) -> Option<u64>`
- `pub fn definition_id(&self) -> Option<i64>`
- `pub fn cause(&self) -> Option<&ErrorCause>`

  The wrapped underlying error, if any.

- `pub fn what(&self) -> String`

  The full formatted text (C++ `what()`).


<a id="cc_skp-errors-result"></a>

### type alias `Result`

```rust
pub type Result<T, E = SkpParseError> = std::result::Result<T, E>
```

Crate-wide result alias.

<a id="mod-cc_skp-face_groups"></a>

## `cc_skp::face_groups`

<sub>`crates/cc_skp/src/face_groups.rs`</sub>

Local-space face grouping shared by the baked (`scene_build.rs`) and
instanced (`instanced_scene_build.rs`) scene builders (`face_groups.hpp` /
`face_groups.cpp`).
A definition's faces are grouped by resolved (color, double_sided, texture)
identity in DEFINITION-LOCAL space (inches, SketchUp Z-up): exactly what
the baked builder assembles just before applying an instance's world
matrix, and exactly what the instanced builder keeps local and puts on the
node instead. One implementation keeps the two paths agreeing on
triangulation, UV seams, normals and front/back handling.
An unpainted face side inherits `fallback_material` (texture image, tile
size and opacity included) from an enclosing painted component or group;
when nothing up the instance path is painted, its color falls back to
`fallback_color` / `fallback_back_color`. Opacity is kept at full `f64`
precision alongside the 3-component RGB key, matching Python's
`_face_groups.py`.

**Items:** [`FaceColorKey`](#cc_skp-face_groups-facecolorkey) · [`transparency_bits`](#cc_skp-face_groups-transparency_bits) · [`GroupKey`](#cc_skp-face_groups-groupkey) · [`FaceVKey`](#cc_skp-face_groups-facevkey) · [`Group`](#cc_skp-face_groups-group) · [`find_material`](#cc_skp-face_groups-find_material) · [`material_color`](#cc_skp-face_groups-material_color) · [`material_transparency`](#cc_skp-face_groups-material_transparency) · [`default_color`](#cc_skp-face_groups-default_color) · [`unpainted_style_colors`](#cc_skp-face_groups-unpainted_style_colors) · [`sniff_image_mime`](#cc_skp-face_groups-sniff_image_mime) · [`describe_image_format`](#cc_skp-face_groups-describe_image_format) · [`original_image_mime`](#cc_skp-face_groups-original_image_mime) · [`TextureRegistry`](#cc_skp-face_groups-textureregistry) · [`FaceGroupContext`](#cc_skp-face_groups-facegroupcontext) · [`invert_3x3`](#cc_skp-face_groups-invert_3x3) · [`UV_VERTICAL_TOLERANCE`](#cc_skp-face_groups-uv_vertical_tolerance) · [`face_uv_basis`](#cc_skp-face_groups-face_uv_basis) · [`compute_face_uv`](#cc_skp-face_groups-compute_face_uv) · [`build_local_face_groups`](#cc_skp-face_groups-build_local_face_groups)

<a id="cc_skp-face_groups-facecolorkey"></a>

### type alias `FaceColorKey`

```rust
pub type FaceColorKey = [i32; 3]
```

Color key: (r, g, b).

<a id="cc_skp-face_groups-transparency_bits"></a>

### fn `transparency_bits`

```rust
pub fn transparency_bits(v: f64) -> u64
```

Canonical `f64` bit pattern for an opacity in `[0.0, 1.0]` with `-0.0`
normalized to `+0.0`.

<a id="cc_skp-face_groups-groupkey"></a>

### struct `GroupKey`

```rust
pub struct GroupKey
```

A face group's identity. Ordered like the C++ `std::tie(color,
transparency, double_sided, texture_index, unpainted_back, colorized,
colorize_type, material_name, avg_rgb)` (an absent texture sorts first).

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`, `Hash`, `PartialOrd`, `Ord`, `Default`

**Fields**

- `color: FaceColorKey`
- `transparency_bits: u64`
- `double_sided: bool`
- `texture_index: Option<usize>`

  The texture is part of the identity, not just the color: two different
  images can average to the same RGB.

- `unpainted_back: bool`

  True for the reverse-wound back primitive of a face with no paint on
  either side when front and back fallback colours differ.

- `colorized: bool`
- `colorize_type: i32`
- `material_name: String`
- `avg_rgb: Option<[u8; 3]>`

**Methods**

- `pub fn transparency(&self) -> f64`

  The group's full-precision opacity in `[0.0, 1.0]`.


<a id="cc_skp-face_groups-facevkey"></a>

### type alias `FaceVKey`

```rust
pub type FaceVKey = (EntityId, u64, u64, i64, i64, i64)
```

A vertex is keyed by (source vertex id, u, v, quantized normal): UVs and
hard-edge normals are per-face, so a position shared by two faces that
disagree on texture mapping or face normal becomes two output vertices
instead of averaging normals across a hard edge (#850). The UV doubles are
stored as bits with `-0.0` folded into `0.0`, matching the C++ `std::map`'s
`<` equivalence.

<a id="cc_skp-face_groups-group"></a>

### struct `Group`

```rust
pub struct Group
```

One group's local-space mesh. `verts`, `uvs` and `normals` (accumulated,
unnormalised) are aligned by output vertex index.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `verts: Vec<Vec3>`
- `uvs: Vec<[f32; 2]>`
- `tris: Vec<[usize; 3]>`
- `back_triangles: Vec<u32>`
- `normals: Vec<Vec3>`

<a id="cc_skp-face_groups-find_material"></a>

### fn `find_material`

```rust
pub fn find_material(parsed: &RawParsed, id: Option<EntityId>) -> Option<&RawMaterial>
```

The material a face (or instance) material id names: by name first, then
by material folder.

<a id="cc_skp-face_groups-material_color"></a>

### fn `material_color`

```rust
pub fn material_color(material: Option<&RawMaterial>) -> Option<FaceColorKey>
```

A material's RGB color key.

<a id="cc_skp-face_groups-material_transparency"></a>

### fn `material_transparency`

```rust
pub fn material_transparency(material: Option<&RawMaterial>) -> f64
```

A material's full-precision opacity in `[0.0, 1.0]`. Combines the RGBA
color record's alpha byte and the XML material's transparency; the
untouched one defaults to fully opaque.

<a id="cc_skp-face_groups-default_color"></a>

### fn `default_color`

```rust
pub fn default_color(parsed: &RawParsed, layer: &str) -> FaceColorKey
```

The layer's color (or SketchUp's default grey).

<a id="cc_skp-face_groups-unpainted_style_colors"></a>

### fn `unpainted_style_colors`

```rust
pub fn unpainted_style_colors(parsed: &RawParsed, unpainted_faces: &str) -> Result<Option<(FaceColorKey, FaceColorKey)>, SkpParseError>
```

Front and back face colours from the model's rendering options (`"style"`),
or `None` when `"tag"` is requested or the file carries no face colours.

<a id="cc_skp-face_groups-sniff_image_mime"></a>

### fn `sniff_image_mime`

```rust
pub fn sniff_image_mime(data: &[u8]) -> Option<&'static str>
```

An image's MIME type from its magic bytes; `None` for anything glTF cannot
carry (glTF only allows PNG and JPEG).

<a id="cc_skp-face_groups-describe_image_format"></a>

### fn `describe_image_format`

```rust
pub(crate) fn describe_image_format(data: &[u8], filename: &str) -> String
```

<a id="cc_skp-face_groups-original_image_mime"></a>

### fn `original_image_mime`

```rust
pub(crate) fn original_image_mime(data: &[u8]) -> Option<&'static str>
```

Real MIME type of a known non-PNG/JPEG texture format from its byte
signature (or TGA footer), or `None` when unrecognized.

<a id="cc_skp-face_groups-textureregistry"></a>

### struct `TextureRegistry`

```rust
pub struct TextureRegistry
```

The scene's texture table, deduplicated by full byte content (the builders'
`texture_index_for`): the same image routinely backs several materials,
while equal-size PNGs/TIFFs share their 16-byte header and must stay
distinct. Checks `(ptr, len)` identity first so repeated face lookups stay
O(1).

**Traits:** `Debug`, `Clone`, `Default`

**Fields**

- `textures: Vec<SceneTexture>`

*Some fields are private.*

**Methods**

- `pub fn from_options(options: &crate::observability::ParseOptions) -> Self`

  Creates a registry configured with the scene build's `ParseOptions`.

- `pub fn index_for(&mut self, material: Option<&RawMaterial>) -> Option<usize>`

  The texture index for a material's image, registering it on first use;
  `None` when the material has no image the scene can carry.


<a id="cc_skp-face_groups-facegroupcontext"></a>

### struct `FaceGroupContext`

```rust
pub struct FaceGroupContext<'a>
```

What `build_local_face_groups` needs from its caller besides the builder.

**Fields**

- `texture_index_for: &'a mut dyn FnMut(Option<&RawMaterial>) -> Option<usize>`
- `fallback_color: FaceColorKey`

  Color an unpainted face front falls back to (the instance's inherited
  paint color, the model's front face color, or the effective layer's color).

- `fallback_back_color: Option<FaceColorKey>`

  Color an unpainted face back falls back to (`fallback_color` when `None`).

- `fallback_material: Option<&'a RawMaterial>`

  Material painted on the enclosing group/component, inherited whole
  (texture, tile size, transparency) by any unpainted face side.

- `use_face_tag_colors: bool`

  When `true`, an unpainted face side resolves its own tag's colour before
  falling back to `fallback_color` / `fallback_back_color` (#697).

- `include_hidden: bool`

  Whether faces carrying SketchUp's own "Hide" flag are emitted.

- `single_surface: bool`

  Emit each face once, double-sided, with its front side's paint.


<a id="cc_skp-face_groups-invert_3x3"></a>

### fn `invert_3x3`

```rust
pub fn invert_3x3(m: &[f64; 9]) -> [f64; 9]
```

Inverse of a row-major 3x3 matrix (cofactor / adjugate); the identity when
singular.

<a id="cc_skp-face_groups-uv_vertical_tolerance"></a>

### const `UV_VERTICAL_TOLERANCE`

```rust
pub const UV_VERTICAL_TOLERANCE: f64
```

Tilt sine below which a face counts as horizontal and its UV basis snaps
to the world axes (SDK-measured).

<a id="cc_skp-face_groups-face_uv_basis"></a>

### fn `face_uv_basis`

```rust
pub fn face_uv_basis(n: &Vec3) -> (Vec3, Vec3)
```

Face-plane basis (xr, yr) for UV projection from a unit face normal:
U = normalize(Z x n), V = n x U; horizontal faces use (X, Y), downward
ones (-X, +Y).

<a id="cc_skp-face_groups-compute_face_uv"></a>

### fn `compute_face_uv`

```rust
pub fn compute_face_uv(p: &Vec3, xr: &Vec3, yr: &Vec3, inv: Option<&[f64; 9]>, tile_w: f64, tile_h: f64) -> (f64, f64)
```

UV of local-space point `p` (inches) on a face with plane basis
(`xr`, `yr`), the inverted per-face uv_transform (or `None` for the
default projection) and the material's tile size.

<a id="cc_skp-face_groups-build_local_face_groups"></a>

### fn `build_local_face_groups`

```rust
pub fn build_local_face_groups(parsed: &RawParsed, b: &GeometryBuilder, ctx: &mut FaceGroupContext<'_>) -> Result<Vec<(GroupKey, Group)>, Error>
```

Groups a definition's faces by resolved material identity, in local space,
preserving first-encounter (face-order) group ordering to match Python's
insertion-ordered dict.
A face whose front and back resolve to the same material, or are both
unpainted with the same color, is emitted once with `double_sided` set;
a face whose sides differ is emitted as two single-sided triangle sets
(one normal-wound front, one reverse-wound back) so each side keeps its
own material and color.
Fails (`OutOfRange`, the C++ `map::at`) when a triangle references a
vertex the builder does not have.

<a id="mod-cc_skp-glb_textures"></a>

## `cc_skp::glb_textures`

<sub>`crates/cc_skp/src/glb_textures.rs`</sub>

Colorized texture baking, built-in PNG decode/encode (on top of in-tree
`inflate` / `deflate` / `zip`), and header-level
pixel-count limits.

**Items:** [`MAX_COLORIZE_BLOCK_PIXELS`](#cc_skp-glb_textures-max_colorize_block_pixels) · [`MAX_DECODE_TEXTURE_PIXELS`](#cc_skp-glb_textures-max_decode_texture_pixels) · [`DecodedRgbaImage`](#cc_skp-glb_textures-decodedrgbaimage) · [`ImageCodec`](#cc_skp-glb_textures-imagecodec) · [`GltfTextureBakeStats`](#cc_skp-glb_textures-gltftexturebakestats) · [`read_jpeg_dimensions`](#cc_skp-glb_textures-read_jpeg_dimensions) · [`decode_png_rgba`](#cc_skp-glb_textures-decode_png_rgba) · [`encode_png_u8`](#cc_skp-glb_textures-encode_png_u8) · [`ResolvedMaterialTexture`](#cc_skp-glb_textures-resolvedmaterialtexture) · [`bake_scene_textures`](#cc_skp-glb_textures-bake_scene_textures)

<a id="cc_skp-glb_textures-max_colorize_block_pixels"></a>

### const `MAX_COLORIZE_BLOCK_PIXELS`

```rust
pub const MAX_COLORIZE_BLOCK_PIXELS: usize
```

Maximum pixels per `f32` colorize row-block (`262,144` pixels).

<a id="cc_skp-glb_textures-max_decode_texture_pixels"></a>

### const `MAX_DECODE_TEXTURE_PIXELS`

```rust
pub const MAX_DECODE_TEXTURE_PIXELS: u64
```

Maximum decoded image size (`178,956,970` pixels, matching Python/Pillow,
C++, TypeScript, .NET, and Dart).

<a id="cc_skp-glb_textures-decodedrgbaimage"></a>

### struct `DecodedRgbaImage`

```rust
pub struct DecodedRgbaImage
```

Decoded 8-bit RGBA image (`width * height * 4` bytes, row-major).

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`

**Fields**

- `width: u32`
- `height: u32`
- `rgba: Vec<u8>`

<a id="cc_skp-glb_textures-imagecodec"></a>

### trait `ImageCodec`

```rust
pub trait ImageCodec: Send + Sync
```

Synchronous codec hook used to decode and re-encode colorized JPEG textures
during scene building and GLB export (PNG textures are decoded and encoded
natively in-tree).

**Implemented by (1):** `cc_skp::glb_textures::(D, E)`

**Required and provided items**

- `fn decode(&self, data: &[u8], mime_type: &str) -> Result<DecodedRgbaImage, String>`

  Decodes compressed image bytes (such as `"image/jpeg"`) into row-major
  8-bit RGBA pixels (`width * height * 4` bytes).

- `fn encode(&self, rgba: &[u8], width: u32, height: u32, mime_type: &str, quality: u8) -> Result<Vec<u8>, String>`

  Encodes row-major 8-bit RGBA pixels (`width * height * 4` bytes) into
  compressed image bytes (such as `"image/jpeg"` at `quality`).


<a id="cc_skp-glb_textures-gltftexturebakestats"></a>

### struct `GltfTextureBakeStats`

```rust
pub struct GltfTextureBakeStats
```

Internal counters exposed for white-box caching tests.

**Traits:** `Debug`, `Default`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Fields**

- `decode_calls: usize`
- `colorize_calls: usize`

<a id="cc_skp-glb_textures-read_jpeg_dimensions"></a>

### fn `read_jpeg_dimensions`

```rust
pub fn read_jpeg_dimensions(data: &[u8]) -> Option<(u32, u32)>
```

Reads JPEG frame `(width, height)` from its `SOF` marker before `SOS`.

<a id="cc_skp-glb_textures-decode_png_rgba"></a>

### fn `decode_png_rgba`

```rust
pub fn decode_png_rgba(data: &[u8]) -> Result<DecodedRgbaImage, String>
```

Decodes PNG bytes into 8-bit RGBA pixels using in-tree `zlib_decompress_capped`.
Enforces `MAX_DECODE_TEXTURE_PIXELS` on `IHDR` before decompressing `IDAT`.

<a id="cc_skp-glb_textures-encode_png_u8"></a>

### fn `encode_png_u8`

```rust
pub fn encode_png_u8(pixels: &[u8], width: u32, height: u32, channels: usize) -> Result<Vec<u8>, String>
```

Encodes 8-bit RGB (`channels == 3`) or RGBA (`channels == 4`) pixels to PNG
using adaptive scanline filtering and in-tree `zlib_compress`.

<a id="cc_skp-glb_textures-resolvedmaterialtexture"></a>

### struct `ResolvedMaterialTexture`

```rust
pub(crate) struct ResolvedMaterialTexture
```

**Traits:** `Clone`, `Copy`

**Fields**

- `image_index: usize`
- `baked: bool`

<a id="cc_skp-glb_textures-bake_scene_textures"></a>

### fn `bake_scene_textures`

```rust
pub(crate) fn bake_scene_textures(raw_textures: &mut Vec<SceneTexture>, materials: &mut [GltfMaterial], log: Option<&Arc<LogFn>>, image_codec: Option<&Arc<dyn ImageCodec>>, mut stats: Option<&mut GltfTextureBakeStats>)
```

<a id="mod-cc_skp-inflate"></a>

## `cc_skp::inflate`

<sub>`crates/cc_skp/src/inflate.rs`</sub>

Pure-Rust DEFLATE (RFC 1951) and zlib (RFC 1950) decoder, replacing the
parts of miniz's `tinfl` / `mz_uncompress` the reader uses.
Validation follows tinfl: a Huffman code must be complete unless it uses at
most one symbol, a length-repeat code may not start the code-length list,
a distance may not reach before the start of the output, and a stored
block's LEN must match ~NLEN. Output can be capped; exceeding the cap is an
error (tinfl's non-wrapping output buffer).

**Items:** [`InflateError`](#cc_skp-inflate-inflateerror) · [`inflate_raw`](#cc_skp-inflate-inflate_raw) · [`adler32`](#cc_skp-inflate-adler32) · [`zlib_decompress`](#cc_skp-inflate-zlib_decompress) · [`zlib_decompress_capped`](#cc_skp-inflate-zlib_decompress_capped) · [`UncompressError`](#cc_skp-inflate-uncompresserror) · [`uncompress`](#cc_skp-inflate-uncompress)

<a id="cc_skp-inflate-inflateerror"></a>

### enum `InflateError`

```rust
pub enum InflateError
```

Why a stream failed to decode.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `fmt::Display`, `std::error::Error`

**Variants**

- `Truncated`

  The input ended before the stream did.

- `InvalidBlockType`

  Block type 3.

- `StoredLengthMismatch`

  A stored block's LEN is not the complement of NLEN.

- `InvalidCodeLengths`

  Over-subscribed / incomplete Huffman code, or a bad repeat code.

- `InvalidSymbol`

  A bit pattern or symbol that no valid code produces.

- `DistanceTooFar`

  A back-reference before the start of the output.

- `OutputLimit`

  The output would exceed the caller's cap.

- `BadZlibHeader`

  Bad zlib CMF/FLG header (or a preset dictionary).

- `Adler32Mismatch`

  zlib Adler-32 trailer mismatch.


<a id="cc_skp-inflate-inflate_raw"></a>

### fn `inflate_raw`

```rust
pub fn inflate_raw(input: &[u8], limit: usize) -> Result<Vec<u8>, InflateError>
```

Decodes a raw DEFLATE stream (no zlib wrapper). Fails with
`InflateError::OutputLimit` when the output would exceed `limit` bytes.

<a id="cc_skp-inflate-adler32"></a>

### fn `adler32`

```rust
pub fn adler32(data: &[u8]) -> u32
```

Adler-32 checksum.

<a id="cc_skp-inflate-zlib_decompress"></a>

### fn `zlib_decompress`

```rust
pub fn zlib_decompress(input: &[u8]) -> Result<Vec<u8>, InflateError>
```

Decodes a complete zlib stream (RFC 1950), verifying the Adler-32 trailer.
The output size is **not** limited: a small hostile stream can expand to
gigabytes. Use this only on input you trust (for example, data you just
compressed yourself); for untrusted input use `zlib_decompress_capped`.
The library itself never calls this on file data.

<a id="cc_skp-inflate-zlib_decompress_capped"></a>

### fn `zlib_decompress_capped`

```rust
pub fn zlib_decompress_capped(input: &[u8], limit: usize) -> Result<Vec<u8>, InflateError>
```

Decodes a complete zlib stream (RFC 1950) up to `limit` uncompressed bytes,
verifying the Adler-32 trailer.

<a id="cc_skp-inflate-uncompresserror"></a>

### enum `UncompressError`

```rust
pub enum UncompressError
```

Result codes of `uncompress`, mirroring `mz_uncompress`.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `fmt::Display`, `std::error::Error`

**Variants**

- `Buf`

  `MZ_BUF_ERROR`: the destination capacity is too small.

- `Data`

  `MZ_DATA_ERROR`: the stream is malformed or truncated.


<a id="cc_skp-inflate-uncompress"></a>

### fn `uncompress`

```rust
pub fn uncompress(src: &[u8], dest_cap: usize) -> Result<Vec<u8>, UncompressError>
```

`mz_uncompress` equivalent: decodes a zlib stream into at most `dest_cap`
bytes. A too-small destination is `UncompressError::Buf` (callers grow
and retry); anything else that fails is `UncompressError::Data`.

<a id="mod-cc_skp-instanced_scene"></a>

## `cc_skp::instanced_scene`

<sub>`crates/cc_skp/src/instanced_scene.rs`</sub>

The instanced scene graph (`instanced_scene.hpp`). Types only; the builder
lives in `instanced_scene_build.rs`.

**Items:** [`LocalPrimitive`](#cc_skp-instanced_scene-localprimitive) · [`InstancedMeshResource`](#cc_skp-instanced_scene-instancedmeshresource) · [`LocalCurve`](#cc_skp-instanced_scene-localcurve) · [`InstancedCurveResource`](#cc_skp-instanced_scene-instancedcurveresource) · [`IDENTITY_GLTF`](#cc_skp-instanced_scene-identity_gltf) · [`InstancedNode`](#cc_skp-instanced_scene-instancednode) · [`SceneBounds`](#cc_skp-instanced_scene-scenebounds) · [`InstancedScene`](#cc_skp-instanced_scene-instancedscene)

<a id="cc_skp-instanced_scene-localprimitive"></a>

### struct `LocalPrimitive`

```rust
pub struct LocalPrimitive
```

One reusable, DEFINITION-LOCAL triangulated mesh: the instanced
counterpart of `GlbPrimitive`, minus the world transform (metres, glTF
Y-up). Normal transformation is deferred to the consumer's node transform.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `positions: Vec<f32>`

  Flat `[x, y, z, ...]` positions in definition-local metres, Y-up,
  relative to the owning `InstancedMeshResource::origin` (already folded
  into placing nodes' matrices).

- `normals: Vec<f32>`
- `uvs: Vec<f32>`
- `indices: Vec<u32>`
- `back_triangles: Vec<u32>`

  Triangle offsets for separately emitted back sides. A primitive can mix
  front and back triangles when they share a material; their front
  counterparts are still present.

- `material_index: usize`
- `unpainted_back: bool`

  True when this primitive is the back copy of a face with no paint on
  either side, split out so the two sides can take different style colours.


<a id="cc_skp-instanced_scene-instancedmeshresource"></a>

### struct `InstancedMeshResource`

```rust
pub struct InstancedMeshResource
```

A definition's geometry resolved for one rendering context. One definition
can yield more than one resource (e.g. painted two colors) - see
`variant_key`.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `id: String`
- `definition_id: Option<EntityId>`

  `None` for the root definition (loose, non-component geometry).

- `definition_name: String`
- `variant_key: String`
- `primitives: Vec<LocalPrimitive>`
- `origin: [f64; 3]`

  Per-mesh origin in definition-local metres (Y-up, float64) that this
  resource's stored float32 positions are relative to. Zero near the origin.


<a id="cc_skp-instanced_scene-localcurve"></a>

### struct `LocalCurve`

```rust
pub struct LocalCurve
```

One loose-edge run in definition-local space (Python port extension).

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `points_m: Vec<[f64; 3]>`
- `closed: bool`
- `layer: String`

  This run's own resolved layer.

- `arc: Option<CurveArc>`

<a id="cc_skp-instanced_scene-instancedcurveresource"></a>

### struct `InstancedCurveResource`

```rust
pub struct InstancedCurveResource
```

A definition's loose edges, ready to be referenced by any number of
nodes - the loose-edge counterpart of `InstancedMeshResource` (Python
port extension).

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `id: String`
- `definition_id: Option<EntityId>`
- `definition_name: String`
- `curves: Vec<LocalCurve>`
- `origin: [f64; 3]`

  Metres, Y-up: the offset the points (and arc points) are relative to.
  Always `InstancedMeshResource::origin` of the same definition's mesh
  resource, because both are placed by one node matrix, which includes it.


<a id="cc_skp-instanced_scene-identity_gltf"></a>

### const `IDENTITY_GLTF`

```rust
pub const IDENTITY_GLTF: [f64; 16]
```

The glTF identity matrix.

<a id="cc_skp-instanced_scene-instancednode"></a>

### struct `InstancedNode`

```rust
pub struct InstancedNode
```

One placed node in the instanced scene graph.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `name: String`
- `name_is_generated: bool`

  True when `name` is a generated fallback rather than a real name.

- `definition_name: String`
- `layer: String`
- `guid: String`

  This instance's own persistent GUID (VFF), or `""`.

- `matrix: [f64; 16]`

  Transform RELATIVE TO THE PARENT, column-major glTF (metres, Y-up).

- `position_mm: [f64; 3]`
- `properties: BTreeMap<String, String>`
- `attribute_dictionaries: StringDictionaries`

  Every attribute dictionary other than `dynamic_attributes` and
  `SU_InstanceSet`, stringified.

- `definition_attribute_dictionaries: StringDictionaries`

  Every attribute dictionary of the definition this node places,
  stringified: a dynamic component's formulas and options live there, not
  on the placement.

- `hidden: Option<bool>`

  Whether this placement itself is hidden (SketchUp's "Hide" on the
  instance, not a tag/layer toggle), the same flag the baked path's
  `Instance::hidden` reports. `Some(false)` for the root. `None` on a
  scene read back from Fragments, whose format carries no per-instance
  visibility. The baked scene builders leave hidden instances out, so
  this is where a consumer finds them.

- `mesh_resource_id: Option<String>`
- `curve_resource_id: Option<String>`

  Python port extension: the loose-edge resource this node places.

- `mesh_origin: [f64; 3]`

  Per-mesh origin (metres, Y-up, float64) that the referenced resource's
  stored positions are relative to. Already folded into `matrix` and
  undone on direct `children`.

- `children: Vec<InstancedNode>`

<a id="cc_skp-instanced_scene-scenebounds"></a>

### struct `SceneBounds`

```rust
pub struct SceneBounds
```

Axis-aligned bounds of the scene as PLACED, metres and Y-up.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Default`

**Fields**

- `min: [f64; 3]`
- `max: [f64; 3]`
- `size: [f64; 3]`
- `center: [f64; 3]`

<a id="cc_skp-instanced_scene-instancedscene"></a>

### struct `InstancedScene`

```rust
pub struct InstancedScene
```

The result of `build_instanced_scene()`: the placed scene graph with
SketchUp's instancing PRESERVED.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `bounds: Option<SceneBounds>`
- `scene_hierarchy: InstancedNode`
- `mesh_resources: Vec<InstancedMeshResource>`
- `gltf_materials: Vec<GltfMaterial>`
- `textures: Vec<SceneTexture>`
- `layer_hidden: BTreeMap<String, bool>`

  The file's own per-layer visibility, by layer name.

- `curve_resources: Vec<InstancedCurveResource>`

  Loose-edge resources, one per (definition, effective layer) (Python
  port extension). Empty for a model whose geometry is all faces.

- `unread_root_entities: usize`

  Number of top-level entities dropped when a classic (pre-2021) root
  entity walk stopped early (`0` for complete classic files, VFF files,
  and scenes read back from `.frag`).

- `pages: Vec<Page>`

  Saved scenes (SketchUp's "Scenes" tabs), identical to `crate::SkpModel::pages`.
  Camera `eye`/`target`/`up` and `ortho_height` stay in SketchUp's native
  Z-up frame and inches (unlike `mesh_resources` and node matrices, which
  are Y-up metres). Empty on scenes read back from `.frag`.


<a id="mod-cc_skp-instanced_scene_build"></a>

## `cc_skp::instanced_scene_build`

<sub>`crates/cc_skp/src/instanced_scene_build.rs`</sub>

The instanced scene builder (`instanced_scene.cpp`'s
`build_instanced_scene_raw`), plus the Python port's loose-edge curve
resources (`instanced_scene.py`'s `curve_resources`).

**Items:** [`build_instanced_scene_raw`](#cc_skp-instanced_scene_build-build_instanced_scene_raw)

<a id="cc_skp-instanced_scene_build-build_instanced_scene_raw"></a>

### fn `build_instanced_scene_raw`

```rust
pub fn build_instanced_scene_raw(mut p: RawParsed, o: &ParseOptions) -> Result<InstancedScene, SkpParseError>
```

Builds the instanced scene graph from a reader's raw output.

<a id="mod-cc_skp-internal"></a>

## `cc_skp::internal`

<sub>`crates/cc_skp/src/internal/mod.rs`</sub>

Reader infrastructure shared by the VFF reader, the legacy reader and the
scene builders (`internal.hpp`).
Public (but `#[doc(hidden)]` from the crate root) so integration tests and
sibling modules can reach the same internals the C++ tests include.

**Re-exports**

- `pub(crate) use self::build_model::{build_model, build_pages}`
- `pub(crate) use self::bytes::{read_f64, read_i32, read_u16, read_u32}`
- `pub(crate) use self::core::{full_parse, stream_parse}`
- `pub(crate) use self::transforms::{ fold_scale, multiply_matrices, transform_determinant, transform_normal, transform_point, }`
- `pub(crate) use self::vff::{extract_version, is_legacy}`
- `pub(crate) use crate::observability::{emit_log, emit_progress}`
- `pub(crate) use self::bytes::{ TlvHeader, parse_tlv_recursive, parse_varint, tlv_headers, tlv_headers_slice, wrapped_model_records, }`
- `pub(crate) use self::core::decode_xml_entities`
- `pub(crate) use self::geometry::{collect_definitions, collect_geometry, collect_layers}`
- `pub(crate) use self::pages_dimensions::{ assign_vff_annotations_with_limit, compose_instance_world, parse_dimensions, parse_pages, }`
- `pub(crate) use self::vff::{read_meta_info, valid_header}`
- `pub(crate) use crate::legacy::{ LegacyEntityListResult, LegacySlotEntry, LegacySlotTable, find_count_after_v20_filler, find_empty_root_after_v20_filler, legacy_connection_paths, legacy_instance_has_guid, read_legacy_attribute_value, read_legacy_entity_list, scan_pages_for_layers, }`

**Items:** [`ErrorKind`](#cc_skp-internal-errorkind) · [`Error`](#cc_skp-internal-error) · [`Result`](#cc_skp-internal-result) · [`Tag`](#cc_skp-internal-tag) · [`TlvNode`](#cc_skp-internal-tlvnode) · [`FaceLoops`](#cc_skp-internal-faceloops) · [`FaceLoopsIter`](#cc_skp-internal-faceloopsiter) · [`RawFaceUv`](#cc_skp-internal-rawfaceuv) · [`RawFaceAttrs`](#cc_skp-internal-rawfaceattrs) · [`RawFace`](#cc_skp-internal-rawface) · [`RawInstance`](#cc_skp-internal-rawinstance) · [`RawArcFrame`](#cc_skp-internal-rawarcframe) · [`GeometryBuilder`](#cc_skp-internal-geometrybuilder) · [`string_property`](#cc_skp-internal-string_property) · [`projection_direction`](#cc_skp-internal-projection_direction) · [`RawDefinition`](#cc_skp-internal-rawdefinition) · [`RawTexture`](#cc_skp-internal-rawtexture) · [`RawMaterial`](#cc_skp-internal-rawmaterial) · [`RawStyle`](#cc_skp-internal-rawstyle) · [`RawPage`](#cc_skp-internal-rawpage) · [`RawDimension`](#cc_skp-internal-rawdimension) · [`RawCamera`](#cc_skp-internal-rawcamera) · [`RawParsed`](#cc_skp-internal-rawparsed) · [`text`](#cc_skp-internal-text) · [`hex_upper`](#cc_skp-internal-hex_upper) · [`guid_from_windows_bytes`](#cc_skp-internal-guid_from_windows_bytes)

<a id="cc_skp-internal-errorkind"></a>

### enum `ErrorKind`

```rust
pub enum ErrorKind
```

Which standard exception the C++ code would have thrown.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`

**Variants**

- `OutOfRange`

  `std::out_of_range`

- `Overflow`

  `std::overflow_error`

- `InvalidArgument`

  `std::invalid_argument`

- `DepthLimit`

  Hard recursion/nesting depth limit exceeded

- `Runtime`

  `std::runtime_error` (and anything else)


<a id="cc_skp-internal-error"></a>

### struct `Error`

```rust
pub struct Error
```

An internal failure: a bounds-checked read past the end, a varint wider
than 64 bits, or a reader giving up (`std::runtime_error`). Readers return
it; the parse entry points wrap it into an `SkpParseError` cause.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`, `fmt::Display`, `std::error::Error`

**Fields**

- `kind: ErrorKind`
- `message: Cow<'static, str>`

**Methods**

- `pub fn new(kind: ErrorKind, message: impl Into<Cow<'static, str>>) -> Self`
- `pub fn out_of_range(message: impl Into<Cow<'static, str>>) -> Self`
- `pub fn overflow(message: impl Into<Cow<'static, str>>) -> Self`
- `pub fn invalid_argument(message: impl Into<Cow<'static, str>>) -> Self`
- `pub fn depth_limit(message: impl Into<Cow<'static, str>>) -> Self`
- `pub fn runtime(message: impl Into<Cow<'static, str>>) -> Self`

<a id="cc_skp-internal-result"></a>

### type alias `Result`

```rust
pub type Result<T, E = Error> = std::result::Result<T, E>
```

Result of an internal reader step.

<a id="cc_skp-internal-tag"></a>

### struct `Tag`

```rust
pub struct Tag([u8; 4])
```

A TLV tag as its 4 upper-case hex digits in byte order (bytes `F4 01` are
`"F401"`), stored inline. Compares directly against `&str`.

**Traits:** `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`, `PartialOrd`, `Ord`, `Default`, `From<&str>`, `PartialEq<str>`, `PartialEq<&str>`, `fmt::Display`, `fmt::Debug`

**Methods**

- `pub const fn from_bytes(b0: u8, b1: u8) -> Self`

  The tag of the two raw bytes `b0 b1`.

- `pub fn as_str(&self) -> &str`

  The tag text (`""` for a default tag).


<a id="cc_skp-internal-tlvnode"></a>

### struct `TlvNode`

```rust
pub struct TlvNode
```

One TLV record: container tags carry `children`, everything else (and a
container whose payload does not parse) carries `payload`.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`, `Default`

**Fields**

- `offset: u64`
- `size: u64`
- `tag: Tag`
- `children: Vec<TlvNode>`
- `payload: Vec<u8>`

**Methods**

- `pub fn leaf(tag: &str, payload: Vec<u8>) -> Self`

  A leaf with a payload (test / builder convenience).

- `pub fn container(tag: &str, children: Vec<TlvNode>) -> Self`

  A container with children (test / builder convenience).


<a id="cc_skp-internal-faceloops"></a>

### enum `FaceLoops`

```rust
pub enum FaceLoops
```

A face's boundary loops: almost every face has zero or one loop, so the
common case keeps the co-edges inline in one `Vec` and only a face with
holes (or a malformed empty loop) pays for the outer `Vec`.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`, `From<Vec<Vec<CoEdge>>>`

**Variants**

- `Single(Vec<CoEdge>)`
- `Multi(Vec<Vec<CoEdge>>)`

**Methods**

- `pub fn push_loop(&mut self, co: Vec<CoEdge>)`

  Appends one loop, keeping the single-loop representation for the
  common case without dropping empty loops (a malformed legacy face can
  still carry one and its loop count is part of the model).

- `pub fn len(&self) -> usize`

  Number of loops, matching `Vec<Vec<CoEdge>>::len` (the default empty
  `Single` has zero loops).

- `pub fn first(&self) -> Option<&[CoEdge]>`

  The first loop, if any.

- `pub fn iter(&self) -> FaceLoopsIter<'_>`

  Iterates the loops as co-edge slices.

- `pub fn into_vec(self) -> Vec<Vec<CoEdge>>`

  Expands to the public `Vec<Vec<CoEdge>>` form.


<a id="cc_skp-internal-faceloopsiter"></a>

### enum `FaceLoopsIter`

```rust
pub enum FaceLoopsIter<'a>
```

Iterator over a face's loops as co-edge slices.

**Traits:** `Iterator`

**Variants**

- `Single(Option<&'a [CoEdge]>)`
- `Multi(std::slice::Iter<'a, Vec<CoEdge>>)`

<a id="cc_skp-internal-rawfaceuv"></a>

### struct `RawFaceUv`

```rust
pub struct RawFaceUv
```

The rare texture-placement payload of a face: only painted faces carry
one, so boxing the whole group costs `RawFace` a single pointer instead of
200-plus inline bytes on every face in the model.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `transform: Option<[f64; 9]>`
- `transform_back: Option<[f64; 9]>`
- `projected: bool`
- `projected_back: bool`
- `projection: Option<Vec3>`
- `projection_back: Option<Vec3>`

**Methods**

- `pub fn is_empty(&self) -> bool`

<a id="cc_skp-internal-rawfaceattrs"></a>

### struct `RawFaceAttrs`

```rust
pub struct RawFaceAttrs
```

A face's attribute dictionaries, boxed because most faces carry none.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `attribute_dicts: ParsedAttrDictionaries`
- `typed_attribute_dicts: OrderedAttributeDictList`

**Methods**

- `pub fn is_empty(&self) -> bool`

<a id="cc_skp-internal-rawface"></a>

### struct `RawFace`

```rust
pub struct RawFace
```

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `loops: FaceLoops`
- `normal: Vec3`
- `material_id: Option<EntityId>`
- `back_material_id: Option<EntityId>`
- `uv: Option<Box<RawFaceUv>>`
- `hidden: bool`
- `layer_id: Option<EntityId>`

  The raw layer id (Python port's `Face.layer`); `None` when the record
  carries none. VFF faces resolve their public `Face::layer` name from
  this id in build_model; classic faces keep it empty, matching the C++
  contract.

- `persistent_id: u64`
- `attribute: Option<Box<RawFaceAttrs>>`

<a id="cc_skp-internal-rawinstance"></a>

### struct `RawInstance`

```rust
pub struct RawInstance
```

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `persistent_id: String`
- `offset: u64`
- `id: Option<EntityId>`
- `ref_guid: String`
- `name: String`
- `ref_idx: Option<EntityId>`
- `material_id: Option<EntityId>`
- `matrix: Vec<f64>`
- `layer: String`
- `properties: BTreeMap<String, String>`

  The "dynamic_attributes" dictionary only, stringified.

- `attribute_dicts: ParsedAttrDictionaries`

  Every named dictionary, values typed.

- `typed_attribute_dicts: OrderedAttributeDictList`
- `hidden: bool`
- `is_group: bool`

<a id="cc_skp-internal-rawarcframe"></a>

### struct `RawArcFrame`

```rust
pub struct RawArcFrame
```

The analytic frame of a Curve that is one arc.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Default`

**Fields**

- `center: Vec3`
- `normal: Vec3`
- `x_axis: Vec3`
- `y_axis: Vec3`
- `start_angle: f64`
- `end_angle: f64`

<a id="cc_skp-internal-geometrybuilder"></a>

### struct `GeometryBuilder`

```rust
pub struct GeometryBuilder
```

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `vertices: BTreeMap<EntityId, Vec3>`
- `edges: BTreeMap<EntityId, (Option<EntityId>, Option<EntityId>)>`
- `edge_flags: BTreeMap<EntityId, i32>`
- `edge_curves: BTreeMap<EntityId, EntityId>`

  Edge id -> entity id of the Curve the edge belongs to (Edge#curve).

- `edge_layers: BTreeMap<EntityId, EntityId>`

  Edge id -> raw layer id (VFF `D007 > D207`; Python's `edge_layers`).

- `edge_pids: Option<BTreeMap<EntityId, u64>>`

  Classic-only: edge archive slot -> persistent entity id (`None` on VFF,
  where `edges` keys are already persistent ids).

- `arc_curves: BTreeMap<EntityId, RawArcFrame>`

  Curve id -> its analytic arc, for the curves that are arcs.

- `faces: BTreeMap<EntityId, RawFace>`
- `face_order: Vec<EntityId>`

  Face entity ids in the order they were first encountered in the source
  file (VFF TLV order or classic entity order). `faces` above is a
  `BTreeMap` (sorted by `EntityId`), so `build_local_face_groups`
  iterates this vector instead to match Python's insertion-ordered dict.

- `instances: Vec<RawInstance>`
- `section_planes: Vec<SectionPlane>`
- `active_section_plane_id: Option<EntityId>`

  Entity id of the section plane that cuts these entities (tag 1394).

- `texts: Vec<TextEntity>`
- `dimensions: Vec<Dimension>`
- `unresolved_dimension_count: usize`
- `construction_lines: Vec<ConstructionLine>`
- `construction_points: Vec<ConstructionPoint>`

**Methods**

- `pub fn add_face(&mut self, id: EntityId, face: RawFace)`

  Inserts or replaces a face, preserving first-encounter order in
  `face_order` (matching Python's dict insertion semantics).


<a id="cc_skp-internal-string_property"></a>

### fn `string_property`

```rust
pub fn string_property(dict: &ParsedAttrDict, key: &str) -> String
```

A string entry of an attribute dictionary; `""` when it is absent or not a
string.

<a id="cc_skp-internal-projection_direction"></a>

### fn `projection_direction`

```rust
pub fn projection_direction(v: Vec3) -> Option<Vec3>
```

A stored texture projection direction, or `None` when it has no length.

<a id="cc_skp-internal-rawdefinition"></a>

### struct `RawDefinition`

```rust
pub struct RawDefinition
```

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `guid: String`
- `name: String`
- `description: String`
- `always_faces_camera: bool`
- `shadows_face_sun: bool`
- `no_scale_mask: u32`
- `is_image: bool`
- `is_group: bool`
- `builder: GeometryBuilder`
- `parsed_dictionaries: ParsedAttrDictionaries`
- `typed_dictionaries: OrderedAttributeDictList`

**Methods**

- `pub fn root() -> Self`

  The implicit root definition (`{"ROOT", "ROOT_MODEL"}`).


<a id="cc_skp-internal-rawtexture"></a>

### struct `RawTexture`

```rust
pub struct RawTexture
```

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `filename: String`
- `x_scale: f64`
- `y_scale: f64`
- `data: Option<Vec<u8>>`
- `avg_color: Option<[u8; 4]>`

<a id="cc_skp-internal-rawmaterial"></a>

### struct `RawMaterial`

```rust
pub struct RawMaterial
```

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `name: String`
- `r: i32`
- `g: i32`
- `b: i32`
- `a: i32`
- `transparency: f64`
- `colorized: bool`
- `colorize_type: i32`
- `texture: Option<RawTexture>`
- `attribute_dicts: ParsedAttrDictionaries`
- `typed_attribute_dicts: OrderedAttributeDictList`

<a id="cc_skp-internal-rawstyle"></a>

### struct `RawStyle`

```rust
pub struct RawStyle
```

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`, `Default`

**Fields**

- `name: String`
- `description: String`
- `front_color: Option<Color3>`
- `back_color: Option<Color3>`
- `items: BTreeMap<i32, StyleItem>`
- `watermarks: Vec<StyleWatermark>`
- `folder: String`
- `active: bool`
- `working_copy: bool`
- `modified: bool`

<a id="cc_skp-internal-rawpage"></a>

### struct `RawPage`

```rust
pub struct RawPage
```

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `name: String`
- `eye: Option<Vec3>`
- `target: Option<Vec3>`
- `up: Option<Vec3>`
- `fov: f64`
- `parallel: bool`
- `ortho_height: f64`
- `hidden_layer_ids: Vec<EntityId>`
- `hidden_entity_ids: Vec<EntityId>`
- `selected: bool`
- `capture_flags: Option<u32>`
- `active_section_plane_id: Option<EntityId>`

<a id="cc_skp-internal-rawdimension"></a>

### struct `RawDimension`

```rust
pub struct RawDimension
```

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `a: Vec3`
- `b: Vec3`
- `offset: f64`
- `plane_x: Option<Vec3>`
- `normal: Option<Vec3>`
- `offset_vector: Option<Vec3>`
- `axis: u32`
- `layer: String`
- `material_id: Option<EntityId>`
- `hidden: bool`
- `text: String`

<a id="cc_skp-internal-rawcamera"></a>

### struct `RawCamera`

```rust
pub struct RawCamera
```

A view camera record (34BC), as scenes and the model's current view store
it.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Default`

**Fields**

- `eye: Option<Vec3>`
- `target: Option<Vec3>`
- `up: Option<Vec3>`
- `fov: f64`
- `parallel: bool`
- `ortho_height: f64`

<a id="cc_skp-internal-rawparsed"></a>

### struct `RawParsed`

```rust
pub struct RawParsed
```

Everything a reader (VFF or legacy) extracts, before build_model /
build_scene_raw / build_instanced_scene_raw shape it.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `model_name: String`
- `model_description: String`
- `version: String`
- `units: Option<String>`

  The model's unit-system string from meta/meta.dat (VFF only).

- `layer_colors: BTreeMap<String, Color3>`
- `layer_order: Vec<String>`

  Layer names in the order first encountered in the file -
  `layer_colors` is sorted by name, so this is the only place file order
  survives.

- `layer_hidden: BTreeMap<String, bool>`

  Layer visibility: VFF from the layer manager's 8E3C byte, legacy from
  the CLayer record.

- `layer_line_styles: BTreeMap<String, String>`
- `layer_attribute_dictionaries: BTreeMap<String, StringDictionaries>`
- `layer_parsed_dictionaries: BTreeMap<String, ParsedAttrDictionaries>`
- `layer_typed_dictionaries: BTreeMap<String, OrderedAttributeDictList>`
- `layer_id_to_name: BTreeMap<EntityId, String>`
- `layer_default_id: Option<EntityId>`

  The id the reader gave the default layer when no record named one
  (VFF: `1 → "Layer0"`, as Python's `layer_id_to_name[1]`); a layer's
  own id comes before it.

- `pages: Vec<RawPage>`
- `camera: Option<ViewCamera>`
- `unread_root_entities: usize`
- `dimensions: Vec<RawDimension>`
- `material_id_to_name: BTreeMap<EntityId, String>`
- `materials: BTreeMap<String, Arc<RawMaterial>>`

  Materials by name. The same `Arc` may also sit in
  `materials_by_folder`; identity (`Arc::ptr_eq`) matters to build_model.

- `material_order: Vec<String>`

  The keys of `materials` in file order.

- `materials_by_folder: BTreeMap<String, Arc<RawMaterial>>`
- `styles: Vec<RawStyle>`
- `face_colors: Option<(Color3, Color3)>`
- `color_by_tag: bool`
- `definitions: BTreeMap<EntityId, RawDefinition>`
- `root: RawDefinition`
- `model_attribute_dicts: ParsedAttrDictionaries`

  Dictionaries attached to the model entity itself (F601 > 8813 > D007 >
  DC05).

- `model_typed_attribute_dicts: OrderedAttributeDictList`

**Methods**

- `pub fn add_material(&mut self, material: Arc<RawMaterial>)`

  Adds a material under its name. A repeated name replaces the earlier
  material and keeps its place in the order.


<a id="cc_skp-internal-text"></a>

### fn `text`

```rust
pub fn text(p: &[u8]) -> String
```

Lossy UTF-8 text of raw bytes (the C++ keeps them as a byte string).

<a id="cc_skp-internal-hex_upper"></a>

### fn `hex_upper`

```rust
pub fn hex_upper(p: &[u8]) -> String
```

Upper-case hex of raw bytes.

<a id="cc_skp-internal-guid_from_windows_bytes"></a>

### fn `guid_from_windows_bytes`

```rust
pub fn guid_from_windows_bytes(bytes: &[u8]) -> Result<String>
```

Canonical uppercase, unhyphenated UUID from 16 Windows-order GUID bytes.

<a id="mod-cc_skp-internal-build_model"></a>

## `cc_skp::internal::build_model`

<sub>`crates/cc_skp/src/internal/build_model.rs`</sub>

Shapes a `RawParsed` into the public `SkpModel` (`model.cpp`'s
`build_model`).

**Items:** [`resolve_layers`](#cc_skp-internal-build_model-resolve_layers) · [`definition`](#cc_skp-internal-build_model-definition) · [`build_model`](#cc_skp-internal-build_model-build_model) · [`build_pages`](#cc_skp-internal-build_model-build_pages)

<a id="cc_skp-internal-build_model-resolve_layers"></a>

### fn `resolve_layers`

```rust
pub(super) fn resolve_layers(d: &mut RawDefinition, names: &BTreeMap<EntityId, String>, o: &ParseOptions)
```

<a id="cc_skp-internal-build_model-definition"></a>

### fn `definition`

```rust
pub(super) fn definition(id: EntityId, r: RawDefinition, layer_names: &BTreeMap<EntityId, String>) -> Definition
```

<a id="cc_skp-internal-build_model-build_model"></a>

### fn `build_model`

```rust
pub fn build_model(p: RawParsed, o: &ParseOptions) -> SkpModel
```

Builds the public model from a reader's raw output.

<a id="cc_skp-internal-build_model-build_pages"></a>

### fn `build_pages`

```rust
pub fn build_pages(pages: &[RawPage], layer_names: &BTreeMap<EntityId, String>) -> Vec<Page>
```

Converts raw scene records into public `Page` values, resolving hidden
layer ids to names and dropping stale references.

<a id="mod-cc_skp-internal-bytes"></a>

## `cc_skp::internal::bytes`

<sub>`crates/cc_skp/src/internal/bytes.rs`</sub>

Bounds-checked little-endian readers, var-ints and the TLV walkers
(`tlv.cpp`).

**Items:** [`read_u16`](#cc_skp-internal-bytes-read_u16) · [`read_u32`](#cc_skp-internal-bytes-read_u32) · [`read_i32`](#cc_skp-internal-bytes-read_i32) · [`read_f64`](#cc_skp-internal-bytes-read_f64) · [`parse_varint`](#cc_skp-internal-bytes-parse_varint) · [`tag_at`](#cc_skp-internal-bytes-tag_at) · [`u32_at`](#cc_skp-internal-bytes-u32_at) · [`is_container`](#cc_skp-internal-bytes-is_container) · [`MAX_TLV_DEPTH`](#cc_skp-internal-bytes-max_tlv_depth) · [`TlvHeader`](#cc_skp-internal-bytes-tlvheader) · [`wrapped_model_records`](#cc_skp-internal-bytes-wrapped_model_records) · [`tlv_headers`](#cc_skp-internal-bytes-tlv_headers) · [`tlv_headers_slice`](#cc_skp-internal-bytes-tlv_headers_slice) · [`parse_tlv_recursive`](#cc_skp-internal-bytes-parse_tlv_recursive) · [`parse_flat`](#cc_skp-internal-bytes-parse_flat)

<a id="cc_skp-internal-bytes-read_u16"></a>

### fn `read_u16`

```rust
pub fn read_u16(d: &[u8], o: usize) -> Result<u16>
```

<a id="cc_skp-internal-bytes-read_u32"></a>

### fn `read_u32`

```rust
pub fn read_u32(d: &[u8], o: usize) -> Result<u32>
```

<a id="cc_skp-internal-bytes-read_i32"></a>

### fn `read_i32`

```rust
pub fn read_i32(d: &[u8], o: usize) -> Result<i32>
```

<a id="cc_skp-internal-bytes-read_f64"></a>

### fn `read_f64`

```rust
pub fn read_f64(d: &[u8], o: usize) -> Result<f64>
```

<a id="cc_skp-internal-bytes-parse_varint"></a>

### fn `parse_varint`

```rust
pub fn parse_varint(d: &[u8], o: usize, n: usize) -> Result<u64>
```

Little-endian unsigned integer of `n` bytes (at most 8).

<a id="cc_skp-internal-bytes-tag_at"></a>

### fn `tag_at`

```rust
pub fn tag_at(d: &[u8], o: usize) -> Result<Tag>
```

The tag of the two bytes at `o`, as upper-case hex in byte order.

<a id="cc_skp-internal-bytes-u32_at"></a>

### fn `u32_at`

```rust
pub(crate) fn u32_at(d: &[u8], o: usize) -> u32
```

Infallible little-endian u32 for offsets already range-checked.

<a id="cc_skp-internal-bytes-is_container"></a>

### fn `is_container`

```rust
pub(crate) fn is_container(b0: u8, b1: u8) -> bool
```

<a id="cc_skp-internal-bytes-max_tlv_depth"></a>

### const `MAX_TLV_DEPTH`

```rust
pub const MAX_TLV_DEPTH: usize
```

Maximum allowed nesting depth for recursive container TLV nodes.

<a id="cc_skp-internal-bytes-tlvheader"></a>

### struct `TlvHeader`

```rust
pub struct TlvHeader
```

Offset and payload size of a single TLV record header.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Fields**

- `offset: u64`
- `size: u64`

<a id="cc_skp-internal-bytes-wrapped_model_records"></a>

### fn `wrapped_model_records`

```rust
pub fn wrapped_model_records<T, L>(end: u64, mut tag: T, mut length: L) -> Option<Vec<TlvHeader>> where T: FnMut(u64) -> u16, L: FnMut(u64) -> u32
```

Disambiguates a `>= 4 GiB` `model.dat` whose outer `F401` 32-bit length
wrapped modulo `2^32`.

<a id="cc_skp-internal-bytes-tlv_headers"></a>

### fn `tlv_headers`

```rust
pub fn tlv_headers<L, C>(start: u64, end: u64, mut length: L, container: C) -> Result<Vec<TlvHeader>> where L: FnMut(u64) -> u32, C: FnMut(u64) -> bool
```

Scans `[start, end)` for direct-child TLV headers, recovering 32-bit
container length wraps across `>= 4 GiB` ranges.

<a id="cc_skp-internal-bytes-tlv_headers_slice"></a>

### fn `tlv_headers_slice`

```rust
pub fn tlv_headers_slice(d: &[u8], start: usize, end: usize) -> Result<Vec<TlvHeader>>
```

Scans `d[start..end]` for direct-child TLV headers.

<a id="cc_skp-internal-bytes-parse_tlv_recursive"></a>

### fn `parse_tlv_recursive`

```rust
pub fn parse_tlv_recursive(d: &[u8], start: usize, end: usize) -> Result<Vec<TlvNode>>
```

Parses `d[start..end]` into TLV nodes, recursing into container tags.

<a id="cc_skp-internal-bytes-parse_flat"></a>

### fn `parse_flat`

```rust
pub fn parse_flat(d: &[u8]) -> Vec<(Tag, &[u8])>
```

One flat level of TLV records over the whole buffer, stopping at the first
record that would run past the end. Payloads borrow from `d`.

<a id="mod-cc_skp-internal-core"></a>

## `cc_skp::internal::core`

<sub>`crates/cc_skp/src/internal/core.rs`</sub>

The VFF (2021+) reader: ZIP container, material/style XML, and the
model.dat record walk (`core.cpp`).
What: collects raw metadata and geometry from VFF `model.dat`, with both
whole-model (`full_parse`) and visitor (`stream_parse`) entry points.
Why: `stream_parse` materialises one `7C15` definition at a time so peak
memory follows the largest definition rather than the entire file.

**Items:** [`MAX_MODEL_ENTRY_BYTES`](#cc_skp-internal-core-max_model_entry_bytes) · [`MAX_OTHER_ENTRY_BYTES`](#cc_skp-internal-core-max_other_entry_bytes) · [`MAX_TOTAL_EXTRACTED_BYTES`](#cc_skp-internal-core-max_total_extracted_bytes) · [`decode_xml_entities_bytes`](#cc_skp-internal-core-decode_xml_entities_bytes) · [`PARSE_STACK_BYTES`](#cc_skp-internal-core-parse_stack_bytes) · [`full_parse`](#cc_skp-internal-core-full_parse) · [`stream_parse`](#cc_skp-internal-core-stream_parse)

<a id="cc_skp-internal-core-max_model_entry_bytes"></a>

### const `MAX_MODEL_ENTRY_BYTES`

```rust
pub const MAX_MODEL_ENTRY_BYTES: u64
```

Largest `model.dat`.

<a id="cc_skp-internal-core-max_other_entry_bytes"></a>

### const `MAX_OTHER_ENTRY_BYTES`

```rust
pub const MAX_OTHER_ENTRY_BYTES: u64
```

Largest other entry (a texture, a style, the metadata).

<a id="cc_skp-internal-core-max_total_extracted_bytes"></a>

### const `MAX_TOTAL_EXTRACTED_BYTES`

```rust
pub const MAX_TOTAL_EXTRACTED_BYTES: u64
```

Most bytes extracted from one file's entries in all.

<a id="cc_skp-internal-core-decode_xml_entities_bytes"></a>

### fn `decode_xml_entities_bytes`

```rust
pub fn decode_xml_entities_bytes(v: &[u8]) -> Vec<u8>
```

`decode_xml_entities` on raw bytes. Numeric references are UTF-8 encoded
with the C++'s byte arithmetic (a 64-bit `unsigned long`); one that
overflows is left as-is.

<a id="cc_skp-internal-core-parse_stack_bytes"></a>

### const `PARSE_STACK_BYTES`

```rust
pub const PARSE_STACK_BYTES: usize
```

Stack of the thread a parse runs on. The readers recurse up to their depth limits
(`MAX_LEGACY_DEPTH`, `MAX_TLV_DEPTH`), which a hostile file reaches, and a debug build
may need more there than the 1 MiB of the Windows main thread.
The stack is reserved, not committed, so a large one costs only address space.

<a id="cc_skp-internal-core-full_parse"></a>

### fn `full_parse`

```rust
pub fn full_parse(data: &[u8], o: &ParseOptions) -> Result<RawParsed, SkpParseError>
```

Reads a whole .skp buffer: legacy (pre-2021) files go to the legacy reader,
VFF files are read here. The parse runs on its own thread with a
`PARSE_STACK_BYTES` stack, so the caller's stack size does not matter.

<a id="cc_skp-internal-core-stream_parse"></a>

### fn `stream_parse`

```rust
pub(crate) fn stream_parse<V: SkpVisitor + ?Sized>(data: &[u8], o: &ParseOptions, visitor: &mut V) -> Result<(), SkpParseError>
```

Streaming counterpart of `full_parse` + `build_model`: streams one
public `crate::model::Definition` per `7C15` record (built from the
borrowed `SpanNode` and dropped right after its callback) for
annotation-free 2021+ VFF files, and falls back to the buffered path for
classic MFC files (SketchUp 3–2020) and VFF files with `5BCC` dimension or
`55F0` text annotations so callback values stay identical.
The parse runs on its own thread with a `PARSE_STACK_BYTES` stack, like
`full_parse`; `visitor` is called on the calling thread, so it need not be
`Send`, and the parse waits for each callback before it reads on.

<a id="mod-cc_skp-internal-geometry"></a>

## `cc_skp::internal::geometry`

<sub>`crates/cc_skp/src/internal/geometry.rs`</sub>

VFF geometry, layer, material-id and definition collection
(`geometry.cpp`).

**Items:** [`TlvView`](#cc_skp-internal-geometry-tlvview) · [`SpanNode`](#cc_skp-internal-geometry-spannode) · [`SpanChildren`](#cc_skp-internal-geometry-spanchildren) · [`find_node`](#cc_skp-internal-geometry-find_node) · [`entity_id`](#cc_skp-internal-geometry-entity_id) · [`extract_attribute_dictionaries`](#cc_skp-internal-geometry-extract_attribute_dictionaries) · [`collect_geometry`](#cc_skp-internal-geometry-collect_geometry) · [`collect_layers_with_styles`](#cc_skp-internal-geometry-collect_layers_with_styles) · [`collect_line_styles`](#cc_skp-internal-geometry-collect_line_styles) · [`collect_model_attribute_dictionaries`](#cc_skp-internal-geometry-collect_model_attribute_dictionaries) · [`collect_material_ids`](#cc_skp-internal-geometry-collect_material_ids) · [`collect_definitions`](#cc_skp-internal-geometry-collect_definitions)

<a id="cc_skp-internal-geometry-tlvview"></a>

### trait `TlvView`

```rust
pub trait TlvView<'a>: Copy
```

A TLV record, viewed either as a node of a parsed `TlvNode` tree or as
an in-place span of the model.dat buffer.

**Implemented by (2):** [`cc_skp::internal::geometry::SpanNode`](cc_skp.md#cc_skp-internal-geometry-spannode), `cc_skp::internal::geometry::&'a TlvNode`

**Required and provided items**

- `type Children: Iterator<Item = Self>`
- `fn tag(self) -> Tag`
- `fn payload(self) -> &'a [u8]`

  The record's payload; empty for a container whose payload is its
  children (a parsed container node is left with an empty payload too).

- `fn offset(self) -> u64`

  The record's offset in its source buffer.

- `fn children(self) -> Result<Self::Children>`

  The record's direct children. Spans fail once a container with a
  non-empty payload sits at `MAX_TLV_DEPTH`, the point at which
  `parse_tlv_recursive` refuses to recurse.


<a id="cc_skp-internal-geometry-spannode"></a>

### struct `SpanNode`

```rust
pub(crate) struct SpanNode<'a>
```

One TLV record read in place from the model.dat buffer.

**Traits:** `Clone`, `Copy`, `TlvView<'a>`

*Some fields are private.*

**Methods**

- `pub(crate) fn try_new(d: &'a [u8], offset: usize, size: usize, depth: usize) -> Result<Self>`

  The record whose 6-byte header starts at `offset`; a top-level record
  sits at depth 0, like the sibling lists `parse_tlv_recursive` reads.
  Every bound is checked so a truncated or overflowing length cannot
  index out of the buffer (including on 32-bit wasm32).


<a id="cc_skp-internal-geometry-spanchildren"></a>

### struct `SpanChildren`

```rust
pub(crate) struct SpanChildren<'a>
```

**Traits:** `Iterator`

*Some fields are private.*

<a id="cc_skp-internal-geometry-find_node"></a>

### fn `find_node`

```rust
pub(crate) fn find_node<'a, N: TlvView<'a>>(nodes: impl IntoIterator<Item = N>, t: &str) -> Result<Option<N>>
```

Depth-first search for the first record tagged `t` among `nodes` and
their descendants.

<a id="cc_skp-internal-geometry-entity_id"></a>

### fn `entity_id`

```rust
pub(crate) fn entity_id<'a, N: TlvView<'a>>(n: N) -> Result<Option<EntityId>>
```

The record's entity id: a direct DE05 child, a DC05 child wrapping a DE05,
or (failing both) the first one found deeper down.

<a id="cc_skp-internal-geometry-extract_attribute_dictionaries"></a>

### fn `extract_attribute_dictionaries`

```rust
pub fn extract_attribute_dictionaries(p: &[u8], out: &mut ParsedAttrDictionaries)
```

Every attribute dictionary in a DC05 payload, keyed by the dictionary's own
declared name (B436). Each dictionary is a B436 name node immediately
followed by a sibling entries container (typically B536) holding B636 key /
A438 value pairs; B436 can occur at any depth reachable through container
tags, so both walks recurse into every container-tagged node.

<a id="cc_skp-internal-geometry-collect_geometry"></a>

### fn `collect_geometry`

```rust
pub fn collect_geometry<'a, N: TlvView<'a>>(nodes: impl IntoIterator<Item = N>, b: &mut GeometryBuilder) -> Result<()>
```

Collects vertices, edges, curves, faces, instances and construction
geometry from a list of records into `b`, descending into any other record
with children. Generic over `TlvView`, so the same collector serves
both the parsed tree and zero-copy model spans.

<a id="cc_skp-internal-geometry-collect_layers_with_styles"></a>

### fn `collect_layers_with_styles`

```rust
pub fn collect_layers_with_styles<'a, N: TlvView<'a>>(nodes: impl IntoIterator<Item = N>, out: &mut BTreeMap<EntityId, String>, hidden: &mut BTreeMap<String, bool>, style_ids: &mut BTreeMap<String, EntityId>, mut folder_to_name: Option<&mut BTreeMap<String, String>>) -> Result<()>
```

Layer ids -> names, visibility, line-style persistent ids, and the optional
`8F3C > C832 > CC32` folder map from every 993A layer-manager list.

<a id="cc_skp-internal-geometry-collect_line_styles"></a>

### fn `collect_line_styles`

```rust
pub fn collect_line_styles<'a, N: TlvView<'a>>(nodes: impl IntoIterator<Item = N>, out: &mut BTreeMap<EntityId, String>) -> Result<()>
```

Line style persistent ids -> names (`0802 -> ... -> 7640 -> DC05 / 7740`).

<a id="cc_skp-internal-geometry-collect_model_attribute_dictionaries"></a>

### fn `collect_model_attribute_dictionaries`

```rust
pub fn collect_model_attribute_dictionaries<'a, N: TlvView<'a>>(model: N, out: &mut ParsedAttrDictionaries) -> Result<()>
```

The model record (F601) carries the model entity's own attributes the same
way an instance does: an 8813 entity base holding a D007 container whose
DC05 payload lists the named dictionaries.

<a id="cc_skp-internal-geometry-collect_material_ids"></a>

### fn `collect_material_ids`

```rust
pub fn collect_material_ids<'a, N: TlvView<'a>>(nodes: impl IntoIterator<Item = N>, out: &mut BTreeMap<EntityId, String>) -> Result<()>
```

Material ids -> names (C832 records: DC05 id, CC32 name).

<a id="cc_skp-internal-geometry-collect_definitions"></a>

### fn `collect_definitions`

```rust
pub fn collect_definitions<'a, N: TlvView<'a>>(nodes: impl IntoIterator<Item = N>, out: &mut BTreeMap<EntityId, RawDefinition>) -> Result<()>
```

Component/group definitions (7C15 records) with their geometry.

<a id="mod-cc_skp-internal-pages_dimensions"></a>

## `cc_skp::internal::pages_dimensions`

<sub>`crates/cc_skp/src/internal/pages_dimensions.rs`</sub>

VFF (2021+) scenes ("pages") and linear dimensions (`pages_dimensions.cpp`,
itself a port of Python's `_core.py`).

**Items:** [`scan_vertex_positions`](#cc_skp-internal-pages_dimensions-scan_vertex_positions) · [`has_vff_annotations`](#cc_skp-internal-pages_dimensions-has_vff_annotations) · [`assign_vff_annotations`](#cc_skp-internal-pages_dimensions-assign_vff_annotations) · [`assign_vff_annotations_with_limit`](#cc_skp-internal-pages_dimensions-assign_vff_annotations_with_limit) · [`find_page_node`](#cc_skp-internal-pages_dimensions-find_page_node) · [`parse_camera`](#cc_skp-internal-pages_dimensions-parse_camera) · [`parse_pages`](#cc_skp-internal-pages_dimensions-parse_pages)

<a id="cc_skp-internal-pages_dimensions-scan_vertex_positions"></a>

### fn `scan_vertex_positions`

```rust
pub fn scan_vertex_positions<'a, N: TlvView<'a>>(nodes: impl IntoIterator<Item = N>, id2pos: &mut BTreeMap<String, Vec3>) -> Result<()>
```

Accumulates every vertex's persistent id (hex) -> (x, y, z) inches. A vertex
is a C409 record: DC05 holds its persistent id (the DE05 var-int payload),
C509 its 3xf64 position. Dimension connection points reference geometry by
this id. Called once per top-level record, on the tree or on a model span.

<a id="cc_skp-internal-pages_dimensions-has_vff_annotations"></a>

### fn `has_vff_annotations`

```rust
pub fn has_vff_annotations(model_dat: &[u8]) -> bool
```

True when the model holds at least one VFF dimension (`5BCC`) or text
(`55F0`) record that `assign_vff_annotations` would visit, using the same
header checks. A model without one needs no vertex-position index.

<a id="cc_skp-internal-pages_dimensions-assign_vff_annotations"></a>

### fn `assign_vff_annotations`

```rust
pub fn assign_vff_annotations(model_dat: &[u8], id2pos: &BTreeMap<String, Vec3>, parsed: &mut RawParsed) -> u64
```

Assigns VFF dimensions (`5BCC`) and texts (`55F0`) to their owning
definition (`7C15`) or to `parsed.root`, and populates `parsed.dimensions`.

<a id="cc_skp-internal-pages_dimensions-assign_vff_annotations_with_limit"></a>

### fn `assign_vff_annotations_with_limit`

```rust
pub fn assign_vff_annotations_with_limit(model_dat: &[u8], id2pos: &BTreeMap<String, Vec3>, parsed: &mut RawParsed, max_visits: u64) -> u64
```

Bounded variant of `assign_vff_annotations` capping visited placements at
`max_visits`.

<a id="cc_skp-internal-pages_dimensions-find_page_node"></a>

### fn `find_page_node`

```rust
pub fn find_page_node<'a, N: TlvView<'a>>(node: N) -> Result<Option<N>>
```

The 0702 scenes node inside `node`'s subtree (including `node` itself).

<a id="cc_skp-internal-pages_dimensions-parse_camera"></a>

### fn `parse_camera`

```rust
pub fn parse_camera(record: &[u8]) -> RawCamera
```

A view camera (34BC): 34BD eye, 34BE target, 34BF up (3xf64, inches), 34C4
field of view (degrees), 34C2 u8 = PERSPECTIVE flag (00 = parallel
projection - calibrated against the bundled scene thumbnails), 34C3 f64 =
visible height when parallel (inches). Scenes and the model's current view
(FA01) use the same record.

<a id="cc_skp-internal-pages_dimensions-parse_pages"></a>

### fn `parse_pages`

```rust
pub fn parse_pages(node: Option<&TlvNode>) -> Result<Vec<RawPage>>
```

Scenes ("pages"). The 0702 node's payload nests 6D60 > 6D61 > one 7148
record per page:

* 6F54 > 6F55 - page name (UTF-8)
* 714A > 34BC - camera (see `parse_camera`)
* 714B - entities hidden in this page: (u8 length, var-int entity id) runs
* 7150 - layers hidden in this page: (u8 length, var-int layer id) runs
* 7151 - the section plane this page makes the active cut, one run in the
  same form (empty when it makes none)
Each page's 6F54 also carries its entity id (DC05 > DE05), and 6D62 next to
6D61 holds the id of the scene selected when the model was saved.

<a id="mod-cc_skp-internal-strconv"></a>

## `cc_skp::internal::strconv`

<sub>`crates/cc_skp/src/internal/strconv.rs`</sub>

C library string-to-number conversions with the C++ `std::stoi` /
`std::stoll` / `std::stod` semantics the reader relies on: leading
whitespace is skipped, the longest valid prefix is converted, trailing text
is ignored, and "no conversion" or "out of range" is `None` (where the C++
would throw).

**Items:** [`c_stoll`](#cc_skp-internal-strconv-c_stoll) · [`c_stoi`](#cc_skp-internal-strconv-c_stoi) · [`c_stoul_digits`](#cc_skp-internal-strconv-c_stoul_digits) · [`c_stod`](#cc_skp-internal-strconv-c_stod)

<a id="cc_skp-internal-strconv-c_stoll"></a>

### fn `c_stoll`

```rust
pub fn c_stoll(s: &str) -> Option<i64>
```

`std::stoll`.

<a id="cc_skp-internal-strconv-c_stoi"></a>

### fn `c_stoi`

```rust
pub fn c_stoi(s: &str) -> Option<i32>
```

`std::stoi`.

<a id="cc_skp-internal-strconv-c_stoul_digits"></a>

### fn `c_stoul_digits`

```rust
pub fn c_stoul_digits(digits: &[u8], base: u32) -> Option<u64>
```

`std::stoul` on a digit string in `base` (10 or 16), with a 64-bit
`unsigned long`.

<a id="cc_skp-internal-strconv-c_stod"></a>

### fn `c_stod`

```rust
pub fn c_stod(s: &str) -> Option<f64>
```

`std::stod`: decimal, hexadecimal (`0x1.8p3`), `inf`/`infinity` and `nan`
prefixes; overflow and underflow (a non-zero value that rounds to zero or
to a subnormal) are range errors.

<a id="mod-cc_skp-internal-transforms"></a>

## `cc_skp::internal::transforms`

<sub>`crates/cc_skp/src/internal/transforms.rs`</sub>

Instance transform helpers (`transforms.cpp`). Matrices are the 13-value
form: 0-8 the row-major 3x3, 9-11 the translation, 12 the scale term.

**Items:** [`transform_determinant`](#cc_skp-internal-transforms-transform_determinant) · [`fold_scale`](#cc_skp-internal-transforms-fold_scale) · [`transform_point`](#cc_skp-internal-transforms-transform_point) · [`transform_normal`](#cc_skp-internal-transforms-transform_normal) · [`multiply_matrices`](#cc_skp-internal-transforms-multiply_matrices)

<a id="cc_skp-internal-transforms-transform_determinant"></a>

### fn `transform_determinant`

```rust
pub fn transform_determinant(m: &[f64]) -> f64
```

<a id="cc_skp-internal-transforms-fold_scale"></a>

### fn `fold_scale`

```rust
pub fn fold_scale(m: &[f64]) -> Vec<f64>
```

Folds a 13-value matrix's scale term (index 12) into its rotation and
translation, so index 12 is 1.
SketchUp can keep a uniform scale in the transformation's homogeneous term:
the 3x3 stays as it is, the translation is in the scaled units, and the 16th
value `w` is the divisor. The 13-value matrix stores `1/w` at index 12, so a
point transforms as `s * (R p + t)` with `s = m[12]`; folding gives the
equivalent `(s R) p + s t` with `s = 1`, which every consumer that reads
only indices 0-11 handles correctly (openskp#444). A matrix whose scale is
already 1 is returned unchanged.

<a id="cc_skp-internal-transforms-transform_point"></a>

### fn `transform_point`

```rust
pub fn transform_point(matrix: &[f64], p: Vec3) -> Vec3
```

<a id="cc_skp-internal-transforms-transform_normal"></a>

### fn `transform_normal`

```rust
pub fn transform_normal(m: &[f64], n: Vec3) -> Vec3
```

Transforms a normal by the inverse transpose (the cofactor matrix, with the
determinant's sign so mirrors keep normals pointing outward).

<a id="cc_skp-internal-transforms-multiply_matrices"></a>

### fn `multiply_matrices`

```rust
pub fn multiply_matrices(a: &[f64], b: &[f64]) -> Vec<f64>
```

`a x b` (apply `b`, then `a`), with both scale terms folded in first so the
product's own scale term is 1.

<a id="mod-cc_skp-internal-vff"></a>

## `cc_skp::internal::vff`

<sub>`crates/cc_skp/src/internal/vff.rs`</sub>

Header, version and meta.dat helpers (`vff.cpp`).

**Items:** [`valid_header`](#cc_skp-internal-vff-valid_header) · [`extract_version`](#cc_skp-internal-vff-extract_version) · [`MetaInfo`](#cc_skp-internal-vff-metainfo) · [`read_meta_info`](#cc_skp-internal-vff-read_meta_info) · [`is_legacy`](#cc_skp-internal-vff-is_legacy)

<a id="cc_skp-internal-vff-valid_header"></a>

### fn `valid_header`

```rust
pub fn valid_header(d: &[u8]) -> bool
```

The SKP magic: `FF FE FF 0E`.

<a id="cc_skp-internal-vff-extract_version"></a>

### fn `extract_version`

```rust
pub fn extract_version(d: &[u8]) -> String
```

The `{major.minor.build}` version string from the UTF-16 header, or
`"unknown"`.

<a id="cc_skp-internal-vff-metainfo"></a>

### struct `MetaInfo`

```rust
pub struct MetaInfo
```

What a VFF file's meta/meta.dat says about the model; `None` for each tag
that isn't there.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`, `Default`

**Fields**

- `units: Option<String>`
- `name: Option<String>`
- `description: Option<String>`

<a id="cc_skp-internal-vff-read_meta_info"></a>

### fn `read_meta_info`

```rust
pub fn read_meta_info(meta_bytes: &[u8]) -> MetaInfo
```

<a id="cc_skp-internal-vff-is_legacy"></a>

### fn `is_legacy`

```rust
pub fn is_legacy(d: &[u8]) -> bool
```

True for a classic (pre-2021, MFC) file: major version <= 20.

<a id="mod-cc_skp-internal-xml"></a>

## `cc_skp::internal::xml`

<sub>`crates/cc_skp/src/internal/xml.rs`</sub>

Hand-written equivalents of the `std::regex` patterns core.cpp uses to pull
attributes out of material.xml / style.xml. Each function documents the
pattern it reproduces and follows ECMAScript leftmost-first backtracking
semantics (`\s` = space, \t, \n, \v, \f, \r; `\w` = [A-Za-z0-9_]).
Everything works on bytes, like the C++ `std::string`s.

**Items:** [`OpenTag`](#cc_skp-internal-xml-opentag) · [`find_open_tag`](#cc_skp-internal-xml-find_open_tag) · [`Element`](#cc_skp-internal-xml-element) · [`find_element`](#cc_skp-internal-xml-find_element) · [`find_screenimage`](#cc_skp-internal-xml-find_screenimage) · [`attr_opt`](#cc_skp-internal-xml-attr_opt) · [`attr`](#cc_skp-internal-xml-attr) · [`attributes`](#cc_skp-internal-xml-attributes)

<a id="cc_skp-internal-xml-opentag"></a>

### struct `OpenTag`

```rust
pub struct OpenTag
```

A match of an opening-tag pattern.

**Fields**

- `attrs: Range<usize>`
- `end: usize`

<a id="cc_skp-internal-xml-find_open_tag"></a>

### fn `find_open_tag`

```rust
pub fn find_open_tag(s: &[u8], from: usize, name: &str, require_gt: bool) -> Option<OpenTag>
```

`<(?:P:)?NAME\b([^>]*)>` (icase) searched from `from`. With
`require_gt = false` the pattern is `<(?:P:)?NAME\b([^>]*)` (no closing
`>`), as material_xml's image lookup uses.

<a id="cc_skp-internal-xml-element"></a>

### struct `Element`

```rust
pub struct Element
```

A match of an element pattern.

**Fields**

- `attrs: Range<usize>`
- `body: Option<Range<usize>>`
- `end: usize`

<a id="cc_skp-internal-xml-find_element"></a>

### fn `find_element`

```rust
pub fn find_element(s: &[u8], from: usize, name: &str) -> Option<Element>
```

`<(?:P:)?NAME\b([^>]*)>([\s\S]*?)</(?:P:)?NAME>` (icase) from `from`.

<a id="cc_skp-internal-xml-find_screenimage"></a>

### fn `find_screenimage`

```rust
pub fn find_screenimage(s: &[u8], from: usize) -> Option<Element>
```

`<(?:P:)?screenimage\b([^>]*?)(?:/>|>([\s\S]*?)</(?:P:)?screenimage>)`
(icase) from `from`: a self-closing tag or one with a body.

<a id="cc_skp-internal-xml-attr_opt"></a>

### fn `attr_opt`

```rust
pub fn attr_opt(s: &[u8], key: &str) -> Option<String>
```

`(?:^|\s)KEY\s*=\s*(?:"([^"]*)"|'([^']*)')` (icase), EOL-normalized and
entity-decoded; `None` when absent.

<a id="cc_skp-internal-xml-attr"></a>

### fn `attr`

```rust
pub fn attr(s: &[u8], key: &str) -> String
```

`(?:^|\s)KEY\s*=\s*(?:"([^"]*)"|'([^']*)')` (icase), entity-decoded; `""`
when absent (core.cpp's `attr`).

<a id="cc_skp-internal-xml-attributes"></a>

### fn `attributes`

```rust
pub fn attributes(s: &[u8]) -> BTreeMap<String, String>
```

Every `name="value"` / `name='value'` attribute
(`([A-Za-z_][\w.:-]*)\s*=\s*(?:"([^"]*)"|'([^']*)')`), entity-decoded;
later duplicates win.

<a id="mod-cc_skp-legacy"></a>

## `cc_skp::legacy`

<sub>`crates/cc_skp/src/legacy/mod.rs`</sub>

Legacy (pre-2021 MFC `CArchive`) reader: SketchUp 3 through 2020
(`legacy.cpp`).
What: decodes classic MFC archive object graphs into the raw model
structures shared with the VFF reader.
Why: classic files are slot-graph based and often large; high-frequency
values live inline in a compact enum, rare payloads are boxed, and
references resolve in explicit passes so peak RAM stays low.
A classic .skp is one MFC object graph: every object is written in full
the first time anything points at it and back-referenced by its store-map
slot afterwards. The walk starts at the material manager (or, with no
materials, at the layer list), recovers the archive's absolute slot base,
then reads materials, layers, component definitions and the root entity
list in file order. Scenes are read from the document tail afterwards.
Beyond the C++ reader this port also surfaces what the Python reader does
(`legacy.py`): each edge's own layer (`GeometryBuilder::edge_layers`),
each face's raw layer id (`RawFace::layer_id`) and attribute values with
their full SketchUp type (`Time`, `Length`, `Point3d`, `Vector3d`, nested
`Array`).

**Re-exports**

- `pub use self::pages::scan_pages_for_layers`
- `pub use self::value::{ LegacyDimConnection, LegacyDimension, LegacyFaceAnchor, LegacyKind, LegacyObject, LegacyPathEntry, LegacyRich, LegacySlotEntry, LegacySlotTable, LegacyText, LegacyValue, }`

**Items:** [`legacy_instance_has_guid`](#cc_skp-legacy-legacy_instance_has_guid) · [`FIRST_V4`](#cc_skp-legacy-first_v4) · [`FIRST_DIB_OBJECT`](#cc_skp-legacy-first_dib_object) · [`FIRST_NAMED_INSTANCE`](#cc_skp-legacy-first_named_instance) · [`FIRST_SINGLE_PREAMBLE_LINE_STYLE`](#cc_skp-legacy-first_single_preamble_line_style) · [`LegacyPathResult`](#cc_skp-legacy-legacypathresult) · [`anchored_text_connection`](#cc_skp-legacy-anchored_text_connection) · [`LegacyEntityListResult`](#cc_skp-legacy-legacyentitylistresult) · [`legacy_connection_paths`](#cc_skp-legacy-legacy_connection_paths) · [`MAX_V20_FILLER_PAD`](#cc_skp-legacy-max_v20_filler_pad) · [`V20FillerHit`](#cc_skp-legacy-v20fillerhit) · [`find_empty_root_after_v20_filler`](#cc_skp-legacy-find_empty_root_after_v20_filler) · [`find_v20_filler_marker`](#cc_skp-legacy-find_v20_filler_marker) · [`parse_legacy`](#cc_skp-legacy-parse_legacy) · [`premodel_attribute_dictionaries_pair`](#cc_skp-legacy-premodel_attribute_dictionaries_pair)

<a id="cc_skp-legacy-legacy_instance_has_guid"></a>

### fn `legacy_instance_has_guid`

```rust
pub fn legacy_instance_has_guid(ver: i32) -> bool
```

<a id="cc_skp-legacy-first_v4"></a>

### const `FIRST_V4`

```rust
pub(crate) const FIRST_V4: i32
```

<a id="cc_skp-legacy-first_dib_object"></a>

### const `FIRST_DIB_OBJECT`

```rust
pub(crate) const FIRST_DIB_OBJECT: i32
```

<a id="cc_skp-legacy-first_named_instance"></a>

### const `FIRST_NAMED_INSTANCE`

```rust
pub(crate) const FIRST_NAMED_INSTANCE: i32
```

<a id="cc_skp-legacy-first_single_preamble_line_style"></a>

### const `FIRST_SINGLE_PREAMBLE_LINE_STYLE`

```rust
pub(crate) const FIRST_SINGLE_PREAMBLE_LINE_STYLE: i32
```

<a id="cc_skp-legacy-legacypathresult"></a>

### struct `LegacyPathResult`

```rust
pub struct LegacyPathResult
```

What follows a legacy linear dimension's connection ref (openskp#384 /
#412): `[entity ref][u32 n1][n1 refs][u32 n2][n2 refs]` - the instance
paths of the anchored entity.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`, `Default`

**Fields**

- `extra: Option<u64>`
- `first: Vec<Option<u64>>`
- `second: Vec<Option<u64>>`
- `first_new: Vec<bool>`

  Whether each entry of `first` / `second` was an object written in full.

- `second_new: Vec<bool>`
- `next: usize`

<a id="cc_skp-legacy-anchored_text_connection"></a>

### fn `anchored_text_connection`

```rust
pub(crate) fn anchored_text_connection(d: &[u8], pos: usize) -> bool
```

Whether the text whose font ends at `pos` is anchored to an entity: after
the two screen-fraction f64s comes the connection block, `[u32 type][u32 4]
[point3d]`, and a type other than 0 or 1 (2, 4, 5 and 7 seen; see
docs/dimension-record-notes.md) anchors the label. Matches Python's
`_anchored_connection`.

<a id="cc_skp-legacy-legacyentitylistresult"></a>

### struct `LegacyEntityListResult`

```rust
pub struct LegacyEntityListResult
```

A legacy definition's entity list, read by `read_legacy_entity_list`:
each item's slot and class name, and the offset just past the list.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`, `Default`

**Fields**

- `items: Vec<(u64, String)>`
- `next: usize`

<a id="cc_skp-legacy-legacy_connection_paths"></a>

### fn `legacy_connection_paths`

```rust
pub fn legacy_connection_paths<F>(data: &[u8], pos: usize, mut read_new_object: F) -> Result<LegacyPathResult> where F: FnMut(usize) -> Result<(u64, usize)>
```

Reads a dimension connection's instance paths from `pos`.
`read_new_object(at)` is called for a path entry MFC wrote in full (the
first time anything pointed at it) and returns `(slot, position just past
the object)`.
A dimension on loose geometry has a null ref and two empty lists (ten zero
bytes, which the old fixed 42/82-byte blocks skipped); one anchored to a
vertex inside nested components carries a ref per component, and a
fixed-size read slid off the record by exactly those refs - silently
truncating the ROOT entity list after it. Matches Python's
`_connection_paths` (openskp#384; found again on a real SketchUp 2017
cabinet, #412).

<a id="cc_skp-legacy-max_v20_filler_pad"></a>

### const `MAX_V20_FILLER_PAD`

```rust
pub(crate) const MAX_V20_FILLER_PAD: usize
```

<a id="cc_skp-legacy-v20fillerhit"></a>

### struct `V20FillerHit`

```rust
pub struct V20FillerHit
```

Result of `find_count_after_v20_filler`: the recovered count and the
offset just past it.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Fields**

- `count: u32`
- `next: usize`

<a id="cc_skp-legacy-find_empty_root_after_v20_filler"></a>

### fn `find_empty_root_after_v20_filler`

```rust
pub fn find_empty_root_after_v20_filler(d: &[u8], count_pos: usize) -> Option<usize>
```

The SketchUp 2020 layout of a model with NO component definitions AND no
root entities. `find_count_after_v20_filler` cannot see it: behind the
filler (an empty string record, then 13 bytes of padding) the only count is
the ROOT entity count, and it is 0, which that search skips as "no count".
Returns the offset of that root count (so the caller can put the cursor
there and read the zero), or `None` when the bytes are not that layout: the
empty string record has to sit within 12 bytes of `count_pos`, and the 13
padding bytes and the count behind it have to be all zero.

<a id="cc_skp-legacy-find_v20_filler_marker"></a>

### fn `find_v20_filler_marker`

```rust
pub(crate) fn find_v20_filler_marker(d: &[u8], count_pos: usize) -> Option<usize>
```

The empty-string filler marker in the 12 bytes from `count_pos`, or `None`
(also when the string there is not empty: that is real data).

<a id="cc_skp-legacy-parse_legacy"></a>

### fn `parse_legacy`

```rust
pub fn parse_legacy(data: &[u8], o: &ParseOptions) -> Result<RawParsed, SkpParseError>
```

Reads a classic (pre-2021) MFC-archive .skp buffer.

<a id="cc_skp-legacy-premodel_attribute_dictionaries_pair"></a>

### fn `premodel_attribute_dictionaries_pair`

```rust
pub(crate) fn premodel_attribute_dictionaries_pair(data: &[u8], ver: i32) -> (ParsedAttrDictionaries, OrderedAttributeDictList)
```

The MODEL's own attribute dictionaries of a classic file (Python's
`_premodel_attribute_dictionaries`, #532).
They sit in the region before the material manager that the object walk
never visits (the model header: thumbnail, attribute containers, camera,
rendering options ...). A component saved as its own file keeps there what
SketchUp's Dynamic Components extension stored on the component's
definition (`dynamic_attributes` with the formulas and options the parts
refer to as `Name!Attr`), so a file of a dynamic component read without
them loses its top level.
The region is not walked, so the store-map numbering is learned from the
bytes: the first CAttributeContainer is a new-class record, followed by
its first CAttributeNamed new-class record (slots b, b+1, b+2); every later
dictionary is a class-ref to b+2, which gives b. Later containers are the
class-refs to b that read as one. Returns the dictionaries of every
container found, empty when there is none or the bytes do not read.
`ModelProperties` (Name, Description, IsDynamic, ...) is SketchUp's own
model-info record. It is stored in a container, but SketchUp's API does
not list it among the model's attribute dictionaries, so it is not one
here either.

<a id="mod-cc_skp-legacy-archive"></a>

## `cc_skp::legacy::archive`

<sub>`crates/cc_skp/src/legacy/archive/mod.rs`</sub>

The MFC object-graph walk (`legacy.cpp`'s `struct Archive`, the per-class
readers and `walk_model`).
What: owns the archive cursor, slot table and per-class object readers,
while `walk` handles slot-base discovery and the top-level walk.
Why: splitting readers from walker coordinates keeps every source module
under the local 2,000-line ratchet without changing slot numbering.

**Re-exports**

- `pub(crate) use walk::{WalkResult, bootstrap_two_materials, probe_layer_anchor_bases, walk_with_bases}`

**Items:** [`Value`](#cc_skp-legacy-archive-value) · [`MAX_LEGACY_DEPTH`](#cc_skp-legacy-archive-max_legacy_depth) · [`is_class_ref`](#cc_skp-legacy-archive-is_class_ref) · [`Archive`](#cc_skp-legacy-archive-archive)

<a id="cc_skp-legacy-archive-value"></a>

### type alias `Value`

```rust
pub(crate) type Value = Rc<LegacyValue>
```

A decoded value (always present for an object read in full).

<a id="cc_skp-legacy-archive-max_legacy_depth"></a>

### const `MAX_LEGACY_DEPTH`

```rust
pub(crate) const MAX_LEGACY_DEPTH: usize
```

Maximum nesting depth for MFC archive objects and attribute arrays (#557).

<a id="cc_skp-legacy-archive-is_class_ref"></a>

### fn `is_class_ref`

```rust
pub(crate) fn is_class_ref(d: &[u8], p: usize, slot: u64) -> bool
```

<a id="cc_skp-legacy-archive-archive"></a>

### struct `Archive`

```rust
pub(crate) struct Archive<'a>
```

**Fields**

- `r: R<'a>`
- `ver: i32`
- `next: u64`
- `base: u64`
- `slots: HashMap<u64, LegacySlotEntry>`
- `pids: HashMap<u64, u64>`
- `class_slot: HashMap<String, u64>`
- `unread_root_entities: usize`
- `walk_start: usize`

*Some fields are private.*

**Methods**

- `pub fn new(d: &'a [u8], ver: i32) -> Self`
- `pub fn object(&mut self, expect: Option<&str>) -> Result<LegacyObject>`
- `pub(crate) fn translate_ref(&self, slot: u64) -> Option<u64>`
- `pub fn collect_trailing_layers(&mut self, mut slots_out: Option<&mut Vec<u64>>, mut layers_out: Option<&mut Vec<(u64, Value)>>, unmatched_class_ref: bool) -> Result<()>`
- `pub(crate) fn resolve_entity_pid(&self, file_slot: u64) -> Option<u64>`
- `pub fn entity_list(&mut self, n: u32, root: bool) -> Result<Vec<LegacyObject>>`

<a id="mod-cc_skp-legacy-archive-walk"></a>

## `cc_skp::legacy::archive::walk`

<sub>`crates/cc_skp/src/legacy/archive/walk.rs`</sub>

Slot-base discovery and the complete classic archive walk.
What: bootstraps the absolute store-map base from the material/layer
prefix and walks definitions and root entities on an `Archive`.
Why: keeping the walker separate from the per-class readers keeps each
source module below the 2,000-line local ratchet while preserving the
same traversal order and slot-base probing semantics.

**Items:** [`WalkResult`](#cc_skp-legacy-archive-walk-walkresult) · [`bootstrap_two_materials`](#cc_skp-legacy-archive-walk-bootstrap_two_materials) · [`probe_layer_anchor_bases`](#cc_skp-legacy-archive-walk-probe_layer_anchor_bases) · [`walk_with_bases`](#cc_skp-legacy-archive-walk-walk_with_bases) · [`definition_starts_at`](#cc_skp-legacy-archive-walk-definition_starts_at)

<a id="cc_skp-legacy-archive-walk-walkresult"></a>

### struct `WalkResult`

```rust
pub(crate) struct WalkResult<'a>
```

The finished walk: the archive (its slot table holds every object), the
root entity list, and the layers and materials in file order.

**Fields**

- `ar: Archive<'a>`
- `root: Vec<LegacyObject>`
- `layers: Vec<(u64, Value)>`
- `materials: Vec<(u64, Option<Value>)>`

<a id="cc_skp-legacy-archive-walk-bootstrap_two_materials"></a>

### fn `bootstrap_two_materials`

```rust
pub(crate) fn bootstrap_two_materials(data: &[u8], ver: i32, mat_hdr: usize) -> Result<u64>
```

<a id="cc_skp-legacy-archive-walk-probe_layer_anchor_bases"></a>

### fn `probe_layer_anchor_bases`

```rust
pub(crate) fn probe_layer_anchor_bases(data: &[u8], ver: i32, start: usize, mat_count: u32) -> Result<Vec<u64>>
```

<a id="cc_skp-legacy-archive-walk-walk_with_bases"></a>

### fn `walk_with_bases`

```rust
pub(crate) fn walk_with_bases<'a>(data: &'a [u8], ver: i32, start: usize, mat_count: u32, bases: &[u64]) -> Result<WalkResult<'a>>
```

<a id="cc_skp-legacy-archive-walk-definition_starts_at"></a>

### fn `definition_starts_at`

```rust
pub(super) fn definition_starts_at(ar: &Archive, at: usize) -> bool
```

<a id="mod-cc_skp-legacy-pages"></a>

## `cc_skp::legacy::pages`

<sub>`crates/cc_skp/src/legacy/pages.rs`</sub>

Scenes (CViewPage records) in a classic file's document tail
(`legacy.cpp`'s `scan_pages_for_layers` and `read_page_list`).

**Items:** [`scan_pages_for_layers`](#cc_skp-legacy-pages-scan_pages_for_layers) · [`read_page_list`](#cc_skp-legacy-pages-read_page_list)

<a id="cc_skp-legacy-pages-scan_pages_for_layers"></a>

### fn `scan_pages_for_layers`

```rust
pub fn scan_pages_for_layers(data: &[u8], start_pos: usize, mut slots: LegacySlotTable) -> Result<Vec<RawPage>>
```

Best-effort scan for CViewPage (scene) records in a legacy (pre-2021 MFC)
file: name + hidden-layer slot ids only, for the narrow capture-flag
combinations this reader understands. `start_pos` is the byte offset to
begin scanning from (where the main entity walk stopped, in a real parse).
Runs as an independent scan over the file tail rather than a sequential
archive read: each candidate is validated by its own local structure (a
name string immediately followed by an empty second string and a
recognized flags word), and any candidate that doesn't fully validate is
silently skipped, so a page this reader can't fully understand is just
absent instead of wrong. Mirrors Python's `legacy._scan_pages`.
Errors only where the C++ throws out of the scan (a flags word cut off by
the end of the buffer, an unreadable header version).

<a id="cc_skp-legacy-pages-read_page_list"></a>

### fn `read_page_list`

```rust
pub(crate) fn read_page_list(data: &[u8], ar: &Archive) -> Option<Vec<RawPage>>
```

Every scene, with its camera and hidden layers, read as a sequence from
the scene list in the file tail. `None` when there is a scene list this
reader can't fully read; an empty list when there is none.

<a id="mod-cc_skp-legacy-reader"></a>

## `cc_skp::legacy::reader`

<sub>`crates/cc_skp/src/legacy/reader.rs`</sub>

The bounds-checked cursor the legacy archive reads through (`legacy.cpp`'s
`struct R`).

**Items:** [`R`](#cc_skp-legacy-reader-r) · [`decode_utf16le`](#cc_skp-legacy-reader-decode_utf16le) · [`header_major`](#cc_skp-legacy-reader-header_major)

<a id="cc_skp-legacy-reader-r"></a>

### struct `R`

```rust
pub(crate) struct R<'a>
```

A read cursor over the whole file: every read is bounds-checked and fails
with `out_of_range` ("legacy archive truncated") past the end.

**Traits:** `Debug`, `Clone`, `Copy`

**Fields**

- `d: &'a [u8]`
- `p: usize`

**Methods**

- `pub fn new(d: &'a [u8], p: usize) -> Self`
- `pub fn need(&self, n: usize) -> Result<()>`
- `pub fn u8(&mut self) -> Result<u8>`
- `pub fn u16(&mut self) -> Result<u16>`
- `pub fn u32(&mut self) -> Result<u32>`
- `pub fn f64(&mut self) -> Result<f64>`
- `pub fn f64s(&mut self, n: usize) -> Result<Vec<f64>>`
- `pub fn vec3(&mut self) -> Result<[f64; 3]>`

  Three doubles.

- `pub fn raw(&mut self, n: usize) -> Result<&'a [u8]>`
- `pub fn skip(&mut self, n: usize) -> Result<()>`
- `pub fn marker(&self) -> bool`

  True when the string-record marker `FF FE FF` starts at the cursor.

- `pub fn peek_u16(&self) -> Result<u16>`
- `pub fn utf16(&mut self) -> Result<String>`

  One MFC `CString` record: `FF FE FF`, a u8 length (escaped to u16 /
  u32), then that many UTF-16LE code units.

- `pub fn attr_value(&mut self, t: u8) -> Result<ParsedAttribute>`

  One typed `CAttributeNamed` value (`Archive::typed`). Every SketchUp
  value type keeps its own kind here (the Python reader's
  `read_typed`): `Byte` (2), `Short` (3), `Int32` (4), `Float` (5),
  `Double` (6), `Bool` (7), `Color` (8), `Time` (9), `String` (10),
  nested `Array` (11), `Length` (12), `Point3d` (17), `Vector3d` (18).

- `pub fn attr_value_pair(&mut self, t: u8) -> Result<(ParsedAttribute, AttributeValue)>`

<a id="cc_skp-legacy-reader-decode_utf16le"></a>

### fn `decode_utf16le`

```rust
pub(crate) fn decode_utf16le(units: &[u8]) -> String
```

UTF-16LE code units to UTF-8: valid surrogate pairs are combined and any
lone surrogate becomes U+FFFD, matching C++'s `decode_utf16le_range`.

<a id="cc_skp-legacy-reader-header_major"></a>

### fn `header_major`

```rust
pub(crate) fn header_major(data: &[u8]) -> Option<std::result::Result<i32, ()>>
```

The major version from the `{N.` in the header's first 96 bytes (NULs
dropped), as the C++ `std::regex("\\{(\\d+)\\.")` + `std::stoi` read it:
`None` when there is no such text, `Some(Err)` when the digits overflow.

<a id="mod-cc_skp-legacy-styles"></a>

## `cc_skp::legacy::styles`

<sub>`crates/cc_skp/src/legacy/styles.rs`</sub>

Classic (SketchUp 2020 and older) model styles (`CSkpStyle` objects in the
file tail; `legacy.cpp`'s `read_model_styles`, #739).

**Items:** [`read_model_styles`](#cc_skp-legacy-styles-read_model_styles)

<a id="cc_skp-legacy-styles-read_model_styles"></a>

### fn `read_model_styles`

```rust
pub(crate) fn read_model_styles(data: &[u8], tail: usize) -> Vec<RawStyle>
```

<a id="mod-cc_skp-legacy-value"></a>

## `cc_skp::legacy::value`

<sub>`crates/cc_skp/src/legacy/value.rs`</sub>

Classic MFC archive decoded value types (`legacy.cpp`'s `V`).
What: holds the decoded entity payloads, slot-table entry and value handle
types shared by the legacy archive walker and PostScript-quality raw model
assembly.
Why: the walker keeps hundreds of thousands of these values alive in the
archive slot table. High-frequency mesh kinds live inline in a compact
`LegacyValue` enum (48 bytes on 64-bit) while rare/large payloads are
boxed behind `LegacyRich`, cutting classic parse peak RAM by more than half.

**Items:** [`LegacyKind`](#cc_skp-legacy-value-legacykind) · [`LegacyDimConnection`](#cc_skp-legacy-value-legacydimconnection) · [`LegacyDimension`](#cc_skp-legacy-value-legacydimension) · [`LegacyFaceAnchor`](#cc_skp-legacy-value-legacyfaceanchor) · [`LegacyPathEntry`](#cc_skp-legacy-value-legacypathentry) · [`LegacyText`](#cc_skp-legacy-value-legacytext) · [`LegacyStrings`](#cc_skp-legacy-value-legacystrings) · [`LegacySpatial`](#cc_skp-legacy-value-legacyspatial) · [`LegacyDictData`](#cc_skp-legacy-value-legacydictdata) · [`LegacyRelations`](#cc_skp-legacy-value-legacyrelations) · [`LegacyRich`](#cc_skp-legacy-value-legacyrich) · [`LegacyEdge`](#cc_skp-legacy-value-legacyedge) · [`LegacyValue`](#cc_skp-legacy-value-legacyvalue) · [`LegacyObject`](#cc_skp-legacy-value-legacyobject) · [`LegacySlotEntry`](#cc_skp-legacy-value-legacyslotentry) · [`LegacySlotTable`](#cc_skp-legacy-value-legacyslottable)

<a id="cc_skp-legacy-value-legacykind"></a>

### enum `LegacyKind`

```rust
pub enum LegacyKind
```

Which entity a decoded `LegacyValue` is (C++ `V::k`).

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`, `Default`

**Variants**

- `None`

  An object this port reads only to stay aligned (camera, thumbnail,
  font).

- `Vertex`
- `Edge`
- `Curve`
- `ArcCurve`
- `EdgeUse`
- `Loop`
- `Face`
- `Attrs`
- `Dict`
- `Layer`
- `Material`
- `Dib`
- `Ftc`
- `Image`
- `Relationship`
- `ConstructionLine`
- `ConstructionPoint`
- `SectionPlane`
- `Dimension`
- `Text`
- `Definition`
- `Instance`

<a id="cc_skp-legacy-value-legacydimconnection"></a>

### struct `LegacyDimConnection`

```rust
pub struct LegacyDimConnection
```

One attached connection of a classic `CDimensionLinear`: the target entity
(vertex, edge, construction point/line, or face), its connection kind and
parameters, and the instance path from the dimension's owner down to the
target (outermost first).

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `kind: u32`
- `target: LegacyPathEntry`
- `path: Vec<LegacyPathEntry>`
- `params: Vec3`

<a id="cc_skp-legacy-value-legacydimension"></a>

### struct `LegacyDimension`

```rust
pub struct LegacyDimension
```

A legacy dimension's decoded geometry, and the raw refs/connections of its
endpoints, resolved in the dimension's owner coordinates once the whole
archive is read.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `geometry: Dimension`
- `connect1: Option<u64>`
- `connect2: Option<u64>`
- `connection1: Option<LegacyDimConnection>`
- `connection2: Option<LegacyDimConnection>`

<a id="cc_skp-legacy-value-legacyfaceanchor"></a>

### struct `LegacyFaceAnchor`

```rust
pub struct LegacyFaceAnchor
```

Raw face-UV anchor carried by a `conn_kind == 7` legacy `CText`, resolved
once the whole archive is read.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `face: u64`
- `path: Vec<u64>`
- `params: Vec3`

<a id="cc_skp-legacy-value-legacypathentry"></a>

### struct `LegacyPathEntry`

```rust
pub struct LegacyPathEntry
```

An instance on the path a classic annotation reaches its anchor through:
`walker` when `slot` is already the walker's (an instance the annotation
wrote in full), else a FILE store-map index, which can point forward and is
translated through the burn bands once the whole archive is read.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`

**Fields**

- `slot: u64`
- `walker: bool`

<a id="cc_skp-legacy-value-legacytext"></a>

### struct `LegacyText`

```rust
pub struct LegacyText
```

A legacy text annotation's decoded geometry and optional vertex/face ref.
One attached to a vertex stores no point: `vertex` is the vertex and
`vertex_path` the instances it is reached through, outermost first (empty
when the vertex is in the label's own entity list).

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `geometry: TextEntity`
- `vertex: Option<u64>`
- `vertex_path: Vec<LegacyPathEntry>`
- `face_anchor: Option<LegacyFaceAnchor>`

<a id="cc_skp-legacy-value-legacystrings"></a>

### struct `LegacyStrings`

```rust
pub struct LegacyStrings
```

The rare string payload of a classic object (names and typed text); boxed
as a group because mesh objects (edge, edge-use, loop, vertex, face) carry
none of it yet make up the vast majority of the archive slot table.
Why: keeping seven empty `String`s inline would waste 168 bytes on every
vertex, edge, edge-use, loop and face slot.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `name: String`
- `description: String`

  Definition only.

- `label: String`
- `line_style: String`
- `text: String`
- `guid: String`
- `tex_file: String`

<a id="cc_skp-legacy-value-legacyspatial"></a>

### struct `LegacySpatial`

```rust
pub struct LegacySpatial
```

The rare spatial payload of a classic object (faces, instances, Ftc,
construction lines, arcs); boxed for the same reason as `LegacyStrings`.
Why: plane/xf/UV vectors, projection directions, construction-line bounds
and arc frames are only needed by a small minority of slots, so boxing
them removes hundreds of inline bytes from every mesh slot.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `plane: Vec<f64>`
- `xf: Vec<f64>`
- `uvf: Vec<f64>`
- `uvb: Vec<f64>`
- `front_projected: bool`
- `back_projected: bool`
- `front_projection: Option<Vec3>`
- `back_projection: Option<Vec3>`
- `direction: Vec3`

  Construction line only: its normalized direction, and its bounded
  segment's start/end (unset when unbounded in that direction).

- `start: Option<Vec3>`
- `end: Option<Vec3>`
- `arc: RawArcFrame`

  Arc curve only.


<a id="cc_skp-legacy-value-legacydictdata"></a>

### struct `LegacyDictData`

```rust
pub struct LegacyDictData
```

Attribute dictionary payload of a `CAttributeNamed`, boxed out of the
common mesh object.
Why: dictionaries are rare and carry two heap-backed collections, so an
inline pair would bloat every vertex/edge/face slot.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `entries: ParsedAttrDict`
- `typed_entries: Vec<(String, AttributeValue)>`

<a id="cc_skp-legacy-value-legacyrelations"></a>

### struct `LegacyRelations`

```rust
pub struct LegacyRelations
```

Child lists used by containers, faces and loops; boxed as a group so mesh
leaves do not carry three empty `Vec`s inline.
Why: each `Vec` costs 24 inline bytes and most slots are leaves that use
none of the three lists.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `loops: Vec<Rc<LegacyValue>>`
- `uses: Vec<Rc<LegacyValue>>`
- `ents: Vec<LegacyObject>`

<a id="cc_skp-legacy-value-legacyrich"></a>

### struct `LegacyRich`

```rust
pub struct LegacyRich
```

Boxed payload for rare or large decoded entity kinds (C++ `V`): material,
layer, definition, instance, face, dictionary, annotation and similar.
What: carries the full flat field set only for kinds that need it; common
mesh kinds are projected out into `LegacyValue`'s inline variants.
Why: faces, materials, layers, instances and annotations are a small
fraction of classic slots, so boxing them behind `LegacyValue::Rich` keeps
the per-slot enum at 48 bytes while preserving every rare payload field
byte-for-byte.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `k: LegacyKind`
- `dimension: Option<Box<LegacyDimension>>`

  Dimension only (boxed, so mesh vertices do not carry it).

- `annotation_text: Option<Box<LegacyText>>`
- `xyz: Vec3`
- `v1: u64`
- `v2: u64`
- `curve: Option<u64>`

  Edge only: the slot of its parent Curve, and the curve itself on the
  edge that first points at it (a back-ref to a curve already read
  carries none).

- `curve_value: Option<Rc<LegacyValue>>`
- `edge: u64`
- `def: u64`
- `attrs: Option<u64>`

  Slot of this entity's CAttributeContainer, or `None` when it has none
  (slot 0 is a legitimate slot, so it cannot double as "absent").

- `tex_dib: u64`
- `inline_tex: bool`

  SketchUp 3-5: the texture image sits inline (bytes in `blob`), no
  store slot.

- `sense: bool`
- `faces_camera: bool`
- `shadows_face_sun: bool`
- `no_scale_mask: u32`
- `is_group: bool`
- `colorized: bool`
- `colorize_type: i32`
- `mat: i32`
- `back_mat: i32`
- `layer: i32`
- `hidden: i32`
- `casts_shadows: i32`
- `receives_shadows: i32`
- `soft: i32`
- `smooth: i32`
- `r: i32`
- `g: i32`
- `b: i32`
- `a: i32`
- `opacity: f64`
- `tw: f64`
- `th: f64`
- `strings: Option<Box<LegacyStrings>>`
- `spatial: Option<Box<LegacySpatial>>`
- `dict: Option<Box<LegacyDictData>>`
- `relations: Option<Box<LegacyRelations>>`
- `blob: Option<Box<[u8]>>`

**Methods**

- `pub fn strings(&self) -> &LegacyStrings`

  Why: returns the same empty default for compact variants as the old flat struct.

- `pub fn strings_mut(&mut self) -> &mut LegacyStrings`
- `pub fn spatial(&self) -> &LegacySpatial`

  Why: preserves the old zeroed spatial payload for compact variants.

- `pub fn spatial_mut(&mut self) -> &mut LegacySpatial`
- `pub fn dict(&self) -> &LegacyDictData`

  Why: preserves the old empty dictionary payload for compact variants.

- `pub fn dict_mut(&mut self) -> &mut LegacyDictData`
- `pub fn loops(&self) -> &[Rc<LegacyValue>]`

  Why: only rich face values carry child loops; other kinds expose an empty slice.

- `pub fn uses(&self) -> &[Rc<LegacyValue>]`

  Why: loops keep ordered edge uses inline, while rich loops retain their boxed relations.

- `pub fn ents(&self) -> &[LegacyObject]`

  Why: only rich containers carry entity lists; other kinds expose an empty slice.

- `pub fn relations_mut(&mut self) -> &mut LegacyRelations`
- `pub fn blob_bytes(&self) -> &[u8]`

  Why: only rich blobs carry bytes; other kinds expose an empty slice.


<a id="cc_skp-legacy-value-legacyedge"></a>

### struct `LegacyEdge`

```rust
pub struct LegacyEdge
```

Compact inline edge payload for the high-frequency `CEdge` slot kind.
Why: edges are a large share of classic slots; packing draw flags and the
curve slot sentinel inline keeps the whole `LegacyValue` enum at <= 48
bytes on 64-bit.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `v1: u64`
- `v2: u64`
- `curve: u64`

  Parent curve slot, or the private `NO_CURVE` sentinel when the edge has
  no curve. Slot numbers are small file indices, so `u64::MAX` is an
  unambiguous marker.

- `curve_value: Option<Rc<LegacyValue>>`
- `layer: i32`
- `mat: u16`

  Drawbase material id, read from the archive's 16-bit material field.

- `flags: u8`

  Bit-packed `hidden`, `casts_shadows`, `receives_shadows`, `soft` and
  `smooth` nonzero flags.


**Methods**

- `pub fn curve(&self) -> Option<u64>`

  Why: `NO_CURVE` is an inline sentinel chosen to keep `LegacyEdge` small
  while preserving the absent/present distinction of the old `Option`,
  encoding the optional curve slot inline without growing the enum past
  48 bytes.


<a id="cc_skp-legacy-value-legacyvalue"></a>

### enum `LegacyValue`

```rust
pub enum LegacyValue
```

One decoded entity of the MFC object graph (C++ `V`), stored compactly.
What: high-frequency geometry slots (`Vertex`, `Edge`, `EdgeUse`, `Loop`,
`Curve`) are small inline variants; rarer/larger classes keep the boxed
`LegacyRich` payload.
Why: classic files allocate one value per entity in the slot table, so
dropping `size_of::<LegacyValue>()` from 888 bytes to 48 bytes saves
hundreds of megabytes on 50k-150k face models and lets them fit the 256 MiB
wasm32 sandbox.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Variants**

- `Empty`

  No decoded payload (`LegacyKind::None`).

- `Vertex(Vec3)`

  `CVertex`: one 3D point.

- `Edge(LegacyEdge)`

  `CEdge`: vertices, curve reference, layer, material and draw flags.

- `EdgeUse { edge: u64, sense: bool }`

  `CEdgeUse`: edge slot and orientation bit.

- `Loop { uses: Vec<Rc<LegacyValue>> }`

  `CLoop`: ordered edge-use children.

- `Curve`

  `CCurve`: plain curve with no decoded payload beyond its kind.

- `Rich(Box<LegacyRich>)`

  Any rarer/larger kind, kept in its full boxed form.


**Methods**

- `pub(crate) fn from_boxed_rich(mut rich: Box<LegacyRich>) -> Self`

  Converts the reader's full draft payload into its compact slot form,
  moving child lists out instead of cloning them.
  Why: the archive reader always fills a flat `LegacyRich`, but the slot
  table keeps values for the whole parse; projecting the common mesh kinds
  here is what drops retained memory from 888 bytes per slot to 48.

- `pub fn kind(&self) -> LegacyKind`

  Why: callers dispatch on the compact variant without matching every enum arm.

- `pub fn strings(&self) -> &LegacyStrings`
- `pub fn spatial(&self) -> &LegacySpatial`
- `pub fn dict(&self) -> &LegacyDictData`
- `pub fn loops(&self) -> &[Rc<LegacyValue>]`
- `pub fn uses(&self) -> &[Rc<LegacyValue>]`
- `pub fn ents(&self) -> &[LegacyObject]`
- `pub fn blob_bytes(&self) -> &[u8]`
- `pub fn xyz(&self) -> Vec3`

  Why: vertices store their point inline while rich kinds read the flat payload.

- `pub fn v1(&self) -> u64`

  Why: edges store endpoint slots inline while rich kinds retain the flat field.

- `pub fn v2(&self) -> u64`

  Why: edges store endpoint slots inline while rich kinds retain the flat field.

- `pub fn edge(&self) -> u64`

  Why: edge-uses store their edge slot inline while rich kinds retain the flat field.

- `pub fn sense(&self) -> bool`

  Why: edge-uses store orientation inline while rich kinds retain the flat field.

- `pub fn curve(&self) -> Option<u64>`
- `pub fn curve_value(&self) -> Option<&Rc<LegacyValue>>`

  Why: edge curve payloads are rare, so the edge keeps only the optional shared handle.

- `pub fn def(&self) -> u64`

  Why: only rich definition/instance values carry a definition slot.

- `pub fn attrs(&self) -> Option<u64>`

  Why: only rich values can reference an attribute container.

- `pub fn inline_tex(&self) -> bool`

  Why: only rich SketchUp 3-5 material values carry an inline texture flag.

- `pub fn faces_camera(&self) -> bool`

  Why: only rich face/instance values carry the camera-facing flag.

- `pub fn shadows_face_sun(&self) -> bool`

  Why: only rich face/instance values carry the sun-shadow flag.

- `pub fn no_scale_mask(&self) -> u32`

  Why: only rich instance values carry the scale-mask bits.

- `pub fn is_group(&self) -> bool`

  Why: only rich instance values distinguish groups from components.

- `pub fn colorized(&self) -> bool`

  Why: only rich instance values carry colorization state.

- `pub fn colorize_type(&self) -> i32`

  Why: only rich instance values carry the colorization type.

- `pub fn mat(&self) -> i32`

  Why: edges store their material inline while rich values read the flat field.

- `pub fn back_mat(&self) -> i32`

  Why: only rich face/texture values carry a back material.

- `pub fn layer(&self) -> i32`

  Why: edges store their layer inline while rich values read the flat field.

- `pub fn hidden(&self) -> i32`

  Why: edges pack hidden state into flags while rich values keep the flat field.

- `pub fn casts_shadows(&self) -> i32`

  Why: edges pack the shadow flag while rich values keep the old default of 1.

- `pub fn receives_shadows(&self) -> i32`

  Why: edges pack the shadow flag while rich values keep the old default of 1.

- `pub fn soft(&self) -> i32`

  Why: edges pack softness into flags while rich values keep the flat field.

- `pub fn smooth(&self) -> i32`

  Why: edges pack smoothness into flags while rich values keep the flat field.

- `pub fn r(&self) -> i32`

  Why: rich colors carry RGB channels; compact variants expose the old default 128.

- `pub fn g(&self) -> i32`

  Why: rich colors carry RGB channels; compact variants expose the old default 128.

- `pub fn b(&self) -> i32`

  Why: rich colors carry RGB channels; compact variants expose the old default 128.

- `pub fn a(&self) -> i32`

  Why: rich colors carry alpha; compact variants expose the old default 255.

- `pub fn opacity(&self) -> f64`

  Why: only rich materials/colors carry opacity.

- `pub fn tw(&self) -> f64`

  Why: only rich textures carry width scale.

- `pub fn th(&self) -> f64`

  Why: only rich textures carry height scale.

- `pub fn tex_dib(&self) -> u64`

  Why: only rich material/texture values carry a DIB slot.

- `pub fn dimension(&self) -> Option<&LegacyDimension>`

  Why: dimensions are rare, so their decoded data stays boxed in rich values.

- `pub fn annotation_text(&self) -> Option<&LegacyText>`

  Why: annotations are rare, so their decoded text stays boxed in rich values.


<a id="cc_skp-legacy-value-legacyobject"></a>

### struct `LegacyObject`

```rust
pub struct LegacyObject
```

One object read off the archive (C++ `tuple<slot, class name, V>`): a null
reference has an empty `name`; a back-ref into the unwalked pre-model
region is named `"premodel"`, one into a burned connection-point band
`"reserved"`.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `slot: u64`
- `name: Rc<str>`
- `v: Option<Rc<LegacyValue>>`

**Methods**

- `pub(crate) fn null() -> Self`

<a id="cc_skp-legacy-value-legacyslotentry"></a>

### struct `LegacySlotEntry`

```rust
pub struct LegacySlotEntry
```

One legacy MFC archive slot-table entry: either a class declaration
(`cls`, `name`/`schema` identify the class, `v` unused) or a read object
(`v` holds its decoded value, possibly `None` for object kinds this port
doesn't decode). Public so `scan_pages_for_layers` is unit-testable
without the full archive type.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `cls: bool`
- `name: Rc<str>`
- `schema: i32`
- `v: Option<Rc<LegacyValue>>`

<a id="cc_skp-legacy-value-legacyslottable"></a>

### struct `LegacySlotTable`

```rust
pub struct LegacySlotTable<'a>
```

A minimal view into an archive's slot-table bookkeeping - the only pieces
the page (scene) scanner needs. The real reader wraps its own archive's
tables; a test can hand-build just the entries a case needs.

**Fields**

- `slots: &'a mut HashMap<u64, LegacySlotEntry>`
- `class_slot: &'a mut HashMap<String, u64>`
- `next: &'a mut u64`

**Methods**

- `pub fn alloc(&mut self, e: LegacySlotEntry) -> u64`

<a id="mod-cc_skp-model"></a>

## `cc_skp::model`

<sub>`crates/cc_skp/src/model.rs`</sub>

The parsed SketchUp model (`model.hpp` / `model.cpp`).

**Items:** [`EntityId`](#cc_skp-model-entityid) · [`ByteBuffer`](#cc_skp-model-bytebuffer) · [`Vec3`](#cc_skp-model-vec3) · [`Color3`](#cc_skp-model-color3) · [`Color4`](#cc_skp-model-color4) · [`METRES_TO_INCHES`](#cc_skp-model-metres_to_inches) · [`AttributeKind`](#cc_skp-model-attributekind) · [`ParsedAttribute`](#cc_skp-model-parsedattribute) · [`format_double`](#cc_skp-model-format_double) · [`ParsedAttrDict`](#cc_skp-model-parsedattrdict) · [`ParsedAttrDictionaries`](#cc_skp-model-parsedattrdictionaries) · [`StringDictionaries`](#cc_skp-model-stringdictionaries) · [`stringify_attr_dict`](#cc_skp-model-stringify_attr_dict) · [`stringify_attr_dictionaries`](#cc_skp-model-stringify_attr_dictionaries) · [`AttributeValue`](#cc_skp-model-attributevalue) · [`OrderedAttributeDict`](#cc_skp-model-orderedattributedict) · [`OrderedAttributeDictList`](#cc_skp-model-orderedattributedictlist) · [`Vertex`](#cc_skp-model-vertex) · [`Edge`](#cc_skp-model-edge) · [`ArcCurve`](#cc_skp-model-arccurve) · [`CoEdge`](#cc_skp-model-coedge) · [`Face`](#cc_skp-model-face) · [`Layer`](#cc_skp-model-layer) · [`Texture`](#cc_skp-model-texture) · [`Material`](#cc_skp-model-material) · [`StyleItem`](#cc_skp-model-styleitem) · [`StyleWatermark`](#cc_skp-model-stylewatermark) · [`Style`](#cc_skp-model-style) · [`Instance`](#cc_skp-model-instance) · [`SectionPlane`](#cc_skp-model-sectionplane) · [`TextEntity`](#cc_skp-model-textentity) · [`Dimension`](#cc_skp-model-dimension) · [`constrained_offset_vector`](#cc_skp-model-constrained_offset_vector) · [`ConstructionLine`](#cc_skp-model-constructionline) · [`ConstructionPoint`](#cc_skp-model-constructionpoint) · [`PAGE_USE_CAMERA`](#cc_skp-model-page_use_camera) · [`PAGE_USE_RENDERING_OPTIONS`](#cc_skp-model-page_use_rendering_options) · [`PAGE_USE_SHADOW_INFO`](#cc_skp-model-page_use_shadow_info) · [`PAGE_USE_AXES`](#cc_skp-model-page_use_axes) · [`PAGE_USE_HIDDEN`](#cc_skp-model-page_use_hidden) · [`PAGE_USE_HIDDEN_LAYERS`](#cc_skp-model-page_use_hidden_layers) · [`PAGE_USE_SECTION_PLANES`](#cc_skp-model-page_use_section_planes) · [`PAGE_USE_HIDDEN_GEOMETRY`](#cc_skp-model-page_use_hidden_geometry) · [`PAGE_USE_HIDDEN_OBJECTS`](#cc_skp-model-page_use_hidden_objects) · [`Page`](#cc_skp-model-page) · [`ViewCamera`](#cc_skp-model-viewcamera) · [`LooseEdgeRun`](#cc_skp-model-looseedgerun) · [`Definition`](#cc_skp-model-definition) · [`loose_edge_runs`](#cc_skp-model-loose_edge_runs) · [`SkpModel`](#cc_skp-model-skpmodel)

<a id="cc_skp-model-entityid"></a>

### type alias `EntityId`

```rust
pub type EntityId = i64
```

Unique entity id from the file.

<a id="cc_skp-model-bytebuffer"></a>

### type alias `ByteBuffer`

```rust
pub type ByteBuffer = Vec<u8>
```

Raw bytes.

<a id="cc_skp-model-vec3"></a>

### type alias `Vec3`

```rust
pub type Vec3 = [f64; 3]
```

`(x, y, z)`.

<a id="cc_skp-model-color3"></a>

### type alias `Color3`

```rust
pub type Color3 = [u8; 3]
```

RGB 0..255.

**Traits:** `MaterialColor`

<a id="cc_skp-model-color4"></a>

### type alias `Color4`

```rust
pub type Color4 = [u8; 4]
```

RGBA 0..255.

**Traits:** `MaterialColor`

<a id="cc_skp-model-metres_to_inches"></a>

### const `METRES_TO_INCHES`

```rust
pub const METRES_TO_INCHES: f64
```

1 metre = 39.37007874015748 inches (SketchUp native unit). Shared by every
exporter that takes a coordinate scale factor.

<a id="cc_skp-model-attributekind"></a>

### enum `AttributeKind`

```rust
pub enum AttributeKind
```

The C++ `ParsedAttribute::Kind` an attribute value maps to. The Rust enum
`ParsedAttribute` distinguishes a few more SketchUp types (Point3d vs
Vector3d, Time) that the C++ port folds into `Vec` / `Integer`.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`

**Variants**

- `Null`
- `String`
- `Integer`
- `Float`
- `Vec`
- `Array`
- `Boolean`
- `Length`

<a id="cc_skp-model-parsedattribute"></a>

### enum `ParsedAttribute`

```rust
pub enum ParsedAttribute
```

One attribute-dictionary value, covering every value type SketchUp stores
(legacy `CAttributeNamed` types 0/4/6/7/9/10/11/12/17/18 and the VFF `A438`
wrapper's AD38/A738/A938/AF38/AA38/B438/B538/AE38 tags):

* `Null` - an explicitly present key with no value (and any value tag this
  reader does not recognise, rather than a wrong guess).
* `Length` keeps its own kind (VFF `AF38`, legacy type 12) so it can be
  written back as a Length; it stringifies exactly like `Float`.
* `Boolean` (VFF `AA38`, legacy type 7) stringifies as `1` / `0`.
* `Time` (legacy type 9, a `time_t`) stringifies like `Integer`.
`Instance::properties` stays a `map<string,string>` view of a dictionary
named `dynamic_attributes`; scene / JSON / IFC stringify every named
dictionary with `ParsedAttribute::to_string`. The model keeps types.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`, `fmt::Display`, `PartialEq<str>`, `PartialEq<&str>`, `PartialEq<String>`, `From<&str>`, `From<String>`

**Variants**

- `Null`
- `String(String)`
- `Integer(i64)`
- `Float(f64)`
- `Length(f64)`

  SketchUp `Length` (inches).

- `Boolean(bool)`
- `Time(i64)`

  `time_t` seconds.

- `Point3d(Vec3)`
- `Vector3d(Vec3)`
- `Array(Vec<ParsedAttribute>)`

**Methods**

- `pub fn kind(&self) -> AttributeKind`

  The C++ kind this value maps to.

- `pub fn text(&self) -> &str`

  The string, or `""` (C++ `text`).

- `pub fn integer(&self) -> i64`

  Integer / Time / Boolean (1/0) value, or 0 (C++ `integer`).

- `pub fn number(&self) -> f64`

  Float / Length value, or 0 (C++ `number`).

- `pub fn vec(&self) -> Vec3`

  Point3d / Vector3d value, or zeros (C++ `vec`).

- `pub fn array(&self) -> &[ParsedAttribute]`

  Array items, or an empty slice (C++ `array`).

- `pub fn is_null(&self) -> bool`

<a id="cc_skp-model-format_double"></a>

### fn `format_double`

```rust
pub fn format_double(v: f64) -> String
```

Shortest round-trip text of a double, as C++ `std::to_chars(double)` writes
it: the shortest digits, in fixed or scientific notation, whichever is
shorter (fixed on a tie); scientific uses a signed, two-digit-minimum
exponent (`1e+20`, `1e-07`).

<a id="cc_skp-model-parsedattrdict"></a>

### type alias `ParsedAttrDict`

```rust
pub type ParsedAttrDict = BTreeMap<String, ParsedAttribute>
```

One named dictionary's entries.

<a id="cc_skp-model-parsedattrdictionaries"></a>

### type alias `ParsedAttrDictionaries`

```rust
pub type ParsedAttrDictionaries = BTreeMap<String, ParsedAttrDict>
```

Dictionaries keyed by their declared name.

<a id="cc_skp-model-stringdictionaries"></a>

### type alias `StringDictionaries`

```rust
pub type StringDictionaries = BTreeMap<String, BTreeMap<String, String>>
```

A stringified dictionary set (scene / JSON / IFC view).

<a id="cc_skp-model-stringify_attr_dict"></a>

### fn `stringify_attr_dict`

```rust
pub fn stringify_attr_dict(src: &ParsedAttrDict) -> BTreeMap<String, String>
```

Stringifies every value of one dictionary.

<a id="cc_skp-model-stringify_attr_dictionaries"></a>

### fn `stringify_attr_dictionaries`

```rust
pub fn stringify_attr_dictionaries(src: &ParsedAttrDictionaries) -> StringDictionaries
```

Stringifies every value of every dictionary.

<a id="cc_skp-model-attributevalue"></a>

### enum `AttributeValue`

```rust
pub enum AttributeValue
```

A custom attribute value covering all 13 classic `CAttributeNamed` value types:
`0x00` `Null`, `0x02` `Byte`, `0x03` `Short`, `0x04` `Int32`, `0x05` `Float`,
`0x06` `Double`, `0x07` `Bool`, `0x08` `Color`, `0x09` `Timestamp`, `0x0A` `String`,
`0x0B` `Array`, `0x0C` `Length`, `0x11` `Point3d`, `0x12` `Vector3d`.

**Traits:** `Clone`, `Debug`, `PartialEq`, `From<&str>`, `From<String>`, `From<i32>`, `From<f64>`, `From<bool>`

**Variants**

- `Null`

  Null / Empty (`0x00`).

- `Byte(u8)`

  Unsigned 8-bit byte (`0x02`).

- `Short(i16)`

  Signed 16-bit integer (`0x03`).

- `Int32(i32)`

  Signed 32-bit integer (`0x04`).

- `Float(f32)`

  IEEE 754 32-bit float (`0x05`).

- `Double(f64)`

  IEEE 754 64-bit double (`0x06`).

- `Bool(bool)`

  Boolean (`0x07`).

- `Color(Color4)`

  RGBA colour (`0x08`).

- `Timestamp(u32)`

  Unsigned 32-bit Unix timestamp in seconds (`0x09`).

- `String(String)`

  UTF-16 string (`0x0A`).

- `Array(Vec<AttributeValue>)`

  Nested array of typed attribute values (`0x0B`).

- `Length(f64)`

  SketchUp `Length` in inches (`0x0C`).

- `Point3d(Vec3)`

  SketchUp `Geom::Point3d` (`0x11`).

- `Vector3d(Vec3)`

  SketchUp `Geom::Vector3d` (`0x12`).


<a id="cc_skp-model-orderedattributedict"></a>

### struct `OrderedAttributeDict`

```rust
pub struct OrderedAttributeDict
```

One ordered `CAttributeNamed` dictionary preserving exact classic value types and entry order.

**Traits:** `Clone`, `Debug`, `PartialEq`, `Default`

**Fields**

- `name: String`
- `entries: Vec<(String, AttributeValue)>`

<a id="cc_skp-model-orderedattributedictlist"></a>

### type alias `OrderedAttributeDictList`

```rust
pub type OrderedAttributeDictList = Vec<OrderedAttributeDict>
```

Ordered list of `OrderedAttributeDict`s on an entity or model.

<a id="cc_skp-model-vertex"></a>

### struct `Vertex`

```rust
pub struct Vertex
```

3D point in raw SketchUp space (Z-up, inches).

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Default`

**Fields**

- `id: EntityId`
- `x: f64`
- `y: f64`
- `z: f64`

<a id="cc_skp-model-edge"></a>

### struct `Edge`

```rust
pub struct Edge
```

Straight line segment connecting two vertices.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `id: EntityId`
- `v1_id: EntityId`
- `v2_id: EntityId`
- `soft: bool`

  Soft edge flag (suppresses edge rendering across coplanar faces).

- `smooth: bool`

  Smooth edge flag (enables vertex normal interpolation).

- `hidden: bool`

  Hidden edge flag (explicit "Hide" bit on this edge).

- `casts_shadows: bool`

  Whether the edge casts shadows (`D307` bit `0x02` in 2021+ files,
  `CDrawBase` byte 3 in SketchUp 4–2020 classic files; `true` when absent
  or in files older than SketchUp 4).

- `curve_id: Option<EntityId>`

  SketchUp's own `Edge#curve` grouping: the id of the Curve this edge
  belongs to, or `None`. Edges sharing a curve_id were drawn as one
  continuous multi-segment line or arc; if the curve is an arc,
  `Definition::arcs` has it under the same id.

- `layer: String`

  This edge's own layer, resolved to a name (Python port's `Edge.layer`,
  VFF `D007 > D207`, the legacy drawbase's layer field); `""` when the
  file carries no explicit override (legacy: the default id 0), the raw id
  as text when it names no known layer. Only meaningful for a *loose*
  edge - a face-bounded edge's layer is cosmetic.

- `layer_id: Option<EntityId>`

  The raw layer id behind `Edge::layer`, or `None`.

- `persistent_id: u64`

  SketchUp's persistent entity id (`0` when the file predates SketchUp
  2017 persistent ids). Matches entries in `Page::hidden_entity_ids`.


<a id="cc_skp-model-arccurve"></a>

### struct `ArcCurve`

```rust
pub struct ArcCurve
```

The analytic arc behind a curve: SketchUp's own ArcCurve.
The arc is the set of points `center + cos(t) * x_axis + sin(t) * y_axis`
for t from `start_angle` to `end_angle`. For a circle `x_axis` and `y_axis`
are perpendicular and both of length `ArcCurve::radius`; an arc scaled
non-uniformly stores an affine image of a circle. Lengths are in inches, in
the definition's local space.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Default`

**Fields**

- `center: Vec3`
- `normal: Vec3`

  Unit normal of the arc's plane.

- `x_axis: Vec3`

  Vector from the centre to the arc's start (length = radius).

- `y_axis: Vec3`

  normal x x_axis.

- `start_angle: f64`

  Start parameter in radians.

- `end_angle: f64`

  End parameter in radians. A full circle has `end_angle == start_angle`
  in a classic (pre-2021) file and `start_angle + 2 pi` in a 2021+ file;
  `ArcCurve::is_full_circle` covers both.


**Methods**

- `pub fn radius(&self) -> f64`

  Length of `x_axis`.

- `pub fn is_full_circle(&self) -> bool`

<a id="cc_skp-model-coedge"></a>

### struct `CoEdge`

```rust
pub struct CoEdge
```

Oriented edge reference within a face loop.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`

**Fields**

- `edge_id: EntityId`
- `orientation: i64`

  +1 = same direction as the edge, -1 = reversed.


<a id="cc_skp-model-face"></a>

### struct `Face`

```rust
pub struct Face
```

Planar polygon bounded by outer and inner (hole) edge loops.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `id: EntityId`
- `loops: Vec<Vec<CoEdge>>`

  `loops[0]` = outer boundary, `loops[1..]` = holes.

- `normal: Option<Vec3>`
- `material_id: Option<EntityId>`

  Front-face material id (references `SkpModel::materials`).

- `back_material_id: Option<EntityId>`

  Back-face material id.

- `uv_transform: Option<[f64; 9]>`

  Front-face 3x3 row-major UV transform.

- `uv_transform_back: Option<[f64; 9]>`

  Back-face 3x3 row-major UV transform.

- `uv_projected: bool`

  The texture is PROJECTED (e.g. the Add Location terrain drape): its UVs
  run in the projection plane's frame, not the face frame.

- `uv_projected_back: bool`
- `uv_projection: Option<Vec3>`

  Direction the front texture is projected along, or `None` when it is
  not projected or the stored vector has no length.

- `uv_projection_back: Option<Vec3>`

  The same for the back side.

- `hidden: bool`

  SketchUp's "Hide" on this face (not a layer visibility toggle).

- `layer: String`

  Name of the face's layer. `""` for faces on the default layer, which
  VFF files don't record per face, and for every legacy face.

- `layer_id: Option<EntityId>`

  The raw layer id behind `Face::layer` (Python port's `Face.layer`), or
  `None`. A legacy face always carries one (its drawbase layer field, `0`
  for the default layer), even though its `layer` name stays `""`.

- `persistent_id: u64`

  SketchUp's persistent entity id (`0` when the file predates SketchUp
  2017 persistent ids). Matches entries in `Page::hidden_entity_ids`.

- `attribute_dictionaries: ParsedAttrDictionaries`

  Named attribute dictionaries attached directly to this face.

- `typed_attribute_dictionaries: OrderedAttributeDictList`

  Ordered typed attribute dictionaries preserving all 13 classic value types.


<a id="cc_skp-model-layer"></a>

### struct `Layer`

```rust
pub struct Layer
```

Organization layer (tag).

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `name: String`
- `color: Color3`
- `hidden: bool`

  Whether the layer's visibility is switched off.

- `line_style: String`

  Name of the tag's line style (`"Dash"`, `"Dot"`, ...), or `""` when unset.

- `attribute_dictionaries: StringDictionaries`

  Named `CAttributeNamed` dictionaries on this `CLayer` (legacy only).

- `parsed_dictionaries: ParsedAttrDictionaries`

  Typed parsed attribute dictionaries on this `CLayer`.

- `typed_attribute_dictionaries: OrderedAttributeDictList`

  Ordered typed attribute dictionaries preserving all 13 classic value types.

- `id: Option<EntityId>`

  The layer (tag) id that `Face::layer_id`, `Edge::layer_id` and
  the other entities' layer ids name, or `None` when no id resolves to
  this layer (Python's `Layer.id`). When several ids name the same
  layer, the first one; `SkpModel::layers_by_id` has them all.


<a id="cc_skp-model-texture"></a>

### struct `Texture`

```rust
pub struct Texture
```

Embedded texture image data and metadata.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `filename: String`

  Original image filename inside the SKP archive.

- `width: f64`

  Horizontal tile size (inches).

- `height: f64`

  Vertical tile size (inches).

- `data: Option<ByteBuffer>`

  Raw image file bytes (PNG/JPG/BMP).


**Methods**

- `pub fn save(&self, path: impl AsRef<Path>) -> io::Result<()>`

  Saves the image bytes to `path`.


<a id="cc_skp-model-material"></a>

### struct `Material`

```rust
pub struct Material
```

Surface material properties.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `name: String`
- `color: Color4`
- `transparency: f64`

  Opacity factor [0 = fully transparent, 1 = fully opaque].

- `id: Option<EntityId>`

  First TLV entity id that names this material.

- `texture: Option<Texture>`
- `colorized: bool`
- `colorize_type: i32`
- `attribute_dictionaries: ParsedAttrDictionaries`
- `typed_attribute_dictionaries: OrderedAttributeDictList`

<a id="cc_skp-model-styleitem"></a>

### struct `StyleItem`

```rust
pub struct StyleItem
```

One `<sty:item>` of a style.xml: the raw `<t:variant>` of a style setting.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`, `Default`

**Fields**

- `r#type: i32`

  Variant type attribute: 1 bool, 3/4 int32, 5 ABGR color in older files,
  6 float, 7 double, 13 nested XML such as the watermark list.

- `value: String`

  Variant text, trimmed; nested XML is kept verbatim.


<a id="cc_skp-model-stylewatermark"></a>

### struct `StyleWatermark`

```rust
pub struct StyleWatermark
```

One watermark of a style (style.xml item 5001, a `<screenimage>`), in file
order. The "<MODEL SPACE>" separator entry is not included.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`, `Default`

**Fields**

- `name: String`
- `attributes: BTreeMap<String, String>`

  Raw `<screenimage>` attributes, entity-decoded (`name` excluded).

- `image_path: String`

  Image path as the style names it.

- `file_name: String`

  Original image file name.

- `image: Option<ByteBuffer>`

  Raw image bytes, when the ZIP has the entry.


<a id="cc_skp-model-style"></a>

### struct `Style`

```rust
pub struct Style
```

Bundled rendering style settings.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`, `Default`

**Fields**

- `name: String`
- `description: String`
- `front_color: Option<Color3>`

  Default front face color (item 2002).

- `back_color: Option<Color3>`

  Default back face color (item 2003).

- `items: BTreeMap<i32, StyleItem>`

  Every item of the style.xml, keyed by SketchUp's item id.

- `watermarks: Vec<StyleWatermark>`
- `folder: String`

  Folder of this style in the SKP ZIP ("styles/<folder>/style.xml").
  Empty for a classic (SketchUp 2020 and older) file, which has no folders.

- `active: bool`

  The model's current style.

- `working_copy: bool`

  Working copy of the current style (folder "<folder>_1").

- `modified: bool`

  On the current style: edited without updating the style.


<a id="cc_skp-model-instance"></a>

### struct `Instance`

```rust
pub struct Instance
```

Component or group placement within a definition.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `name: String`
- `ref_idx: Option<EntityId>`

  Id of the placed definition.

- `guid: String`

  GUID of the placed definition.

- `matrix: Vec<f64>`

  13-value transform: 0-8 the row-major 3x3, 9-11 translation, 12 the
  scale term (`1/w`); empty when the file stores none.

- `layer: String`

  This instance's own explicit layer override, or `""`.

- `properties: BTreeMap<String, String>`

  View of `attribute_dictionaries["dynamic_attributes"]`, stringified.

- `attribute_dictionaries: ParsedAttrDictionaries`

  Every attribute dictionary on this instance, values typed.

- `material_id: Option<EntityId>`

  Instance material override id.

- `hidden: bool`

  SketchUp's "Hide" on this placement.

- `id: Option<EntityId>`

  The placement's own persistent entity id (VFF and 2017+ classic).

- `is_group: bool`

  True when this placement was read from a classic `CGroup` record.

- `typed_attribute_dictionaries: OrderedAttributeDictList`

  Ordered typed attribute dictionaries preserving all 13 classic value types.


**Methods**

- `pub fn matrix4x4(&self) -> Option<[f64; 16]>`

  `Instance::matrix` as a column-major 4x4 matrix with the scale term
  folded in (Python's `Instance.matrix4x4`); see
  [`instance_matrix_to_4x4`](crate::transforms::instance_matrix_to_4x4).


<a id="cc_skp-model-sectionplane"></a>

### struct `SectionPlane`

```rust
pub struct SectionPlane
```

Section plane entity.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `plane: [f64; 4]`

  `[a, b, c, d]` of the plane `a*x + b*y + c*z + d = 0`, in the owner's
  local inches.

- `name: String`
- `label: String`

  The plane's short symbol, shown on its tag.

- `layer: String`
- `hidden: bool`

  Whether the plane itself is hidden. A hidden plane can still be the
  active cut.

- `id: Option<EntityId>`

  The plane's persistent entity id, or `None` when the reader found
  none. `Definition::active_section_plane_id` and
  `Page::active_section_plane_id` refer to planes by this id, and
  `Page::hidden_entity_ids` lists it when a scene hides the plane.


<a id="cc_skp-model-textentity"></a>

### struct `TextEntity`

```rust
pub struct TextEntity
```

Text annotation entity.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `text: String`
- `hidden: bool`
- `layer: String`

  Explicit tag name, or empty for the default tag.

- `point: Option<Vec3>`

  Anchor position in owner-local inches; `None` when unresolved. For a
  label attached to a vertex it is that vertex's position, taken out
  through the instances the label reaches it through.

- `label_point: Option<Vec3>`

  Same stored 3-vector as `Self::leader` in inches, or `None` when
  unresolved; kept for compatibility (earlier OpenSKP writers stored
  `point + leader` here).

- `leader: Option<Vec3>`

  The leader as SketchUp stores it (the same stored value as
  `Self::label_point`), in inches, or `None` when unresolved. With a
  pushpin leader (`leader_type == 2`) it is the vector from `Self::point`
  to the label, in owner-local space. With a view-based leader
  (`leader_type == 1`) it is in the saved camera's frame, `x` to the right
  and `y` up on screen (`z` zero): the label is at
  `point + x * right + y * up` independent of zoom or projection.

- `screen_position: Option<[f64; 2]>`

  Normalized screen fractions (used when `leader_type` is zero).

- `leader_type: i32`
- `arrow_type: i32`
- `display_leader: bool`
- `material_id: Option<EntityId>`

  ID of the material painted on the label (`Material::id`), which colors
  its text and leader; `None` when it has SketchUp's default color.


<a id="cc_skp-model-dimension"></a>

### struct `Dimension`

```rust
pub struct Dimension
```

A linear dimension (SketchUp's Dimension tool).
The legacy reader recovers free endpoints and vertex attachments in the
owning entities; unresolved attachments remain unset. See
`SkpModel::dimensions` for the VFF model-level, world-space list.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `text: String`

  Displayed text; empty when it shows the auto-computed value.

- `hidden: bool`
- `a: Option<Vec3>`

  First measured point in inches in the owning entities' space
  (definition-local, or world at the model root), or unset when
  unresolved.

- `b: Option<Vec3>`

  Second measured point.

- `offset: f64`

  Offset distance (inches) of the dimension line from the a-b segment.

- `plane_x: Option<Vec3>`

  Historical frame field: VFF `5BCF` (plane normal), legacy X axis, or
  unset.

- `normal: Option<Vec3>`

  Historical frame field: VFF `5BD0` (X axis), legacy plane normal, or
  unset.

- `offset_vector: Option<Vec3>`

  Explicit offset for legacy or VFF dimensions constrained to a plane
  axis. Preserves the side of the line independently of endpoint order.

- `axis: u32`

  What the dimension line is constrained to: `0` nothing (it runs along
  `b - a`), `1` the plane's X axis, `2` the plane's Y axis.

- `layer: String`

  Explicit tag name, or empty for the default tag.

- `material_id: Option<EntityId>`

  ID of the material painted on the dimension (`Material::id`), which
  colors its text and lines; `None` when it has SketchUp's default color.


<a id="cc_skp-model-constrained_offset_vector"></a>

### fn `constrained_offset_vector`

```rust
pub(crate) fn constrained_offset_vector(axis: u32, normal: Vec3, x: Vec3, offset: f64) -> Option<Vec3>
```

The offset vector of a dimension constrained to a plane axis (`axis` 1 or
2), from its plane `normal`, X axis `x` and signed `offset`; `None` for
any other mode, which keeps only the scalar offset.

<a id="cc_skp-model-constructionline"></a>

### struct `ConstructionLine`

```rust
pub struct ConstructionLine
```

A construction/guide line: point + normalized direction; `start`/`end` are
unset when the line is unbounded in that direction.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `point: Vec3`
- `direction: Vec3`
- `start: Option<Vec3>`
- `end: Option<Vec3>`
- `layer: String`

  Name of the layer (tag) the guide is assigned to, or `""` for the
  default layer (Layer0).

- `hidden: bool`

  Whether the guide is hidden (SketchUp's "Hide" on this specific guide,
  not a layer/tag visibility toggle).

- `attribute_dictionaries: ParsedAttrDictionaries`

  Every custom attribute dictionary attached to the guide, keyed by name,
  with values keeping their real type.

- `typed_attribute_dictionaries: OrderedAttributeDictList`

  The same dictionaries in file order with writer-ready values. Classic
  files only, like the other entities' typed dictionaries.


<a id="cc_skp-model-constructionpoint"></a>

### struct `ConstructionPoint`

```rust
pub struct ConstructionPoint
```

A construction/guide point.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `position: Vec3`
- `layer: String`

  Name of the layer (tag) the guide is assigned to, or `""` for the
  default layer (Layer0).

- `hidden: bool`

  Whether the guide is hidden (SketchUp's "Hide" on this specific guide,
  not a layer/tag visibility toggle).

- `attribute_dictionaries: ParsedAttrDictionaries`

  Every custom attribute dictionary attached to the guide, keyed by name,
  with values keeping their real type.

- `typed_attribute_dictionaries: OrderedAttributeDictList`

  The same dictionaries in file order with writer-ready values. Classic
  files only, like the other entities' typed dictionaries.


<a id="cc_skp-model-page_use_camera"></a>

### const `PAGE_USE_CAMERA`

```rust
pub const PAGE_USE_CAMERA: u32
```

Bits of `Page::capture_flags`, named after SketchUp's public Ruby API
(`Sketchup::Page#use_camera?` and so on).

<a id="cc_skp-model-page_use_rendering_options"></a>

### const `PAGE_USE_RENDERING_OPTIONS`

```rust
pub const PAGE_USE_RENDERING_OPTIONS: u32
```

<a id="cc_skp-model-page_use_shadow_info"></a>

### const `PAGE_USE_SHADOW_INFO`

```rust
pub const PAGE_USE_SHADOW_INFO: u32
```

<a id="cc_skp-model-page_use_axes"></a>

### const `PAGE_USE_AXES`

```rust
pub const PAGE_USE_AXES: u32
```

<a id="cc_skp-model-page_use_hidden"></a>

### const `PAGE_USE_HIDDEN`

```rust
pub const PAGE_USE_HIDDEN: u32
```

<a id="cc_skp-model-page_use_hidden_layers"></a>

### const `PAGE_USE_HIDDEN_LAYERS`

```rust
pub const PAGE_USE_HIDDEN_LAYERS: u32
```

<a id="cc_skp-model-page_use_section_planes"></a>

### const `PAGE_USE_SECTION_PLANES`

```rust
pub const PAGE_USE_SECTION_PLANES: u32
```

<a id="cc_skp-model-page_use_hidden_geometry"></a>

### const `PAGE_USE_HIDDEN_GEOMETRY`

```rust
pub const PAGE_USE_HIDDEN_GEOMETRY: u32
```

<a id="cc_skp-model-page_use_hidden_objects"></a>

### const `PAGE_USE_HIDDEN_OBJECTS`

```rust
pub const PAGE_USE_HIDDEN_OBJECTS: u32
```

<a id="cc_skp-model-page"></a>

### struct `Page`

```rust
pub struct Page
```

A saved scene ("page").

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `name: String`
- `eye: Option<Vec3>`
- `target: Option<Vec3>`
- `up: Option<Vec3>`
- `fov: f64`

  Field of view in degrees.

- `parallel: bool`

  Parallel (orthographic) projection; `fov` still holds the stored angle.

- `ortho_height: f64`

  Visible height in inches when `parallel`.

- `hidden_layers: Vec<String>`

  Names of the layers this scene hides.

- `hidden_entity_ids: Vec<EntityId>`

  Persistent entity ids of the entities this scene hides (matching
  `Instance::id`, `Edge::persistent_id` and `Face::persistent_id`).

- `selected: bool`

  The scene selected when the model was saved.

- `capture_flags: Option<u32>`

  Which properties the scene saves ("Properties to save" in SketchUp's
  Scenes panel), as the u32 the file stores, or `None` when unknown.

- `active_section_plane_id: Option<EntityId>`

  The `SectionPlane::id` of the plane this scene makes the active cut,
  or `None` when it makes none (or the reader found none: 2021+ files
  store it as tag 7151 of the scene's 7148 record; classic files are not
  read yet). It only applies when the scene saves its section planes
  (`Page::use_section_planes`).


**Methods**

- `pub fn use_camera(&self) -> Option<bool>`

  The scene saves its camera ("Camera Location"), `0x001`.

- `pub fn use_rendering_options(&self) -> Option<bool>`

  The scene saves its style ("Style and Fog"), `0x002`.

- `pub fn use_shadow_info(&self) -> Option<bool>`

  The scene saves its shadows ("Shadow Settings"), `0x004`.

- `pub fn use_axes(&self) -> Option<bool>`

  The scene saves the axes ("Axes Location"), `0x008`.

- `pub fn use_hidden_layers(&self) -> Option<bool>`

  The scene saves which layers it hides ("Visible Tags"), `0x020`.

- `pub fn use_section_planes(&self) -> Option<bool>`

  The scene saves the active section ("Active Section Planes"), `0x040`.

- `pub fn use_hidden_geometry(&self) -> Option<bool>`

  The scene saves which edges and faces it hides ("Hidden Geometry"), `0x080`.

- `pub fn use_hidden_objects(&self) -> Option<bool>`

  The scene saves which groups and components it hides ("Hidden Objects"), `0x100`.


<a id="cc_skp-model-viewcamera"></a>

### struct `ViewCamera`

```rust
pub struct ViewCamera
```

A view camera (VFF `34BC` record or classic document-prefix `CCamera`).

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Default`

**Fields**

- `eye: Vec3`
- `target: Vec3`
- `up: Vec3`
- `fov: f64`
- `parallel: bool`
- `ortho_height: f64`

<a id="cc_skp-model-looseedgerun"></a>

### struct `LooseEdgeRun`

```rust
pub struct LooseEdgeRun
```

One ordered run of loose edges (see `Definition::loose_edge_runs`).

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`, `Default`

**Fields**

- `edge_ids: Vec<EntityId>`
- `vertex_ids: Vec<EntityId>`

  Vertex ids in walk order; a closed run does not repeat its first vertex.

- `closed: bool`

<a id="cc_skp-model-definition"></a>

### struct `Definition`

```rust
pub struct Definition
```

Reusable geometry container (component definition or group).

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `id: EntityId`
- `guid: String`
- `name: String`
- `description: String`

  The component's description, as typed in SketchUp's Entity Info or
  Component Attributes; `""` when it has none.

- `vertices: BTreeMap<EntityId, Vertex>`
- `edges: BTreeMap<EntityId, Edge>`
- `faces: BTreeMap<EntityId, Face>`
- `instances: Vec<Instance>`
- `section_planes: Vec<SectionPlane>`
- `active_section_plane_id: Option<EntityId>`

  The `SectionPlane::id` of the plane that cuts these entities (2021+
  tag 1394 next to the 1393 plane pool), or `None`. Classic files are not
  read yet.

- `texts: Vec<TextEntity>`
- `dimensions: Vec<Dimension>`
- `unresolved_dimension_count: usize`

  How many linear dimensions here have an end point that could not be
  found. 2021+ files leave them out of `dimensions`; classic files keep
  them there with `a` or `b` unset.

- `construction_lines: Vec<ConstructionLine>`
- `construction_points: Vec<ConstructionPoint>`
- `always_faces_camera: bool`
- `shadows_face_sun: bool`
- `no_scale_mask: u32`

  SketchUp's native scale-grip suppression mask (`SUComponentBehavior`'s
  `component_scale_mask`): bits 0-6 hide the X, Y, Z, XZ, YZ, XY and
  XYZ scale handles. Unknown bits are kept. On the root definition it is
  the model's own behavior, used when the file is placed as a component.

- `arcs: BTreeMap<EntityId, ArcCurve>`

  The analytic arc of every curve that is one, keyed by curve id.

- `is_image: bool`

  Backs an Image entity.

- `is_group: bool`

  SketchUp made this definition for a group rather than a component.

- `parsed_dictionaries: ParsedAttrDictionaries`

  Native definition attributes from VFF files, preserving booleans, nil and arrays.

- `typed_attribute_dictionaries: OrderedAttributeDictList`

  Ordered typed attribute dictionaries preserving all 13 classic value types.


**Methods**

- `pub fn loose_edge_runs(&self) -> Vec<LooseEdgeRun>`

  Groups this definition's LOOSE edges (edges no face uses) into ordered
  polyline runs (Python's `loose_edge_runs`).
  Grouping comes from the file's own `Edge#curve` (`Edge::curve_id`),
  not a vertex-adjacency guess. An edge with no curve id is its own
  two-point run - joining it to neighbours by adjacency alone would
  invent a curve the author never drew. Each curve's edges are walked in
  order (a SketchUp Curve is a path or a single cycle); a branched group
  emits its longest walk and orders the remainder again.


<a id="cc_skp-model-loose_edge_runs"></a>

### fn `loose_edge_runs`

```rust
pub fn loose_edge_runs(definition: &Definition) -> Vec<LooseEdgeRun>
```

Free-function form of `Definition::loose_edge_runs` (Python API name).

<a id="cc_skp-model-skpmodel"></a>

### struct `SkpModel`

```rust
pub struct SkpModel
```

Top-level model: definitions, layers, materials, styles and scenes.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `name: String`

  The model's name (Model Info > File), or `""`.

- `description: String`

  The model's description (Model Info > File), or `""`.

- `version: String`

  SketchUp version string (e.g. "{25.0.575}").

- `units: Option<String>`

  Unit-system string from meta/meta.dat (VFF only).

- `definitions: BTreeMap<EntityId, Definition>`

  Component/group definitions keyed by entity id.

- `layers: Vec<Layer>`

  Layers in file order.

- `pages: Vec<Page>`

  Saved scenes.

- `camera: Option<ViewCamera>`

  The view the model was saved with (VFF `FA01` > `34BC`; in a classic
  pre-2021 file, the document prefix's `CCamera`). SketchUp reopens the
  file at this view whichever scene is selected, even when the scene was
  not updated.

- `unread_root_entities: usize`

  How many top-level entities of a classic (pre-2021) file the reader
  couldn't read. It keeps what it read before the first root record it
  can't parse and drops that record and everything after it, so a nonzero
  count means the model lost geometry, components, groups, text or
  dimensions. Phantom entries the root count includes but the file never
  writes are not counted. Always 0 for VFF files.

- `dimensions: Vec<Dimension>`

  All VFF linear dimensions with world-space endpoints (compatibility
  view). Both VFF and legacy also expose owner-local geometry and drawing
  properties through `root().dimensions` and `Definition::dimensions`.

- `materials: Vec<Material>`

  In the order the file stores them.

- `styles: Vec<Style>`
- `face_front_color: Option<Color3>`

  The colour SketchUp shows on the front side of a face with no paint on
  that side, `[r, g, b]` 0-255: the model's current rendering options,
  which is what SketchUp displays even when the style was changed and not
  saved (so it can differ from every entry in `SkpModel::styles`). Read
  from 2021+ files and from classic files of SketchUp 4 to 2020; `None`
  when the file does not give it (SketchUp 3).

- `face_back_color: Option<Color3>`

  The same for the back side of a face.

- `color_by_tag: bool`

  Whether SketchUp's "Color by Tag" (`DisplayColorByLayer`) style setting
  is enabled in the model's active rendering options. Read from 2021+
  files and from classic files of SketchUp 4 to 2020; `false` when off or
  when the file does not give it (SketchUp 3).

- `attribute_dictionaries: ParsedAttrDictionaries`

  Dictionaries attached to the model itself (VFF and classic), values typed.

- `typed_attribute_dictionaries: OrderedAttributeDictList`

  Ordered typed attribute dictionaries on the model preserving all 13 classic value types.

- `root: Definition`
- `material_indices: HashMap<EntityId, usize>`
- `layer_names: BTreeMap<EntityId, String>`

**Methods**

- `pub fn root(&self) -> &Definition`

  The implicit root model definition.

- `pub fn root_mut(&mut self) -> &mut Definition`
- `pub fn unresolved_dimension_count(&self) -> usize`

  `Definition::unresolved_dimension_count` summed over the root and
  every definition.

- `pub fn material_by_id(&self, id: EntityId) -> Option<&Material>`

  Looks up a material by any TLV entity id that names it.

- `pub fn material_by_id_mut(&mut self, id: EntityId) -> Option<&mut Material>`
- `pub fn material_index(&self, id: EntityId) -> Option<usize>`

  Index into `SkpModel::materials` of the material an id names.

- `pub fn materials_by_id(&self) -> BTreeMap<EntityId, &Material>`

  Every material keyed by each TLV entity id that names it (several ids
  may alias one material).

- `pub fn layers_by_id(&self) -> BTreeMap<EntityId, &Layer>`

  Every layer (tag) keyed by each id that names it, the ids that
  `Face::layer_id`, `Edge::layer_id` and the other entities' layer
  ids hold (Python's `SkpModel.layers_by_id`). Several ids may name one
  layer.

- `pub fn layer_by_id(&self, id: EntityId) -> Option<&Layer>`

  The layer (tag) a layer id names, or `None` when it names none.


<a id="mod-cc_skp-observability"></a>

## `cc_skp::observability`

<sub>`crates/cc_skp/src/observability.rs`</sub>

Parse progress and log callbacks (`observability.hpp`).

**Items:** [`LogLevel`](#cc_skp-observability-loglevel) · [`ParseStage`](#cc_skp-observability-parsestage) · [`stage_name`](#cc_skp-observability-stage_name) · [`ParseProgress`](#cc_skp-observability-parseprogress) · [`ProgressFn`](#cc_skp-observability-progressfn) · [`LogFn`](#cc_skp-observability-logfn) · [`ParseOptions`](#cc_skp-observability-parseoptions) · [`PROGRESS_INTERVAL`](#cc_skp-observability-progress_interval) · [`emit_log`](#cc_skp-observability-emit_log) · [`emit_progress`](#cc_skp-observability-emit_progress)

<a id="cc_skp-observability-loglevel"></a>

### enum `LogLevel`

```rust
pub enum LogLevel
```

Severity of a log message emitted through `ParseOptions::log`.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`

**Variants**

- `Debug`
- `Information`
- `Warning`

<a id="cc_skp-observability-parsestage"></a>

### enum `ParseStage`

```rust
pub enum ParseStage
```

The stage of the parse pipeline a progress report or error refers to.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`, `fmt::Display`

**Variants**

- `Header`
- `ZipExtract`
- `TlvWalk`
- `LegacyWalk`
- `LegacyDefs`
- `BuildScene`

**Methods**

- `pub const fn name(self) -> &'static str`

  The stage's snake_case name, as it appears in error messages.


<a id="cc_skp-observability-stage_name"></a>

### fn `stage_name`

```rust
pub const fn stage_name(s: ParseStage) -> &'static str
```

The stage's snake_case name (`"header"`, `"zip_extract"`, ...).

<a id="cc_skp-observability-parseprogress"></a>

### struct `ParseProgress`

```rust
pub struct ParseProgress
```

One progress report: `current` of `total` units done in `stage`.

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`

**Fields**

- `stage: ParseStage`
- `current: u64`
- `total: u64`

<a id="cc_skp-observability-progressfn"></a>

### type alias `ProgressFn`

```rust
pub type ProgressFn = dyn Fn(&ParseProgress) + Send + Sync
```

Progress callback type.

<a id="cc_skp-observability-logfn"></a>

### type alias `LogFn`

```rust
pub type LogFn = dyn Fn(LogLevel, &str) + Send + Sync
```

Log callback type.

<a id="cc_skp-observability-parseoptions"></a>

### struct `ParseOptions`

```rust
pub struct ParseOptions
```

Optional progress and logging callbacks, plus scene-building options.
Callbacks are invoked while the call waits, on the thread that does the work
(a parse has its own).

**Traits:** `Clone`, `Default`, `fmt::Debug`

**Fields**

- `progress: Option<Arc<ProgressFn>>`
- `log: Option<Arc<LogFn>>`
- `unpainted_faces: String`

  `"style"` (default) gives unpainted faces the model's front and back
  face colours; `"tag"` gives them their tag's colour.

- `original_textures: bool`

  Keeps a texture that is not PNG or JPEG in `Scene::textures` and
  `InstancedScene::textures` in its own format (`image/tiff`, `image/gif`,
  `image/bmp`, `image/x-tga`, `image/webp`, `image/vnd.adobe.photoshop`,
  `image/vnd.ms-dds`, `image/jp2`) instead of leaving it out with a
  warning. Off by default because glTF carries only PNG and JPEG.

- `include_curve_sets: bool`

  Bake loose edges (edges no face uses) into `Scene::curve_sets` and
  `InstancedScene::curve_resources`. Defaults to `true`.

- `include_hidden: bool`

  Also emit faces, loose edges, and (in `build_scene`) group/component
  placements carrying SketchUp's own "Hide" flag. Off by default:
  SketchUp does not draw them. In `build_instanced_scene`, hidden
  placements always remain in `InstancedScene::scene_hierarchy` with
  `InstancedNode::hidden` set to `Some(true)`, while hidden faces inside
  mesh resources and hidden loose edges inside curve resources are
  omitted unless `include_hidden` is `true`. Tag (layer) visibility is
  separate and unchanged (`Scene::layer_hidden`).

- `single_surface: bool`

  Emit each face once, double-sided, with its front side's paint and
  texture placement, instead of a separate back copy wherever the sides
  differ. The overlapping copies render black in path tracers such as
  Blender Cycles. What is painted only on the back is lost. Off by
  default.

- `image_codec: Option<Arc<dyn ImageCodec>>`

  Optional synchronous codec used to decode and re-encode colorized JPEG
  textures during scene building (colorized PNG textures are baked
  natively in-tree without external crates).


**Methods**

- `pub fn new() -> Self`

  Options with no callbacks.

- `pub fn with_progress(mut self, f: impl Fn(&ParseProgress) + Send + Sync + 'static) -> Self`

  Sets the progress callback.

- `pub fn with_log(mut self, f: impl Fn(LogLevel, &str) + Send + Sync + 'static) -> Self`

  Sets the log callback.

- `pub fn with_unpainted_faces(mut self, mode: impl Into<String>) -> Self`

  Sets how unpainted faces are coloured (`"style"` or `"tag"`).

- `pub fn with_original_textures(mut self, keep: bool) -> Self`

  Sets whether non-PNG/JPEG textures are kept in their own format.

- `pub fn with_include_curve_sets(mut self, include: bool) -> Self`

  Sets whether loose edges are baked into `Scene::curve_sets` and
  `InstancedScene::curve_resources`.

- `pub fn with_include_hidden(mut self, include: bool) -> Self`

  Sets whether hidden faces (and hidden placements in `build_scene`) are
  included.

- `pub fn with_single_surface(mut self, single: bool) -> Self`

  Sets whether each face is emitted once, double-sided, with its front
  side's paint.

- `pub fn with_image_codec<C: ImageCodec + 'static>(mut self, codec: C) -> Self`

  Sets the synchronous codec used to decode and re-encode colorized JPEG
  textures during scene building.


<a id="cc_skp-observability-progress_interval"></a>

### const `PROGRESS_INTERVAL`

```rust
pub const PROGRESS_INTERVAL: u64
```

Progress is reported every this many records (and on the last one).

<a id="cc_skp-observability-emit_log"></a>

### fn `emit_log`

```rust
pub fn emit_log(o: &ParseOptions, level: LogLevel, message: &str)
```

Invokes the log callback, if any (`emit_log`).

<a id="cc_skp-observability-emit_progress"></a>

### fn `emit_progress`

```rust
pub fn emit_progress(o: &ParseOptions, stage: ParseStage, current: u64, total: u64)
```

Invokes the progress callback, if any (`emit_progress`).

<a id="mod-cc_skp-parser"></a>

## `cc_skp::parser`

<sub>`crates/cc_skp/src/parser.rs`</sub>

Public entry points (`parser.hpp` / `parser.cpp`).
What: exposes whole-model parsing, scene baking, instanced baking and the
streaming definition-visitor API.
Why: callers can choose between a convenient DOM (`parse_skp`) and bounded
memory streaming (`parse_skp_streaming`) while sharing one parse pipeline.

**Items:** [`parse_skp`](#cc_skp-parser-parse_skp) · [`ModelHeader`](#cc_skp-parser-modelheader) · [`SkpVisitor`](#cc_skp-parser-skpvisitor) · [`parse_skp_streaming`](#cc_skp-parser-parse_skp_streaming) · [`build_scene`](#cc_skp-parser-build_scene) · [`build_instanced_scene`](#cc_skp-parser-build_instanced_scene) · [`SkpFile`](#cc_skp-parser-skpfile)

<a id="cc_skp-parser-parse_skp"></a>

### fn `parse_skp`

```rust
pub fn parse_skp(buffer: &[u8], options: &ParseOptions) -> Result<SkpModel, SkpParseError>
```

Parses an SKP buffer into its definitions, geometry, materials, layers,
and styles. Callbacks in `options` run synchronously on this thread.

<a id="cc_skp-parser-modelheader"></a>

### struct `ModelHeader`

```rust
pub struct ModelHeader
```

The non-definition metadata delivered to `SkpVisitor::on_header` once
before any definition or root geometry is visited.
It holds the same model-level fields as `SkpModel` except
`definitions` and the root `Definition`, which are streamed separately.
Why: hosts need layers, materials, styles, pages and camera before geometry
arrives, without retaining the full `SkpModel` definition map in memory.

**Traits:** `Debug`, `Clone`, `PartialEq`

**Fields**

- `name: String`

  The model's name (Model Info > File), or `""`.

- `description: String`

  The model's description (Model Info > File), or `""`.

- `version: String`

  SketchUp version string (e.g. "{25.0.575}").

- `units: Option<String>`

  Unit-system string from meta/meta.dat (VFF only).

- `layers: Vec<Layer>`

  Layers in file order.

- `pages: Vec<Page>`

  Saved scenes.

- `camera: Option<ViewCamera>`

  The view the model was saved with (VFF `FA01` > `34BC`; in a classic
  pre-2021 file, the document prefix's `CCamera`).

- `unread_root_entities: usize`

  How many top-level entities of a classic (pre-2021) file the reader
  couldn't read; always 0 for VFF files.

- `dimensions: Vec<Dimension>`

  All VFF linear dimensions with world-space endpoints.

- `materials: Vec<Material>`

  In the order the file stores them.

- `styles: Vec<Style>`

  The model's styles.

- `face_front_color: Option<Color3>`

  The colour SketchUp shows on the front side of an unpainted face,
  `[r, g, b]` 0-255; `None` when the file does not give it (SketchUp 3).

- `face_back_color: Option<Color3>`

  The same for the back side of a face.

- `color_by_tag: bool`

  Whether SketchUp's "Color by Tag" (`DisplayColorByLayer`) style setting
  is enabled in the model's active rendering options.

- `attribute_dictionaries: ParsedAttrDictionaries`

  Dictionaries attached to the model itself (VFF and classic), values typed.

- `typed_attribute_dictionaries: OrderedAttributeDictList`

  Ordered typed attribute dictionaries on the model preserving all 13 classic value types.


**Methods**

- `pub(crate) fn from_model(model: &SkpModel) -> Self`

<a id="cc_skp-parser-skpvisitor"></a>

### trait `SkpVisitor`

```rust
pub trait SkpVisitor
```

Callback sink for `parse_skp_streaming`. Each definition is handed to
`SkpVisitor::on_definition` as soon as it has been parsed and is dropped
before the next record is read, so peak memory tracks the largest single
definition rather than every definition in the file.
Why: a host such as a wasm scene importer can translate one definition into
its own IR and release it immediately instead of holding every definition
in an `SkpModel` at once.
Returning `Err` from any callback stops the parse immediately and
`parse_skp_streaming` returns that error; no further callbacks run.

**Implemented by (1):** `cc_skp::internal::core::Relay`

**Required and provided items**

- `fn on_header(&mut self, header: ModelHeader) -> Result<(), SkpParseError>`

  Receives model metadata once before definitions are streamed.

- `fn on_definition(&mut self, id: EntityId, definition: Definition) -> Result<(), SkpParseError>`

  Receives one definition; the value is dropped after this call returns.
  The relative order of calls is unspecified (streaming files follow
  file record order, buffered files ascending entity id).

- `fn on_root(&mut self, root: Definition) -> Result<(), SkpParseError>`

  Receives the root definition after all component definitions.


<a id="cc_skp-parser-parse_skp_streaming"></a>

### fn `parse_skp_streaming`

```rust
pub fn parse_skp_streaming<V: SkpVisitor + ?Sized>(buffer: &[u8], options: &ParseOptions, visitor: &mut V) -> Result<(), SkpParseError>
```

Parses an SKP buffer and streams each component definition and the root
definition through `visitor` instead of accumulating them in an `SkpModel`.
VFF files without dimension/text annotations take the zero-copy `7C15`
span path: one definition is materialised at a time and dropped right
after its callback.
Files that still use the buffered path (a full `SkpModel` is built in
memory and then delivered to `visitor` in the same order, with identical
callback values):

- Classic MFC files (SketchUp 3–2020, pre-2021 `.skp`).
- 2021+ VFF files containing a `5BCC` dimension or a `55F0` text
  annotation record, whose assignment needs the full definitions graph
  and global vertex index.
Why: peak memory scales with the largest single definition (plus the
model.dat buffer) instead of the sum of every definition in the file.
Callbacks run synchronously on the calling thread: `SkpVisitor::on_header`
once, then `SkpVisitor::on_definition` for each component definition,
then `SkpVisitor::on_root` once. Returning `Err` from a callback aborts
the parse and returns that error unchanged.

<a id="cc_skp-parser-build_scene"></a>

### fn `build_scene`

```rust
pub fn build_scene(buffer: &[u8], options: &ParseOptions) -> Result<Scene, SkpParseError>
```

Parses an SKP buffer and bakes it into world-space, GLB-ready scene data.

<a id="cc_skp-parser-build_instanced_scene"></a>

### fn `build_instanced_scene`

```rust
pub fn build_instanced_scene(buffer: &[u8], options: &ParseOptions) -> Result<InstancedScene, SkpParseError>
```

Parses an SKP buffer and builds the placed scene graph with SketchUp's
component/group instancing PRESERVED instead of baked into world-space
vertex data: output grows with unique geometry + instance transforms
rather than definition geometry x placement count.

<a id="cc_skp-parser-skpfile"></a>

### struct `SkpFile`

```rust
pub struct SkpFile
```

In-memory handle for repeatedly parsing or baking one SKP source. Each call
starts from the original bytes and performs an independent parse.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`

*Some fields are private.*

**Methods**

- `pub fn open(path: impl AsRef<Path>) -> io::Result<SkpFile>`

  Reads an SKP file into memory, checking the (case-insensitive) `.skp`
  extension; format validation is deferred to `parse()`.
  Errors: `NotFound` when the path does not exist, `InvalidInput` for
  another extension, and the underlying error when reading fails.

- `pub fn from_buffer(buffer: ByteBuffer) -> SkpFile`

  A handle owning bytes already in memory.

- `pub fn path(&self) -> Option<&Path>`

  Source file path when opened via `SkpFile::open`, or `None` for `SkpFile::from_buffer`.

- `pub fn data(&self) -> &[u8]`

  The source bytes.

- `pub fn parse(&self, options: &ParseOptions) -> Result<SkpModel, SkpParseError>`

  Parses the stored source into a new model.

- `pub fn build_scene(&self, options: &ParseOptions) -> Result<Scene, SkpParseError>`

  Parses the stored source and bakes a new world-space scene.

- `pub fn build_instanced_scene(&self, options: &ParseOptions) -> Result<InstancedScene, SkpParseError>`

  Parses the stored source and builds a new instanced scene.


<a id="mod-cc_skp-scene"></a>

## `cc_skp::scene`

<sub>`crates/cc_skp/src/scene.rs`</sub>

The baked, world-space scene (`scene.hpp`). Types only; the builder lives
in `scene_build.rs`.

**Items:** [`InstanceNode`](#cc_skp-scene-instancenode) · [`MeshMetadata`](#cc_skp-scene-meshmetadata) · [`GlbPrimitive`](#cc_skp-scene-glbprimitive) · [`MESH_ORIGIN_THRESHOLD_M`](#cc_skp-scene-mesh_origin_threshold_m) · [`is_non_zero_origin`](#cc_skp-scene-is_non_zero_origin) · [`compute_mesh_origin_from_bounds`](#cc_skp-scene-compute_mesh_origin_from_bounds) · [`world_positions`](#cc_skp-scene-world_positions) · [`PbrMetallicRoughness`](#cc_skp-scene-pbrmetallicroughness) · [`GltfMaterial`](#cc_skp-scene-gltfmaterial) · [`SceneTexture`](#cc_skp-scene-scenetexture) · [`CurveArc`](#cc_skp-scene-curvearc) · [`CurveSetMetadata`](#cc_skp-scene-curvesetmetadata) · [`Scene`](#cc_skp-scene-scene)

<a id="cc_skp-scene-instancenode"></a>

### struct `InstanceNode`

```rust
pub struct InstanceNode
```

One node of the baked instance tree.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `name: String`
- `name_is_generated: bool`

  True when `name` is a fallback this project generated rather than a
  real name from the file (Python port extension; see
  `InstancedNode::name_is_generated`).

- `definition_name: String`
- `layer: String`
- `position_mm: [f64; 3]`
- `properties: BTreeMap<String, String>`
- `children: Vec<InstanceNode>`
- `attribute_dictionaries: StringDictionaries`

  Every attribute dictionary other than SketchUp's own
  `dynamic_attributes` (already on `properties`) and `SU_InstanceSet`
  (always-present Owner/Status boilerplate). Values are stringified.

- `definition_attribute_dictionaries: StringDictionaries`

  The attribute dictionaries of the DEFINITION this instance places,
  every one by name (`dynamic_attributes` included), values stringified
  like `properties`. SketchUp's Dynamic Components keep a component's
  attributes, formulas and options on the definition and only the
  current values on each instance, so a reader needs both. The same for
  every placement of one definition.

- `path: String`

  The full-path string this node's meshes carry as `MeshMetadata::path`
  (Python port extension), or `""`.


<a id="cc_skp-scene-meshmetadata"></a>

### struct `MeshMetadata`

```rust
pub struct MeshMetadata
```

Metadata for one baked mesh, keyed like its primitive's `geom_name`.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `name: String`
- `definition_name: String`
- `layer: String`
- `position_mm: [f64; 3]`
- `properties: BTreeMap<String, String>`
- `path: String`
- `attribute_dictionaries: StringDictionaries`

  Same as `InstanceNode::attribute_dictionaries`, backfilled from the
  instance that placed this mesh's definition.

- `origin: [f64; 3]`

  Per-mesh origin in world-space metres (Y-up, float64) that the
  corresponding `GlbPrimitive::positions` are stored relative to;
  `[0.0; 3]` for meshes within `MESH_ORIGIN_THRESHOLD_M` of the origin.


<a id="cc_skp-scene-glbprimitive"></a>

### struct `GlbPrimitive`

```rust
pub struct GlbPrimitive
```

One triangulated, world-space mesh (metres, glTF Y-up).

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `positions: Vec<f32>`

  Flat `[x, y, z, ...]` vertex positions in metres, Y-up, relative to
  `origin`. Add `origin` (or call `world_positions`) for world space.

- `normals: Vec<f32>`
- `uvs: Vec<f32>`

  Flat `[u, v, ...]` texture coordinates matching positions 1:1.

- `indices: Vec<u32>`
- `back_triangles: Vec<u32>`

  Triangle offsets for separately emitted back sides. A primitive can mix
  front and back triangles when they share a material; their front
  counterparts are still present.

- `material_index: usize`
- `geom_name: String`
- `unpainted_back: bool`

  True when this primitive is the back copy of a face with no paint on
  either side, split out so the two sides can take different style colours.

- `origin: [f64; 3]`

  Per-mesh origin in world-space metres (Y-up, float64) that `positions`
  are stored relative to; `[0.0; 3]` for meshes near the origin.


<a id="cc_skp-scene-mesh_origin_threshold_m"></a>

### const `MESH_ORIGIN_THRESHOLD_M`

```rust
pub const MESH_ORIGIN_THRESHOLD_M: f64
```

Distance (metres along any axis) past which a mesh's float32 positions are
stored relative to a float64 per-mesh origin so far-from-origin coordinates
keep millimetre precision.

<a id="cc_skp-scene-is_non_zero_origin"></a>

### fn `is_non_zero_origin`

```rust
pub(crate) fn is_non_zero_origin(origin: [f64; 3]) -> bool
```

<a id="cc_skp-scene-compute_mesh_origin_from_bounds"></a>

### fn `compute_mesh_origin_from_bounds`

```rust
pub(crate) fn compute_mesh_origin_from_bounds(min: [f64; 3], max: [f64; 3]) -> [f64; 3]
```

<a id="cc_skp-scene-world_positions"></a>

### fn `world_positions`

```rust
pub fn world_positions(prim: &GlbPrimitive) -> Vec<f64>
```

Returns `prim`'s vertex positions in float64 world metres (Y-up), adding
`prim.origin` back to `prim.positions`.

<a id="cc_skp-scene-pbrmetallicroughness"></a>

### struct `PbrMetallicRoughness`

```rust
pub struct PbrMetallicRoughness
```

glTF `pbrMetallicRoughness`.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `base_color_factor: [f64; 4]`

  The SketchUp colour divided by 255: sRGB, 0 to 1, not glTF's linear
  values, although the field has glTF's name. Convert red, green and
  blue to linear before handing them to a renderer that expects linear
  colours; alpha stays as it is. The GLB exporters do that conversion
  themselves, so the files they write hold linear colours.

- `metallic_factor: f64`
- `roughness_factor: f64`
- `base_color_texture: Option<usize>`

  Index into `Scene::textures`, or `None` for an untextured material.
  `base_color_factor` stays the resolved color even with a texture set:
  glTF multiplies the two, and colorized materials rely on that tint.


<a id="cc_skp-scene-gltfmaterial"></a>

### struct `GltfMaterial`

```rust
pub struct GltfMaterial
```

One glTF material.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `name: String`
- `texture_path: String`
- `pbr_metallic_roughness: PbrMetallicRoughness`
- `double_sided: bool`
- `colorized: bool`
- `colorize_type: i32`
- `texture_avg_color: Option<[u8; 3]>`

<a id="cc_skp-scene-scenetexture"></a>

### struct `SceneTexture`

```rust
pub struct SceneTexture
```

One texture image referenced by the scene's glTF materials.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`, `Default`

**Fields**

- `data: ByteBuffer`

  The image file's raw bytes, exactly as stored in the .skp.

- `mime_type: String`

  Sniffed from the bytes, not from `filename`.

- `filename: String`

<a id="cc_skp-scene-curvearc"></a>

### struct `CurveArc`

```rust
pub struct CurveArc
```

An analytic arc recovered for a loose-edge run (Python port extension):
points in the run's own frame plus 0-based `(start, mid, end)` index
triples into them, ready to become IFC4 `IfcArcIndex` entries.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `points: Vec<[f64; 3]>`
- `segments: Vec<[usize; 3]>`

<a id="cc_skp-scene-curvesetmetadata"></a>

### struct `CurveSetMetadata`

```rust
pub struct CurveSetMetadata
```

Metadata for one run of *loose* edges - edges no face uses (Python port
extension; the C++ port does not emit these). Points are world-space
metres in glTF's Y-up frame, like `GlbPrimitive::positions`.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `name: String`
- `definition_name: String`
- `layer: String`
- `path: String`
- `name_is_generated: bool`

  `name` was synthesised rather than read from the file.

- `points_m: Vec<[f64; 3]>`
- `closed: bool`

  The run returns to its own first point.

- `arc: Option<CurveArc>`

  Set only when the run provably is one whole circular arc.

- `attribute_dictionaries: StringDictionaries`

<a id="cc_skp-scene-scene"></a>

### struct `Scene`

```rust
pub struct Scene
```

The result of `build_scene()`: the placed instances baked into a flat,
world-space scene.

**Traits:** `Debug`, `Clone`, `PartialEq`, `Default`

**Fields**

- `scene_hierarchy: InstanceNode`
- `mesh_index: BTreeMap<String, MeshMetadata>`
- `glb_primitives: Vec<GlbPrimitive>`
- `gltf_materials: Vec<GltfMaterial>`
- `textures: Vec<SceneTexture>`

  Distinct texture images the placed materials use, deduplicated by
  source bytes.

- `layer_hidden: BTreeMap<String, bool>`

  Each layer's own hidden/visible state, by layer name.

- `curve_sets: Vec<CurveSetMetadata>`

  Loose-edge runs, one per chained polyline (Python port extension; the
  meshes above are unaffected by them). Empty for a model whose geometry
  is all faces.

- `unread_root_entities: usize`

  Number of top-level entities dropped when a classic (pre-2021) root
  entity walk stopped early (`0` for complete classic files and VFF files).

- `pages: Vec<Page>`

  Saved scenes (SketchUp's "Scenes" tabs), identical to `crate::SkpModel::pages`.
  Camera `eye`/`target`/`up` and `ortho_height` stay in SketchUp's native
  Z-up frame and inches (unlike `glb_primitives`, which are Y-up metres).


**Methods**

- `pub fn surface_primitives(&self) -> Vec<&GlbPrimitive>`

  Primitives without the back copies of unpainted faces.


<a id="mod-cc_skp-scene_build"></a>

## `cc_skp::scene_build`

<sub>`crates/cc_skp/src/scene_build.rs`</sub>

The baked scene builder (`scene.cpp`'s `build_scene_raw`), plus the Python
port's loose-edge curve sets (`scene.py`'s `curve_sets`).

**Items:** [`IDENTITY`](#cc_skp-scene_build-identity) · [`is_generic_definition_name`](#cc_skp-scene_build-is_generic_definition_name) · [`omitted_from_scene`](#cc_skp-scene_build-omitted_from_scene) · [`name_override`](#cc_skp-scene_build-name_override) · [`scene_dictionaries`](#cc_skp-scene_build-scene_dictionaries) · [`DefinitionDictionaries`](#cc_skp-scene_build-definitiondictionaries) · [`instance_layer`](#cc_skp-scene_build-instance_layer) · [`definition_name`](#cc_skp-scene_build-definition_name) · [`FaceLayerSummary`](#cc_skp-scene_build-facelayersummary) · [`summarize_face_layers`](#cc_skp-scene_build-summarize_face_layers) · [`build_error`](#cc_skp-scene_build-build_error) · [`MAX_COMPONENT_DEPTH`](#cc_skp-scene_build-max_component_depth) · [`MAX_EXPANDED_INSTANCES`](#cc_skp-scene_build-max_expanded_instances) · [`validate_hierarchy`](#cc_skp-scene_build-validate_hierarchy) · [`recursive_definition`](#cc_skp-scene_build-recursive_definition) · [`max_depth_exceeded`](#cc_skp-scene_build-max_depth_exceeded) · [`max_instances_exceeded`](#cc_skp-scene_build-max_instances_exceeded) · [`build_scene_raw`](#cc_skp-scene_build-build_scene_raw)

<a id="cc_skp-scene_build-identity"></a>

### const `IDENTITY`

```rust
pub(crate) const IDENTITY: [f64; 13]
```

The 13-value identity matrix.

<a id="cc_skp-scene_build-is_generic_definition_name"></a>

### fn `is_generic_definition_name`

```rust
pub(crate) fn is_generic_definition_name(name: &str) -> bool
```

SketchUp's own auto-generated placeholder definition names
(`^(?:Group|Component)\d*#\d+$`: "Group#1", "Component#12", "Group86#2"),
which carry no more meaning than the internal index.

<a id="cc_skp-scene_build-omitted_from_scene"></a>

### fn `omitted_from_scene`

```rust
pub(crate) fn omitted_from_scene(dict_name: &str) -> bool
```

Scene nodes omit SketchUp's own dictionaries: `dynamic_attributes` is
already on `properties`, `SU_InstanceSet` is Owner/Status boilerplate.

<a id="cc_skp-scene_build-name_override"></a>

### fn `name_override`

```rust
pub(crate) fn name_override(i: &RawInstance) -> Option<String>
```

The attribute-dictionary display-name override: "name", "label" or "code"
on any dictionary except the omitted ones; first dictionary and first key
with a non-empty value wins.

<a id="cc_skp-scene_build-scene_dictionaries"></a>

### fn `scene_dictionaries`

```rust
pub(crate) fn scene_dictionaries(i: &RawInstance) -> StringDictionaries
```

The instance's dictionaries minus the omitted ones, stringified.

<a id="cc_skp-scene_build-definitiondictionaries"></a>

### struct `DefinitionDictionaries`

```rust
pub(crate) struct DefinitionDictionaries(HashMap<EntityId, StringDictionaries>)
```

Each definition's own dictionaries, stringified once and shared by every
node that places it (`definition_attribute_dictionaries` of both scenes'
nodes).

**Traits:** `Default`

**Methods**

- `pub(crate) fn of(&mut self, p: &RawParsed, r: Option<EntityId>) -> StringDictionaries`

  The stringified dictionaries of definition `r`, empty when the
  reference names no definition.


<a id="cc_skp-scene_build-instance_layer"></a>

### fn `instance_layer`

```rust
pub(crate) fn instance_layer(p: &RawParsed, o: &ParseOptions, i: &RawInstance, parent_layer: &str) -> String
```

An instance's layer: its own id resolved to a name, the parent's layer
when the id names no layer, or the raw text when it is not a number.

<a id="cc_skp-scene_build-definition_name"></a>

### fn `definition_name`

```rust
pub(crate) fn definition_name(p: &RawParsed, i: &RawInstance) -> String
```

The definition's name, or `""` when the instance names none / an unknown
one.

<a id="cc_skp-scene_build-facelayersummary"></a>

### struct `FaceLayerSummary`

```rust
pub(crate) struct FaceLayerSummary
```

Per-definition face-tag summary: `uniform_layer` is `Some` only when every
face of the definition has the same tag (other than `Layer0`);
`has_untagged_face` is `true` when at least one face has no non-`Layer0` tag.

**Traits:** `Clone`, `Debug`, `Default`

**Fields**

- `uniform_layer: Option<String>`
- `has_untagged_face: bool`

<a id="cc_skp-scene_build-summarize_face_layers"></a>

### fn `summarize_face_layers`

```rust
pub(crate) fn summarize_face_layers(p: &RawParsed, b: &GeometryBuilder) -> FaceLayerSummary
```

<a id="cc_skp-scene_build-build_error"></a>

### fn `build_error`

```rust
pub(crate) fn build_error(e: Error) -> SkpParseError
```

A missing vertex (the C++ `std::out_of_range` from `map::at`).

<a id="cc_skp-scene_build-max_component_depth"></a>

### const `MAX_COMPONENT_DEPTH`

```rust
pub(crate) const MAX_COMPONENT_DEPTH: usize
```

Maximum component nesting depth before rejecting the hierarchy.

<a id="cc_skp-scene_build-max_expanded_instances"></a>

### const `MAX_EXPANDED_INSTANCES`

```rust
pub(crate) const MAX_EXPANDED_INSTANCES: u64
```

Maximum total expanded component instances in a scene build (guards against
exponential DAG expansion / "billion laughs" component graphs).

<a id="cc_skp-scene_build-validate_hierarchy"></a>

### fn `validate_hierarchy`

```rust
pub(crate) fn validate_hierarchy(p: &RawParsed, include_hidden: bool) -> Result<(), SkpParseError>
```

Validates component hierarchy depth, cycles, and expanded instance bounds
before initiating expensive scene allocation. Uses memoization so DAGs with
exponential expansions are detected in linear time O(V + E) without allocating.

<a id="cc_skp-scene_build-recursive_definition"></a>

### fn `recursive_definition`

```rust
pub(crate) fn recursive_definition(id: EntityId) -> SkpParseError
```

<a id="cc_skp-scene_build-max_depth_exceeded"></a>

### fn `max_depth_exceeded`

```rust
pub(crate) fn max_depth_exceeded(id: EntityId) -> SkpParseError
```

<a id="cc_skp-scene_build-max_instances_exceeded"></a>

### fn `max_instances_exceeded`

```rust
pub(crate) fn max_instances_exceeded(id: EntityId) -> SkpParseError
```

<a id="cc_skp-scene_build-build_scene_raw"></a>

### fn `build_scene_raw`

```rust
pub fn build_scene_raw(mut p: RawParsed, o: &ParseOptions) -> Result<Scene, SkpParseError>
```

Bakes a reader's raw output into a world-space `Scene`.

<a id="mod-cc_skp-transforms"></a>

## `cc_skp::transforms`

<sub>`crates/cc_skp/src/transforms.rs`</sub>

Texture-projection and matrix helpers for code that builds its own geometry
from a parsed model (Python's `openskp.transforms`).
The 4x4 matrices here are column-major (element `(row, col)` is at index
`col * 4 + row`), unlike the 13-value [`Instance::matrix`](crate::Instance::matrix);
`instance_matrix_to_4x4` converts.

**Re-exports**

- `pub use crate::face_groups::UV_VERTICAL_TOLERANCE`

**Items:** [`INCHES_TO_METRES`](#cc_skp-transforms-inches_to_metres) · [`IDENTITY_MATRIX`](#cc_skp-transforms-identity_matrix) · [`face_uv_basis`](#cc_skp-transforms-face_uv_basis) · [`compute_face_uv`](#cc_skp-transforms-compute_face_uv) · [`instance_matrix_to_4x4`](#cc_skp-transforms-instance_matrix_to_4x4) · [`multiply_matrices`](#cc_skp-transforms-multiply_matrices) · [`transform_point`](#cc_skp-transforms-transform_point) · [`decompose_translation`](#cc_skp-transforms-decompose_translation) · [`is_identity`](#cc_skp-transforms-is_identity) · [`z_up_to_y_up`](#cc_skp-transforms-z_up_to_y_up) · [`inches_to_metres`](#cc_skp-transforms-inches_to_metres)

<a id="cc_skp-transforms-inches_to_metres"></a>

### const `INCHES_TO_METRES`

```rust
pub const INCHES_TO_METRES: f64
```

Metres in one of SketchUp's inches.

<a id="cc_skp-transforms-identity_matrix"></a>

### const `IDENTITY_MATRIX`

```rust
pub const IDENTITY_MATRIX: [f64; 16]
```

The 4x4 identity.

<a id="cc_skp-transforms-face_uv_basis"></a>

### fn `face_uv_basis`

```rust
pub fn face_uv_basis(normal: Vec3) -> (Vec3, Vec3)
```

The plane basis `(xr, yr)` SketchUp projects a face's texture with, from
the face's unit normal.
`xr` is `normalize(Z x n)` and `yr` is `n x xr`. A face whose tilt sine is
below `UV_VERTICAL_TOLERANCE` counts as horizontal: it uses the world
`(X, Y)` axes when it looks up and `(-X, Y)` when it looks down.

<a id="cc_skp-transforms-compute_face_uv"></a>

### fn `compute_face_uv`

```rust
pub fn compute_face_uv(p: Vec3, xr: Vec3, yr: Vec3, uv_transform: Option<&[f64; 9]>, tile_w: f64, tile_h: f64) -> (f64, f64)
```

The UV of point `p` (inches, in the face's own space) on a face with the
plane basis of `face_uv_basis`.
`uv_transform` is [`Face::uv_transform`](crate::Face::uv_transform) or its
back counterpart, `None` for the default projection. `tile_w` and `tile_h`
are the texture's size in inches ([`Texture::width`](crate::Texture::width)
and `height`).

<a id="cc_skp-transforms-instance_matrix_to_4x4"></a>

### fn `instance_matrix_to_4x4`

```rust
pub fn instance_matrix_to_4x4(matrix: &[f64]) -> Option<[f64; 16]>
```

An [`Instance::matrix`](crate::Instance::matrix) as a column-major 4x4
matrix, in inches, with the scale term folded in.
Accepts 13 values, 12 (no scale term), none at all (the identity) or a
4x4 matrix, which is returned as it is. `None` for any other length.

<a id="cc_skp-transforms-multiply_matrices"></a>

### fn `multiply_matrices`

```rust
pub fn multiply_matrices(a: &[f64; 16], b: &[f64; 16]) -> [f64; 16]
```

`a x b` of two column-major 4x4 matrices (apply `b`, then `a`).

<a id="cc_skp-transforms-transform_point"></a>

### fn `transform_point`

```rust
pub fn transform_point(m: &[f64; 16], p: Vec3) -> Vec3
```

Applies a column-major affine 4x4 matrix to a point.

<a id="cc_skp-transforms-decompose_translation"></a>

### fn `decompose_translation`

```rust
pub fn decompose_translation(m: &[f64; 16]) -> Vec3
```

The translation of a column-major 4x4 matrix.

<a id="cc_skp-transforms-is_identity"></a>

### fn `is_identity`

```rust
pub fn is_identity(m: &[f64; 16], tolerance: f64) -> bool
```

Whether every element is within `tolerance` of the identity's.

<a id="cc_skp-transforms-z_up_to_y_up"></a>

### fn `z_up_to_y_up`

```rust
pub fn z_up_to_y_up(p: Vec3) -> Vec3
```

SketchUp's Z-up point in a Y-up system: `(x, z, -y)`.

<a id="cc_skp-transforms-inches_to_metres"></a>

### fn `inches_to_metres`

```rust
pub fn inches_to_metres(p: Vec3) -> Vec3
```

A point in inches, in metres.

<a id="mod-cc_skp-triangulator"></a>

## `cc_skp::triangulator`

<sub>`crates/cc_skp/src/triangulator.rs`</sub>

Face normals and planar-face triangulation (`triangulator.hpp` /
`triangulator.cpp`).

**Items:** [`compute_face_normal`](#cc_skp-triangulator-compute_face_normal) · [`triangulate_face_3d`](#cc_skp-triangulator-triangulate_face_3d) · [`triangulate_with`](#cc_skp-triangulator-triangulate_with)

<a id="cc_skp-triangulator-compute_face_normal"></a>

### fn `compute_face_normal`

```rust
pub fn compute_face_normal(points: &[Vec3]) -> Option<Vec3>
```

Newell's-method unit normal of a polygon, or `None` for fewer than three
points or a degenerate (zero-area) polygon.

<a id="cc_skp-triangulator-triangulate_face_3d"></a>

### fn `triangulate_face_3d`

```rust
pub fn triangulate_face_3d(vertices: &BTreeMap<EntityId, Vertex>, loops: &[Vec<EntityId>], normal: Vec3) -> Vec<[EntityId; 3]>
```

Triangulates a planar face given as vertex-id loops (`loops[0]` the outer
boundary, the rest holes) in the plane of `normal`. Returns vertex-id
triples; empty when a general-path loop references a vertex missing from
`vertices`.

<a id="cc_skp-triangulator-triangulate_with"></a>

### fn `triangulate_with`

```rust
pub(crate) fn triangulate_with(lookup: impl Fn(EntityId) -> Option<Vec3>, loops: &[Vec<EntityId>], mut n: Vec3) -> Vec<[EntityId; 3]>
```

`triangulate_face_3d` over any vertex lookup (the scene builders read the
builder's own `id -> position` map instead of copying it into `Vertex`es).

<a id="mod-cc_skp-zip"></a>

## `cc_skp::zip`

<sub>`crates/cc_skp/src/zip.rs`</sub>

Minimal in-memory ZIP reader replacing the miniz `mz_zip_reader_*` calls
core.cpp makes: init from memory, file count/stat, locate by name, and
extract to memory (stored or deflated, CRC-checked).
The central-directory validation, the case-insensitive heap-sorted name
index used by `locate`, and the extraction checks mirror miniz so the same
archives are accepted and rejected.

**Items:** [`ZipError`](#cc_skp-zip-ziperror) · [`crc32_update`](#cc_skp-zip-crc32_update) · [`crc32`](#cc_skp-zip-crc32) · [`ZipFileStat`](#cc_skp-zip-zipfilestat) · [`ZipArchive`](#cc_skp-zip-ziparchive) · [`write_zip`](#cc_skp-zip-write_zip)

<a id="cc_skp-zip-ziperror"></a>

### enum `ZipError`

```rust
pub enum ZipError
```

Why an archive or entry was rejected (miniz's `mz_zip_error`).

**Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `fmt::Display`, `std::error::Error`

**Variants**

- `NotAnArchive`
- `FailedFindingCentralDir`
- `InvalidHeaderOrCorrupted`
- `UnsupportedMultidisk`
- `TooManyFiles`
- `UnsupportedCdirSize`
- `UnsupportedEncryption`
- `UnsupportedMethod`
- `FileReadFailed`
- `InvalidParameter`
- `DecompressionFailed`
- `UnexpectedDecompressedSize`
- `CrcCheckFailed`

<a id="cc_skp-zip-crc32_update"></a>

### fn `crc32_update`

```rust
pub fn crc32_update(crc: u32, data: &[u8]) -> u32
```

Continues a CRC-32 (IEEE) from `crc` (0 to start).

<a id="cc_skp-zip-crc32"></a>

### fn `crc32`

```rust
pub fn crc32(data: &[u8]) -> u32
```

CRC-32 (IEEE) of `data`.

<a id="cc_skp-zip-zipfilestat"></a>

### struct `ZipFileStat`

```rust
pub struct ZipFileStat
```

One entry's central-directory metadata (`mz_zip_archive_file_stat`).

**Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`

**Fields**

- `index: u32`
- `filename: Vec<u8>`

  Name bytes as miniz exposes them: at most 511 bytes, cut at the first
  NUL (it is a C string).

- `comp_size: u64`
- `uncomp_size: u64`
- `crc32: u32`
- `method: u16`
- `bit_flag: u16`
- `local_header_ofs: u64`
- `external_attr: u32`
- `is_directory: bool`

**Methods**

- `pub fn filename_str(&self) -> String`

  The name as (lossy) UTF-8.


<a id="cc_skp-zip-ziparchive"></a>

### struct `ZipArchive`

```rust
pub struct ZipArchive<'a>
```

A ZIP archive held in memory (`mz_zip_reader_init_mem`).

*Some fields are private.*

**Methods**

- `pub fn new(data: &'a [u8]) -> Result<Self, ZipError>`

  Reads and validates the central directory.

- `pub fn len(&self) -> usize`

  Number of entries (`mz_zip_reader_get_num_files`).

- `pub fn is_empty(&self) -> bool`
- `pub fn stat(&self, index: u32) -> Result<ZipFileStat, ZipError>`

  Entry metadata (`mz_zip_reader_file_stat`), resolving zip64 extended
  sizes/offsets.

- `pub fn locate(&self, name: &[u8]) -> Option<u32>`

  Index of the entry named `name` (`mz_zip_reader_locate_file` with no
  flags: an ASCII case-insensitive binary search). The name is a C
  string, so it ends at its first NUL.

- `pub fn extract(&self, index: u32) -> Result<Vec<u8>, ZipError>`

  Extracts an entry into a buffer of exactly its declared uncompressed
  size (`mz_zip_reader_extract_to_mem` with a buffer that size).


<a id="cc_skp-zip-write_zip"></a>

### fn `write_zip`

```rust
pub fn write_zip(entries: &[(&str, &[u8])]) -> Vec<u8>
```

Builds a standard ZIP 2.0 archive (DEFLATE level 6, UTF-8 entry names) in
the exact slice order supplied.

{% endraw %}
