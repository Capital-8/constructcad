//! Revisions and revision clouds: the project's sequence of revisions,
//! clouds drawn in a view around a revision's changes, the revisions each
//! sheet lists and writes in its title block, and issued revisions whose
//! clouds stay as they are.

// Test helpers outside #[test] functions may fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cc_engine::{ErrorCode, Session};
use cc_views::Prim;
use serde_json::{Value, json};

fn run(s: &mut Session, name: &str, args: Value) -> Value {
    s.execute(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn fails(s: &mut Session, name: &str, args: Value) -> ErrorCode {
    s.execute(name, args).map(|v| panic!("{name} should fail, gave {v}")).unwrap_err().code
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Value {
    json!([{"kind": "rectangle", "corner": [x0, y0], "opposite": [x1, y1]}])
}

fn numbers(s: &mut Session) -> Vec<String> {
    let list = run(s, "revisions_list", json!({}));
    list["revisions"].as_array().unwrap().iter().map(|r| r["number"].as_str().unwrap().to_string()).collect()
}

#[test]
fn revisions_are_numbered_moved_and_listed_by_the_sheets_of_their_clouds() {
    let mut s = Session::default();
    let plan = run(&mut s, "views_list", json!({"category": "floor_plan"}))[0]["id"].as_u64().unwrap();
    // A cloud in a project with no revision makes the first.
    let cloud = run(&mut s, "revision_cloud_create", json!({"view": plan, "curves": rect(0.0, 0.0, 4.0, 3.0)}));
    assert_eq!(cloud["revision"], "1");
    let r1 = run(&mut s, "revisions_list", json!({}))["revisions"][0]["id"].as_u64().unwrap();
    run(&mut s, "revision_set", json!({"revision": r1, "date": "2026-12-01", "description": "Kitchen moved"}));
    let r2 = run(&mut s, "revision_create", json!({"date": "2026-12-15", "description": "Stair widened"}));
    assert_eq!(r2["number"], "2");
    assert_eq!(numbers(&mut s), ["1", "2"]);
    // Bad dates are refused.
    assert_eq!(fails(&mut s, "revision_create", json!({"date": "15/12/2026"})), ErrorCode::InvalidArguments);

    // The cloud is drawn in its view with scallops and the number.
    let id = cloud["id"].as_u64().unwrap();
    let d = s.drawing(cc_core::ViewId(plan)).unwrap();
    let lines = d.prims.iter().filter(|p| p.element().map(|e| e.0) == Some(id) && matches!(p, Prim::Line { .. }));
    assert!(lines.count() > 40, "scallops of the cloud");
    assert!(d.prims.iter().any(|p| matches!(p, Prim::Text { text, element: Some(e), .. } if e.0 == id && text == "1")));

    // The sheet with the plan lists revision 1 and writes it in its fields.
    let sheet = run(&mut s, "views_list", json!({"category": "sheet"}))[0]["id"].as_u64().unwrap();
    let empty = run(&mut s, "view_create", json!({"kind": "sheet"}))["id"].as_u64().unwrap();
    assert_eq!(run(&mut s, "view_get", json!({"view": empty}))["revisions"], json!([]));
    let got = run(&mut s, "view_get", json!({"view": sheet}));
    assert_eq!(got["revisions"].as_array().unwrap().len(), 1, "{got}");
    assert_eq!(got["revisions"][0]["description"], "Kitchen moved");
    // Revision 2 set by hand becomes the latest.
    run(&mut s, "sheet_set", json!({"sheet": sheet, "revisions": ["2"]}));
    let fields = run(&mut s, "sheet_fields", json!({"sheet": sheet}));
    assert_eq!(fields["fields"]["revision"], "2", "{fields}");
    assert_eq!(fields["fields"]["revision_description"], "Stair widened");
    let list = run(&mut s, "revisions_list", json!({}));
    assert_eq!(list["revisions"][0]["clouds"], 1);
    assert_eq!(list["revisions"][1]["sheets"][0]["id"], sheet);

    // Letters, and a new place in the sequence: the numbers follow.
    run(&mut s, "revision_set", json!({"numbering": "alphabetic"}));
    run(&mut s, "revision_set", json!({"revision": "B", "index": 1}));
    let list = run(&mut s, "revisions_list", json!({}));
    assert_eq!(list["revisions"][0]["description"], "Stair widened");
    assert_eq!(list["revisions"][0]["number"], "A");
    let d = s.drawing(cc_core::ViewId(plan)).unwrap();
    assert!(d.prims.iter().any(|p| matches!(p, Prim::Text { text, element: Some(e), .. } if e.0 == id && text == "B")));

    // The cloud moves to another revision by its number.
    run(&mut s, "element_set", json!({"id": id, "params": {"revision": "A"}}));
    assert_eq!(run(&mut s, "revisions_list", json!({}))["revisions"][0]["clouds"], 1);

    // Saved and read back.
    let text = cc_core::to_ron(s.project()).unwrap();
    let (back, fixes) = cc_core::from_ron_with_repairs(&text).unwrap();
    assert_eq!(fixes, 0);
    assert_eq!(back.revisions, s.project().revisions);
    assert_eq!(back.revision_numbering, s.project().revision_numbering);
}

#[test]
fn issued_revisions_keep_their_clouds_and_deleting_asks_about_them() {
    let mut s = Session::default();
    let plan = run(&mut s, "views_list", json!({"category": "floor_plan"}))[0]["id"].as_u64().unwrap();
    let r1 = run(&mut s, "revision_create", json!({"description": "First"}))["id"].as_u64().unwrap();
    let cloud = run(&mut s, "revision_cloud_create", json!({"view": plan, "curves": rect(0.0, 0.0, 2.0, 2.0)}));
    let id = cloud["id"].as_u64().unwrap();
    run(&mut s, "revision_set", json!({"revision": r1, "issued": true}));
    // Issued: its clouds cannot move, change or go, nor can new ones join it.
    assert_eq!(fails(&mut s, "elements_move", json!({"ids": [id], "delta": [1.0, 0.0]})), ErrorCode::Rejected);
    assert_eq!(fails(&mut s, "elements_delete", json!({"ids": [id]})), ErrorCode::Rejected);
    let again = json!({"view": plan, "curves": rect(5.0, 0.0, 6.0, 1.0), "revision": r1});
    assert_eq!(fails(&mut s, "revision_cloud_create", again), ErrorCode::Rejected);
    // A new cloud without a revision goes to the last open one: a new revision.
    let other = run(&mut s, "revision_cloud_create", json!({"view": plan, "curves": rect(5.0, 0.0, 6.0, 1.0)}));
    assert_eq!(other["revision"], "2");
    // Reopened, it can be changed again.
    run(&mut s, "revision_set", json!({"revision": r1, "issued": false}));
    run(&mut s, "elements_move", json!({"ids": [id], "delta": [1.0, 0.0]}));

    // Deleting a revision with clouds is refused unless they are moved or deleted.
    assert_eq!(fails(&mut s, "revision_delete", json!({"revision": r1})), ErrorCode::Rejected);
    let out = run(&mut s, "revision_delete", json!({"revision": r1, "move_to": "2"}));
    assert_eq!(out["clouds"], 1);
    assert_eq!(numbers(&mut s), ["1"]);
    let list = run(&mut s, "revisions_list", json!({}));
    assert_eq!(list["revisions"][0]["clouds"], 2);
    run(&mut s, "revision_delete", json!({"revision": "1", "delete_clouds": true}));
    assert!(!s.project().elements.contains_key(&cc_core::ElementId(id)));
    // One undo step brings the revision and its clouds back.
    run(&mut s, "undo", json!({}));
    assert_eq!(numbers(&mut s), ["1"]);
    assert!(s.project().elements.contains_key(&cc_core::ElementId(id)));
}

#[test]
fn files_with_broken_revisions_are_repaired() {
    let mut s = Session::default();
    let plan = run(&mut s, "views_list", json!({"category": "floor_plan"}))[0]["id"].as_u64().unwrap();
    run(&mut s, "revision_cloud_create", json!({"view": plan, "curves": rect(0.0, 0.0, 2.0, 2.0)}));
    let mut p = s.project().clone();
    // A bad date, and a cloud pointing at a revision that is gone.
    p.revisions[0].date = "yesterday".into();
    let text = cc_core::to_ron(&p).unwrap();
    let (back, fixes) = cc_core::from_ron_with_repairs(&text).unwrap();
    assert!(fixes >= 2, "{fixes}");
    assert!(back.revisions.is_empty());
    assert!(back.elements.values().all(|e| match &e.kind {
        cc_core::ElementKind::RevisionCloud(r) => r.revision.is_none(),
        _ => true,
    }));
}
