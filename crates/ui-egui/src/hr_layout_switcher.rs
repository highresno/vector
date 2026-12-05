//! fork: Photo's layout switcher at the right of the title bar (UPSTREAM.md › Title bar like Photo),
//! copied from Photo's `panels/hr_layout_switcher.rs` onto Vector's workspaces. A compact 26 pt
//! control (layout icon, name, chevron, a dot when the panels moved since the layout was saved),
//! and a menu with a small picture of each layout, which panels it holds, a check on the active
//! one, an "Edited" mark, and the layout actions (save changes, revert, save as new, rename,
//! delete).

use craft::behavior::Axis;
use craft::behavior::dock::{DockEdge, Layout, Node, SplitSize};
use egui::{Align2, CornerRadius, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use serde_json::json;

use crate::VectorcraftApp;
use crate::hr_look::{Tokens, medium, semibold};
use crate::panel_docking::CANVAS;
use crate::workspaces as ws;

/// Height of the control: the options bar's standard control height.
const H: f32 = 26.0;
/// The control's narrowest and widest width.
const MIN_W: f32 = 84.0;
const MAX_W: f32 = 180.0;
const MENU_W: f32 = 300.0;
const THUMB: egui::Vec2 = vec2(52.0, 32.0);
/// The window size a thumbnail stands for (fixed panel widths are drawn to this scale).
const WINDOW: egui::Vec2 = vec2(1600.0, 940.0);

/// What the menu picked.
enum Pick {
    Switch(String),
    Update,
    Revert,
    New,
    Manage,
}

struct Entry {
    id: String,
    name: String,
    detail: String,
    layout: Layout<String>,
}

/// A panel's name, from the panel tables.
fn label(id: &str) -> Option<&'static str> {
    crate::state::ICON_PANELS.iter().find(|(p, ..)| *p == id).map(|(_, l, _)| *l).or_else(|| crate::state::DockTab::from_id(id).map(|t| t.info().1))
}

fn entries(app: &VectorcraftApp) -> Vec<Entry> {
    let set = &app.ui.workspaces.set;
    let default = set.builtin.iter().filter(|w| ws::hr_listed(&w.id, ws::ESSENTIALS_ID));
    default
        .map(|w| (w, true))
        .chain(set.saved.iter().map(|w| (w, false)))
        .map(|(w, builtin)| {
            let layout = w.layout.layout().clone();
            Entry { id: w.id.clone(), name: if builtin { ws::hr_name(&w.id, &w.name) } else { w.name.clone() }, detail: describe(&layout), layout }
        })
        .collect()
}

/// "Layers, Color, Properties +2 · 1 floating".
fn describe(layout: &Layout<String>) -> String {
    let names: Vec<&str> = layout.panels().into_iter().filter(|p| p.as_str() != CANVAS).filter_map(|p| label(p)).collect();
    let mut s = if names.is_empty() { "Canvas only".to_string() } else { names.iter().take(3).copied().collect::<Vec<_>>().join(", ") };
    if names.len() > 3 {
        s.push_str(&format!(" +{}", names.len() - 3));
    }
    if !layout.floating.is_empty() {
        s.push_str(&format!(" · {} floating", layout.floating.len()));
    }
    s
}

/// Whether the panels have moved since the current layout was saved.
fn edited(app: &VectorcraftApp) -> bool {
    app.ui.workspaces.set.current().is_some_and(|w| w.layout.layout() != app.ui.dock_workspace.layout())
}

/// The switcher. Draws nothing when the bar has less than [`MIN_W`] left.
pub(crate) fn switcher(app: &mut VectorcraftApp, ui: &mut Ui) {
    let room = ui.available_width();
    if room < MIN_W {
        return;
    }
    let t = Tokens::get(ui.ctx());
    let current = app.ui.workspaces.set.current.clone();
    let builtin = ws::is_builtin(&app.ui, &current);
    let name = app.ui.workspaces.set.current().map_or_else(|| "Default".to_string(), |w| ws::hr_name(&w.id, &w.name));
    let is_edited = edited(app);

    // Width: padding, icon, gap, name, gap, chevron, padding.
    let font = medium(12.5);
    let fixed = 8.0 + 16.0 + 6.0 + 6.0 + 10.0 + 8.0 + if is_edited { 10.0 } else { 0.0 };
    let max_w = room.min(MAX_W);
    let mut job = egui::text::LayoutJob::simple_singleline(name.clone(), font, t.text);
    job.wrap = egui::text::TextWrapping::truncate_at_width((max_w - fixed).max(10.0));
    let galley = ui.painter().layout_job(job);
    let w = (fixed + galley.size().x).clamp(MIN_W.min(max_w), max_w);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, H), Sense::click());
    let popup_id = resp.id.with("menu");
    let open = egui::Popup::is_id_open(ui.ctx(), popup_id);
    resp.widget_info(|| {
        let mut info = egui::WidgetInfo::new(egui::Role::ComboBox);
        info.label = Some("Layout".into());
        info.current_text_value = Some(name.clone());
        info
    });
    let resp = resp.on_hover_text(if is_edited { "Layout (panels moved since it was saved)" } else { "Layout" });

    let p = ui.painter();
    let fill = if open {
        t.pressed
    } else if resp.hovered() {
        t.hover
    } else {
        t.field
    };
    let border = if open || resp.has_focus() { t.accent_border } else { t.field_border };
    p.rect(rect, CornerRadius::same(t.radius_sm as u8), fill, Stroke::new(1.0, border), StrokeKind::Inside);
    let mut x = rect.left() + 8.0;
    crate::hr_look::paint_icon(
        ui,
        Rect::from_center_size(pos2(x + 8.0, rect.center().y), vec2(16.0, 16.0)),
        "panels_top_left",
        15.0,
        if open { t.accent } else { t.icon },
    );
    x += 16.0 + 6.0;
    p.galley(pos2(x, rect.center().y - galley.size().y / 2.0), galley.clone(), t.text);
    x += galley.size().x;
    if is_edited {
        p.circle_filled(pos2(x + 7.0, rect.center().y), 2.5, t.accent);
    }
    let chev = Rect::from_center_size(pos2(rect.right() - 8.0 - 5.0, rect.center().y), vec2(12.0, 12.0));
    crate::hr_look::paint_icon(ui, chev, if open { "chevron_up" } else { "chevron_down" }, 12.0, t.text_dim);

    let mut picked: Option<Pick> = None;
    egui::Popup::menu(&resp)
        .id(popup_id)
        .align(egui::RectAlign::BOTTOM_END)
        .gap(4.0)
        .width(MENU_W)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClick)
        .show(|ui| {
            ui.set_min_width(MENU_W);
            ui.spacing_mut().item_spacing.y = 2.0;
            picked = menu(app, ui, &t, &current, builtin, is_edited);
        });
    match picked {
        Some(Pick::Switch(id)) => crate::menus::invoke(app, "window.workspace", json!({"name": id})),
        Some(Pick::Update) => {
            if let Err(e) = ws::save_as(&mut app.ui, &name) {
                app.status(e);
            }
        }
        Some(Pick::Revert) => crate::menus::invoke(app, "window.workspace.reset", json!({})),
        Some(Pick::New) => crate::menus::invoke(app, "window.workspace.new", json!({})),
        Some(Pick::Manage) => crate::menus::invoke(app, "window.workspace.manage", json!({})),
        None => {}
    }
}

fn menu(app: &VectorcraftApp, ui: &mut Ui, t: &Tokens, current: &str, builtin: bool, is_edited: bool) -> Option<Pick> {
    let mut picked = None;
    heading(ui, t, "Layouts");
    for e in entries(app) {
        let active = e.id == current;
        if layout_row(ui, t, &e, active, active && is_edited).clicked() {
            picked = Some(Pick::Switch(e.id.clone()));
        }
    }
    hairline(ui, t);
    if !builtin {
        let name = ws::current_name(&app.ui);
        if action(ui, t, "pin", &format!("Save Changes to \u{201c}{name}\u{201d}"), is_edited).clicked() {
            picked = Some(Pick::Update);
        }
        if action(ui, t, "rotate_ccw", "Revert to Saved", is_edited).clicked() {
            picked = Some(Pick::Revert);
        }
    } else if action(ui, t, "rotate_ccw", "Reset Default", is_edited).clicked() {
        picked = Some(Pick::Revert);
    }
    if action(ui, t, "square_plus", "Save as New Layout\u{2026}", true).clicked() {
        picked = Some(Pick::New);
    }
    if !builtin {
        hairline(ui, t);
        // Rename and Delete happen in Manage Workspaces, Vector's dialog for both.
        if action(ui, t, "pencil", "Rename\u{2026}", true).clicked() {
            picked = Some(Pick::Manage);
        }
        if action(ui, t, "trash", "Delete\u{2026}", true).clicked() {
            picked = Some(Pick::Manage);
        }
    }
    picked
}

fn hairline(ui: &mut Ui, t: &Tokens) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 7.0), Sense::hover());
    ui.painter().hline(rect.x_range(), rect.center().y, Stroke::new(1.0, t.separator));
}

fn heading(ui: &mut Ui, t: &Tokens, text: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
    ui.painter().text(pos2(rect.left() + 8.0, rect.center().y), Align2::LEFT_CENTER, text, semibold(11.0), t.text_dim);
}

fn row_bg(ui: &Ui, t: &Tokens, rect: Rect, resp: &egui::Response, active: bool) {
    let fill = if resp.hovered() || resp.has_focus() {
        t.hover
    } else if active {
        t.accent_soft
    } else {
        return;
    };
    ui.painter().rect_filled(rect, CornerRadius::same(t.radius_sm as u8), fill);
}

fn layout_row(ui: &mut Ui, t: &Tokens, e: &Entry, active: bool, is_edited: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), THUMB.y + 12.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::MenuItemRadio, true, active, &e.name));
    row_bg(ui, t, rect, &resp, active);
    let thumb = Rect::from_min_size(pos2(rect.left() + 6.0, rect.center().y - THUMB.y / 2.0), THUMB);
    paint_thumb(ui.painter(), t, thumb, &e.layout, active);
    let text_x = thumb.right() + 10.0;
    let right = rect.right() - 28.0;
    let p = ui.painter();
    let mut job = egui::text::LayoutJob::simple_singleline(e.name.clone(), medium(13.0), t.text);
    job.wrap = egui::text::TextWrapping::truncate_at_width((right - text_x - if is_edited { 50.0 } else { 0.0 }).max(20.0));
    let name = p.layout_job(job);
    let name_w = name.size().x;
    p.galley(pos2(text_x, rect.center().y - name.size().y - 1.0), name, t.text);
    if is_edited {
        p.text(pos2(text_x + name_w + 8.0, rect.center().y - 8.0), Align2::LEFT_CENTER, "Edited", medium(10.5), t.accent_text);
    }
    let mut job = egui::text::LayoutJob::simple_singleline(e.detail.clone(), egui::FontId::proportional(11.0), t.text_dim);
    job.wrap = egui::text::TextWrapping::truncate_at_width((right - text_x).max(20.0));
    p.galley(pos2(text_x, rect.center().y + 2.0), p.layout_job(job), t.text_dim);
    if active {
        let c = pos2(rect.right() - 16.0, rect.center().y);
        let stroke = Stroke::new(1.8, t.accent);
        let r = 5.0;
        p.add(egui::Shape::line(vec![c + vec2(-r, 0.0), c + vec2(-r * 0.3, r * 0.7), c + vec2(r, -r * 0.7)], stroke));
    }
    resp
}

fn action(ui: &mut Ui, t: &Tokens, icon: &'static str, label: &str, enabled: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), if enabled { Sense::click() } else { Sense::hover() });
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::MenuItem, enabled, label));
    if enabled {
        row_bg(ui, t, rect, &resp, false);
    }
    let (ic, tx) = if enabled { (t.icon, t.text) } else { (t.text_faint, t.text_faint) };
    crate::hr_look::paint_icon(ui, Rect::from_center_size(pos2(rect.left() + 6.0 + 8.0, rect.center().y), vec2(16.0, 16.0)), icon, 15.0, ic);
    ui.painter().text(pos2(rect.left() + 6.0 + 16.0 + 10.0, rect.center().y), Align2::LEFT_CENTER, label, egui::FontId::proportional(13.0), tx);
    resp
}

// ---------------------------------------------------------------------------- the small picture

/// A small picture of a layout: the canvas, the docked panels and the floating windows.
fn paint_thumb(p: &egui::Painter, t: &Tokens, rect: Rect, layout: &Layout<String>, active: bool) {
    let border = if active { t.accent_border } else { t.field_border };
    p.rect(rect, CornerRadius::same(3), t.canvas, Stroke::new(1.0, border), StrokeKind::Inside);
    let inner = rect.shrink(2.0);
    let scale = vec2(inner.width() / WINDOW.x, inner.height() / WINDOW.y);
    if let Some(root) = layout.root.as_ref() {
        node(p, t, inner, root, scale, 0);
    }
    for f in &layout.floating {
        let r = Rect::from_min_size(
            inner.min + vec2(f.rect.min.x * scale.x, f.rect.min.y * scale.y),
            vec2(f.rect.width() * scale.x, f.rect.height() * scale.y),
        )
        .intersect(inner);
        if r.is_finite() && r.width() >= 2.0 && r.height() >= 2.0 {
            p.rect(r, CornerRadius::same(1), t.card, Stroke::new(1.0, t.accent_border), StrokeKind::Inside);
        }
    }
}

fn panel(p: &egui::Painter, t: &Tokens, r: Rect) {
    if r.width() >= 1.0 && r.height() >= 1.0 {
        p.rect(r, CornerRadius::same(1), t.dock, Stroke::new(1.0, t.card_border), StrokeKind::Inside);
    }
}

/// Groups stacked top to bottom, sized by `weights`.
fn stack(p: &egui::Painter, t: &Tokens, r: Rect, weights: &[f32]) {
    let total: f32 = weights.iter().sum();
    if total <= 0.0 || weights.is_empty() {
        return panel(p, t, r);
    }
    let gap = 1.0;
    let free = r.height() - gap * (weights.len() as f32 - 1.0);
    let mut y = r.top();
    for w in weights {
        let h = free * w / total;
        panel(p, t, Rect::from_min_max(pos2(r.left(), y), pos2(r.right(), y + h)));
        y += h + gap;
    }
}

fn node(p: &egui::Painter, t: &Tokens, r: Rect, n: &Node<String>, scale: egui::Vec2, depth: u8) {
    if depth > 24 || !r.is_finite() || r.width() < 1.0 || r.height() < 1.0 {
        return;
    }
    match n {
        Node::Split { axis, size, first, second, .. } => {
            let horizontal = matches!(axis, Axis::X);
            let (len, s) = if horizontal { (r.width(), scale.x) } else { (r.height(), scale.y) };
            let a = match size {
                SplitSize::Ratio(f) => len * f,
                SplitSize::FixedFirst(v) => v * s,
                SplitSize::FixedSecond(v) => len - v * s,
                _ => len / 2.0,
            };
            let a = if a.is_finite() { a.clamp(0.0, len) } else { len / 2.0 };
            let (r1, r2) = if horizontal {
                (Rect::from_min_max(r.min, pos2(r.left() + a, r.bottom())), Rect::from_min_max(pos2(r.left() + a + 1.0, r.top()), r.max))
            } else {
                (Rect::from_min_max(r.min, pos2(r.right(), r.top() + a)), Rect::from_min_max(pos2(r.left(), r.top() + a + 1.0), r.max))
            };
            node(p, t, r1, first, scale, depth + 1);
            node(p, t, r2, second, scale, depth + 1);
        }
        Node::Tabs { panels, .. } => {
            if !panels.iter().any(|id| id == CANVAS) {
                panel(p, t, r);
            }
        }
        Node::Stack { entries, .. } => {
            let weights: Vec<f32> = entries.iter().map(|e| if e.open { 1.0 } else { 0.25 }).collect();
            stack(p, t, r, &weights);
        }
        Node::Dock { side, columns, .. } => {
            let start = matches!(side, DockEdge::Start);
            let mut edge = if start { r.left() } else { r.right() };
            for c in columns {
                let w = if c.iconic { 3.0 } else { (c.width.unwrap_or(260.0) * scale.x).clamp(2.0, r.width()) };
                let (l, rr) = if start { (edge, edge + w) } else { (edge - w, edge) };
                let col = Rect::from_min_max(pos2(l.max(r.left()), r.top()), pos2(rr.min(r.right()), r.bottom()));
                let weights: Vec<f32> = c.groups.iter().map(|g| if g.minimized { 0.15 } else { 1.0 }).collect();
                stack(p, t, col, &weights);
                edge = if start { rr + 1.0 } else { l - 1.0 };
            }
        }
        _ => panel(p, t, r),
    }
}
