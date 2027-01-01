//! Tests for built-in PNG colorized texture baking, optional `ImageCodec` JPEG
//! baking and header-level pixel limits.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use super::common::fixture;
use cc_skp::deflate::zlib_compress;
use cc_skp::glb_textures::{
    GltfTextureBakeStats, MAX_COLORIZE_BLOCK_PIXELS, MAX_DECODE_TEXTURE_PIXELS, bake_scene_textures, colorize_image_u8,
    decode_png_rgba, read_jpeg_dimensions, read_png_dimensions,
};
use cc_skp::zip::crc32;
use cc_skp::{
    ByteBuffer, DecodedRgbaImage, GltfMaterial, ImageCodec, ParseOptions, PbrMetallicRoughness, SceneTexture, SkpFile,
};

fn append_chunk(buf: &mut Vec<u8>, tag: &[u8; 4], payload: &[u8]) {
    buf.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    let start = buf.len();
    buf.extend_from_slice(tag);
    buf.extend_from_slice(payload);
    let c = crc32(&buf[start..]);
    buf.extend_from_slice(&c.to_be_bytes());
}

#[allow(clippy::too_many_arguments)]
fn build_custom_png(
    width: u32,
    height: u32,
    bit_depth: u8,
    color_type: u8,
    interlace: u8,
    plte: Option<&[u8]>,
    trns: Option<&[u8]>,
    raw_scanlines: &[u8],
) -> Vec<u8> {
    let mut out = vec![137, 80, 78, 71, 13, 10, 26, 10];
    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&width.to_be_bytes());
    ihdr[4..8].copy_from_slice(&height.to_be_bytes());
    ihdr[8] = bit_depth;
    ihdr[9] = color_type;
    ihdr[12] = interlace;
    append_chunk(&mut out, b"IHDR", &ihdr);
    if let Some(p) = plte {
        append_chunk(&mut out, b"PLTE", p);
    }
    if let Some(t) = trns {
        append_chunk(&mut out, b"tRNS", t);
    }
    let z = zlib_compress(raw_scanlines, 6);
    append_chunk(&mut out, b"IDAT", &z);
    append_chunk(&mut out, b"IEND", &[]);
    out
}

fn build_test_jpeg_with_app1(width: u16, height: u16, include_app1: bool) -> Vec<u8> {
    let mut jpg = vec![0xFF, 0xD8]; // SOI
    // APP0 JFIF (16 bytes including length)
    jpg.extend_from_slice(&[
        0xFF, 0xE0, 0x00, 0x10, b'J', b'F', b'I', b'F', 0x00, 0x01, 0x01, 0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00,
    ]);
    if include_app1 {
        let exif_payload = b"Exif\0\0MM\0*\0\0\0\x08";
        let seg_len = (exif_payload.len() + 2) as u16;
        jpg.extend_from_slice(&[0xFF, 0xE1]);
        jpg.extend_from_slice(&seg_len.to_be_bytes());
        jpg.extend_from_slice(exif_payload);
    }
    // SOF0 baseline (17 bytes length)
    jpg.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x11, 0x08]);
    jpg.extend_from_slice(&height.to_be_bytes());
    jpg.extend_from_slice(&width.to_be_bytes());
    jpg.extend_from_slice(&[0x03, 0x01, 0x11, 0x00, 0x02, 0x11, 0x00, 0x03, 0x11, 0x00]);
    // SOS (12 bytes length) + entropy-coded stub + EOI
    jpg.extend_from_slice(&[
        0xFF, 0xDA, 0x00, 0x0C, 0x03, 0x01, 0x00, 0x02, 0x00, 0x03, 0x00, 0x00, 0x3F, 0x00, 0xA5, 0x5A, 0xFF, 0x00,
        0x42, 0xFF, 0xD9,
    ]);
    jpg
}

#[test]
fn decodes_indexed_subbyte_greyscale_trns_and_16bit_adam7_pngs() {
    // 1) 4-bit indexed PNG (3x1) with PLTE + tRNS: indices [0, 1, 2] packed as [0x01, 0x20].
    let plte = [200u8, 40, 40, 40, 200, 80, 10, 20, 230];
    let trns_idx = [255u8, 128]; // entry 2 defaults to 255
    let raw_idx = [0u8, 0x01, 0x20];
    let png_idx = build_custom_png(3, 1, 4, 3, 0, Some(&plte), Some(&trns_idx), &raw_idx);
    let dec_idx = decode_png_rgba(&png_idx).unwrap();
    assert_eq!((dec_idx.width, dec_idx.height), (3, 1));
    assert_eq!(dec_idx.rgba, vec![200, 40, 40, 255, 40, 200, 80, 128, 10, 20, 230, 255]);

    // 2) 2-bit greyscale PNG (4x1) with tRNS key == sample 2: samples [0, 1, 2, 3] -> byte 0b00_01_10_11 = 0x1B.
    let trns_grey = [0u8, 2];
    let raw_grey = [0u8, 0x1B];
    let png_grey = build_custom_png(4, 1, 2, 0, 0, None, Some(&trns_grey), &raw_grey);
    let dec_grey = decode_png_rgba(&png_grey).unwrap();
    assert_eq!(
        dec_grey.rgba,
        vec![
            0, 0, 0, 255, // sample 0 -> 0
            85, 85, 85, 255, // sample 1 -> 85
            170, 170, 170, 0, // sample 2 -> transparent via tRNS
            255, 255, 255, 255 // sample 3 -> 255
        ]
    );

    // 3) 16-bit RGB Adam7 interlaced PNG (5x5).
    let w = 5usize;
    let h = 5usize;
    let mut expected_rgba = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let r = (x * 50 + y * 10) as u8;
            let g = (200 - x * 20 - y * 15) as u8;
            let b = (30 + x * 30 + y * 25) as u8;
            let i = (y * w + x) * 4;
            expected_rgba[i..i + 4].copy_from_slice(&[r, g, b, 255]);
        }
    }
    let passes: [(usize, usize, usize, usize); 7] =
        [(0, 8, 0, 8), (4, 8, 0, 8), (0, 4, 4, 8), (2, 4, 0, 4), (0, 2, 2, 4), (1, 2, 0, 2), (0, 1, 1, 2)];
    let mut adam7_raw = Vec::new();
    for (x0, dx, y0, dy) in passes {
        let pw = if w > x0 { (w - x0).div_ceil(dx) } else { 0 };
        let ph = if h > y0 { (h - y0).div_ceil(dy) } else { 0 };
        if pw == 0 || ph == 0 {
            continue;
        }
        for py in 0..ph {
            adam7_raw.push(0); // filter None
            let y = y0 + py * dy;
            for px in 0..pw {
                let x = x0 + px * dx;
                let i = (y * w + x) * 4;
                for c in 0..3 {
                    let v8 = u16::from(expected_rgba[i + c]);
                    let v16 = v8 * 257; // exact 8->16 expansion
                    adam7_raw.extend_from_slice(&v16.to_be_bytes());
                }
            }
        }
    }
    let png_adam7 = build_custom_png(5, 5, 16, 2, 1, None, None, &adam7_raw);
    let dec_adam7 = decode_png_rgba(&png_adam7).unwrap();
    assert_eq!((dec_adam7.width, dec_adam7.height), (5, 5));
    assert_eq!(dec_adam7.rgba, expected_rgba);
}

#[test]
fn hls_colorize_edge_cases_and_row_block_chunk_invariance() {
    // 1) Greyscale source pixels tinted and shifted to chromatic target, preserving alpha.
    let grey_rgba = [0u8, 0, 0, 255, 128, 128, 128, 200, 255, 255, 255, 90];
    for mode in [0, 1] {
        let out = colorize_image_u8(&grey_rgba, 3, 1, [30, 160, 60], mode, true, MAX_COLORIZE_BLOCK_PIXELS);
        assert_eq!(out.len(), 12);
        assert_eq!(out[3], 255);
        assert_eq!(out[7], 200);
        assert_eq!(out[11], 90);
        // Middle pixel should become green-dominant.
        assert!(out[5] > out[4] && out[5] > out[6], "mode {mode}: {out:?}");
    }

    // 2) Chromatic pixels colorized to grey target (tgt_s == 0 && avg_s > 0 => delta_s = -1.0).
    let chrom_rgba = [200u8, 40, 40, 255, 40, 200, 80, 255];
    for mode in [0, 1] {
        let out = colorize_image_u8(&chrom_rgba, 2, 1, [128, 128, 128], mode, false, 1024);
        assert_eq!(out.len(), 6);
        assert_eq!(out[0], out[1]);
        assert_eq!(out[1], out[2]);
        assert_eq!(out[3], out[4]);
        assert_eq!(out[4], out[5]);
    }

    // 3) Chromatic pixels whose mean RGB is neutral grey (avg_s == 0.0) shifted to chromatic target.
    let balanced_rgba = [200u8, 50, 50, 255, 50, 200, 200, 255];
    let shifted = colorize_image_u8(&balanced_rgba, 2, 1, [30, 160, 60], 0, false, 1024);
    assert_eq!(shifted.len(), 6);
    assert_ne!(&shifted[0..3], &shifted[3..6]);

    // 4) Row-block chunk invariance: small max_block_pixels == single full-image block.
    let w = 19u32;
    let h = 37u32;
    let mut img = vec![0u8; (w * h * 4) as usize];
    for (i, px) in img.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        px[0] = ((i * 73 + 19) % 256) as u8;
        px[1] = ((i * 151 + 47) % 256) as u8;
        px[2] = ((i * 211 + 103) % 256) as u8;
        px[3] = ((i * 29 + 11) % 256) as u8;
    }
    for mode in [0, 1] {
        let chunked = colorize_image_u8(&img, w, h, [210, 85, 35], mode, true, 40);
        let full = colorize_image_u8(&img, w, h, [210, 85, 35], mode, true, 100_000);
        assert_eq!(chunked, full, "mode {mode} row-block mismatch");
    }
}

#[test]
fn sdk_fixtures_match_sketchup_colorized_image_rep_in_scenes() {
    let sdk_ground_truth: [(&str, [u8; 3], f64, [u8; 24]); 4] = [
        (
            "Tile Plain",
            [132, 115, 115],
            1.0,
            [220, 50, 40, 40, 190, 70, 50, 70, 220, 210, 190, 40, 0, 0, 0, 120, 120, 120, 240, 240, 240, 180, 60, 190],
        ),
        (
            "Tile Shift",
            [210, 95, 30],
            1.0,
            [252, 105, 0, 0, 223, 125, 68, 7, 255, 183, 242, 0, 4, 2, 0, 195, 91, 37, 249, 232, 223, 242, 0, 173],
        ),
        (
            "Tile Tint",
            [35, 165, 90],
            1.0,
            [0, 213, 90, 0, 183, 77, 0, 223, 94, 0, 203, 85, 1, 4, 2, 40, 152, 87, 194, 238, 213, 0, 203, 85],
        ),
        (
            "Tile Shift Glass",
            [50, 110, 220],
            0.6,
            [27, 95, 255, 253, 0, 38, 140, 255, 37, 143, 17, 255, 4, 9, 18, 52, 110, 210, 249, 250, 253, 17, 255, 153],
        ),
    ];

    for fixture_name in ["sdk_colorized_textures_2018.skp", "sdk_colorized_textures_2021.skp"] {
        let skp = SkpFile::open(fixture(fixture_name)).unwrap();
        let scene = skp.build_scene(&ParseOptions::default()).unwrap();
        let instanced = skp.build_instanced_scene(&ParseOptions::default()).unwrap();

        for (materials, textures) in
            [(&scene.gltf_materials, &scene.textures), (&instanced.gltf_materials, &instanced.textures)]
        {
            assert_eq!(textures.len(), 4, "{fixture_name}");
            let by_name: BTreeMap<&str, &GltfMaterial> = materials
                .iter()
                .filter(|m| m.pbr_metallic_roughness.base_color_texture.is_some())
                .map(|m| (m.name.as_str(), m))
                .collect();
            assert_eq!(by_name.len(), sdk_ground_truth.len(), "{fixture_name}");
            let mut seen_tex = std::collections::BTreeSet::new();

            for (mname, srgb, opacity, exp_rgb) in sdk_ground_truth {
                let mat = by_name[mname];
                assert!(!mat.colorized, "{fixture_name}/{mname}");
                assert_eq!(mat.colorize_type, 0, "{fixture_name}/{mname}");
                let bcf = mat.pbr_metallic_roughness.base_color_factor;
                assert!((bcf[0] - f64::from(srgb[0]) / 255.0).abs() < 1e-4);
                assert!((bcf[1] - f64::from(srgb[1]) / 255.0).abs() < 1e-4);
                assert!((bcf[2] - f64::from(srgb[2]) / 255.0).abs() < 1e-4);
                assert!((bcf[3] - opacity).abs() < 1e-4);

                let tex_idx = mat.pbr_metallic_roughness.base_color_texture.unwrap();
                seen_tex.insert(tex_idx);
                let tex = &textures[tex_idx];
                assert_eq!(tex.mime_type, "image/png");
                let dec = decode_png_rgba(&tex.data).unwrap();
                assert_eq!((dec.width, dec.height), (4, 2));
                for p in 0..8 {
                    assert_eq!(dec.rgba[p * 4 + 3], 255);
                    for c in 0..3 {
                        assert!(
                            dec.rgba[p * 4 + c].abs_diff(exp_rgb[p * 3 + c]) <= 1,
                            "{fixture_name}/{mname} px {p} ch {c}: got {}, want {}",
                            dec.rgba[p * 4 + c],
                            exp_rgb[p * 3 + c]
                        );
                    }
                }
            }
            assert_eq!(seen_tex, std::collections::BTreeSet::from([0usize, 1, 2, 3]));
        }

        assert_eq!(scene.glb_primitives.len(), 7);
        assert_eq!(instanced.mesh_resources.len(), 3);
    }
}

#[test]
fn writer_avgcolor_fixture_uses_stored_avgcolor() {
    let writer_ground_truth: [(&str, [u8; 3], [u8; 12]); 4] = [
        ("MosaicPlain", [120, 120, 100], [220, 60, 40, 40, 180, 70, 50, 80, 210, 170, 160, 80]),
        ("MosaicShiftStoredAvg", [40, 150, 210], [31, 169, 223, 179, 35, 123, 213, 210, 41, 80, 74, 170]),
        ("MosaicTintStoredAvg", [195, 110, 45], [220, 118, 40, 180, 100, 40, 210, 119, 50, 170, 119, 80]),
        ("MosaicIdentityStoredAvg", [165, 95, 55], [220, 60, 40, 40, 180, 70, 50, 80, 210, 170, 160, 80]),
    ];

    let skp = SkpFile::open(fixture("writer_colorized_avgcolor_2021.skp")).unwrap();
    let scene = skp.build_scene(&ParseOptions::default()).unwrap();
    let instanced = skp.build_instanced_scene(&ParseOptions::default()).unwrap();

    for (materials, textures) in
        [(&scene.gltf_materials, &scene.textures), (&instanced.gltf_materials, &instanced.textures)]
    {
        let by_name: BTreeMap<&str, &GltfMaterial> = materials
            .iter()
            .filter(|m| m.pbr_metallic_roughness.base_color_texture.is_some())
            .map(|m| (m.name.as_str(), m))
            .collect();
        assert_eq!(by_name.len(), writer_ground_truth.len());
        for (mname, srgb, exp_rgb) in writer_ground_truth {
            let mat = by_name[mname];
            assert!(!mat.colorized);
            assert!(mat.texture_avg_color.is_none());
            let bcf = mat.pbr_metallic_roughness.base_color_factor;
            assert!((bcf[0] - f64::from(srgb[0]) / 255.0).abs() < 1e-4);
            assert!((bcf[1] - f64::from(srgb[1]) / 255.0).abs() < 1e-4);
            assert!((bcf[2] - f64::from(srgb[2]) / 255.0).abs() < 1e-4);
            assert!((bcf[3] - 1.0).abs() < 1e-4);

            let tex_idx = mat.pbr_metallic_roughness.base_color_texture.unwrap();
            let dec = decode_png_rgba(&textures[tex_idx].data).unwrap();
            assert_eq!((dec.width, dec.height), (2, 2));
            for p in 0..4 {
                for c in 0..3 {
                    assert!(dec.rgba[p * 4 + c].abs_diff(exp_rgb[p * 3 + c]) <= 1);
                }
            }
        }
    }
}

/// A colorized material over texture `tex_idx`.
fn colorized(rgb: [u8; 3], mode: i32, tex_idx: usize) -> GltfMaterial {
    GltfMaterial {
        pbr_metallic_roughness: PbrMetallicRoughness {
            base_color_factor: [f64::from(rgb[0]) / 255.0, f64::from(rgb[1]) / 255.0, f64::from(rgb[2]) / 255.0, 1.0],
            base_color_texture: Some(tex_idx),
            ..Default::default()
        },
        colorized: true,
        colorize_type: mode,
        ..Default::default()
    }
}

fn texture(data: Vec<u8>, mime_type: &str) -> SceneTexture {
    SceneTexture { data: ByteBuffer::from(data), mime_type: mime_type.into(), filename: "t".into() }
}

/// Two variants of one JPEG are baked from a single decode, each with its own tint; without a
/// codec the JPEG stays as it is, with one warning.
#[test]
fn bakes_jpeg_variants_through_the_image_codec() {
    let jpeg = build_test_jpeg_with_app1(2, 1, true);
    let materials = vec![colorized([30, 160, 60], 1, 0), colorized([200, 90, 20], 0, 0)];

    let decodes = Arc::new(AtomicUsize::new(0));
    let encodes: Arc<Mutex<Vec<Vec<u8>>>> = Arc::default();
    let (d, e) = (Arc::clone(&decodes), Arc::clone(&encodes));
    let codec: Arc<dyn ImageCodec> = Arc::new((
        move |_: &[u8], mime: &str| {
            assert_eq!(mime, "image/jpeg");
            d.fetch_add(1, Ordering::SeqCst);
            Ok(DecodedRgbaImage { width: 2, height: 1, rgba: vec![200, 40, 40, 255, 40, 40, 200, 255] })
        },
        move |rgba: &[u8], w: u32, h: u32, mime: &str, quality: u8| {
            assert_eq!((w, h, mime, quality), (2, 1, "image/jpeg", 95));
            let mut done = e.lock().unwrap();
            done.push(rgba.to_vec());
            Ok(vec![0xFF, 0xD8, done.len() as u8, 0xFF, 0xD9])
        },
    ));
    let (mut textures, mut mats) = (vec![texture(jpeg.clone(), "image/jpeg")], materials.clone());
    let mut stats = GltfTextureBakeStats::default();
    bake_scene_textures(&mut textures, &mut mats, None, Some(&codec), Some(&mut stats));
    assert_eq!((decodes.load(Ordering::SeqCst), stats.decode_calls, stats.colorize_calls), (1, 1, 2));
    assert_eq!(textures.len(), 2);
    assert!(mats.iter().all(|m| !m.colorized));
    assert_eq!(mats[0].pbr_metallic_roughness.base_color_texture, Some(0));
    assert_eq!(mats[1].pbr_metallic_roughness.base_color_texture, Some(1));
    let want = [[32u8, 237, 80, 255, 32, 237, 80, 255], [172, 253, 46, 255, 253, 46, 172, 255]];
    for (got, want) in encodes.lock().unwrap().iter().zip(want) {
        assert_eq!(got.len(), want.len());
        assert!(got.iter().zip(want).all(|(g, w)| g.abs_diff(w) <= 1), "{got:?}");
    }

    let warnings: Arc<Mutex<Vec<String>>> = Arc::default();
    let w = Arc::clone(&warnings);
    let options = ParseOptions::default().with_log(move |_, m| w.lock().unwrap().push(m.to_owned()));
    let (mut textures, mut mats) = (vec![texture(jpeg.clone(), "image/jpeg")], materials);
    bake_scene_textures(&mut textures, &mut mats, options.log.as_ref(), None, None);
    assert_eq!(textures[0].data[..], jpeg[..]);
    assert!(mats.iter().all(|m| m.colorized));
    assert_eq!(warnings.lock().unwrap().len(), 1);
}

/// Pictures declaring too many pixels are refused from their headers, before any decoding, and
/// damaged ones too; all keep their bytes and their tint.
#[test]
fn oversized_and_damaged_textures_are_left_as_they_are() {
    let mut huge_png = vec![137, 80, 78, 71, 13, 10, 26, 10];
    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&40_000u32.to_be_bytes());
    ihdr[4..8].copy_from_slice(&40_000u32.to_be_bytes());
    ihdr[8] = 8;
    ihdr[9] = 2;
    append_chunk(&mut huge_png, b"IHDR", &ihdr);
    append_chunk(&mut huge_png, b"IDAT", &[0x78, 0x9C, 0x03, 0x00, 0x00, 0x00, 0x00, 0x01]);
    append_chunk(&mut huge_png, b"IEND", &[]);
    assert_eq!(read_png_dimensions(&huge_png), Some((40_000, 40_000)));
    let limit = MAX_DECODE_TEXTURE_PIXELS.to_string();
    assert!(decode_png_rgba(&huge_png).unwrap_err().contains(&limit));
    let huge_jpg = build_test_jpeg_with_app1(50_000, 50_000, true);
    assert_eq!(read_jpeg_dimensions(&huge_jpg), Some((50_000, 50_000)));

    let codec: Arc<dyn ImageCodec> = Arc::new((
        |_: &[u8], _: &str| -> Result<DecodedRgbaImage, String> { panic!("an oversized JPEG was decoded") },
        |_: &[u8], _: u32, _: u32, _: &str, _: u8| Ok(vec![0xFF, 0xD8]),
    ));
    let sources = [huge_png, huge_jpg, vec![137, 80, 78, 71, 13, 10, 26, 10]];
    let mimes = ["image/png", "image/jpeg", "image/png"];
    let mut textures: Vec<_> = sources.iter().zip(mimes).map(|(d, m)| texture(d.clone(), m)).collect();
    let mut mats: Vec<_> = (0..3).map(|i| colorized([50, 150, 200], 1, i)).collect();
    bake_scene_textures(&mut textures, &mut mats, None, Some(&codec), None);
    for (i, source) in sources.iter().enumerate() {
        assert!(mats[i].colorized);
        assert_eq!(mats[i].pbr_metallic_roughness.base_color_texture, Some(i));
        assert_eq!(textures[i].data[..], source[..]);
    }
}
