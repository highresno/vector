//! fork: Photo's Home screen (UPSTREAM.md › Home like Photo): one centred column with the app
//! icon and name, the New Document cards (one click creates), and Recent files as a grid of
//! cards with previews or as a list. Replaces upstream's start screen (`home.rs`).

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use egui::{Color32, ColorImage, CornerRadius, Id, Rect, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Vec2, pos2, vec2};
use serde_json::json;

use super::VectorcraftApp;
use crate::hr_look::{self, Tokens};

/// Width of the column: four New Document cards (240) and their gaps (16).
const COLUMN: f32 = 4.0 * 240.0 + 3.0 * 16.0;
/// Recent files shown.
const RECENT: usize = 11;
/// Grid card and list row sizes (Photo's).
const CARD_W: f32 = 184.0;
const CARD_H: f32 = 244.0;
const PREVIEW_H: f32 = 168.0;
const ROW_H: f32 = 34.0;
/// Longest side of a preview, pixels.
const THUMB: f64 = 336.0;

/// What a click on Home asked for.
enum Action {
    Open(String),
    Remove(String),
    Clear,
    OpenDialog,
}

/// The Home screen in `rect`.
pub(super) fn home(app: &mut VectorcraftApp, ui: &mut egui::Ui, rect: Rect) {
    let t = Tokens::get(ui.ctx());
    paint_dots(ui, rect, &t);
    // Double-clicking the blank background shows File › Open, as in Photo.
    if ui.interact(rect, Id::unique("hr-home-background"), Sense::CLICK).double_clicked() {
        let _ = app.run("file.open", json!({}));
    }
    let recent: Vec<String> =
        if cfg!(target_arch = "wasm32") { Vec::new() } else { crate::io::recent_files(app).iter().take(RECENT).cloned().collect() };
    let pad_x = if rect.width() < 640.0 { 16.0 } else { 36.0 };
    let w = (rect.width() - pad_x * 2.0).clamp(0.0, COLUMN);
    let column = Rect::from_min_max(pos2(rect.center().x - w / 2.0, rect.top() + 40.0), pos2(rect.center().x + w / 2.0, rect.bottom() - 16.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(column).layout(egui::Layout::top_down(egui::Align::Min)));
    egui::ScrollArea::vertical().id_salt("hr-home-scroll").auto_shrink([false, false]).show(&mut child, |ui| {
        content(app, ui, &recent, w, &t);
    });
}

/// The canvas colour with Photo's dot grid.
fn paint_dots(ui: &egui::Ui, rect: Rect, t: &Tokens) {
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 0.0, t.canvas);
    const STEP: f32 = 22.0;
    let mut y = rect.top() + STEP / 2.0;
    while y < rect.bottom() {
        let mut x = rect.left() + STEP / 2.0;
        while x < rect.right() {
            p.rect_filled(Rect::from_center_size(pos2(x, y), vec2(1.5, 1.5)), 0.0, t.canvas_dot);
            x += STEP;
        }
        y += STEP;
    }
}

fn content(app: &mut VectorcraftApp, ui: &mut egui::Ui, recent: &[String], w: f32, t: &Tokens) {
    ui.add_space(8.0);
    ui.vertical_centered(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(72.0, 72.0), Sense::hover());
        if let Some(tex) = brand_texture(ui.ctx()) {
            ui.painter().image(tex.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        ui.add_space(10.0);
        ui.label(egui::RichText::new(crate::os_window::APP_NAME).font(hr_look::semibold(22.0)).color(t.text));
    });
    ui.add_space(24.0);
    crate::hr_new_doc::home_presets(app, ui, w);
    ui.add_space(32.0);
    let action = if recent.is_empty() { first_run(ui, w, t) } else { recent_files(ui, recent, w, t) };
    ui.add_space(24.0);
    match action {
        Some(Action::Open(path)) => drop(crate::io::open_reporting(app, &path)),
        Some(Action::Remove(path)) => {
            app.ui.recent_files.retain(|p| p != &path);
            forget(&path);
        }
        Some(Action::Clear) => {
            let _ = app.run("file.clearRecent", json!({}));
            if let Ok(mut c) = cache().lock() {
                c.clear();
            }
        }
        Some(Action::OpenDialog) => drop(app.run("file.open", json!({}))),
        None => {}
    }
}

/// The app icon as a texture, uploaded once.
pub(crate) fn brand_texture(ctx: &egui::Context) -> Option<TextureHandle> {
    let id = Id::unique("hr-home-brand");
    if let Some(t) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return Some(t);
    }
    let img = crate::brand::image();
    let tex = ctx.load_texture("hr-home-brand", (*img).clone(), TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
    Some(tex)
}

const DROP_HINT: &str = "Drop a file anywhere to open it.";

/// No recent files yet: one big drop box that opens File › Open.
fn first_run(ui: &mut egui::Ui, w: f32, t: &Tokens) -> Option<Action> {
    let size = vec2(540.0f32.min(w - 24.0).max(200.0), 200.0);
    ui.add_space(24.0);
    let mut action = None;
    ui.vertical_centered(|ui| {
        let (r, resp) = ui.allocate_exact_size(size, Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tl!("Open…")));
        let hov = resp.hovered();
        ui.painter().rect_filled(r, 8.0, if hov { t.hover } else { Color32::TRANSPARENT });
        ui.painter().rect_stroke(r, 8.0, Stroke::new(1.0, if hov { t.text_dim } else { t.separator }), StrokeKind::Inside);
        let icon = Rect::from_center_size(pos2(r.center().x, r.center().y - 18.0), vec2(40.0, 40.0));
        hr_look::paint_icon(ui, icon, "file", 34.0, if hov { t.text } else { t.text_dim });
        ui.painter().text(
            pos2(r.center().x, r.center().y + 20.0),
            egui::Align2::CENTER_CENTER,
            tl!(DROP_HINT),
            hr_look::medium(14.0),
            if hov { t.text } else { t.text_faint },
        );
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tl!("Open…")).clicked() {
            action = Some(Action::OpenDialog);
        }
    });
    action
}

/// "Recent" with the grid/list switch, then the files.
fn recent_files(ui: &mut egui::Ui, recent: &[String], w: f32, t: &Tokens) -> Option<Action> {
    let grid_id = Id::unique("hr-home-recent-grid");
    let mut grid = ui.ctx().data_mut(|d| d.get_persisted::<bool>(grid_id)).unwrap_or(true);
    if header(ui, &mut grid, w, t) {
        ui.ctx().data_mut(|d| d.insert_persisted(grid_id, grid));
    }
    ui.add_space(14.0);
    let mut action = None;
    if grid {
        let cols = ((w + 16.0) / (CARD_W + 16.0)).floor().max(1.0) as usize;
        egui::Grid::new("hr-home-recent-grid").spacing(vec2(16.0, 16.0)).show(ui, |ui| {
            for (i, path) in recent.iter().enumerate() {
                let thumb = thumbnail(ui.ctx(), path);
                let resp = grid_card(ui, path, thumb.as_ref(), t, &mut action);
                context_menu(&resp, path, &mut action);
                if (i + 1) % cols == 0 {
                    ui.end_row();
                }
            }
            if drop_card(ui, t) {
                action = Some(Action::OpenDialog);
            }
        });
    } else {
        for path in recent {
            let thumb = thumbnail(ui.ctx(), path);
            let resp = list_row(ui, path, thumb.as_ref(), w, t, &mut action);
            context_menu(&resp, path, &mut action);
        }
    }
    action
}

fn context_menu(resp: &egui::Response, path: &str, action: &mut Option<Action>) {
    resp.context_menu(|ui| {
        if ui.button(tl!("Remove from Recent")).clicked() {
            *action = Some(Action::Remove(path.to_string()));
            ui.close();
        }
        if ui.button(tl!("Clear Recent Files")).clicked() {
            *action = Some(Action::Clear);
            ui.close();
        }
    });
}

/// "Recent" and the 60×28 grid/list switch at the right; true when the view changed.
fn header(ui: &mut egui::Ui, grid: &mut bool, w: f32, t: &Tokens) -> bool {
    let (r, _) = ui.allocate_exact_size(vec2(w, 28.0), Sense::hover());
    let g = ui.painter().layout_no_wrap(tl!("Recent").to_string(), hr_look::semibold(17.0), t.text);
    ui.painter().galley(pos2(r.left(), r.center().y - g.size().y / 2.0), g, t.text);
    let bx = Rect::from_min_size(pos2(r.right() - 60.0, r.top()), vec2(60.0, 28.0));
    ui.painter().rect_filled(bx, 4.0, t.field);
    ui.painter().rect_stroke(bx, 4.0, Stroke::new(1.0, t.field_border), StrokeKind::Inside);
    let mut changed = false;
    for (i, (icon, is_grid, label)) in [("grid", true, tl!("Grid view")), ("list", false, tl!("List view"))].into_iter().enumerate() {
        let b = Rect::from_min_size(pos2(bx.left() + 2.0 + i as f32 * 28.0, bx.top() + 2.0), vec2(28.0, 24.0));
        let resp = ui.interact(b, Id::unique(("hr-home-view", i)), Sense::click());
        let on = *grid == is_grid;
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, label));
        if on {
            ui.painter().rect_filled(b, 3.0, t.hover);
            ui.painter().rect_stroke(b, 3.0, Stroke::new(1.0, t.accent), StrokeKind::Inside);
        }
        hr_look::paint_icon(ui, b, icon, 15.0, if on { t.text } else { t.text_dim });
        if resp.on_hover_text(label).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !on {
            *grid = is_grid;
            changed = true;
        }
    }
    changed
}

fn name_of(path: &str) -> String {
    Path::new(path).file_name().map_or_else(|| path.to_string(), |n| n.to_string_lossy().into_owned())
}

fn folder_of(path: &str) -> String {
    Path::new(path).parent().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default()
}

/// `text` on one line, cut with "…" to `max_w`.
fn elided(ui: &egui::Ui, text: &str, font: egui::FontId, color: Color32, max_w: f32) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple(text.to_owned(), font, color, max_w.max(1.0));
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    ui.painter().layout_job(job)
}

/// `size` fitted inside `bounds`, centred.
fn fit(size: Vec2, bounds: Rect) -> Rect {
    if size.x > 0.0 && size.y > 0.0 {
        let s = (bounds.width() / size.x).min(bounds.height() / size.y);
        Rect::from_center_size(bounds.center(), size * s)
    } else {
        bounds
    }
}

/// The hover "x" that removes a file from Recent.
fn remove_button(ui: &egui::Ui, r: Rect, id: Id, name: &str, dark: bool, t: &Tokens) -> bool {
    let resp = ui.interact(r, id, Sense::click());
    let label = format!("{} {name}", tl!("Remove from Recent"));
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
    if dark {
        ui.painter().rect_filled(r, 10.0, Color32::from_black_alpha(190));
    } else if resp.hovered() {
        ui.painter().rect_filled(r, t.radius_sm, t.hover);
    }
    let color = if resp.hovered() { if dark { Color32::WHITE } else { t.text } } else { t.text_dim };
    hr_look::paint_icon(ui, r, "close", 11.0, color);
    resp.on_hover_text(tl!("Remove from Recent")).clicked()
}

fn grid_card(ui: &mut egui::Ui, path: &str, thumb: Option<&TextureHandle>, t: &Tokens, action: &mut Option<Action>) -> egui::Response {
    let (card, resp) = ui.allocate_exact_size(vec2(CARD_W, CARD_H), Sense::click());
    let hovered = ui.rect_contains_pointer(card);
    let name = name_of(path);
    ui.painter().rect_filled(card, 6.0, t.card);
    ui.painter().rect_stroke(card, 6.0, Stroke::new(1.0, if hovered { t.accent } else { t.card_border }), StrokeKind::Inside);
    let preview = Rect::from_min_size(card.min + vec2(1.0, 1.0), vec2(CARD_W - 2.0, PREVIEW_H));
    ui.painter().rect_filled(preview, CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 }, t.field);
    match thumb {
        Some(tex) => {
            let r = fit(tex.size_vec2(), preview.shrink(8.0));
            ui.painter().image(tex.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        None => hr_look::paint_icon(ui, Rect::from_center_size(preview.center(), Vec2::splat(40.0)), "file", 34.0, t.text_faint),
    }
    let top = preview.bottom() + 8.0;
    let x = card.left() + 14.0;
    let max_w = (card.right() - x - 12.0).max(10.0);
    ui.painter().galley(pos2(x, top), elided(ui, &name, hr_look::semibold(13.0), t.text, max_w), t.text);
    hr_look::paint_icon(ui, Rect::from_center_size(pos2(x + 6.0, top + 28.0), vec2(14.0, 14.0)), "monitor", 12.0, t.text_faint);
    let folder = folder_of(path);
    let folder = if folder.is_empty() { tl!("On your computer").to_string() } else { folder };
    ui.painter().galley(pos2(x + 18.0, top + 22.0), elided(ui, &folder, egui::FontId::proportional(11.0), t.text_faint, max_w - 18.0), t.text_faint);
    let mut removed = false;
    if hovered {
        let r = Rect::from_center_size(pos2(card.right() - 14.0, card.top() + 14.0), vec2(20.0, 20.0));
        removed = remove_button(ui, r, resp.id.with("remove"), &name, true, t);
        if removed {
            *action = Some(Action::Remove(path.to_string()));
        }
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
    let resp = resp.on_hover_text(path).on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.clicked() && !removed {
        *action = Some(Action::Open(path.to_string()));
    }
    resp
}

/// The last grid cell: a hairline box that opens File › Open.
fn drop_card(ui: &mut egui::Ui, t: &Tokens) -> bool {
    let (card, resp) = ui.allocate_exact_size(vec2(CARD_W, CARD_H), Sense::click());
    let hov = ui.rect_contains_pointer(card);
    ui.painter().rect_filled(card, 6.0, if hov { t.hover } else { Color32::TRANSPARENT });
    ui.painter().rect_stroke(card, 6.0, Stroke::new(1.0, if hov { t.accent } else { t.separator }), StrokeKind::Inside);
    let icon = Rect::from_center_size(pos2(card.center().x, card.center().y - 20.0), vec2(36.0, 36.0));
    hr_look::paint_icon(ui, icon, "file", 28.0, if hov { t.text } else { t.text_dim });
    let color = if hov { t.text } else { t.text_faint };
    let mut job = egui::text::LayoutJob::simple(tl!(DROP_HINT).to_string(), egui::FontId::proportional(11.5), color, card.width() - 24.0);
    job.halign = egui::Align::Center;
    let g = ui.painter().layout_job(job);
    ui.painter().galley(pos2(card.center().x, card.center().y + 8.0), g, color);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tl!("Open…")));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tl!("Open…")).clicked()
}

fn list_row(ui: &mut egui::Ui, path: &str, thumb: Option<&TextureHandle>, w: f32, t: &Tokens, action: &mut Option<Action>) -> egui::Response {
    let (row, resp) = ui.allocate_exact_size(vec2(w, ROW_H), Sense::click());
    let hovered = ui.rect_contains_pointer(row);
    let name = name_of(path);
    if hovered {
        ui.painter().rect_filled(row, t.radius_sm, t.hover);
    }
    let close = Rect::from_center_size(pos2(row.right() - 16.0, row.center().y), vec2(22.0, 22.0));
    let right = if hovered { close.left() - 4.0 } else { row.right() - 10.0 };
    let tb = Rect::from_center_size(pos2(row.left() + 18.0, row.center().y), vec2(24.0, 24.0));
    ui.painter().rect_filled(tb, t.radius_sm, t.field);
    match thumb {
        Some(tex) => {
            ui.painter().image(tex.id(), fit(tex.size_vec2(), tb), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        None => hr_look::paint_icon(ui, tb, "file", 14.0, t.text_dim),
    }
    let x = row.left() + 38.0;
    let ng = elided(ui, &name, hr_look::semibold(12.5), t.text, 220.0);
    let nw = ng.size().x;
    ui.painter().galley(pos2(x, row.center().y - ng.size().y / 2.0), ng, t.text);
    let folder = folder_of(path);
    let room = (right - (x + nw + 14.0)).max(0.0);
    if room > 20.0 && !folder.is_empty() {
        let fg = elided(ui, &folder, egui::FontId::proportional(11.5), t.text_faint, room);
        ui.painter().galley(pos2(right - fg.size().x, row.center().y - fg.size().y / 2.0), fg, t.text_faint);
    }
    let mut removed = false;
    if hovered {
        removed = remove_button(ui, close, resp.id.with("remove"), &name, false, t);
        if removed {
            *action = Some(Action::Remove(path.to_string()));
        }
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
    let resp = resp.on_hover_text(path).on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.clicked() && !removed {
        *action = Some(Action::Open(path.to_string()));
    }
    resp
}

// Previews: a native file's embedded preview, else the file read and its first artboard drawn,
// on a background thread, one file at a time. Kept per path and modification time.

/// A preview being made (`None` inside: not done yet), or made (`None`: the file has none).
enum Slot {
    Loading(Arc<Mutex<Option<Option<ColorImage>>>>),
    Ready(Option<TextureHandle>),
}

struct Entry {
    stamp: Option<std::time::SystemTime>,
    slot: Slot,
}

fn cache() -> &'static Mutex<HashMap<String, Entry>> {
    static CACHE: std::sync::OnceLock<Mutex<HashMap<String, Entry>>> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn forget(path: &str) {
    if let Ok(mut c) = cache().lock() {
        c.remove(path);
    }
}

/// The preview of `path`, starting it when there is none yet (and again when the file changed).
fn thumbnail(ctx: &egui::Context, path: &str) -> Option<TextureHandle> {
    if cfg!(target_arch = "wasm32") {
        return None;
    }
    let stamp = std::fs::metadata(path).and_then(|m| m.modified()).ok();
    let mut c = cache().lock().ok()?;
    let fresh = c.get(path).is_some_and(|e| e.stamp == stamp);
    if !fresh {
        let out = Arc::new(Mutex::new(None));
        let (job_out, job_path, job_ctx) = (out.clone(), path.to_string(), ctx.clone());
        let started = std::thread::Builder::new().name("vectorcraft-home-preview".into()).spawn(move || {
            static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
            let _turn = ONE_AT_A_TIME.lock();
            let img = std::panic::catch_unwind(|| load_preview(&job_path)).ok().flatten();
            if let Ok(mut o) = job_out.lock() {
                *o = Some(img);
            }
            job_ctx.request_repaint();
        });
        let slot = if started.is_ok() { Slot::Loading(out) } else { Slot::Ready(None) };
        c.insert(path.to_string(), Entry { stamp, slot });
    }
    let entry = c.get_mut(path)?;
    if let Slot::Loading(out) = &entry.slot {
        let done = out.lock().ok().and_then(|mut o| o.take());
        if let Some(img) = done {
            let tex = img.map(|img| ctx.load_texture(format!("hr-home-preview:{path}"), img, TextureOptions::LINEAR));
            entry.slot = Slot::Ready(tex);
        }
    }
    match &entry.slot {
        Slot::Ready(tex) => tex.clone(),
        Slot::Loading(_) => None,
    }
}

/// Read `path` and make its preview: the PNG a native file carries, else its first artboard drawn
/// on white. Files over 200 MB are left without one.
fn load_preview(path: &str) -> Option<ColorImage> {
    if std::fs::metadata(path).ok()?.len() > 200 * 1024 * 1024 {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    if let Some(png) = vectorcraft_format::preview(&bytes)
        && let Ok(img) = craft_image_codecs::decode_as(craft_image_codecs::Format::Png, &png)
    {
        return Some(ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], &img.to_rgba8()));
    }
    let loaded = vectorcraft_engine::cmd::fileio::load(path, &bytes).ok()?;
    let doc = &loaded.doc;
    let region = doc.artboards.first()?.rect;
    let side = region.width().max(region.height());
    if side <= 0.0 {
        return None;
    }
    let scale = (THUMB / side).min(4.0);
    let r = vectorcraft_render::Renderer::new().render_region(doc, region, scale, true);
    if r.width == 0 || r.height == 0 {
        return None;
    }
    Some(ColorImage::from_rgba_unmultiplied([r.width as usize, r.height as usize], &r.to_straight()))
}
