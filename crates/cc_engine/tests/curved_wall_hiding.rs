//! What stands behind a curved wall does not show through the joints of its
//! facets (#794).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_engine::Session;
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

/// The walls of the report, one a quarter of a circle, with or without the
/// ceiling inside them, 0.6 m under their top.
fn house(ceiling: bool) -> Session {
    let mut s = Session::default();
    run(&mut s, "wall_create", json!({"start": [0, 0], "end": [6, 0], "height": 3}));
    run(&mut s, "wall_create", json!({"start": [6, 0], "end": [9, 3], "bulge": 0.41421356, "height": 3}));
    run(&mut s, "wall_create", json!({"start": [9, 3], "end": [9, 8], "height": 3}));
    run(&mut s, "wall_create", json!({"start": [9, 8], "end": [0, 8], "height": 3}));
    run(&mut s, "wall_create", json!({"start": [0, 8], "end": [0, 0], "height": 3}));
    if ceiling {
        let boundary =
            json!([[0.2, 0.2], [5.9, 0.2], [7.0, 0.45], [7.95, 1.05], [8.55, 2.0], [8.8, 3.1], [8.8, 7.8], [0.2, 7.8]]);
        run(&mut s, "ceiling_create", json!({"boundary": boundary, "height": 2.4}));
    }
    s
}

/// Pixels of the elevation looking along `direction` that differ, by more
/// than a rounding, with and without the ceiling.
fn leaked(direction: cc_core::Direction, dpi: f64) -> usize {
    let image = |ceiling: bool| {
        let mut s = house(ceiling);
        let views = s.project().views.values();
        let elevation =
            |v: &&cc_core::View| matches!(v.kind, cc_core::ViewKind::Elevation { direction: d } if d == direction);
        let view = views.clone().find(elevation).unwrap().id;
        let drawing = s.drawing(view).unwrap();
        // The model alone: the annotations around it are the same.
        let lines = drawing.prims.iter().filter(|p| p.element().is_some_and(|id| s.project().element(id).is_some()));
        // At 1:100, in millimeters of paper, away from its edges.
        let to_paper = |q: glam::DVec2| q * 10.0 + glam::DVec2::splat(10.0);
        let turned = if direction == cc_core::Direction::East { glam::DVec2::X * -0.5 } else { glam::DVec2::ZERO };
        let paper = cc_views::Drawing2D {
            prims: lines.map(|p| p.mapped(|q| to_paper(q + turned))).collect(),
            ..Default::default()
        };
        let png = cc_views::export::to_png(&paper, glam::DVec2::new(120.0, 60.0), dpi).unwrap();
        image::load_from_memory(&png).unwrap().into_luma8()
    };
    let (with, without) = (image(true), image(false));
    assert_eq!(with.dimensions(), without.dimensions());
    // The walls are there to hide it.
    assert!(without.pixels().filter(|p| p.0[0] < 128).count() > 100);
    with.pixels().zip(without.pixels()).filter(|(a, b)| a.0[0].abs_diff(b.0[0]) > 2).count()
}

#[test]
fn a_ceiling_behind_a_curved_wall_does_not_show_between_its_facets() {
    for direction in [cc_core::Direction::South, cc_core::Direction::East] {
        for dpi in [150.0, 300.0] {
            assert_eq!(leaked(direction, dpi), 0, "{direction:?} at {dpi} dpi");
        }
    }
}
