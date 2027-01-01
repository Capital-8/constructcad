//! A 3D view's projection (perspective or orthographic) and home camera,
//! set with `view_set`, undone, saved and rendered.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_core::{CameraProjection, CameraState, ViewKind};
use cc_engine::Session;
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn house() -> Session {
    let mut s = Session::default();
    let sample = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/casa_simples.ccad");
    run(&mut s, "project_open", json!({"path": sample}));
    s
}

/// The camera and home of the 3D view `{3D}`.
fn camera(s: &Session) -> (CameraState, Option<CameraState>) {
    let view = s.project().views.values().find(|v| v.name == "{3D}").unwrap();
    match &view.kind {
        ViewKind::ThreeD { camera, home, .. } => (*camera, *home),
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_projection_is_set_undone_and_saved_with_the_view() {
    let mut s = house();
    let before = camera(&s).0;
    assert_eq!(before.projection, CameraProjection::Perspective);
    let out = run(&mut s, "view_set", json!({"view": "{3D}", "params": {"camera": {"projection": "Orthographic"}}}));
    assert_eq!(out["params"]["camera"]["projection"], "Orthographic", "{out}");
    let after = camera(&s).0;
    // Only the projection changed.
    assert_eq!(after, CameraState { projection: CameraProjection::Orthographic, ..before });
    // Saved and read back.
    let text = cc_core::to_ron(s.project()).unwrap();
    let back = cc_core::from_ron(&text).unwrap();
    let view = back.views.values().find(|v| v.name == "{3D}").unwrap();
    assert!(matches!(view.kind, ViewKind::ThreeD { camera, .. } if camera.is_orthographic()));
    // One undo step.
    run(&mut s, "undo", json!({}));
    assert_eq!(camera(&s).0, before);
    // An unknown projection is refused.
    let bad = s.execute("view_set", json!({"view": "{3D}", "params": {"camera": {"projection": "Fisheye"}}}));
    assert!(bad.is_err());
}

#[test]
fn files_without_a_projection_open_in_perspective() {
    let text = include_str!("../../../examples/casa_simples.ccad");
    assert!(!text.contains("projection:"), "the example should not name a projection");
    let p = cc_core::from_ron(text).unwrap();
    assert!(p.views.values().all(|v| match &v.kind {
        ViewKind::ThreeD { camera, home, .. } => !camera.is_orthographic() && home.is_none(),
        _ => true,
    }));
}

#[test]
fn a_home_camera_is_saved_and_forgotten() {
    let mut s = house();
    let home = json!({"target": [1.0, 2.0, 3.0], "yaw_deg": 10.0, "pitch_deg": 20.0, "distance": 30.0});
    run(&mut s, "view_set", json!({"view": "{3D}", "params": {"home": home}}));
    let saved = camera(&s).1.unwrap();
    assert_eq!((saved.yaw_deg, saved.pitch_deg, saved.distance), (10.0, 20.0, 30.0));
    assert_eq!(saved.target, glam::DVec3::new(1.0, 2.0, 3.0));
    run(&mut s, "view_set", json!({"view": "{3D}", "params": {"home": null}}));
    assert_eq!(camera(&s).1, None);
}

#[test]
fn a_home_that_is_not_a_number_is_dropped_on_load() {
    let mut p = cc_core::Project::from_template();
    let view = p.views.values_mut().find(|v| matches!(v.kind, ViewKind::ThreeD { .. })).unwrap();
    if let ViewKind::ThreeD { camera, home, .. } = &mut view.kind {
        *home = Some(CameraState { distance: f64::NAN, ..CameraState::default() });
        camera.yaw_deg = f64::INFINITY;
        camera.projection = CameraProjection::Orthographic;
    }
    let (fixed, repairs) = cc_core::from_ron_with_repairs(&cc_core::to_ron(&p).unwrap()).unwrap();
    assert!(repairs >= 2, "{repairs}");
    let view = fixed.views.values().find(|v| matches!(v.kind, ViewKind::ThreeD { .. })).unwrap();
    let ViewKind::ThreeD { camera, home, .. } = &view.kind else { panic!("not a 3D view") };
    assert!(home.is_none() && camera.is_finite() && camera.is_orthographic(), "{camera:?}");
}

/// An orthographic view renders, and not as the perspective one does.
#[test]
fn an_orthographic_view_renders_in_parallel() {
    let mut s = house();
    let dir = std::env::temp_dir().join(format!("ccad-projection-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let settings = json!({"samples": 2, "width": 48, "height": 32});
    let persp = dir.join("persp.png");
    run(&mut s, "view_render", json!({"view": "{3D}", "path": persp, "settings": settings}));
    run(&mut s, "view_set", json!({"view": "{3D}", "params": {"camera": {"projection": "Orthographic"}}}));
    let ortho = dir.join("ortho.png");
    run(&mut s, "view_render", json!({"view": "{3D}", "path": ortho, "settings": settings}));
    let (a, b) = (image::open(&persp).unwrap().to_rgb8(), image::open(&ortho).unwrap().to_rgb8());
    let first = b.get_pixel(0, 0);
    assert!(b.pixels().any(|p| p != first), "the house is in the picture");
    assert!(a.pixels().zip(b.pixels()).any(|(p, q)| p != q), "the projections differ");
    let _ = std::fs::remove_dir_all(&dir);
}
