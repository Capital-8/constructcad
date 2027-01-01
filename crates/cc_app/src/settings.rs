//! Building blocks of settings pages: a dialog body with a sidebar of pages
//! beside the page shown (the Preferences window), a page title with what
//! the page holds, groups of setting rows (the setting's name and what it
//! does on the left, its control on the right, a divider between rows),
//! switches, segmented choices, framed combo boxes and buttons, folder
//! fields and the picture cards of the theme.
//!
//! Every control reports its role and label (`Response::widget_info`), so
//! the UI tests find a switch as a checkbox by the setting's name.

use crate::dialog::DIALOG_RADIUS;
use crate::icons::{self, Icon};
use crate::theme::{self, PALETTE, Palette, ThemeChoice};
use egui::{Align, Align2, Color32, CornerRadius, FontId, Layout, Rect, RichText, Sense, Stroke, Ui, UiBuilder};
use egui::{pos2, vec2};
use std::path::Path;

/// Width of the sidebar of pages.
pub const SIDEBAR_WIDTH: f32 = 212.0;
/// Space around a page's content.
const PAGE_PAD_X: f32 = 28.0;
const PAGE_PAD_TOP: f32 = 22.0;
/// Space between a setting's text and its control.
const GAP: f32 = 24.0;
/// Space above and below a setting's text.
const ROW_PAD_Y: f32 = 11.0;
/// Width a control is first given, before its own width is known.
const CONTROL_GUESS: f32 = 160.0;

/// Text sizes follow the font size preference.
fn size(points: f32) -> f32 {
    points * theme::font_scale()
}

/// Which side of a [`sidebar_layout`] is being drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    Sidebar,
    Page,
}

/// A dialog body (of a `Dialog::flush` dialog) as a sidebar of pages under
/// `title` beside the page: `pane` draws the sidebar's items and then the
/// page, both `height` tall. The page is padded; a long page scrolls in a
/// [`page`].
pub fn sidebar_layout(ui: &mut Ui, title: &str, height: f32, mut pane: impl FnMut(&mut Ui, Pane)) {
    let rect = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), height));
    let side = Rect::from_min_max(rect.min, pos2(rect.left() + SIDEBAR_WIDTH, rect.bottom()));
    let radius = CornerRadius { nw: DIALOG_RADIUS, ..CornerRadius::ZERO };
    // The page on the content color, the sidebar a shade darker.
    let page_rect = Rect::from_min_max(pos2(side.right(), rect.top()), rect.max);
    ui.painter().rect_filled(page_rect, CornerRadius { ne: DIALOG_RADIUS, ..CornerRadius::ZERO }, PALETTE.canvas);
    ui.painter().rect_filled(side, radius, PALETTE.surface);
    ui.painter().vline(side.right(), side.y_range(), Stroke::new(1.0, PALETTE.border));
    let font = FontId::new(size(16.0), theme::semibold());
    let heading = ui.painter().layout(title.to_string(), font, PALETTE.text, side.width() - 40.0);
    let single_line = heading.rows.len() <= 1;
    let title_top = if single_line { side.top() + 26.0 - heading.size().y / 2.0 } else { side.top() + 17.0 };
    let title_height = heading.size().y;
    ui.painter().galley(pos2(side.left() + 20.0, title_top), heading, PALETTE.text);

    let items_top = if single_line { side.top() + 52.0 } else { title_top + title_height + 14.0 };
    let items = Rect::from_min_max(pos2(side.left() + 10.0, items_top), side.max - vec2(10.0, 10.0));
    let mut sidebar = ui.new_child(UiBuilder::new().max_rect(items).layout(Layout::top_down(Align::Min)));
    sidebar.spacing_mut().item_spacing.y = 2.0;
    pane(&mut sidebar, Pane::Sidebar);

    let content = Rect::from_min_max(
        pos2(side.right() + PAGE_PAD_X, rect.top() + PAGE_PAD_TOP),
        pos2(rect.right() - PAGE_PAD_X / 2.0, rect.bottom()),
    );
    let mut page = ui.new_child(UiBuilder::new().max_rect(content).layout(Layout::top_down(Align::Min)));
    page.set_clip_rect(content.intersect(ui.clip_rect()));
    page.spacing_mut().item_spacing.y = 0.0;
    pane(&mut page, Pane::Page);
    ui.allocate_rect(rect, Sense::hover());
}

/// An item of the sidebar: its icon and name, the page shown highlighted.
pub fn nav_item(ui: &mut Ui, icon: Icon, label: &str, selected: bool) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), size(13.0) + 21.0), Sense::click());
    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, 6.0, PALETTE.accent_soft);
    } else if r.hovered() {
        painter.rect_filled(rect, 6.0, PALETTE.hover);
    }
    let color = if selected { PALETTE.accent_text } else { PALETTE.text };
    let icon_rect = Rect::from_center_size(pos2(rect.left() + 20.0, rect.center().y), vec2(18.0, 18.0));
    icons::paint(painter, icon_rect, icon, if selected { color } else { PALETTE.text_muted });
    let font = if selected { FontId::new(size(13.0), theme::semibold()) } else { FontId::proportional(size(13.0)) };
    painter.text(pos2(rect.left() + 38.0, rect.center().y), Align2::LEFT_CENTER, label, font, color);
    r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, label));
    r
}

/// The page: its title and what it holds, a divider, and `add` drawing the
/// page's settings in a scroll area (`scroll`: false when `add` scrolls a
/// part of the page itself, under a search field for instance).
pub fn page(
    ui: &mut Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    title: &str,
    description: &str,
    scroll: bool,
    add: impl FnOnce(&mut Ui),
) {
    let width = ui.available_width() - PAGE_PAD_X / 2.0;
    ui.add(egui::Label::new(RichText::new(title).family(theme::semibold()).size(size(19.0)).color(PALETTE.text)));
    ui.add_space(4.0);
    ui.allocate_ui(vec2(width, 0.0), |ui| {
        ui.set_width(width);
        ui.add(egui::Label::new(RichText::new(description).size(size(12.5)).color(PALETTE.text_muted)).wrap());
    });
    ui.add_space(14.0);
    let (line, _) = ui.allocate_exact_size(vec2(width, 1.0), Sense::hover());
    ui.painter().hline(line.x_range(), line.center().y, Stroke::new(1.0, PALETTE.border));
    if !scroll {
        ui.add_space(12.0);
        ui.allocate_ui(vec2(width, ui.available_height()), |ui| {
            ui.set_width(width);
            add(ui);
        });
        return;
    }
    egui::ScrollArea::vertical().id_salt(("settings-page", id)).auto_shrink([false, false]).show(ui, |ui| {
        ui.set_width(width);
        ui.spacing_mut().item_spacing.y = 0.0;
        add(ui);
        ui.add_space(20.0);
    });
}

/// A group heading: small muted capitals with space above.
pub fn group(ui: &mut Ui, title: &str) {
    ui.add_space(22.0);
    let text = RichText::new(title.to_uppercase()).family(theme::semibold()).size(size(11.0)).color(PALETTE.text_faint);
    ui.add(egui::Label::new(text).selectable(false));
    ui.add_space(2.0);
}

/// A thin line across the page, between settings.
pub fn divider(ui: &mut Ui) {
    let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline(line.x_range(), line.center().y, Stroke::new(1.0, PALETTE.border));
}

/// A setting: its name and what it does (wrapped) on the left, `control`
/// on the right (laid out right to left, centered on the text), then a
/// divider.
pub fn setting<R>(ui: &mut Ui, title: &str, description: Option<&str>, control: impl FnOnce(&mut Ui) -> R) -> R {
    let out = setting_row(ui, title, description, control);
    divider(ui);
    out
}

/// A [`setting`] without the divider under it: something more of the
/// setting follows (call [`divider`] after it).
pub fn setting_row<R>(ui: &mut Ui, title: &str, description: Option<&str>, control: impl FnOnce(&mut Ui) -> R) -> R {
    // A setting without a description takes less room.
    let pad = if description.is_some_and(|d| !d.is_empty()) { ROW_PAD_Y } else { 8.0 };
    row(ui, title, description, pad, control)
}

/// A row of a long list (the commands and their keys): a [`setting`] with
/// less space around it.
pub fn list_row<R>(ui: &mut Ui, title: &str, control: impl FnOnce(&mut Ui) -> R) -> R {
    let out = row(ui, title, None, 4.0, control);
    divider(ui);
    out
}

fn row<R>(ui: &mut Ui, title: &str, description: Option<&str>, pad: f32, control: impl FnOnce(&mut Ui) -> R) -> R {
    let id = ui.id().with(("setting", title));
    let full = ui.available_width();
    // The control's width in the last frame leaves the rest to the text.
    let reserved = ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(CONTROL_GUESS).min(full * 0.62);
    let text_width = (full - reserved - GAP).max(60.0);
    let painter = ui.painter();
    let name = painter.layout(title.to_string(), FontId::proportional(size(13.5)), PALETTE.text, text_width);
    let what = description
        .filter(|d| !d.is_empty())
        .map(|d| painter.layout(d.to_string(), FontId::proportional(size(12.0)), PALETTE.text_muted, text_width));
    let text_height = name.size().y + what.as_ref().map_or(0.0, |g| 3.0 + g.size().y);

    let top = ui.cursor().min;
    let band = text_height.max(28.0);
    let control_rect = Rect::from_min_size(pos2(top.x + full - reserved.max(1.0), top.y + pad), vec2(reserved, band));
    let right = Rect::from_min_max(pos2(top.x, control_rect.top()), pos2(top.x + full, control_rect.bottom()));
    let mut child = ui.new_child(UiBuilder::new().max_rect(right).layout(Layout::right_to_left(Align::Center)));
    let out = control(&mut child);
    let used = child.min_rect();
    let width = used.width().ceil();
    if (width - reserved).abs() > 1.0 && width.is_finite() {
        ui.data_mut(|d| d.insert_temp(id, width));
        ui.ctx().request_discard("setting control width");
    }
    let height = band.max(used.height()) + 2.0 * pad;
    let rect = Rect::from_min_size(top, vec2(full, height));
    let text_top = rect.center().y - text_height / 2.0;
    let mut y = text_top;
    let name_height = name.size().y;
    ui.painter().galley(pos2(top.x, y), name, PALETTE.text);
    y += name_height + 3.0;
    if let Some(what) = what {
        ui.painter().galley(pos2(top.x, y), what, PALETTE.text_muted);
    }
    ui.allocate_rect(rect, Sense::hover());
    out
}

/// A text under the settings, in small muted type (what a group does).
pub fn note(ui: &mut Ui, text: &str) {
    ui.add_space(8.0);
    ui.add(egui::Label::new(RichText::new(text).size(size(12.0)).color(PALETTE.text_muted)).wrap());
    ui.add_space(8.0);
}

/// An on/off switch for a setting named `label` (reported as a checkbox).
pub fn switch(ui: &mut Ui, on: &mut bool, label: &str) -> egui::Response {
    let (rect, mut r) = ui.allocate_exact_size(vec2(36.0, 20.0), Sense::click());
    if r.clicked() {
        *on = !*on;
        r.mark_changed();
    }
    let t = ui.ctx().animate_bool_responsive(r.id, *on);
    let enabled = ui.is_enabled();
    let off_fill = if r.hovered() { PALETTE.border_strong } else { PALETTE.pressed };
    let mut fill = lerp_color(off_fill, PALETTE.accent, t);
    if !enabled {
        fill = fill.gamma_multiply(0.5);
    }
    let painter = ui.painter();
    painter.rect_filled(rect, rect.height() / 2.0, fill);
    let knob_x = egui::lerp(rect.left() + 10.0..=rect.right() - 10.0, t);
    let knob = pos2(knob_x, rect.center().y);
    painter.circle_filled(knob + vec2(0.0, 0.5), 8.0, Color32::from_black_alpha(30));
    painter.circle_filled(knob, 8.0, if enabled { Color32::WHITE } else { Color32::from_gray(235) });
    if r.has_focus() {
        painter.rect_stroke(
            rect.expand(2.0),
            rect.height() / 2.0 + 2.0,
            Stroke::new(1.5, PALETTE.accent),
            egui::StrokeKind::Outside,
        );
    }
    let value = *on;
    r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, enabled, value, label));
    r
}

/// A [`setting`] turned on and off by a [`switch`].
pub fn switch_setting(ui: &mut Ui, title: &str, description: Option<&str>, on: &mut bool) -> egui::Response {
    setting(ui, title, description, |ui| switch(ui, on, title))
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()))
}

/// Make the combo boxes, buttons and text fields drawn in `ui` framed and
/// filled like fields, as they stand on the page and not in a table.
pub fn framed(ui: &mut Ui) {
    let field = ui.visuals().extreme_bg_color;
    let w = &mut ui.visuals_mut().widgets;
    w.inactive.bg_stroke = Stroke::new(1.0, PALETTE.border_strong);
    w.inactive.weak_bg_fill = field;
    w.hovered.bg_stroke = Stroke::new(1.0, PALETTE.accent);
    w.hovered.weak_bg_fill = field;
    w.open.bg_stroke = Stroke::new(1.0, PALETTE.accent);
    w.open.weak_bg_fill = field;
}

/// A framed combo box `width` wide choosing among `options`.
pub fn combo<T: PartialEq + Copy>(
    ui: &mut Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    width: f32,
    value: &mut T,
    options: impl IntoIterator<Item = T>,
    label: impl Fn(T) -> String,
) -> bool {
    let before = *value;
    ui.scope(|ui| {
        framed(ui);
        ui.spacing_mut().interact_size.y = 28.0;
        egui::ComboBox::from_id_salt(("settings-combo", id)).width(width).selected_text(label(*value)).show_ui(
            ui,
            |ui| {
                for option in options {
                    ui.selectable_value(value, option, label(option));
                }
            },
        );
    });
    *value != before
}

/// A framed button.
pub fn button(ui: &mut Ui, enabled: bool, text: &str) -> egui::Response {
    ui.scope(|ui| {
        framed(ui);
        let w = &mut ui.visuals_mut().widgets;
        w.hovered.weak_bg_fill = PALETTE.hover;
        w.hovered.bg_stroke = Stroke::new(1.0, PALETTE.border_strong);
        ui.add_enabled(enabled, egui::Button::new(RichText::new(text).size(size(12.5))).min_size(vec2(0.0, 28.0)))
    })
    .inner
}

/// One option of a [`segmented`] control: what it shows, at what size, and
/// its name (its tooltip and accessible label when it shows something else).
pub struct Segment<T> {
    pub value: T,
    pub text: String,
    pub text_size: f32,
    pub name: String,
}

/// Options side by side in one pill, the chosen one raised.
pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: Vec<Segment<T>>) -> bool {
    let before = *value;
    let galleys: Vec<_> = options
        .iter()
        .map(|o| ui.painter().layout_no_wrap(o.text.clone(), FontId::proportional(o.text_size), PALETTE.text))
        .collect();
    let widths: Vec<f32> = galleys.iter().map(|g| (g.size().x + 24.0).max(40.0)).collect();
    let total = widths.iter().sum::<f32>() + 6.0;
    let (rect, _) = ui.allocate_exact_size(vec2(total, 32.0), Sense::hover());
    ui.painter().rect(rect, 7.0, PALETTE.surface, Stroke::new(1.0, PALETTE.border), egui::StrokeKind::Inside);
    let mut x = rect.left() + 3.0;
    for ((option, galley), width) in options.iter().zip(galleys).zip(widths) {
        let cell = Rect::from_min_size(pos2(x, rect.top() + 3.0), vec2(width, rect.height() - 6.0));
        x += width;
        let r = ui.interact(cell, ui.id().with(("segment", &option.name)), Sense::click());
        let selected = *value == option.value;
        if r.clicked() {
            *value = option.value;
        }
        let painter = ui.painter();
        if selected {
            painter.rect_filled(cell.translate(vec2(0.0, 1.0)), 5.0, Color32::from_black_alpha(18));
            painter.rect_filled(cell, 5.0, if PALETTE.dark { PALETTE.pressed } else { Color32::WHITE });
        } else if r.hovered() {
            painter.rect_filled(cell, 5.0, PALETTE.hover);
        }
        let color = if selected { PALETTE.accent_text } else { PALETTE.text_muted };
        painter.galley(cell.center() - galley.size() / 2.0, galley, color);
        let name = option.name.clone();
        let r = if option.text != option.name { r.on_hover_text(&name) } else { r };
        r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, &name));
    }
    *value != before
}

/// The theme as three picture cards (light, dark, the system's), each a
/// small window drawn in that theme's colors, the chosen one outlined.
pub fn theme_cards(ui: &mut Ui, value: &mut ThemeChoice) {
    let order = [ThemeChoice::Light, ThemeChoice::Dark, ThemeChoice::System];
    let gap = 16.0;
    let width = ((ui.available_width() - 2.0 * gap) / 3.0).floor();
    let height = (width * 0.56).round();
    let label_height = size(13.0) + 12.0;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height + label_height + 4.0), Sense::hover());
    for (i, choice) in order.into_iter().enumerate() {
        let card =
            Rect::from_min_size(pos2(rect.left() + i as f32 * (width + gap), rect.top() + 2.0), vec2(width, height));
        let hit = Rect::from_min_max(card.min, pos2(card.right(), card.bottom() + label_height));
        let r = ui.interact(hit, ui.id().with(("theme-card", choice.code())), Sense::click());
        if r.clicked() {
            *value = choice;
        }
        let selected = *value == choice;
        let painter = ui.painter();
        match choice {
            ThemeChoice::Light => mini_window(painter, card, &theme::LIGHT),
            ThemeChoice::Dark => mini_window(painter, card, &theme::DARK),
            ThemeChoice::System => {
                mini_window(painter, card, &theme::LIGHT);
                let right = Rect::from_min_max(pos2(card.center().x, card.top()), card.max);
                mini_window(&painter.with_clip_rect(right.intersect(painter.clip_rect())), card, &theme::DARK);
            }
        }
        let outline = if selected {
            Stroke::new(2.0, PALETTE.accent)
        } else if r.hovered() {
            Stroke::new(1.0, PALETTE.border_strong)
        } else {
            Stroke::new(1.0, PALETTE.border)
        };
        painter.rect_stroke(card.expand(if selected { 2.0 } else { 0.0 }), 9.0, outline, egui::StrokeKind::Outside);
        if selected {
            let center = card.right_bottom() - vec2(16.0, 16.0);
            painter.circle_filled(center, 10.0, PALETTE.accent);
            let tick = Stroke::new(2.0, Color32::WHITE);
            painter.line_segment([center + vec2(-4.5, 0.0), center + vec2(-1.2, 3.3)], tick);
            painter.line_segment([center + vec2(-1.2, 3.3), center + vec2(4.8, -3.2)], tick);
        }
        let font = if selected { FontId::new(size(13.0), theme::semibold()) } else { FontId::proportional(size(13.0)) };
        let label = choice.label();
        painter.text(pos2(card.left() + 2.0, card.bottom() + 10.0), Align2::LEFT_TOP, &label, font, PALETTE.text);
        r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, selected, &label));
    }
}

/// A small window in `p`'s colors: a title strip, a sidebar and lines of text.
fn mini_window(painter: &egui::Painter, rect: Rect, p: &Palette) {
    painter.rect_filled(rect, 8.0, p.app_bg);
    let window = rect.shrink2(vec2(rect.width() * 0.07, rect.height() * 0.1));
    painter.rect_filled(window, 5.0, p.canvas);
    let side = Rect::from_min_max(window.min, pos2(window.left() + window.width() * 0.3, window.bottom()));
    painter.rect_filled(side, CornerRadius { nw: 5, sw: 5, ..CornerRadius::ZERO }, p.panel);
    painter.vline(side.right(), side.y_range(), Stroke::new(1.0, p.border));
    for (k, color) in [p.text_faint, p.border_strong, p.border_strong].into_iter().enumerate() {
        painter.circle_filled(pos2(window.left() + 8.0 + k as f32 * 6.0, window.top() + 8.0), 2.0, color);
    }
    let bar = |painter: &egui::Painter, x: f32, y: f32, w: f32, color: Color32| {
        painter.rect_filled(Rect::from_min_size(pos2(x, y), vec2(w, 3.0)), 1.5, color);
    };
    let step = (window.height() - 22.0) / 6.0;
    for k in 0..5 {
        let y = window.top() + 20.0 + k as f32 * step;
        let w = side.width() - 14.0 - if k % 2 == 1 { 8.0 } else { 0.0 };
        bar(painter, side.left() + 7.0, y, w.max(4.0), if k == 1 { p.accent } else { p.border_strong });
    }
    let main = Rect::from_min_max(pos2(side.right() + 10.0, window.top() + 12.0), window.max - vec2(10.0, 8.0));
    painter.circle_filled(pos2(main.left() + 4.0, main.top() + 4.0), 4.0, p.border_strong);
    bar(painter, main.left() + 12.0, main.top() + 2.5, main.width() * 0.35, p.text_faint);
    for k in 0..4 {
        let y = main.top() + 16.0 + k as f32 * step;
        if y + 3.0 > main.bottom() {
            break;
        }
        let w = main.width() * [0.9, 0.75, 0.82, 0.6][k];
        bar(painter, main.left(), y, w, p.border);
    }
}

/// A folder as a field-like box: its icon and path (shortened to fit,
/// whole on hover), or `empty`; a folder that is gone is marked `missing`.
pub fn path_box(ui: &mut Ui, path: Option<&Path>, empty: &str, missing_text: &str) {
    let width = ui.available_width();
    let (rect, r) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
    let missing = path.is_some_and(|p| !p.is_dir());
    let painter = ui.painter();
    painter.rect(
        rect,
        theme::RADIUS as f32,
        PALETTE.surface,
        Stroke::new(1.0, PALETTE.border),
        egui::StrokeKind::Inside,
    );
    let icon = Rect::from_center_size(pos2(rect.left() + 16.0, rect.center().y), vec2(16.0, 16.0));
    let tone = if missing {
        PALETTE.warning
    } else if path.is_some() {
        PALETTE.text_muted
    } else {
        PALETTE.text_faint
    };
    icons::paint(painter, icon, Icon::Open, tone);
    let mut right = rect.right() - 10.0;
    if missing {
        let font = FontId::new(size(11.5), theme::semibold());
        let badge = painter.layout_no_wrap(missing_text.to_string(), font, PALETTE.warning);
        let at = pos2(right - badge.size().x, rect.center().y - badge.size().y / 2.0);
        right = at.x - 10.0;
        painter.galley(at, badge, PALETTE.warning);
    }
    let room = (right - rect.left() - 32.0).max(20.0);
    let (text, color) = match path {
        Some(p) => (p.display().to_string(), if missing { PALETTE.warning } else { PALETTE.text }),
        None => (empty.to_string(), PALETTE.text_faint),
    };
    let font = FontId::proportional(size(12.5));
    let shown = fit_middle(ui, &text, &font, room);
    painter.text(pos2(rect.left() + 32.0, rect.center().y), Align2::LEFT_CENTER, shown, font, color);
    if path.is_some() {
        r.on_hover_text(text);
    }
}

/// `text` shortened in the middle (with an ellipsis) to fit `room` points in `font`.
fn fit_middle(ui: &Ui, text: &str, font: &FontId, room: f32) -> String {
    let fits = |s: &str| ui.painter().layout_no_wrap(s.to_string(), font.clone(), Color32::WHITE).size().x <= room;
    if fits(text) {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    // Shorter and shorter until it fits: keep more of the end (the folder's own name).
    let mut keep = chars.len().saturating_sub(1);
    while keep > 4 {
        let tail = keep * 3 / 5;
        let head = keep - tail;
        let shortened: String =
            chars[..head].iter().chain(['…'].iter()).chain(chars[chars.len() - tail..].iter()).collect();
        if fits(&shortened) {
            return shortened;
        }
        keep -= (keep / 12).max(1);
    }
    format!("…{}", chars.iter().rev().take(4).collect::<Vec<_>>().into_iter().rev().collect::<String>())
}

// --- Forms: dialogs that ask for a few values ---

/// A form field: its name above `add` (an input as wide as the form, see
/// [`text_edit`]), and what it is for under it.
pub fn field<R>(ui: &mut Ui, label: &str, hint: Option<&str>, add: impl FnOnce(&mut Ui) -> R) -> R {
    let name = RichText::new(label).family(theme::semibold()).size(size(12.5)).color(PALETTE.text);
    ui.add(egui::Label::new(name).selectable(false));
    ui.add_space(2.0);
    let out = ui
        .scope(|ui| {
            framed(ui);
            add(ui)
        })
        .inner;
    if let Some(hint) = hint.filter(|h| !h.is_empty()) {
        ui.add(egui::Label::new(RichText::new(hint).size(size(11.5)).color(PALETTE.text_muted)).wrap());
    }
    ui.add_space(8.0);
    out
}

/// A one-line text input of a form, `width` wide (`f32::INFINITY`: the whole row).
pub fn text_edit(text: &mut String, width: f32) -> egui::TextEdit<'_> {
    egui::TextEdit::singleline(text).margin(egui::Margin::symmetric(8, 6)).desired_width(width)
}

/// Two columns of fields side by side, `gap` apart; `column` draws column 0 then 1.
pub fn columns(ui: &mut Ui, gap: f32, column: impl FnMut(&mut Ui, usize)) {
    columns_n(ui, 2, gap, column);
}

/// `n` columns of fields side by side, `gap` apart; `column` draws each in turn.
pub fn columns_n(ui: &mut Ui, n: usize, gap: f32, mut column: impl FnMut(&mut Ui, usize)) {
    let n = n.max(1);
    let width = ((ui.available_width() - gap * (n - 1) as f32) / n as f32).floor();
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for i in 0..n {
            ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing.x = 8.0;
                column(ui, i);
            });
        }
    });
}

/// The file a dialog works on: its icon and name in a box across the form.
pub fn file_box(ui: &mut Ui, icon: Icon, name: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
    let painter = ui.painter();
    painter.rect(rect, 6.0, PALETTE.surface, Stroke::new(1.0, PALETTE.border), egui::StrokeKind::Inside);
    let badge = Rect::from_center_size(pos2(rect.left() + 22.0, rect.center().y), vec2(26.0, 26.0));
    painter.rect_filled(badge, 5.0, PALETTE.accent_soft);
    icons::paint(painter, badge.shrink(5.0), icon, PALETTE.accent_text);
    let font = FontId::new(size(13.0), theme::semibold());
    let shown = fit_middle(ui, name, &font, rect.width() - 56.0);
    painter.text(pos2(rect.left() + 44.0, rect.center().y), Align2::LEFT_CENTER, shown, font, PALETTE.text);
    ui.add_space(4.0);
}

/// A framed combo box choosing among `items` (value and name).
pub fn combo_items<T: PartialEq + Copy>(
    ui: &mut Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    width: f32,
    value: &mut T,
    items: &[(T, String)],
) -> bool {
    let name = |v: T| items.iter().find(|(x, _)| *x == v).map(|(_, n)| n.clone()).unwrap_or_default();
    combo(ui, id, width, value, items.iter().map(|(v, _)| *v), name)
}

/// A framed number field.
pub fn drag(ui: &mut Ui, value: egui::DragValue<'_>) -> egui::Response {
    ui.scope(|ui| {
        framed(ui);
        ui.spacing_mut().interact_size = vec2(80.0, 28.0);
        ui.add(value)
    })
    .inner
}

/// A framed number field as wide as the form's column (in a [`field`]).
pub fn drag_wide(ui: &mut Ui, value: egui::DragValue<'_>) -> egui::Response {
    ui.scope(|ui| {
        framed(ui);
        ui.add_sized(vec2(ui.available_width(), 28.0), value)
    })
    .inner
}

/// A setting that only shows a value (a result), in the value's weight.
pub fn value_row(ui: &mut Ui, title: &str, value: &str) {
    setting(ui, title, None, |ui| {
        ui.label(RichText::new(value).family(theme::semibold()).size(size(13.0)).color(PALETTE.text));
    });
}

/// A message across the form in a tinted box: `color` is its tone
/// (`PALETTE.warning`, `danger`, `success`, or `text_muted` for a note).
pub fn callout(ui: &mut Ui, color: Color32, text: &str) {
    let fill = color.gamma_multiply(0.1);
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, color.gamma_multiply(0.35)))
        .corner_radius(6)
        .inner_margin(egui::Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(egui::Label::new(RichText::new(text).size(size(12.5)).color(color)).wrap());
        });
}

// --- Lists: cards of rows across the dialog ---

/// Tabs as a row of names over a line, the current one underlined in the accent.
pub fn tabs<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, items: &[(T, String)]) {
    let top = ui.cursor().min;
    let full = ui.available_width();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (item, label) in items {
            let selected = *value == *item;
            let font =
                if selected { FontId::new(size(13.5), theme::semibold()) } else { FontId::proportional(size(13.5)) };
            let galley = ui.painter().layout_no_wrap(label.clone(), font, PALETTE.text);
            let (rect, r) = ui.allocate_exact_size(vec2(galley.size().x + 24.0, 36.0), Sense::click());
            if r.clicked() {
                *value = *item;
            }
            let color = if selected {
                PALETTE.accent_text
            } else if r.hovered() {
                PALETTE.text
            } else {
                PALETTE.text_muted
            };
            ui.painter().galley(rect.center() - galley.size() / 2.0, galley, color);
            if selected {
                let bar = Rect::from_min_max(
                    pos2(rect.left() + 6.0, rect.bottom() - 2.5),
                    pos2(rect.right() - 6.0, rect.bottom()),
                );
                ui.painter().rect_filled(bar, 1.0, PALETTE.accent);
            }
            r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, label));
        }
    });
    let y = top.y + 36.0;
    ui.painter().hline(top.x..=top.x + full, y, Stroke::new(1.0, PALETTE.border));
    ui.add_space(14.0);
}

/// A section title over a list, with a count and room on the right for
/// its buttons (`actions`, laid out right to left).
pub fn list_title(ui: &mut Ui, title: &str, count: Option<usize>, actions: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        let text =
            RichText::new(title.to_uppercase()).family(theme::semibold()).size(size(11.0)).color(PALETTE.text_faint);
        ui.add(egui::Label::new(text).selectable(false));
        if let Some(n) = count {
            badge(ui, &n.to_string(), PALETTE.text_muted);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            actions(ui);
        });
    });
    ui.add_space(6.0);
}

/// A small rounded label in `color` on a tint of it.
pub fn badge(ui: &mut Ui, text: &str, color: Color32) -> egui::Response {
    let font = FontId::new(size(11.0), theme::semibold());
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, color);
    let (rect, r) = ui.allocate_exact_size(galley.size() + vec2(14.0, 6.0), Sense::hover());
    ui.painter().rect_filled(rect, rect.height() / 2.0, color.gamma_multiply(0.14));
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, color);
    r
}

/// A bordered card holding the rows of a list ([`card_row`]).
pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(PALETTE.canvas)
        .stroke(Stroke::new(1.0, PALETTE.border))
        .corner_radius(8)
        .inner_margin(egui::Margin::same(1))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            add(ui)
        })
        .inner
}

/// The column names of a card: each name and the x where its cell starts
/// (from the left of the row content, as the rows lay out their cells).
pub fn card_header(ui: &mut Ui, columns: &[(f32, String)]) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius { nw: 7, ne: 7, ..CornerRadius::ZERO }, PALETTE.surface);
    let font = FontId::new(size(11.0), theme::semibold());
    for (x, name) in columns {
        let at = pos2(rect.left() + ROW_PAD_X + x, rect.center().y);
        painter.text(at, Align2::LEFT_CENTER, name.to_uppercase(), font.clone(), PALETTE.text_faint);
    }
    painter.hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, PALETTE.border));
}

/// Space at the left and right of the rows of a card.
pub const ROW_PAD_X: f32 = 12.0;
/// Space between the cells of a card row.
pub const CELL_GAP: f32 = 10.0;

/// A row of a card, `height` tall: highlighted when `selected`, tinted
/// when hovered; `add` lays the cells out left to right (centered). The
/// response is the row background (a click on it), and a divider follows
/// unless it is the `last`.
pub fn card_row<R>(
    ui: &mut Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    height: f32,
    selected: bool,
    last: bool,
    add: impl FnOnce(&mut Ui) -> R,
) -> (R, egui::Response) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let r = ui.interact(rect, ui.id().with(("card-row", id)), Sense::click());
    let fill = if selected {
        Some(PALETTE.accent_soft)
    } else if ui.rect_contains_pointer(rect) {
        Some(PALETTE.hover.gamma_multiply(0.6))
    } else {
        None
    };
    if let Some(fill) = fill {
        ui.painter().rect_filled(rect, 0.0, fill);
    }
    if selected {
        let bar = Rect::from_min_size(rect.left_top(), vec2(3.0, rect.height()));
        ui.painter().rect_filled(bar, 0.0, PALETTE.accent);
    }
    let inner = rect.shrink2(vec2(ROW_PAD_X, 0.0));
    let mut child = ui.new_child(UiBuilder::new().max_rect(inner).layout(Layout::left_to_right(Align::Center)));
    child.spacing_mut().item_spacing.x = CELL_GAP;
    let out = add(&mut child);
    if !last {
        ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, PALETTE.border));
    }
    (out, r)
}

/// A cell of a card row, `width` wide (its content left to right, centered).
pub fn cell<R>(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let height = ui.available_height();
    ui.allocate_ui_with_layout(vec2(width, height), Layout::left_to_right(Align::Center), |ui| {
        ui.set_width(width);
        ui.set_height(height);
        add(ui)
    })
    .inner
}

/// A message in the middle of an empty list.
pub fn empty_state(ui: &mut Ui, icon: Icon, text: &str) {
    ui.add_space(18.0);
    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 20.0, PALETTE.surface);
        icons::paint(ui.painter(), rect.shrink(10.0), icon, PALETTE.text_faint);
        ui.add_space(6.0);
        ui.label(RichText::new(text).size(size(12.5)).color(PALETTE.text_muted));
    });
    ui.add_space(18.0);
}

/// A small square button with `icon` (and `label` as its tooltip and
/// accessible name); `danger` tints it red on hover.
pub fn icon_button(ui: &mut Ui, icon: Icon, label: &str, enabled: bool, danger: bool) -> egui::Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, r) = ui.allocate_exact_size(vec2(28.0, 28.0), sense);
    let hovered = enabled && r.hovered();
    if hovered {
        let fill = if danger { PALETTE.danger.gamma_multiply(0.12) } else { PALETTE.hover };
        ui.painter().rect_filled(rect, 6.0, fill);
    }
    let color = match (enabled, hovered, danger) {
        (false, _, _) => PALETTE.text_faint.gamma_multiply(0.6),
        (_, true, true) => PALETTE.danger,
        (_, true, false) => PALETTE.text,
        _ => PALETTE.text_muted,
    };
    icons::paint(ui.painter(), rect.shrink(6.0), icon, color);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
    if enabled { r.on_hover_text(label) } else { r.on_disabled_hover_text(label) }
}

/// A line as it prints: `weight_mm` thick, in `color`, dashed by `dashes_mm`
/// (dash, gap, …), across a strip of white paper.
pub fn line_sample(ui: &mut Ui, size: egui::Vec2, weight_mm: f64, color: Color32, dashes_mm: &[f64]) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(size, Sense::hover());
    paint_line_sample(ui.painter(), rect, weight_mm, color, dashes_mm);
    r
}

/// [`line_sample`] painted in `rect`.
pub fn paint_line_sample(painter: &egui::Painter, rect: Rect, weight_mm: f64, color: Color32, dashes_mm: &[f64]) {
    painter.rect(rect, 5.0, PALETTE.paper, Stroke::new(1.0, PALETTE.border), egui::StrokeKind::Inside);
    // Five points per paper millimeter; the weight a little bolder so thin lines read.
    const SCALE: f32 = 5.0;
    let width = (weight_mm as f32 * SCALE * 1.6).clamp(0.8, 7.0);
    let stroke = Stroke::new(width, color);
    let (x0, x1, y) = (rect.left() + 12.0, rect.right() - 12.0, rect.center().y);
    let dashes: Vec<f32> = dashes_mm.iter().map(|d| (*d as f32 * SCALE).max(width.min(2.0))).collect();
    if dashes.is_empty() {
        painter.line_segment([pos2(x0, y), pos2(x1, y)], stroke);
        return;
    }
    let (mut x, mut i) = (x0, 0usize);
    // Bounded: a strip holds a few hundred pieces at most.
    for _ in 0..1000 {
        if x >= x1 {
            break;
        }
        let len = dashes.get(i % dashes.len()).copied().unwrap_or(1.0).max(0.5);
        let end = (x + len).min(x1);
        if i % 2 == 0 {
            painter.line_segment([pos2(x, y), pos2(end, y)], stroke);
        }
        x = end;
        i += 1;
    }
}
