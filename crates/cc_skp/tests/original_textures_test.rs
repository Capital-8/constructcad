#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::common;

use std::sync::{Arc, Mutex};

use cc_skp::{GltfMaterial, LogLevel, ParseOptions, SkpFile};

struct KeptCase {
    fixture: &'static str,
    material_name: &'static str,
    mime: &'static str,
    format: &'static str,
    file: &'static str,
    signature: &'static [u8],
}

const KEPT_CASES: &[KeptCase] = &[
    KeptCase {
        fixture: "texture_tiff_2017.skp",
        material_name: "Tex_TIF",
        mime: "image/tiff",
        format: "TIFF",
        file: "tex.tif",
        signature: b"II*\x00",
    },
    KeptCase {
        fixture: "texture_tiff_2021.skp",
        material_name: "Tex_TIF",
        mime: "image/tiff",
        format: "TIFF",
        file: "tex.tif",
        signature: b"II*\x00",
    },
    KeptCase {
        fixture: "texture_tga_2021.skp",
        material_name: "Tex_TGA",
        mime: "image/x-tga",
        format: "TGA",
        file: "tex.tga",
        signature: b"",
    },
    KeptCase {
        fixture: "texture_gif_2021.skp",
        material_name: "Tex_GIF",
        mime: "image/gif",
        format: "GIF",
        file: "tex.gif",
        signature: b"GIF89a",
    },
];

fn count_textured_materials(materials: &[GltfMaterial]) -> usize {
    let mut count = 0;
    for m in materials {
        if let Some(idx) = m.pbr_metallic_roughness.base_color_texture {
            assert_eq!(idx, 0);
            count += 1;
        }
    }
    count
}

#[test]
fn keeps_non_gltf_textures_in_own_format_when_requested() {
    for instanced in [false, true] {
        for tc in KEPT_CASES {
            let skp = SkpFile::open(common::fixture(tc.fixture)).unwrap();
            let warnings: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
            let log_sink = Arc::clone(&warnings);
            let opts = ParseOptions::new().with_original_textures(true).with_log(move |lvl, msg| {
                if lvl == LogLevel::Warning && msg.starts_with("Texture of material") {
                    log_sink.lock().unwrap().push(msg.to_owned());
                }
            });

            let (textures, materials) = if instanced {
                let s = skp.build_instanced_scene(&opts).unwrap();
                (s.textures, s.gltf_materials)
            } else {
                let s = skp.build_scene(&opts).unwrap();
                (s.textures, s.gltf_materials)
            };

            assert_eq!(textures.len(), 1);
            assert_eq!(textures[0].mime_type, tc.mime);
            if !tc.signature.is_empty() {
                assert!(textures[0].data.starts_with(tc.signature));
            }

            let model = skp.parse(&ParseOptions::default()).unwrap();
            let stored =
                model.materials.iter().find(|m| m.name == tc.material_name).and_then(|m| m.texture.as_ref()).unwrap();
            assert_eq!(Some(&textures[0].data), stored.data.as_ref());
            assert_eq!(count_textured_materials(&materials), 1);
            assert!(warnings.lock().unwrap().is_empty());
        }
    }
}

#[test]
fn drops_non_gltf_textures_by_default_and_warns_naming_option() {
    for instanced in [false, true] {
        for tc in KEPT_CASES {
            let skp = SkpFile::open(common::fixture(tc.fixture)).unwrap();
            let warnings: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
            let log_sink = Arc::clone(&warnings);
            let opts = ParseOptions::new().with_log(move |lvl, msg| {
                if lvl == LogLevel::Warning && msg.starts_with("Texture of material") {
                    log_sink.lock().unwrap().push(msg.to_owned());
                }
            });

            if instanced {
                let s = skp.build_instanced_scene(&opts).unwrap();
                assert!(s.textures.is_empty());
                assert_eq!(count_textured_materials(&s.gltf_materials), 0);
            } else {
                let s = skp.build_scene(&opts).unwrap();
                assert!(s.textures.is_empty());
                assert_eq!(count_textured_materials(&s.gltf_materials), 0);
            }

            let expected = format!(
                "Texture of material '{}' ({}) is {}, which a scene cannot carry \
                 (only PNG and JPEG): the material is built without its texture \
                 (pass original_textures: true to keep it in its own format)",
                tc.material_name, tc.file, tc.format
            );
            let logged = warnings.lock().unwrap();
            assert_eq!(logged.as_slice(), [expected]);
        }
    }
}

#[test]
fn leaves_png_and_jpeg_textures_unchanged() {
    for instanced in [false, true] {
        for fixture in ["texture_bmp_2021.skp", "capilla_quiroz_v17.skp"] {
            let skp = SkpFile::open(common::fixture(fixture)).unwrap();
            let kept_opts = ParseOptions::new().with_original_textures(true);
            if instanced {
                let plain = skp.build_instanced_scene(&ParseOptions::default()).unwrap();
                let kept = skp.build_instanced_scene(&kept_opts).unwrap();
                assert!(!plain.textures.is_empty());
                assert_eq!(kept.textures, plain.textures);
                assert_eq!(kept.gltf_materials, plain.gltf_materials);
            } else {
                let plain = skp.build_scene(&ParseOptions::default()).unwrap();
                let kept = skp.build_scene(&kept_opts).unwrap();
                assert!(!plain.textures.is_empty());
                assert_eq!(kept.textures, plain.textures);
                assert_eq!(kept.gltf_materials, plain.gltf_materials);
            }
        }
    }
}
