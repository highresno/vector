//! fork: Photo's toolbar for the Tools panel (UPSTREAM.md › Toolbar like Photo), measured from
//! Photo's `panels/toolbar.rs`: its widths, header row (drawn over the dock column's bar), button
//! and gap sizes, hairlines, flyouts, "…" for Edit Toolbar, square colour chips (Fill and Stroke
//! here), Draw Mode and Screen Mode in Photo's quick mask and screen mode places, and the violet
//! wash. Upstream's craft rail still draws custom toolbars, torn-off groups and
//! the Tools panel while Edit Toolbar or a Learn tutorial is using it.

use egui::{Align2, Color32, Id, Pos2, Rect, Sense, Stroke, Ui, pos2, vec2};
use serde_json::json;
use vectorcraft_color::Paint;
use vectorcraft_tools::tool_info;

use crate::VectorcraftApp;
use crate::hr_look::{self, Tokens};

/// Photo's toolbar: 50 points wide with one column, a 36-point button column and 7 points each
/// side; a second column adds a button and a 2-point gap. Rows are 3 points apart.
const FIRST: f32 = 50.0;
const BOX: f32 = 36.0;
const GAP_X: f32 = 2.0;
const GAP_Y: f32 = 3.0;
/// The dock column's own bar (`size.bar.column`), which the header row is drawn over: the room
/// over the rail when the dock area's top is not known yet.
const BAR: f32 = 14.0;
/// From the column's top: Photo's 8-point margin, its 14-point header row, and 4 points under it.
const HEADER_TOP: f32 = 8.0;
const TOOLS_TOP: f32 = 26.0;
/// How long a press holds before the group's flyout opens.
const HOLD: f64 = 0.35;
/// Photo's colour chips: chip side, the back chip's offset, and the icons over them.
const CHIP: f32 = 21.0;
const STEP: f32 = 12.0;
const CHIP_ICON: f32 = 13.0;
const CHIPS_H: f32 = CHIP_ICON + 3.0 + CHIP + STEP;

/// The dock grid of the Tools panel: Photo's widths, one or two columns.
pub(crate) fn grid() -> craft::ui::docking::DockGrid {
    craft::ui::docking::DockGrid::new(FIRST, BOX + GAP_X, 2)
}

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
    if width >= 2.0 * BOX + GAP_X + 8.0 { 2 } else { 1 }
}

fn button_side(width: f32) -> f32 {
    BOX.min((width - 6.0).max(20.0))
}

/// Whether the Tools panel is docked: its column then has the bar Photo's header row covers.
fn docked(app: &VectorcraftApp) -> bool {
    crate::panel_docking::column_of(crate::panel_docking::layout_of(&app.ui), super::TOOLS).is_some_and(|(slot, _)| slot.is_some())
}

fn above_id() -> Id {
    Id::unique("hr-rail-above")
}

/// Room above the first tool, under the rail's top: Photo's 26 points from the column's top when
/// docked (the column's bar and anything else craft puts over the rail are covered).
fn top_room(app: &VectorcraftApp, ctx: &egui::Context) -> f32 {
    if !docked(app) {
        return 6.0;
    }
    let above = ctx.data(|d| d.get_temp::<f32>(above_id())).unwrap_or(BAR);
    (TOOLS_TOP - above).max(4.0)
}

/// The height of the tool part (groups and the "…" button) at `width`.
fn tools_height(app: &VectorcraftApp, ctx: &egui::Context, width: f32) -> f32 {
    let (cols, b) = (columns(width), button_side(width));
    let rows: Vec<usize> = groups(app).iter().map(|g| g.len().div_ceil(cols)).collect();
    let n: usize = rows.iter().sum::<usize>() + 1;
    let seps = rows.len().saturating_sub(1) as f32;
    top_room(app, ctx) + n as f32 * b + (n as f32 - 1.0) * GAP_Y + seps * (4.0 + 1.0 + GAP_Y + 4.0 + GAP_Y)
}

/// The foot under the tools: Photo's 14 points, the chips, 8 points, the two buttons, 8 points.
fn footer_height(width: f32) -> f32 {
    let (cols, b) = (columns(width), button_side(width));
    let buttons = if cols == 2 { b } else { 2.0 * b + GAP_Y };
    GAP_Y + 14.0 + CHIPS_H + GAP_Y + 8.0 + buttons + 8.0
}

/// The Tools panel's rail at `at`: measured (the height it needs) or shown.
pub(crate) fn show(app: &mut VectorcraftApp, ui: &mut Ui, at: craft::ui::docking::GroupAt) -> f32 {
    use craft::ui::docking::GroupAt;
    let rect = match at {
        GroupAt::Measure(width) => return tools_height(app, ui.ctx(), width) + footer_height(width),
        GroupAt::Show(rect) => rect,
    };
    let t = Tokens::get(ui.ctx());
    let width = rect.width();
    let (cols, b) = (columns(width), button_side(width));
    let block_w = cols as f32 * b + (cols as f32 - 1.0) * GAP_X;
    let left = (rect.center().x - block_w / 2.0).round();
    let right_side = rect.center().x > ui.ctx().content_rect().center().x;
    if docked(app) {
        // The column starts at the dock area's top; everything craft draws between it and the rail goes under Photo's header.
        let column_top = crate::panel_docking::area_top(app).filter(|top| *top <= rect.top() - 1.0).unwrap_or(rect.top() - BAR);
        let above = rect.top() - column_top;
        if ui.ctx().data(|d| d.get_temp::<f32>(above_id())) != Some(above) {
            ui.ctx().data_mut(|d| d.insert_temp(above_id(), above));
            ui.ctx().request_repaint();
        }
        header(app, ui, &t, rect, column_top, left, b, cols == 2, right_side);
    }
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)));
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    wash(&child, &t, rect);
    child.spacing_mut().item_spacing = vec2(GAP_X, GAP_Y);
    let tools_room = (rect.height() - footer_height(width)).max(b);
    let flyout_id = Id::unique("hr-rail-flyout");
    let groups = groups(app);
    let top = top_room(app, ui.ctx());
    egui::ScrollArea::vertical().id_salt("hr-rail-tools").max_height(tools_room).min_scrolled_height(0.0).auto_shrink([false, true]).show(
        &mut child,
        |ui| {
            ui.spacing_mut().item_spacing = vec2(GAP_X, GAP_Y);
            ui.add_space(top);
            let mut index = 0usize;
            for (gi, group) in groups.iter().enumerate() {
                if gi > 0 {
                    // Photo's hairline: 4 points, a line inset 8 points from the buttons' edges, 4 points.
                    ui.add_space(4.0);
                    let (r, _) = ui.allocate_exact_size(vec2(width, 1.0), Sense::hover());
                    ui.painter().hline((left + 8.0)..=(left + block_w - 8.0), r.center().y, Stroke::new(1.0, t.separator));
                    ui.add_space(4.0);
                }
                for row in group.chunks(cols) {
                    let (row_r, _) = ui.allocate_exact_size(vec2(width, b), Sense::hover());
                    for (k, slot) in row.iter().enumerate() {
                        let r = Rect::from_min_size(pos2(left + k as f32 * (b + GAP_X), row_r.top()), vec2(b, b));
                        slot_button(app, ui, &t, r, slot, index, flyout_id, right_side);
                        index += 1;
                    }
                }
            }
            // "…": Edit Toolbar.
            let (row_r, _) = ui.allocate_exact_size(vec2(width, b), Sense::hover());
            let r = Rect::from_min_size(pos2(left, row_r.top()), vec2(b, b));
            let resp = ui.interact(r, Id::unique("hr-rail-more"), Sense::click());
            paint_button(ui, &t, r, "ellipsis", false, resp.hovered());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tl!("Edit Toolbar…")));
            if resp.on_hover_text(tl!("Edit Toolbar…")).clicked() {
                app.run("window.editToolbar", json!({})).ok();
            }
        },
    );
    // The foot, right under the tools as in Photo: the colour chips, then Draw Mode and Screen Mode.
    child.add_space(14.0);
    chips(app, &mut child, &t, rect);
    child.add_space(8.0);
    footer_buttons(app, &mut child, &t, left, cols, b, width, right_side);
    rect.height()
}

/// Photo's header row over the column's bar: the chevrons switch one or two columns, the panel
/// icon moves the toolbar to the other side of the window.
#[allow(clippy::too_many_arguments)]
fn header(app: &mut VectorcraftApp, ui: &mut Ui, t: &Tokens, rect: Rect, column_top: f32, left: f32, b: f32, double: bool, right_side: bool) {
    let bar = Rect::from_x_y_ranges(rect.x_range(), column_top..=rect.top());
    let row = Rect::from_min_size(pos2(left, bar.top() + HEADER_TOP), vec2(b, 14.0));
    let mut hdr = ui.new_child(egui::UiBuilder::new().max_rect(bar.union(row)));
    hdr.set_clip_rect(bar.union(row).intersect(ui.ctx().content_rect()));
    // The column bar's chevron and grip marks go under the toolbar's own colour.
    hdr.painter().rect_filled(bar, 0.0, t.chrome);
    let chevron = Rect::from_min_size(row.min, vec2(b.min(14.0), 14.0));
    let dock = Rect::from_min_size(pos2(chevron.right() + 2.0, row.top()), vec2((b - 16.0).max(14.0), 14.0));
    let c = hdr.interact(chevron, Id::unique("hr-rail-columns"), Sense::click());
    let (shrink, grow) = if right_side { ("chevrons-right", "chevrons-left") } else { ("chevrons-left", "chevrons-right") };
    hr_look::paint_icon(&hdr, chevron, if double { shrink } else { grow }, 11.0, if c.hovered() { t.text } else { t.text_faint });
    c.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tl!("Toolbar")));
    if c.on_hover_text(if double { tl!("One Column") } else { tl!("Two Columns") }).clicked() {
        app.run("window.toolbarColumns", json!({ "panel": super::TOOLS, "double": !double })).ok();
    }
    let (tip, icon, side) = if right_side {
        (tl!("Move Toolbar to the Left"), "hr-panel-left", "left")
    } else {
        (tl!("Move Toolbar to the Right"), "hr-panel-right", "right")
    };
    let d = hdr.interact(dock, Id::unique("hr-rail-side"), Sense::click());
    hr_look::paint_icon(&hdr, dock, icon, 11.0, if d.hovered() { t.text } else { t.text_faint });
    d.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tip));
    if d.on_hover_text(tip).clicked()
        && let Err(e) = app.run("window.panel.dock", json!({ "panel": super::TOOLS, "side": side }))
    {
        app.status(e);
    }
}

/// Photo's violet wash at the foot of the toolbar, in dark looks.
fn wash(ui: &Ui, t: &Tokens, rect: Rect) {
    if t.chrome.r() as u16 + t.chrome.g() as u16 + t.chrome.b() as u16 > 3 * 110 {
        return;
    }
    let r = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 260.0), pos2(rect.right(), rect.bottom() + 8.0));
    let (top, bottom) = (Color32::TRANSPARENT, Color32::from_rgba_unmultiplied(90, 70, 190, 34));
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(r.left_top(), top);
    mesh.colored_vertex(r.right_top(), top);
    mesh.colored_vertex(r.right_bottom(), bottom);
    mesh.colored_vertex(r.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(mesh);
}

/// Photo's colour chips for Fill and Stroke: Fill where Photo's foreground is, Stroke (a frame)
/// where its background is, the active one in front; Default Fill and Stroke at the top left and
/// Swap at the top right. A click makes a chip active, a double click opens the Color Picker.
fn chips(app: &mut VectorcraftApp, ui: &mut Ui, t: &Tokens, column: Rect) {
    let group = CHIP + STEP;
    let (rect, _) = ui.allocate_exact_size(vec2(column.width(), CHIPS_H), Sense::hover());
    let x = (column.center().x - group / 2.0).round();
    let fill_r = Rect::from_min_size(pos2(x, rect.top() + CHIP_ICON + 3.0), vec2(CHIP, CHIP));
    let stroke_r = fill_r.translate(vec2(STEP, STEP));
    let (fill, stroke) = crate::panels::current_paints(app);
    let mixed = crate::panels::mixed_paints(app, ui.ctx());
    let fill_active = app.session.fill_active;
    let radius = t.radius_sm.min(3.0);
    let p = ui.painter().clone();
    let frame = |r: Rect| {
        // A light line inside a dark one, so any colour reads against the toolbar.
        p.rect_stroke(r, radius, Stroke::new(1.0, t.text.gamma_multiply(0.9)), egui::StrokeKind::Inside);
        p.rect_stroke(r, radius, Stroke::new(1.0, t.field_border), egui::StrokeKind::Outside);
    };
    let order = if fill_active {
        [(stroke_r, &stroke, mixed.1, true), (fill_r, &fill, mixed.0, false)]
    } else {
        [(fill_r, &fill, mixed.0, false), (stroke_r, &stroke, mixed.1, true)]
    };
    for (i, (r, paint, mixed, ring)) in order.into_iter().enumerate() {
        if i == 1 {
            p.rect_filled(r.expand(2.0), radius + 2.0, t.chrome);
        }
        paint_chip(&p, t, r, radius, paint, mixed);
        if ring {
            // The stroke chip is a frame: its middle shows the toolbar.
            let hole = r.shrink(6.0);
            p.rect_filled(hole, 1.0, t.chrome);
            p.rect_stroke(hole, 1.0, Stroke::new(1.0, t.field_border), egui::StrokeKind::Outside);
            p.rect_stroke(hole, 1.0, Stroke::new(1.0, t.text.gamma_multiply(0.9)), egui::StrokeKind::Inside);
        }
        frame(r);
    }
    // The front chip takes the pointer where they overlap.
    let (front, back) = if fill_active { ((fill_r, true), (stroke_r, false)) } else { ((stroke_r, false), (fill_r, true)) };
    for (i, (r, is_fill)) in [back, front].into_iter().enumerate() {
        let resp = ui.interact(r, Id::unique(("hr-rail-chip", i)), Sense::click());
        let name = if is_fill { tl!("Fill") } else { tl!("Stroke") };
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, is_fill == fill_active, name));
        let tip = if is_fill { tl!("Fill (double-click to pick a color)") } else { tl!("Stroke (double-click to pick a color)") };
        let resp = resp.on_hover_text(tip);
        if resp.double_clicked() {
            app.run("ui.colorPicker", json!({ "stroke": !is_fill })).ok();
        } else if resp.clicked() && is_fill != fill_active {
            app.run("paint.toggleActive", json!({ "fill": is_fill })).ok();
        }
    }
    let dr = Rect::from_min_size(pos2(x, rect.top()), vec2(CHIP_ICON, CHIP_ICON));
    let sr = Rect::from_min_size(pos2(x + group - CHIP_ICON, rect.top()), vec2(CHIP_ICON, CHIP_ICON));
    let d = ui.interact(dr, Id::unique("hr-rail-default"), Sense::click());
    let s = ui.interact(sr, Id::unique("hr-rail-swap"), Sense::click());
    for (r, resp) in [(dr, &d), (sr, &s)] {
        if resp.hovered() {
            p.rect_filled(r.expand(2.0), radius, t.hover);
        }
    }
    let ink = |resp: &egui::Response| if resp.hovered() { t.text } else { t.icon };
    swap_glyph(&p, sr.min, ink(&s));
    // Default: a small white chip with a black one over it, as in Photo.
    let small = 7.0;
    let (bk, wh) =
        (Rect::from_min_size(dr.min + vec2(1.0, 1.0), vec2(small, small)), Rect::from_min_size(dr.min + vec2(5.0, 5.0), vec2(small, small)));
    p.rect_filled(wh, 1.0, Color32::WHITE);
    p.rect_stroke(wh, 1.0, Stroke::new(1.0, ink(&d)), egui::StrokeKind::Inside);
    p.rect_filled(bk.expand(1.0), 1.5, t.chrome);
    p.rect_filled(bk, 1.0, Color32::BLACK);
    p.rect_stroke(bk, 1.0, Stroke::new(1.0, ink(&d)), egui::StrokeKind::Inside);
    d.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tl!("Default Fill and Stroke (D)")));
    s.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tl!("Swap Fill and Stroke (Shift+X)")));
    if s.on_hover_text(tl!("Swap Fill and Stroke (Shift+X)")).clicked() {
        app.run("paint.swap", json!({})).ok();
    }
    if d.on_hover_text(tl!("Default Fill and Stroke (D)")).clicked() {
        app.run("paint.default", json!({})).ok();
    }
}

/// One chip's paint: a colour, a gradient's stops left to right, a pattern's checks, None's red
/// slash on white, or "?" where the selection's paints differ.
fn paint_chip(p: &egui::Painter, t: &Tokens, r: Rect, radius: f32, paint: &Paint, mixed: bool) {
    if mixed {
        p.rect_filled(r, radius, t.field);
        p.text(r.center(), Align2::CENTER_CENTER, "?", hr_look::semibold(12.0), t.text);
        return;
    }
    match paint {
        Paint::Solid { color, .. } => {
            p.rect_filled(r, radius, crate::panels::c32(color));
        }
        Paint::Gradient(g) => {
            let stops = &g.gradient.stops;
            let mut mesh = egui::Mesh::default();
            let mut prev: Option<(f32, Color32)> = None;
            for stop in stops {
                let x = r.left() + stop.offset.clamp(0.0, 1.0) * r.width();
                let c = crate::panels::c32(&stop.color);
                let (x0, c0) = prev.unwrap_or((r.left(), c));
                let i = mesh.vertices.len() as u32;
                mesh.colored_vertex(pos2(x0, r.top()), c0);
                mesh.colored_vertex(pos2(x, r.top()), c);
                mesh.colored_vertex(pos2(x, r.bottom()), c);
                mesh.colored_vertex(pos2(x0, r.bottom()), c0);
                mesh.add_triangle(i, i + 1, i + 2);
                mesh.add_triangle(i, i + 2, i + 3);
                prev = Some((x, c));
            }
            if let Some((x0, c0)) = prev {
                let i = mesh.vertices.len() as u32;
                for q in [pos2(x0, r.top()), pos2(r.right(), r.top()), pos2(r.right(), r.bottom()), pos2(x0, r.bottom())] {
                    mesh.colored_vertex(q, c0);
                }
                mesh.add_triangle(i, i + 1, i + 2);
                mesh.add_triangle(i, i + 2, i + 3);
            }
            p.add(mesh);
        }
        Paint::Pattern { .. } => {
            p.rect_filled(r, radius, Color32::from_gray(200));
            let cell = r.width() / 4.0;
            for row in 0..4 {
                for col in 0..4 {
                    if (row + col) % 2 == 0 {
                        let q = Rect::from_min_size(r.min + vec2(col as f32 * cell, row as f32 * cell), vec2(cell, cell));
                        p.rect_filled(q, 0.0, Color32::from_gray(120));
                    }
                }
            }
        }
        Paint::None => {
            p.rect_filled(r, radius, Color32::WHITE);
            p.line_segment([r.left_bottom() + vec2(1.5, -1.5), r.right_top() + vec2(-1.5, 1.5)], Stroke::new(2.0, t.danger));
        }
    }
}

/// Photo's swap glyph on a 13-point grid: a shaft leaving to the right that bends clockwise down,
/// with filled heads pointing left and down.
fn swap_glyph(p: &egui::Painter, o: Pos2, ink: Color32) {
    let (start, control, end) = (pos2(4.0, 4.0), pos2(9.0, 4.0), pos2(9.0, 9.0));
    let curve: Vec<Pos2> = (0..=10)
        .map(|i| {
            let s = i as f32 / 10.0;
            let (a, b) = (1.0 - s, s);
            o + vec2(a * a * start.x + 2.0 * a * b * control.x + b * b * end.x, a * a * start.y + 2.0 * a * b * control.y + b * b * end.y)
        })
        .collect();
    p.add(egui::Shape::line(curve, Stroke::new(1.6, ink)));
    for (pt, out) in [(start, vec2(-1.0, 0.0)), (end, vec2(0.0, 1.0))] {
        let tip = o + pt.to_vec2() + out * 3.0;
        let side = vec2(-out.y, out.x);
        let base = o + pt.to_vec2();
        p.add(egui::Shape::convex_polygon(vec![tip, base + side * 2.8, base - side * 2.8], ink, Stroke::NONE));
    }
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
#[allow(clippy::too_many_arguments)]
fn slot_button(app: &mut VectorcraftApp, ui: &mut Ui, t: &Tokens, r: Rect, slot: &[&'static str], index: usize, flyout_id: Id, right_side: bool) {
    let key = Id::unique(("hr-rail-slot", index));
    let shown = super::shown_tool(app, slot);
    let on = slot.contains(&app.session.tool_id());
    let resp = ui.interact(r, key, Sense::click_and_drag());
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

/// Draw Mode (cycles; Shift+D) and Screen Mode: Photo's two buttons under the colours, stacked
/// with one column and side by side with two. Screen Mode cycles on a click and lists its modes on
/// a right-click or a hold, like Photo's.
#[allow(clippy::too_many_arguments)]
fn footer_buttons(app: &mut VectorcraftApp, ui: &mut Ui, t: &Tokens, left: f32, cols: usize, b: f32, width: f32, right_side: bool) {
    let mode = match app.session.draw_mode {
        vectorcraft_engine::DrawMode::Behind => ("dc-draw-behind", tl!("Draw Behind")),
        vectorcraft_engine::DrawMode::Inside => ("dc-draw-inside", tl!("Draw Inside")),
        _ => ("dc-draw-normal", tl!("Draw Normal")),
    };
    let draw_tip = format!("{}  (Shift+D)", mode.1);
    let rows = if cols == 2 { 1 } else { 2 };
    let (area, _) = ui.allocate_exact_size(vec2(width, rows as f32 * b + (rows as f32 - 1.0) * GAP_Y), Sense::hover());
    let at = |i: usize| {
        let (col, row) = if cols == 2 { (i, 0) } else { (0, i) };
        Rect::from_min_size(pos2(left + col as f32 * (b + GAP_X), area.top() + row as f32 * (b + GAP_Y)), vec2(b, b))
    };
    let draw_r = at(0);
    let dm = ui.interact(draw_r, Id::unique(("hr-rail-foot", 0)), Sense::click());
    paint_button(ui, t, draw_r, mode.0, false, dm.hovered());
    dm.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, draw_tip.as_str()));
    if dm.on_hover_text(draw_tip.as_str()).clicked() {
        app.run("view.drawMode", json!({})).ok();
    }
    let screen_r = at(1);
    let sm = ui.interact(screen_r, Id::unique(("hr-rail-foot", 1)), Sense::click());
    paint_button(ui, t, screen_r, "dc-screen-mode", false, sm.hovered());
    paint_more(ui, t, screen_r, right_side);
    sm.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tl!("Change Screen Mode")));
    let held_id = sm.id.with("held");
    let was_held = ui.data(|d| d.get_temp::<bool>(held_id)).unwrap_or(false);
    let held_for = sm.is_pointer_button_down_on().then(|| ui.input(|i| i.pointer.press_start_time().map(|t0| i.time - t0))).flatten();
    if let Some(s) = held_for.filter(|s| *s < HOLD) {
        ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(HOLD - s));
    }
    let long_press = !was_held && held_for.is_some_and(|s| s >= HOLD);
    if long_press {
        ui.data_mut(|d| d.insert_temp(held_id, true));
    } else if was_held && !sm.is_pointer_button_down_on() {
        ui.data_mut(|d| d.remove::<bool>(held_id));
    }
    let sm = sm.on_hover_text(tl!("Change Screen Mode"));
    let cycle = sm.clicked() && !was_held;
    if cycle {
        app.run("view.screenMode", json!({})).ok();
    }
    let open = if sm.secondary_clicked() || long_press {
        Some(egui::SetOpenCommand::Bool(true))
    } else if cycle {
        Some(egui::SetOpenCommand::Bool(false))
    } else {
        None
    };
    let close = if was_held || long_press { egui::PopupCloseBehavior::IgnoreClicks } else { egui::PopupCloseBehavior::CloseOnClick };
    let current = app.ui.screen_mode;
    let mut picked = None;
    egui::Popup::menu(&sm).open_memory(open).close_behavior(close).at_pointer_fixed().show(|ui| {
        ui.set_min_width(220.0);
        for (m, label) in [(0u8, tl!("Normal Screen Mode")), (1, tl!("Full Screen Mode with Menu Bar")), (2, tl!("Full Screen Mode"))] {
            if ui.add(egui::Button::selectable(current == m, label)).clicked() {
                picked = Some(m);
                ui.close();
            }
        }
    });
    if let Some(m) = picked {
        app.run("view.screenMode", json!({ "mode": m })).ok();
    }
}
