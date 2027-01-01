//! Schedule definitions (see `cc_core::schedule`): the fields a schedule
//! shows, its filters, its sorting and grouping, how each column is written
//! and how the table looks on paper.

use super::edit;
use crate::error::{EngineError, Result};
use crate::refs::{self, Ref};
use crate::registry::{Command, CommandKind};
use crate::session::Session;
use crate::t;
use cc_core::{
    Category, ColumnFormat, ScheduleAppearance, ScheduleDef, ScheduleField, ScheduleFilter, SortLevel, View, ViewId,
    ViewKind,
};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// The schedule view `view` names: its id, category and definition.
fn schedule_of(s: &Session, view: &Ref) -> Result<(ViewId, Category, ScheduleDef)> {
    let p = s.project();
    let id = refs::view(p, view)?;
    match p.view(id).map(|v| &v.kind) {
        Some(ViewKind::Schedule { category, def }) => Ok((id, *category, def.clone())),
        _ => Err(EngineError::invalid("not a schedule view")),
    }
}

/// A field by its name, as the model writes it (`Mark`, `Type`, `Length`…),
/// or a project parameter's name (a built-in field's name wins).
fn field(p: &cc_core::Project, name: &str) -> Result<ScheduleField> {
    serde_json::from_value(Value::String(name.trim().to_string()))
        .ok()
        .or_else(|| p.parameter_named(name).map(|x| ScheduleField::Parameter(x.id)))
        .ok_or_else(|| EngineError::invalid(format!("unknown field `{name}` (see `schedule_get`'s `available`)")))
}

/// `value` (a list of objects with a `field`) with each field given by a
/// project parameter's name written as the model keeps it.
fn parameter_fields_in(p: &cc_core::Project, value: &Value) -> Value {
    let mut value = value.clone();
    for item in value.as_array_mut().into_iter().flatten() {
        if let Some(f) = item.get_mut("field")
            && let Some(name) = f.as_str()
            && serde_json::from_value::<ScheduleField>(Value::String(name.to_string())).is_err()
            && let Some(x) = p.parameter_named(name)
        {
            *f = serde_json::to_value(ScheduleField::Parameter(x.id)).unwrap_or(Value::Null);
        }
    }
    value
}

/// `value` (a list of objects with a `field`) with project parameters'
/// fields written by their names, as `fields` shows them.
fn parameter_names_in(p: &cc_core::Project, mut value: Value) -> Value {
    for item in value.as_array_mut().into_iter().flatten() {
        if let Some(f) = item.get_mut("field")
            && let Ok(field) = serde_json::from_value::<ScheduleField>(f.clone())
        {
            *f = name_of(p, field);
        }
    }
    value
}

/// `value` read as part of a definition, with what it is in the message.
fn part<T: DeserializeOwned>(value: &Value, what: &str) -> Result<T> {
    serde_json::from_value(value.clone()).map_err(|e| EngineError::invalid(format!("{what}: {e}")))
}

/// Filters with each JSON number `value` written as text (`0.008` as
/// `"0.008"`), the way a definition keeps it.
fn numbers_as_text(filters: &Value) -> Value {
    let mut filters = filters.clone();
    if let Some(list) = filters.as_array_mut() {
        for filter in list {
            if let Some(value) = filter.get_mut("value").filter(|v| v.is_number()) {
                *value = Value::String(value.to_string());
            }
        }
    }
    filters
}

/// A field's name: the model's (`Width`), or a project parameter's own.
fn name_of(p: &cc_core::Project, f: ScheduleField) -> Value {
    match f.parameter().and_then(|id| p.parameter(id)) {
        Some(x) => json!(x.name),
        None => serde_json::to_value(f).unwrap_or(Value::Null),
    }
}

/// A definition as the queries show it: every part written out, the older
/// single filter and sort field read as the first of `filters` and `sorting`.
fn def_json(p: &cc_core::Project, category: Category, def: &ScheduleDef) -> Value {
    let fields = def.fields_for(category);
    let named = |v: Value| parameter_names_in(p, v);
    json!({
        "fields": fields.iter().map(|f| name_of(p, *f)).collect::<Vec<_>>(),
        "filters": named(json!(def.all_filters())),
        "sorting": named(json!(def.all_sorting())),
        "itemize": !def.collapse,
        "totals": !def.hide_totals,
        "columns": named(json!(fields.iter().map(|f| def.format_of(*f)).collect::<Vec<_>>())),
        "appearance": def.appearance,
        "bending": def.bending,
    })
}

/// A schedule's definition: the `fields` it shows in order, its `filters`
/// (`field`, `op`, `value`), its `sorting` levels (`field`, `descending`,
/// `header`, `footer`, `blank_line`), whether every element has its own row
/// (`itemize`), whether the totals row shows (`totals`), each column's
/// format (`columns`: `heading`, `align`, `hidden`, `total`) and the table's
/// `appearance` on paper; and the fields `available` to schedules of its
/// category. `schedule_set` changes any of them.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScheduleGet {
    /// Schedule view id or name.
    pub view: Ref,
}

impl Command for ScheduleGet {
    const NAME: &'static str = "schedule_get";
    const KIND: CommandKind = CommandKind::Query;
    fn run(self, s: &mut Session) -> Result<Value> {
        let (id, category, def) = schedule_of(s, &self.view)?;
        let p = s.project();
        let mut out = def_json(p, category, &def);
        out["view"] = json!(id.0);
        out["category"] = json!(category);
        out["available"] = ScheduleField::available_in(p, category).into_iter().map(|f| name_of(p, f)).collect();
        Ok(out)
    }
}

/// Change a schedule's definition; every part is optional and replaces the
/// part it names, the others staying as they are. `fields` are the columns
/// in order. `filters` keep the rows that pass every one: each compares a
/// `field` with a `value` by `op` (`equals`, `not_equals`, `contains`,
/// `not_contains`, `begins_with`, `not_begins_with`, `greater`,
/// `greater_or_equal`, `less`, `less_or_equal`, `has_value`,
/// `has_no_value`); numbers compare as numbers in SI units (lengths and
/// diameters in meters, slopes as rise over run), also when the column
/// writes them otherwise (`Ø 12.5`), texts without case; a `value` may be
/// a JSON number or a text. `sorting` orders the rows by up to four
/// levels, the first outermost; a level with `header`, `footer` or
/// `blank_line` groups the rows alike in it under a heading, over a footer
/// (the group's count and totals) or apart by a blank line. With `itemize`
/// false, the elements alike in every sorting level share one row (with no
/// sorting, those alike in every column shown but `Count` and the totaled
/// ones): values that differ among them read as varying and totaled columns
/// add up (the `Count` field says how many). `columns` formats the columns of the fields
/// named (`heading`, `align`: `Auto`, `Left`, `Center`, `Right`; `hidden`: a
/// hidden field still sorts and filters; `total`: add the column up in
/// footers and totals), `totals` shows or hides the totals row, and
/// `appearance` is how the table is drawn on sheets and exports
/// (`grid_lines`, `outline`, `show_title`, `show_headers`, and the
/// `title_size`, `header_size` and `text_size` in millimeters, and the
/// `font` of its texts, `{"family", "bold", "italic"}`). A bending
/// schedule's `bending` options change by a patch too (`partitions`,
/// `group_by_partition`, `waste_percent`, `row_height`: the height of every
/// row with a sketch in millimeters, 4 to 50, `null` for each row as its
/// sketch needs). One undo step; returns the definition as `schedule_get`
/// does.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct ScheduleSet {
    /// Schedule view id or name.
    pub view: Ref,
    /// The fields shown, in order (names as `schedule_get` lists them in `available`).
    #[serde(default)]
    pub fields: Option<Vec<String>>,
    /// The filters, `[{"field": "Level", "op": "equals", "value": "Térreo"}, {"field": "Diameter", "op":
    /// "greater_or_equal", "value": 0.008}, …]` (at most 8; `[]` for none).
    #[serde(default)]
    pub filters: Option<Value>,
    /// The sorting levels, `[{"field": "Type", "header": true, "footer": true}, …]` (at most 4; `[]` for none).
    #[serde(default)]
    pub sorting: Option<Value>,
    /// One row per element (default true); false gathers the elements alike in every sorting level in one row
    /// (with no sorting, those alike in every column shown but the count and the totaled ones).
    #[serde(default)]
    pub itemize: Option<bool>,
    /// Show the totals row.
    #[serde(default)]
    pub totals: Option<bool>,
    /// Column formats, `[{"field": "Area", "heading": "Net area", "align": "Right", "total": true}, …]`: the fields named take the format given, the others keep theirs (`[]` clears every format).
    #[serde(default)]
    pub columns: Option<Value>,
    /// How the table looks on paper: a patch over `{grid_lines, outline, show_title, show_headers, title_size, header_size, text_size, font}`.
    #[serde(default)]
    pub appearance: Option<Value>,
    /// A bending schedule's options: a patch over `{partitions, group_by_partition, waste_percent, row_height}`
    /// (`row_height`: millimeters, 4 to 50, or `null` for each row as its sketch needs).
    #[serde(default)]
    pub bending: Option<Value>,
}

impl Command for ScheduleSet {
    const NAME: &'static str = "schedule_set";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        let (id, category, mut def) = schedule_of(s, &self.view)?;
        let p = s.project();
        let available = ScheduleField::available_in(p, category);
        let known = |f: ScheduleField| match available.contains(&f) {
            true => Ok(f),
            false => Err(EngineError::invalid(format!("schedules of this category have no `{}` field", name_of(p, f)))),
        };
        if let Some(names) = &self.fields {
            let mut fields = Vec::new();
            for name in names {
                let f = known(field(p, name)?)?;
                if fields.contains(&f) {
                    return Err(EngineError::invalid(format!("the field `{name}` is listed twice")));
                }
                fields.push(f);
            }
            if fields.is_empty() {
                return Err(EngineError::invalid("a schedule shows at least one field"));
            }
            def.fields = fields;
        }
        if let Some(value) = &self.filters {
            let filters: Vec<ScheduleFilter> = part(&numbers_as_text(&parameter_fields_in(p, value)), "filters")?;
            for f in &filters {
                known(f.field)?;
            }
            // The older single filter is one of these now.
            (def.filters, def.filter) = (filters, None);
        }
        if let Some(value) = &self.sorting {
            let sorting: Vec<SortLevel> = part(&parameter_fields_in(p, value), "sorting")?;
            for l in &sorting {
                known(l.field)?;
            }
            (def.sorting, def.sort_by, def.descending) = (sorting, None, false);
        }
        if let Some(itemize) = self.itemize {
            def.collapse = !itemize;
        }
        if let Some(totals) = self.totals {
            def.hide_totals = !totals;
        }
        if let Some(value) = &self.columns {
            let columns: Vec<ColumnFormat> = part(&parameter_fields_in(p, value), "columns")?;
            if columns.is_empty() {
                def.columns.clear();
            }
            for c in columns {
                known(c.field)?;
                def.columns.retain(|x| x.field != c.field);
                // A format that says nothing is not kept.
                if !c.is_plain() {
                    def.columns.push(ColumnFormat { heading: c.heading.map(|h| h.trim().to_string()), ..c });
                }
            }
        }
        if let Some(patch) = &self.appearance {
            let mut value = serde_json::to_value(&def.appearance).unwrap_or(Value::Null);
            super::merge(&mut value, patch);
            let appearance: ScheduleAppearance = part(&value, "appearance")?;
            def.appearance = appearance;
        }
        if let Some(patch) = &self.bending {
            let Some(current) = &def.bending else {
                return Err(EngineError::invalid("not a bending schedule (see `bending_schedule_create`)"));
            };
            const KEYS: [&str; 4] = ["partitions", "group_by_partition", "waste_percent", "row_height"];
            let Some(keys) = patch.as_object() else {
                return Err(EngineError::invalid("bending: expected an object"));
            };
            if let Some(k) = keys.keys().find(|k| !KEYS.contains(&k.as_str())) {
                return Err(EngineError::invalid(format!("bending: unknown field '{k}'")));
            }
            let mut value = serde_json::to_value(current).unwrap_or(Value::Null);
            super::merge(&mut value, patch);
            let options: cc_core::BendingOptions = part(&value, "bending")?;
            def.bending = Some(options);
        }
        if let Some(message) = def.check() {
            return Err(EngineError::invalid(message));
        }
        edit(s, t!("tx-modify-view"), |e| {
            if let Some(ViewKind::Schedule { def: d, .. }) = e.view_mut(id).map(|v| &mut v.kind) {
                *d = def.clone();
            }
            Ok(())
        })?;
        let mut out = def_json(s.project(), category, &def);
        out["view"] = json!(id.0);
        Ok(out)
    }
}

/// Create the ready-made Room Finishing Schedule: a Room schedule with the
/// room number, name and level, then each surface's finish name and measured
/// quantity (floor, wall, ceiling areas and base length), with the finish
/// measurement note. Like any schedule it is placed on sheets, exported and
/// written to CSV; `schedule_set` changes its fields, grouping, sorting,
/// totals and formatting later. Returns the new view.
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct RoomFinishingScheduleCreate {
    /// View name (default: the language's).
    #[serde(default)]
    pub name: Option<String>,
}

impl Command for RoomFinishingScheduleCreate {
    const NAME: &'static str = "room_finishing_schedule_create";
    const KIND: CommandKind = CommandKind::Edit;
    fn run(self, s: &mut Session) -> Result<Value> {
        use ScheduleField as F;
        let fields = vec![
            F::Number,
            F::Name,
            F::Level,
            F::FloorFinishName,
            F::FloorFinishArea,
            F::WallFinishName,
            F::WallFinishArea,
            F::CeilingFinishName,
            F::CeilingFinishArea,
            F::BaseFinishName,
            F::BaseFinishLength,
        ];
        let def = ScheduleDef { fields, ..Default::default() };
        let name =
            self.name.filter(|n| !n.trim().is_empty()).unwrap_or_else(|| t!("default-room-finishing-schedule-name"));
        let id = edit(s, t!("tx-new-view"), |e| {
            let id = ViewId(e.alloc_id());
            Ok(e.add_view(View::new(id, name, 1, ViewKind::Schedule { category: Category::Room, def })))
        })?;
        Ok(super::views::view_out(s, id))
    }
}
