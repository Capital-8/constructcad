//! Plans show the elevation markers before anything is built.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used)]

use cc_core::{Element, ElementKind, Project, ViewKind};
use cc_geom::ModelGeometry;
use cc_views::Drawing2D;

fn plan_of(project: &Project, ceiling: bool) -> Drawing2D {
    let plan = project.views.values().find(|v| match v.kind {
        ViewKind::FloorPlan { .. } => !ceiling,
        ViewKind::CeilingPlan { .. } => ceiling,
        _ => false,
    });
    cc_views::generate(project, &ModelGeometry::build(project), plan.unwrap()).unwrap()
}

/// An empty plan shows the template's four markers, each open to a click,
/// and zoom to fit frames them, since there is no model to frame.
#[test]
fn an_empty_plan_shows_and_frames_the_markers() {
    let project = Project::from_template();
    let drawing = plan_of(&project, false);
    let (low, high) = drawing.fit_bounds().unwrap();
    assert_eq!(drawing.marks.len(), 4);
    for mark in &drawing.marks {
        assert!(drawing.mark_at(mark.center).is_some());
        assert!((mark.center - low).min_element() > 0.0 && (high - mark.center).min_element() > 0.0);
    }
    assert!(plan_of(&project, true).marks.is_empty(), "ceiling plans have none");
}

/// With grids and nothing built yet the markers stand around the grids.
#[test]
fn markers_stand_around_the_grids_of_an_empty_model() {
    let mut project = Project::from_template();
    let id = cc_core::ElementId(project.alloc_id());
    let type_id = project.default_type(cc_core::Category::Grid).unwrap();
    let (start, end) = (glam::DVec2::new(100.0, 50.0), glam::DVec2::new(130.0, 50.0));
    let element = Element {
        id,
        uid: Default::default(),
        level: project.levels[0].id,
        type_id,
        mark: String::new(),
        comments: String::new(),
        kind: ElementKind::Grid(cc_core::Grid { start, end, name: "1".into(), ends: None }),
        phase_created: Default::default(),
        phase_demolished: None,
        design_option: None,
        paints: Vec::new(),
        side_finishes: Default::default(),
        plugin_data: Default::default(),
        params: Default::default(),
    };
    project.elements.insert(id, element);
    for mark in &plan_of(&project, false).marks {
        assert!(mark.center.x > 95.0 && mark.center.x < 135.0 && mark.center.y > 45.0, "{:?}", mark.center);
    }
}
