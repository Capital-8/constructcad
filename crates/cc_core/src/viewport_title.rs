//! How the titles of viewports on sheets look (issue #768): the texts, with
//! `{fields}` filled in from the view and its sheet, their paper sizes, the
//! alignment and the line under the name. The project has one style
//! ([`crate::Project::viewport_title`]) and a viewport may have its own
//! ([`crate::Viewport::title_style`]).

use serde::{Deserialize, Serialize};

/// The smallest and the largest text of a title, paper millimeters.
pub const MIN_TITLE_TEXT: f64 = 0.5;
pub const MAX_TITLE_TEXT: f64 = 50.0;
/// The widest pen of the title's line, paper millimeters.
pub const MAX_TITLE_PEN: f64 = 5.0;
/// Most characters of each text of a title.
pub const MAX_TITLE_CHARS: usize = 200;

/// Where a title's texts stand along its line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TitleAlign {
    #[default]
    Left,
    Center,
    Right,
}

/// The look of a viewport's title: the name over a line and the scale under it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ViewportTitle {
    /// The text over the line: `{view_name}`, `{scale}` and the fields of title blocks.
    pub name: String,
    /// Height of the text over the line, paper millimeters.
    pub name_size: f64,
    /// The text under the line (3D views, which have no scale, go without this row).
    pub scale: String,
    /// Height of the texts under the line, paper millimeters.
    pub scale_size: f64,
    /// A text at the left end under the line; with one, `scale` goes to the
    /// right end (`SCALE ({paper})` … `1:75`).
    pub label: String,
    /// Where the texts stand along the line.
    pub align: TitleAlign,
    /// Pen of the line, paper millimeters (`None`: the pen of cut lines).
    pub line_weight: Option<f64>,
    /// Length of the line, paper millimeters, in viewports that do not set
    /// theirs (`None`: the drawing's half width, at most 60).
    pub line_length: Option<f64>,
    /// A detail component drawn instead of the texts and the line, with the
    /// same fields in its texts. Its origin goes where the line is, at the
    /// end (or the middle) `align` names.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component: Option<crate::ElementTypeId>,
}

impl Default for ViewportTitle {
    fn default() -> Self {
        ViewportTitle {
            name: "{view_name}".into(),
            name_size: 3.0,
            scale: "{scale}".into(),
            scale_size: 2.2,
            label: String::new(),
            align: TitleAlign::Left,
            line_weight: None,
            line_length: None,
            component: None,
        }
    }
}

impl ViewportTitle {
    /// Whether nothing differs from the defaults (files leave it out).
    pub fn is_default(&self) -> bool {
        *self == ViewportTitle::default()
    }

    /// Why the values cannot be kept (`None`: they can), as a message.
    pub fn check(&self) -> Option<String> {
        if [&self.name, &self.scale, &self.label].iter().any(|t| t.chars().count() > MAX_TITLE_CHARS) {
            return Some(format!("a title's texts have at most {MAX_TITLE_CHARS} characters"));
        }
        if [self.name_size, self.scale_size].iter().any(|s| !(MIN_TITLE_TEXT..=MAX_TITLE_TEXT).contains(s)) {
            return Some(format!("name_size and scale_size must be between {MIN_TITLE_TEXT} and {MAX_TITLE_TEXT} mm"));
        }
        if self.line_weight.is_some_and(|w| !(w > 0.0 && w <= MAX_TITLE_PEN)) {
            return Some(format!("line_weight must be more than 0 and at most {MAX_TITLE_PEN} mm"));
        }
        if self.line_length.is_some_and(|l| !(crate::MIN_TITLE_LINE..=crate::MAX_TITLE_LINE).contains(&l)) {
            return Some(format!(
                "line_length must be between {} and {} mm",
                crate::MIN_TITLE_LINE,
                crate::MAX_TITLE_LINE
            ));
        }
        None
    }

    /// Puts each value that cannot be kept back to its default; how many were.
    pub fn repair(&mut self) -> usize {
        let base = ViewportTitle::default();
        let mut repairs = 0;
        for (text, default) in
            [(&mut self.name, base.name), (&mut self.scale, base.scale), (&mut self.label, base.label)]
        {
            if text.chars().count() > MAX_TITLE_CHARS {
                *text = default;
                repairs += 1;
            }
        }
        for (size, default) in [(&mut self.name_size, base.name_size), (&mut self.scale_size, base.scale_size)] {
            if !(MIN_TITLE_TEXT..=MAX_TITLE_TEXT).contains(size) {
                *size = default;
                repairs += 1;
            }
        }
        if self.line_weight.is_some_and(|w| !(w > 0.0 && w <= MAX_TITLE_PEN)) {
            self.line_weight = None;
            repairs += 1;
        }
        if self.line_length.is_some_and(|l| !(crate::MIN_TITLE_LINE..=crate::MAX_TITLE_LINE).contains(&l)) {
            self.line_length = None;
            repairs += 1;
        }
        repairs
    }
}

impl crate::Project {
    /// Whether a title is drawn as something that is not a detail component
    /// (a type that is gone, or of another kind).
    fn title_is_stale(&self, title: &ViewportTitle) -> bool {
        title.component.is_some_and(|c| !crate::tag::is_detail_component(self.element_type(c)))
    }

    /// Whether the project's title is stale, and the sheets with a viewport
    /// whose own one is (see [`ViewportTitle::component`]).
    pub(crate) fn stale_titles(&self) -> (bool, Vec<crate::ViewId>) {
        let stale = |vp: &crate::Viewport| vp.title_style.as_ref().is_some_and(|t| self.title_is_stale(t));
        let sheets = self
            .views
            .values()
            .filter(|v| matches!(&v.kind, crate::ViewKind::Sheet { viewports, .. } if viewports.iter().any(stale)));
        (self.title_is_stale(&self.viewport_title), sheets.map(|v| v.id).collect())
    }

    /// The types `view`'s titles may no longer be drawn as, given back
    /// their texts; returns how many there were.
    pub(crate) fn reset_stale_titles(
        view: &mut crate::View,
        is_detail: &dyn Fn(crate::ElementTypeId) -> bool,
    ) -> usize {
        let crate::ViewKind::Sheet { viewports, .. } = &mut view.kind else { return 0 };
        let mut n = 0;
        for title in viewports.iter_mut().filter_map(|vp| vp.title_style.as_mut()) {
            if title.component.is_some_and(|c| !is_detail(c)) {
                title.component = None;
                n += 1;
            }
        }
        n
    }

    /// Titles drawn as a component that is gone are texts again; returns
    /// how many.
    pub(crate) fn repair_titles(&mut self) -> usize {
        let (own, _) = self.stale_titles();
        if own {
            self.viewport_title.component = None;
        }
        let types = &self.types;
        let is_detail = |c: crate::ElementTypeId| crate::tag::is_detail_component(types.get(&c));
        usize::from(own) + self.views.values_mut().map(|v| Self::reset_stale_titles(v, &is_detail)).sum::<usize>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bad_values_are_named_and_repaired() {
        let mut t = ViewportTitle {
            name: "x".repeat(MAX_TITLE_CHARS + 1),
            name_size: f64::NAN,
            scale_size: 1e9,
            line_weight: Some(-1.0),
            line_length: Some(f64::INFINITY),
            label: "SCALE".into(),
            ..Default::default()
        };
        assert!(t.check().is_some());
        assert_eq!(t.repair(), 5);
        assert_eq!(t, ViewportTitle { label: "SCALE".into(), ..Default::default() });
        assert!(t.check().is_none() && t.repair() == 0);
    }

    #[test]
    fn missing_fields_take_the_defaults() {
        let t: ViewportTitle = ron::from_str("(name_size: 5.0)").unwrap();
        assert_eq!(t, ViewportTitle { name_size: 5.0, ..Default::default() });
    }
}
