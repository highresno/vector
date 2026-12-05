//! fork: Photo's toolbar for the Tools panel (UPSTREAM.md › Toolbar like Photo). Tool groups are
//! split by hairlines instead of captions, buttons are Photo's (36 pt, the active tool in the
//! accent's soft fill and edge, a corner triangle on a group with more tools), a group's other
//! tools open beside it (right-click, hold, or drag off the button), "…" is Edit Toolbar, and the
//! foot holds the Fill/Stroke proxy and the Draw Mode and Screen Mode buttons, Photo's quick mask
//! and screen mode places. Upstream's craft rail still draws custom toolbars, torn-off groups and
//! the Tools panel while Edit Toolbar or a Learn tutorial is using it.

use egui::{Align2, Id, Pos2, Rect, Sense, Stroke, Ui, pos2, vec2};
use serde_json::json;
use vectorcraft_tools::tool_info;

use crate::VectorcraftApp;
use crate::hr_look::{self, Tokens};

/// Button side and the gap between buttons (Photo's).
const BOX: f32 = 36.0;
const GAP: f32 = 3.0;
/// Room above the first tool, and the space around a group's hairline.
const TOP: f32 = 6.0;
const SEP: f32 = 4.0;
/// How long a press holds before the group's flyout opens.
const HOLD: f64 = 0.35;

/// The groups of slots: a slot with a category starts a new group.
fn groups(app: &VectorcraftApp) -> Vec<Vec<Vec<&'static str>>> {
    let mut out: Vec<Vec<Vec<&'static str>>> = Vec::new();
    let advanced = app.ui.toolbar_advanced && crate::edit_toolbar::edited_slots(app).is_none();
    for (cat, tools) in super::slots(app) {
        if tools.is_empty() {
            continue;
        }
        if cat.is_some() || out.is_empty() || advanced {
            out.push(Vec::new());
        }
        if let Some(group) = out.last_mut() {
            group.push(tools);
        }
    }
    // The Advanced toolbar has no categories: one long group would have no hairlines, so every
    // few slots make one, as Photo's sections do.
    if advanced {
        out = out.into_iter().flatten().collect::<Vec<_>>().chunks(4).map(<[_]>::to_vec).collect();
    }
    out
}

/// Columns for a rail `width` wide.
fn columns(width: f32) -> usize {
    if width >= 2.0 * BOX + GAP + 8.0 { 2 } else { 1 }
}

fn button_side(width: f32) -> f32 {
    BOX.min((width - 6.0).max(20.0))
}

/// The height of the tool part (groups and the "…" button) at `width`.
fn tools_height(app: &VectorcraftApp, width: f32) -> f32 {
    let (cols, b) = (columns(width), button_side(width));
    let rows: Vec<usize> = groups(app).iter().map(|g| g.len().div_ceil(cols)).collect();
    let n: usize = rows.iter().sum::<usize>() + 1;
    let seps = rows.len().saturating_sub(1) as f32;
    TOP + n as f32 * (b + GAP) + seps * (2.0 * SEP + 1.0)
}

fn footer_id() -> Id {
    Id::unique("hr-rail-footer-height")
}

/// The Tools panel's rail at `at`: measured (the height it needs) or shown.
pub(crate) fn show(app: &mut VectorcraftApp, ui: &mut Ui, at: craft::ui::docking::GroupAt) -> f32 {
    use craft::ui::docking::GroupAt;
    let footer_h = ui.ctx().data(|d| d.get_temp::<f32>(footer_id())).unwrap_or(150.0);
    let rect = match at {
        GroupAt::Measure(width) => return tools_height(app, width) + footer_h,
        GroupAt::Show(rect) => rect,
    };
    let t = Tokens::get(ui.ctx());
    let width = rect.width();
    let (cols, b) = (columns(width), button_side(width));
    let block_w = cols as f32 * b + (cols as f32 - 1.0) * GAP;
    let left = (rect.center().x - block_w / 2.0).round();
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::top_down(egui::Align::Center)));
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    let tools_room = (rect.height() - footer_h).max(b + GAP);
    let flyout_id = Id::unique("hr-rail-flyout");
    let groups = groups(app);
    egui::ScrollArea::vertical().id_salt("hr-rail-tools").max_height(tools_room).auto_shrink([false, true]).show(&mut child, |ui| {
        ui.spacing_mut().item_spacing = vec2(GAP, GAP);
        ui.add_space(TOP);
        let mut index = 0usize;
        for (gi, group) in groups.iter().enumerate() {
            if gi > 0 {
                ui.add_space(SEP - GAP);
                let (r, _) = ui.allocate_exact_size(vec2(width, 1.0), Sense::hover());
                let inset = if cols == 1 { 8.0 } else { 10.0 };
                ui.painter().hline((left + inset)..=(left + block_w - inset), r.center().y, Stroke::new(1.0, t.separator));
                ui.add_space(SEP);
            }
            for row in group.chunks(cols) {
                let (row_r, _) = ui.allocate_exact_size(vec2(width, b), Sense::hover());
                for (k, slot) in row.iter().enumerate() {
                    let r = Rect::from_min_size(pos2(left + k as f32 * (b + GAP), row_r.top()), vec2(b, b));
                    slot_button(app, ui, &t, r, slot, index, flyout_id);
                    index += 1;
                }
            }
        }
        // "…": Edit Toolbar.
        let (row_r, _) = ui.allocate_exact_size(vec2(width, b), Sense::hover());
        let r = Rect::from_min_size(pos2(left, row_r.top()), vec2(b, b));
        let resp = ui.interact(r, Id::unique("hr-rail-more"), Sense::click());
        paint_button(ui, &t, r, "ellipsis", false, resp.hovered());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tl!("Edit Toolbar")));
        if resp.on_hover_text(tl!("Edit Toolbar")).clicked() {
            app.run("window.editToolbar", json!({})).ok();
        }
    });
    // The foot: Fill/Stroke, then Draw Mode and Screen Mode.
    let top = child.min_rect().bottom();
    child.add_space(14.0);
    child.scope(|ui| {
        ui.set_max_width(width);
        crate::panels::proxy(app, ui);
    });
    child.add_space(8.0);
    footer_buttons(app, &mut child, &t, left, cols, b, width);
    child.add_space(6.0);
    let h = child.min_rect().bottom() - top;
    if (h - footer_h).abs() > 0.5 {
        ui.ctx().data_mut(|d| d.insert_temp(footer_id(), h));
        ui.ctx().request_repaint();
    }
    rect.height()
}

/// A Photo tool button: the accent's soft fill and edge when on, the hover fill under the pointer.
fn paint_button(ui: &Ui, t: &Tokens, r: Rect, icon: &'static str, on: bool, hovered: bool) {
    if on {
        ui.painter().rect_filled(r, t.radius_sm, t.accent_soft);
        ui.painter().rect_stroke(r, t.radius_sm, Stroke::new(1.0, t.accent_border), egui::StrokeKind::Inside);
    } else if hovered {
        ui.painter().rect_filled(r, t.radius_sm, t.hover);
    }
    let tint = if on {
        t.accent_text
    } else if hovered {
        t.text
    } else {
        t.icon
    };
    hr_look::paint_icon(ui, r, icon, (r.width() * 0.52).round(), tint);
}

/// The corner triangle of a group with more tools, on the side facing the canvas.
fn paint_more(ui: &Ui, t: &Tokens, r: Rect, right_side: bool) {
    let tri = if right_side {
        vec![r.left_bottom() + vec2(2.0, -2.0), r.left_bottom() + vec2(6.0, -2.0), r.left_bottom() + vec2(2.0, -6.0)]
    } else {
        vec![r.right_bottom() + vec2(-2.0, -2.0), r.right_bottom() + vec2(-6.0, -2.0), r.right_bottom() + vec2(-2.0, -6.0)]
    };
    ui.painter().add(egui::Shape::convex_polygon(tri, t.text_faint, Stroke::NONE));
}

fn icon_of(tool: &str) -> &'static str {
    tool_info(tool).map_or("dc-options", |i| crate::icons::tool_icon(i.icon))
}

fn select(app: &mut VectorcraftApp, slot: &[&'static str], tool: &str) {
    if tool != app.session.tool_id() {
        // A tool the command refuses stays unselected; that is no error to report.
        app.run("tool.select", json!({ "tool": tool })).ok();
    }
    if let Some(first) = slot.first() {
        app.ui.tools_last_used.set(super::slot_id(first), tool.to_string());
    }
}

/// One slot: its button, and its flyout while open.
fn slot_button(app: &mut VectorcraftApp, ui: &mut Ui, t: &Tokens, r: Rect, slot: &[&'static str], index: usize, flyout_id: Id) {
    let key = Id::unique(("hr-rail-slot", index));
    let shown = super::shown_tool(app, slot);
    let on = slot.contains(&app.session.tool_id());
    let resp = ui.interact(r, key, Sense::click_and_drag());
    let right_side = r.center().x > ui.ctx().content_rect().center().x;
    paint_button(ui, t, r, icon_of(shown), on, resp.hovered());
    if slot.len() > 1 {
        paint_more(ui, t, r, right_side);
    }
    let label = tool_info(shown).map_or_else(|| shown.to_string(), |i| super::tip(ui.ctx(), i));
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, &label));
    let open = ui.data(|d| d.get_temp::<(Id, Rect)>(flyout_id));
    let open_here = open.is_some_and(|(k, _)| k == key);
    let resp = if open.is_none() && !ui.input(|i| i.pointer.primary_down()) { resp.on_hover_text(&label) } else { resp };
    let held_id = key.with("held");
    if resp.clicked() && ui.data(|d| d.get_temp::<bool>(held_id)) != Some(true) {
        if open_here {
            ui.data_mut(|d| d.remove::<(Id, Rect)>(flyout_id));
        }
        select(app, slot, shown);
    }
    if resp.double_clicked() {
        // Tools without options answer with an error; a double click on one does nothing more.
        app.run("tool.options", json!({ "tool": shown })).ok();
    }
    // Right-click, a long press, or a drag off the button opens the group's flyout.
    if slot.len() > 1 {
        let held_for = resp.is_pointer_button_down_on().then(|| ui.input(|i| i.pointer.press_start_time().map(|t0| i.time - t0))).flatten();
        if let Some(s) = held_for.filter(|s| *s < HOLD) {
            ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(HOLD - s));
        }
        let long_press = held_for.is_some_and(|s| s >= HOLD);
        let dragged_off = resp.dragged() && ui.input(|i| i.pointer.hover_pos()).is_some_and(|p| !r.contains(p));
        if resp.secondary_clicked() && open_here {
            ui.data_mut(|d| d.remove::<(Id, Rect)>(flyout_id));
        } else if (resp.secondary_clicked() || long_press || dragged_off) && !open_here {
            ui.data_mut(|d| d.insert_temp(flyout_id, (key, r)));
            if long_press || dragged_off {
                ui.data_mut(|d| d.insert_temp(held_id, true));
                if long_press {
                    select(app, slot, shown);
                }
            }
        }
        if !ui.input(|i| i.pointer.any_down()) && ui.input(|i| !i.pointer.any_released()) {
            ui.data_mut(|d| d.remove::<bool>(held_id));
        }
    }
    if open_here {
        flyout(app, ui, t, r, slot, shown, key, flyout_id, right_side);
    }
}

/// The group's tools beside its button: icon, name, shortcut; the shown one marked.
#[allow(clippy::too_many_arguments)]
fn flyout(app: &mut VectorcraftApp, ui: &Ui, t: &Tokens, anchor: Rect, slot: &[&'static str], shown: &str, key: Id, flyout_id: Id, right_side: bool) {
    let (pivot, pos) =
        if right_side { (Align2::RIGHT_TOP, anchor.left_top() - vec2(6.0, 0.0)) } else { (Align2::LEFT_TOP, anchor.right_top() + vec2(6.0, 0.0)) };
    let held = ui.data(|d| d.get_temp::<bool>(key.with("held"))) == Some(true);
    let mut picked: Option<&'static str> = None;
    let frame = egui::Frame::new()
        .fill(t.card)
        .stroke(Stroke::new(1.0, t.card_border))
        .corner_radius(t.radius)
        .inner_margin(4)
        .shadow(egui::Shadow { offset: [0, 6], blur: 20, spread: 0, color: t.shadow });
    let area = egui::Area::new(key.with("flyout")).order(egui::Order::Foreground).pivot(pivot).fixed_pos(pos).show(ui.ctx(), |ui| {
        frame.show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let infos: Vec<_> = slot.iter().filter_map(|id| tool_info(id)).collect();
            let label_w = infos
                .iter()
                .map(|i| ui.painter().layout_no_wrap(tl!(i.label).to_string(), egui::FontId::proportional(12.5), t.text).size().x)
                .fold(0.0f32, f32::max);
            let w = (label_w + 42.0 + 50.0).max(180.0);
            for info in infos {
                let (r, ir) = ui.allocate_exact_size(vec2(w, 26.0), Sense::click());
                let pointer = ui.input(|i| i.pointer.hover_pos());
                let under = pointer.is_some_and(|p| r.contains(p));
                if ir.hovered() || (held && under) {
                    ui.painter().rect_filled(r, t.radius_sm, t.hover);
                }
                if info.id == shown {
                    ui.painter().rect_filled(Rect::from_center_size(pos2(r.left() + 8.0, r.center().y), vec2(4.0, 4.0)), 1.0, t.text);
                }
                hr_look::paint_icon(
                    ui,
                    Rect::from_center_size(pos2(r.left() + 26.0, r.center().y), vec2(18.0, 18.0)),
                    crate::icons::tool_icon(info.icon),
                    15.0,
                    t.icon,
                );
                ui.painter().text(
                    pos2(r.left() + 42.0, r.center().y),
                    Align2::LEFT_CENTER,
                    tl!(info.label),
                    egui::FontId::proportional(12.5),
                    t.text,
                );
                if let Some(sc) = info.shortcut {
                    ui.painter().text(pos2(r.right() - 8.0, r.center().y), Align2::RIGHT_CENTER, sc, egui::FontId::proportional(12.0), t.text_dim);
                }
                ir.widget_info(|| egui::WidgetInfo::labeled(egui::Role::MenuItem, true, tl!(info.label)));
                let released_here = held && under && ui.input(|i| i.pointer.primary_released());
                if ir.clicked() || released_here {
                    picked = Some(info.id);
                }
            }
        });
    });
    if let Some(tool) = picked {
        select(app, slot, tool);
        ui.data_mut(|d| d.remove::<(Id, Rect)>(flyout_id));
        return;
    }
    // A press outside the flyout and its button, a release outside after a hold, or Esc closes it.
    let outside = |p: Option<Pos2>| p.is_some_and(|p| !area.response.rect.contains(p) && !anchor.contains(p));
    let pressed_outside = ui.input(|i| i.pointer.any_pressed() && outside(i.pointer.press_origin()));
    let released_outside = held && ui.input(|i| i.pointer.primary_released() && outside(i.pointer.hover_pos()));
    if pressed_outside || released_outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui.data_mut(|d| d.remove::<(Id, Rect)>(flyout_id));
    }
}

/// Draw Mode (cycles; Shift+D) and Screen Mode (F fits the artboard in this fork): Photo's two buttons under the colours.
fn footer_buttons(app: &mut VectorcraftApp, ui: &mut Ui, t: &Tokens, left: f32, cols: usize, b: f32, width: f32) {
    let mode = match app.session.draw_mode {
        vectorcraft_engine::DrawMode::Behind => ("dc-draw-behind", tl!("Draw Behind")),
        vectorcraft_engine::DrawMode::Inside => ("dc-draw-inside", tl!("Draw Inside")),
        _ => ("dc-draw-normal", tl!("Draw Normal")),
    };
    let draw_tip = format!("{} (Shift+D)", mode.1);
    let buttons: [(&'static str, String, &str); 2] =
        [(mode.0, draw_tip, "view.drawMode"), ("dc-screen-mode", tl!("Change Screen Mode").to_string(), "view.screenMode")];
    let rows = if cols == 2 { 1 } else { 2 };
    let (area, _) = ui.allocate_exact_size(vec2(width, rows as f32 * b + (rows as f32 - 1.0) * GAP), Sense::hover());
    let mut run = None;
    for (i, (icon, tip, cmd)) in buttons.iter().enumerate() {
        let (col, row) = if cols == 2 { (i, 0) } else { (0, i) };
        let r = Rect::from_min_size(pos2(left + col as f32 * (b + GAP), area.top() + row as f32 * (b + GAP)), vec2(b, b));
        let resp = ui.interact(r, Id::unique(("hr-rail-foot", i)), Sense::click());
        paint_button(ui, t, r, icon, false, resp.hovered());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tip.as_str()));
        if resp.on_hover_text(tip.as_str()).clicked() {
            run = Some(*cmd);
        }
    }
    if let Some(cmd) = run {
        app.run(cmd, json!({})).ok();
    }
}
