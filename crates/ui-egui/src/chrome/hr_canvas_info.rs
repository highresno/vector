//! fork: floating canvas info and Fit, in place of the status bar and the hint row, like Photo
//! (UPSTREAM.md › Canvas info floats, no bottom bars). Copied from Photo's
//! `canvas/canvas_overlay.rs` onto Vector's data.
//!
//! The zoom, the artboard with its size, status messages and background work float in a small
//! pill at the canvas's bottom-left corner. It shrinks to just the zoom % by itself and shows the
//! rest while the pointer is over it (and for 2 s after a new status message). Fit on Screen is a
//! single icon at the bottom-right. Neither takes a row away from the canvas. Window › Status Bar
//! still shows or hides them.

use egui::{Align2, Color32, CornerRadius, Id, Margin, Rect, RichText, Sense, Stroke, vec2};
use serde_json::json;

use crate::VectorcraftApp;
use crate::hr_look::Tokens;

/// The status bar row and the hint row are replaced by this overlay. `false` brings them back.
pub const REPLACES_BARS: bool = true;

/// Gap between the floating controls and the canvas edges, in points.
const INSET: f32 = 8.0;
const CONTROL_H: f32 = 20.0;

/// How long the info stays open after a new status message, in seconds.
const SHOW_AFTER_CHANGE: f64 = 2.0;

fn frame(t: &Tokens) -> egui::Frame {
    egui::Frame::NONE
        .fill(Color32::from_rgba_unmultiplied(t.chrome.r(), t.chrome.g(), t.chrome.b(), 235))
        .stroke(Stroke::new(1.0, t.separator))
        .corner_radius(CornerRadius::same(7))
        .inner_margin(Margin::symmetric(4, 3))
}

fn vline(ui: &mut egui::Ui, t: &Tokens) {
    let (rect, _) = ui.allocate_exact_size(vec2(1.0, 14.0), Sense::hover());
    ui.painter().vline(rect.center().x, rect.y_range(), Stroke::new(1.0, t.separator));
}

/// Draw the floating info pill and Fit button over the canvas area `rect`.
pub fn show(app: &mut VectorcraftApp, ui: &egui::Ui, rect: Rect) {
    if !REPLACES_BARS || !app.ui.status_bar || app.ui.screen_mode == 3 || !rect.is_positive() {
        return;
    }
    let ctx = ui.ctx().clone();
    let t = Tokens::get(&ctx);
    let area_id = Id::unique("fork-canvas-info");
    let now = ctx.input(|i| i.time);
    // All of it while the pointer is over it (or the zoom is being dragged), and for a moment
    // after a new status message; otherwise only the zoom %.
    let hovered =
        ctx.input(|i| i.pointer.hover_pos()).is_some_and(|p| ctx.memory(|m| m.area_rect(area_id)).is_some_and(|r| r.expand(4.0).contains(p)));
    let message = super::status_bar::status_message(app);
    let watch_id = Id::unique("fork-canvas-info-watch");
    let (last, mut until) = ctx.data_mut(|d| d.get_temp::<(String, f64)>(watch_id)).unwrap_or((message.clone(), 0.0));
    if last != message {
        until = now + SHOW_AFTER_CHANGE;
    }
    ctx.data_mut(|d| d.insert_temp(watch_id, (message.clone(), until)));
    let focus_id = Id::unique("fork-canvas-info-focus");
    let editing = ctx.data(|d| d.get_temp::<bool>(focus_id)).unwrap_or(false);
    let collapsed = !(hovered || editing || now < until);
    if now < until {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64((until - now).max(0.0)));
    }

    let print = app.print_ppi();
    let shown_zoom = app.view().map(|v| crate::state::zoom_display_percent(v.zoom, print));
    let busy: Vec<String> = super::status_bar::busy_labels(app).into_iter().map(crate::i18n::msg).collect();
    let unit = app.session.general_unit();
    let artboard = app.session.active().and_then(|st| {
        let cur = crate::panels::artboards::selected(app, st.doc.artboards.len());
        st.doc.artboards.get(cur).map(|a| (a.name.clone(), format!("{} \u{d7} {}", unit.readout(a.rect.width()), unit.readout(a.rect.height()))))
    });
    let mut zoom_to = None;
    let mut field_focus = false;

    egui::Area::new(area_id).pivot(Align2::LEFT_BOTTOM).fixed_pos(rect.left_bottom() + vec2(INSET, -INSET)).constrain_to(rect).show(&ctx, |ui| {
        frame(&t).show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.visuals_mut().override_text_color = Some(t.text);
                if let Some(pct) = shown_zoom {
                    let mut value = pct;
                    let field = ui
                        .add_sized(
                            vec2(64.0, CONTROL_H),
                            egui::DragValue::new(&mut value).range(1.0..=64000.0).suffix("%").max_decimals(2).speed((pct * 0.01).max(0.1)),
                        )
                        .on_hover_text("Zoom");
                    field_focus = field.has_focus() || field.dragged();
                    if field.changed() && value.is_finite() && value != pct {
                        zoom_to = Some(value);
                    }
                }
                if collapsed {
                    // Only the zoom (and background work) until the pointer comes over it.
                    if let Some(job) = busy.first() {
                        ui.add(egui::Spinner::new().size(12.0).color(t.accent)).on_hover_text(job.as_str());
                    }
                    return;
                }
                let dim = |s: String| RichText::new(s).color(t.text_dim).size(12.0);
                if let Some((name, size)) = &artboard {
                    vline(ui, &t);
                    ui.label(dim(name.clone()));
                    vline(ui, &t);
                    ui.label(dim(size.clone()));
                }
                if let Some(job) = busy.first() {
                    vline(ui, &t);
                    ui.add(egui::Spinner::new().size(12.0).color(t.accent));
                    let more = if busy.len() > 1 { format!(" (+{})", busy.len() - 1) } else { String::new() };
                    ui.label(dim(format!("{job}\u{2026}{more}")));
                } else if !message.is_empty() {
                    vline(ui, &t);
                    let is_err = message.starts_with("Couldn") || message.starts_with("Internal error");
                    ui.label(RichText::new(&message).color(if is_err { t.warning } else { t.text_dim }).size(12.0));
                }
            });
        });
    });
    ctx.data_mut(|d| d.insert_temp(focus_id, field_focus));
    if let Some(zoom) = zoom_to {
        app.run("view.setZoom", json!({ "zoom": zoom })).ok();
    }

    if app.session.active().is_none() {
        return;
    }
    let mut fit = false;
    egui::Area::new(Id::unique("fork-canvas-fit"))
        .pivot(Align2::RIGHT_BOTTOM)
        .fixed_pos(rect.right_bottom() + vec2(-INSET, -INSET))
        .constrain_to(rect)
        .show(&ctx, |ui| {
            frame(&t).show(ui, |ui| {
                let (r, resp) = ui.allocate_exact_size(vec2(CONTROL_H, CONTROL_H), Sense::click());
                if resp.hovered() {
                    ui.painter().rect_filled(r, CornerRadius::same(4), t.hover);
                }
                crate::hr_look::paint_icon(ui, r, "scan", 15.0, if resp.hovered() { t.text } else { t.icon });
                fit = resp.on_hover_text("Fit Artboard in Window").clicked();
            });
        });
    if fit {
        app.run("view.fitArtboard", json!({})).ok();
    }
}
