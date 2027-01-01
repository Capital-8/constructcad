//! SketchUp (.skp) files: reader (current and legacy formats, scenes and
//! per-definition instanced scenes) and writer (`create` for the classic
//! format, `create_vff` for SketchUp 2021 and later, `edit`).
//!
//! Derived from the MIT-licensed OpenSKP toolkit (see `LICENSE`), without its
//! exporters to other formats; no external dependencies. Lengths in the
//! parsed model are inches, as in the file.
//!
//! ```no_run
//! use cc_skp::{ParseOptions, SkpFile};
//!
//! let model = SkpFile::open("building.skp")?.parse(&ParseOptions::default())?;
//! println!("{} {} definitions", model.version, model.definitions.len());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

pub mod create;
pub mod create_vff;
pub mod edit;
pub mod errors;
pub mod instanced_scene;
pub mod model;
pub mod observability;
pub mod parser;
pub mod scene;
pub mod transforms;

pub mod triangulator;

/// Raw DEFLATE / zlib compressor (no external crates).
pub mod deflate;
/// Raw DEFLATE / zlib decompressor (miniz `tinfl` / `mz_uncompress` replacement).
pub mod inflate;
/// In-memory ZIP reader (miniz `mz_zip_reader_*` replacement).
pub mod zip;

pub(crate) mod curves;
pub(crate) mod earcut;
pub(crate) mod face_groups;
pub(crate) mod glb_textures;
pub(crate) mod instanced_scene_build;
pub(crate) mod internal;
pub(crate) mod legacy;
pub(crate) mod scene_build;

#[cfg(test)]
extern crate self as cc_skp;
#[cfg(test)]
mod unit_tests;

pub use edit::{OpenExistingError, OpenExistingResult, open_existing};
pub use errors::SkpParseError;
pub use glb_textures::{DecodedRgbaImage, ImageCodec};
pub use instanced_scene::{
    InstancedCurveResource, InstancedMeshResource, InstancedNode, InstancedScene, LocalCurve, LocalPrimitive,
    SceneBounds,
};
pub use model::{
    ArcCurve, AttributeKind, ByteBuffer, CoEdge, Color3, Color4, ConstructionLine, ConstructionPoint, Definition,
    Dimension, Edge, EntityId, Face, Instance, Layer, LooseEdgeRun, METRES_TO_INCHES, Material, OrderedAttributeDict,
    OrderedAttributeDictList, PAGE_USE_AXES, PAGE_USE_CAMERA, PAGE_USE_HIDDEN, PAGE_USE_HIDDEN_GEOMETRY,
    PAGE_USE_HIDDEN_LAYERS, PAGE_USE_HIDDEN_OBJECTS, PAGE_USE_RENDERING_OPTIONS, PAGE_USE_SECTION_PLANES,
    PAGE_USE_SHADOW_INFO, Page, ParsedAttrDict, ParsedAttrDictionaries, ParsedAttribute, SectionPlane, SkpModel,
    StringDictionaries, Style, StyleItem, StyleWatermark, TextEntity, Texture, Vec3, Vertex, ViewCamera,
    loose_edge_runs, stringify_attr_dict, stringify_attr_dictionaries,
};
pub use observability::{LogLevel, PROGRESS_INTERVAL, ParseOptions, ParseProgress, ParseStage, stage_name};
pub use parser::{
    ModelHeader, SkpFile, SkpVisitor, build_instanced_scene, build_scene, parse_skp, parse_skp_streaming,
};
pub use scene::{
    CurveArc, CurveSetMetadata, GlbPrimitive, GltfMaterial, InstanceNode, MESH_ORIGIN_THRESHOLD_M, MeshMetadata,
    PbrMetallicRoughness, Scene, SceneTexture, world_positions,
};
pub use transforms::{compute_face_uv, face_uv_basis, instance_matrix_to_4x4};
pub use triangulator::{compute_face_normal, triangulate_face_3d};

pub use create::{
    ArcOptions, AttributeDict, AttributeValue, CircleOptions, ComponentDefinitionBuilder, DefinitionHandle,
    DefinitionOptions, DimensionOptions, DocumentOptions, FaceOptions, GroupInstanceOptions, GroupOptions,
    GuideOptions, ImageOptions, InstanceOptions, LayerOptions, MaterialOptions, PolylineOptions, SceneOptions,
    SectionPlaneOptions, SkpBuilder, SkpWriteError, TextOptions, TextureMaterialOptions, create,
    create_with_model_attributes,
};
