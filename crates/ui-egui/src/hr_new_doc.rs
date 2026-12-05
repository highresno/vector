//! fork: Photo's New Document (UPSTREAM.md › New Document like Photo). File › New (Ctrl+N) opens
//! this dialog instead of upstream's: cards on the left (Square, Full HD, the last document made,
//! the presets saved with Add), Preset Details on the right with only the settings a vector
//! document needs. The Home screen shows the same cards ([`home_presets`]); one click there
//! creates the document. Everything runs through `file.new` and `file.newPresets.*`, as the
//! upstream dialog does, so automation sees the same commands.

use egui::{Align2, Color32, CornerRadius, Id, Rect, RichText, Sense, Stroke, StrokeKind, pos2, vec2};
use serde_json::{Map, Value, json};
use vectorcraft_doc::{Background, ColorMode, Unit};
use vectorcraft_engine::cmd::newdoc::{self, DocSettings, MAX_ARTBOARDS, RASTER_PPI};

use crate::VectorcraftApp;
use crate::hr_look::{self, Tokens};

/// The fields `file.new` takes from the dialog (upstream `new_document::PARAMS` less `preset`:
/// every setting is sent as it is).
const PARAMS: [&str; 12] = [
    "width",
    "height",
    "units",
    "artboards",
    "artboardLayout",
    "bleed",
    "backgroundContents",
    "colorMode",
    "rasterEffectsPpi",
    "previewMode",
    "alignNewObjectsToPixelGrid",
    "profile",
];

/// Magnus's sizes, in pixels, like Photo's `FORK_PRESETS`.
const PRESETS: [(&str, f64, f64); 2] = [("Square", 1024.0, 1024.0), ("Full HD", 1920.0, 1080.0)];

/// The screen preset the two sizes take their other settings from (RGB, 72 ppi, pixel grid).
const SCREEN_BASE: &str = "Web 1920×1080";

/// Width of the card column and of Preset Details, and the gap between cards.
const CARDS_W: f32 = 560.0;
const DETAILS_W: f32 = 270.0;
const GAP: f32 = 16.0;

/// A card: one of [`PRESETS`], the last document made, or a saved preset.
#[derive(Clone)]
enum Card {
    Builtin(&'static str, DocSettings),
    Recent(DocSettings),
    Saved(DocSettings),
}

impl Card {
    fn settings(&self) -> &DocSettings {
        match self {
            Card::Builtin(_, s) | Card::Recent(s) | Card::Saved(s) => s,
        }
    }

    fn label(&self) -> String {
        match self {
            Card::Builtin(name, _) => tl!(name).to_string(),
            Card::Recent(_) => tl!("Last used").to_string(),
            Card::Saved(s) => s.name.clone(),
        }
    }

    /// "1920 × 1080 px · RGB".
    fn size_line(&self) -> String {
        let s = self.settings();
        let mode = if s.color_mode == ColorMode::Cmyk { "CMYK" } else { "RGB" };
        format!("{} · {mode}", s.size_label())
    }
}

/// One of [`PRESETS`] as settings.
fn builtin(app: &VectorcraftApp, w: f64, h: f64) -> DocSettings {
    let base = newdoc::find(&app.session, SCREEN_BASE).unwrap_or_default();
    DocSettings { name: "Custom".into(), width: w, height: h, units: Unit::Pixels, artboards: 1, ..base }
}

/// The cards, in order: [`PRESETS`], Last used, saved presets.
fn cards(app: &VectorcraftApp) -> Vec<Card> {
    let mut cards: Vec<Card> = PRESETS.iter().map(|(name, w, h)| Card::Builtin(name, builtin(app, *w, *h))).collect();
    cards.extend(app.session.prefs.recent_new_docs.first().cloned().map(Card::Recent));
    cards.extend(app.session.prefs.new_doc_presets.iter().cloned().map(Card::Saved));
    cards
}

/// The `file.new` params of `s`, named `title`.
fn params(s: &DocSettings, title: &str) -> Value {
    let Value::Object(all) = s.to_json() else { return json!({}) };
    let mut p: Map<String, Value> = PARAMS.iter().filter_map(|k| Some((k.to_string(), all.get(*k)?.clone()))).collect();
    if s.profile.is_none() {
        p.remove("profile");
    }
    p.insert("name".into(), json!(title));
    Value::Object(p)
}

/// Create the document, as the upstream dialog's Create does.
fn create(app: &mut VectorcraftApp, s: &DocSettings, title: &str) -> Result<(), String> {
    let r = app.run("file.new", params(s, title))?;
    report_profile(app, &r);
    Ok(())
}

/// Say in the status line when `file.new` reports a profile it could not read or unusable colour
/// profiles (as upstream `new_document::report_profile`).
fn report_profile(app: &mut VectorcraftApp, r: &Value) {
    if let Some(e) = r.get("profileError") {
        let (name, reason) = (e["profile"].as_str().unwrap_or_default(), e["reason"].as_str().unwrap_or_default());
        app.status(format!("The {name} profile could not be read, so the new document has the default settings: {reason}"));
    } else if let Some(w) = r["warnings"].as_array().filter(|w| !w.is_empty()) {
        app.status(w.iter().filter_map(Value::as_str).collect::<Vec<_>>().join("; "));
    }
}

/// The open dialog's state (egui temp data while it shows).
#[derive(Clone)]
struct State {
    title: String,
    s: DocSettings,
    /// The card the settings came from, until a field is edited.
    picked: Option<usize>,
    /// The Name field was focused and selected (first frame).
    focused: bool,
    error: Option<String>,
}

fn state_id() -> Id {
    Id::unique("hr-new-document")
}

/// File › New: show the dialog on the last document's settings (or Square). Always true: the
/// caller skips the upstream dialog.
pub(crate) fn open(app: &mut VectorcraftApp) -> bool {
    let Some(ctx) = app.ui_ctx.clone() else { return false };
    let all = cards(app);
    let picked = all.iter().position(|c| matches!(c, Card::Recent(_))).unwrap_or(0);
    let s = all.get(picked).map(|c| c.settings().clone()).unwrap_or_default();
    let st = State { title: app.session.peek_untitled(), s, picked: Some(picked), focused: false, error: None };
    ctx.data_mut(|d| d.insert_temp(state_id(), st));
    ctx.request_repaint();
    true
}

/// Whether the dialog is showing.
pub(crate) fn is_open(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<State>(state_id()).is_some())
}

/// Field look: Photo's fields (filled, hairline edge, accent when active), on raw egui widgets.
fn field_style(ui: &mut egui::Ui, t: &Tokens) {
    let r = CornerRadius::same(t.radius_sm.round() as u8);
    let v = &mut ui.style_mut().visuals;
    v.extreme_bg_color = t.field;
    v.text_edit_bg_color = Some(t.field);
    v.selection.bg_fill = t.accent_soft;
    v.selection.stroke = Stroke::new(1.0, t.accent);
    v.override_text_color = Some(t.text);
    for (w, edge) in [
        (&mut v.widgets.inactive, t.field_border),
        (&mut v.widgets.hovered, t.text_faint),
        (&mut v.widgets.active, t.accent),
        (&mut v.widgets.open, t.accent),
    ] {
        w.bg_fill = t.field;
        w.weak_bg_fill = t.field;
        w.bg_stroke = Stroke::new(1.0, edge);
        w.corner_radius = r;
        w.fg_stroke.color = t.text;
        w.expansion = 0.0;
    }
    v.widgets.noninteractive.fg_stroke.color = t.text_dim;
    let s = ui.spacing_mut();
    s.interact_size.y = 26.0;
    s.button_padding = vec2(8.0, 4.0);
    s.item_spacing = vec2(8.0, 4.0);
}

fn small_label(ui: &mut egui::Ui, t: &Tokens, s: &str) {
    ui.label(RichText::new(s).size(11.5).color(t.text_dim));
}

/// A dialog button: primary (filled) or secondary, 30 pt tall.
fn button(ui: &mut egui::Ui, t: &Tokens, label: &str, primary: bool, min_w: f32) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(label.to_owned(), hr_look::medium(13.0), t.text);
    let size = vec2((galley.size().x + 28.0).max(min_w), 30.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    let (bg, fg) = if primary { (t.primary_bg, t.primary_text) } else { (t.field, t.text) };
    let bg = if resp.is_pointer_button_down_on() {
        bg.gamma_multiply(0.8)
    } else if resp.hovered() {
        if primary { bg.gamma_multiply(0.9) } else { t.hover }
    } else {
        bg
    };
    ui.painter().rect_filled(rect, t.radius_sm, bg);
    if !primary {
        ui.painter().rect_stroke(rect, t.radius_sm, Stroke::new(1.0, t.field_border), StrokeKind::Inside);
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(rect.expand(2.0), t.radius_sm + 2.0, Stroke::new(2.0, t.accent), StrokeKind::Outside);
    }
    let text = ui.painter().layout_no_wrap(label.to_owned(), hr_look::medium(13.0), fg);
    ui.painter().galley(rect.center() - text.size() / 2.0, text, fg);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A 26 pt icon toggle (Orientation).
fn icon_toggle(ui: &mut egui::Ui, t: &Tokens, icon: &'static str, on: bool, tip: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, tip));
    if on {
        ui.painter().rect_filled(rect, t.radius_sm, t.accent_soft);
        ui.painter().rect_stroke(rect, t.radius_sm, Stroke::new(1.0, t.accent_border), StrokeKind::Inside);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, t.radius_sm, t.hover);
    }
    hr_look::paint_icon(ui, rect, icon, 16.0, if on { t.accent_text } else { t.text_dim });
    resp.on_hover_text(tip)
}

/// A preset card's title, centred in `width`: at most two lines, the rest elided.
fn card_title(painter: &egui::Painter, title: &str, width: f32, color: Color32) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple(title.to_owned(), egui::FontId::proportional(12.0), color, width);
    job.wrap.max_rows = 2;
    job.halign = egui::Align::Center;
    painter.layout_job(job)
}

/// A page outline with the preset's aspect ratio.
fn page_icon(ui: &egui::Ui, r: Rect, w: f64, h: f64, t: &Tokens) {
    let s = 30.0 / w.max(h).max(1.0) as f32;
    let page = Rect::from_center_size(r.center(), vec2((w as f32 * s).max(3.0), (h as f32 * s).max(3.0)));
    ui.painter().rect_stroke(page, 1.0, Stroke::new(1.2, t.text_dim), StrokeKind::Inside);
}

/// Paint card `c` in `r`: page outline, title and size line (`dy` moves the content up).
fn paint_card(ui: &egui::Ui, t: &Tokens, r: Rect, c: &Card, fill: Color32, dy: f32) {
    ui.painter().rect_filled(r, t.radius, fill);
    let mid = r.center().y;
    let s = c.settings();
    page_icon(ui, Rect::from_center_size(pos2(r.center().x, mid - 30.0 + dy), vec2(40.0, 40.0)), s.width, s.height, t);
    let title = card_title(ui.painter(), &c.label(), r.width() - 12.0, t.text);
    ui.painter().galley(pos2(r.center().x, mid + 18.0 + dy - title.size().y / 2.0), title, t.text);
    ui.painter().text(pos2(r.center().x, mid + 44.0 + dy), Align2::CENTER_CENTER, c.size_line(), egui::FontId::proportional(11.0), t.text_faint);
}

/// Right-click › Delete on a saved preset's card.
fn delete_menu(resp: &egui::Response, c: &Card, delete: &mut Option<String>) {
    if let Card::Saved(s) = c {
        resp.context_menu(|ui| {
            if ui.button(tl!("Delete")).clicked() {
                *delete = Some(s.name.clone());
                ui.close();
            }
        });
    }
}

/// Draw the dialog while it is open (each frame, after the other dialogs).
pub(crate) fn show(app: &mut VectorcraftApp, ctx: &egui::Context) {
    let Some(mut st) = ctx.data(|d| d.get_temp::<State>(state_id())) else { return };
    let t = Tokens::get(ctx);
    let frame = egui::Frame::new()
        .fill(t.card)
        .stroke(Stroke::new(1.0, t.card_border))
        .corner_radius(CornerRadius::same(t.radius_lg.round() as u8))
        .inner_margin(20)
        .shadow(egui::Shadow { offset: [0, 10], blur: 32, spread: 0, color: t.shadow });
    let mut outcome: Option<bool> = None;
    let all = cards(app);
    let mut delete: Option<String> = None;
    let mut add = false;
    let modal = egui::Modal::new(Id::unique("hr-new-document-modal")).frame(frame).backdrop_color(Color32::from_black_alpha(70)).show(ctx, |ui| {
        field_style(ui, &t);
        ui.set_width(CARDS_W + 24.0 + DETAILS_W);
        // Title row with a close box.
        ui.horizontal(|ui| {
            ui.label(RichText::new(tl!("New Document")).font(hr_look::semibold(15.0)).color(t.text));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (r, resp) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
                if resp.hovered() {
                    ui.painter().rect_filled(r, t.radius_sm, t.hover);
                }
                hr_look::paint_icon(ui, r, "close", 14.0, if resp.hovered() { t.text } else { t.text_dim });
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tl!("Close")));
                if resp.on_hover_text(tl!("Close")).clicked() {
                    outcome = Some(false);
                }
            });
        });
        ui.add_space(4.0);
        let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
        ui.painter().hline(line.x_range(), line.center().y, Stroke::new(1.0, t.separator));
        ui.add_space(12.0);
        body(app, ui, &t, &mut st, &all, &mut delete, &mut add, &mut outcome);
        ui.add_space(16.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            if button(ui, &t, tl!("Create"), true, 84.0).clicked() {
                outcome = Some(true);
            }
            if button(ui, &t, tl!("Close"), false, 84.0).clicked() {
                outcome = Some(false);
            }
        });
    });
    let popup_open = egui::Popup::is_any_open(ctx);
    if outcome.is_none() && !popup_open && ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
        outcome = Some(true);
    }
    if outcome.is_none() && !popup_open && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
        outcome = Some(false);
    }
    let _ = modal;
    if add {
        st.error = save_preset(app, &st).err();
    }
    if let Some(name) = delete
        && let Err(e) = app.run("file.newPresets.delete", json!({ "name": name }))
    {
        st.error = Some(e);
    }
    match outcome {
        Some(true) => match create(app, &st.s, &st.title) {
            Ok(()) => return ctx.data_mut(|d| d.remove::<State>(state_id())),
            Err(e) => st.error = Some(e),
        },
        Some(false) => return ctx.data_mut(|d| d.remove::<State>(state_id())),
        None => {}
    }
    ctx.data_mut(|d| d.insert_temp(state_id(), st));
}

/// Preset Details › Add: save the settings as a preset named after the Name field (one of the same
/// name is replaced).
fn save_preset(app: &mut VectorcraftApp, st: &State) -> Result<Value, String> {
    let name = st.title.trim().to_string();
    if app.session.prefs.new_doc_presets.iter().any(|p| p.name.eq_ignore_ascii_case(&name)) {
        app.run("file.newPresets.delete", json!({ "name": name }))?;
    }
    let mut p = params(&st.s, &name);
    if let Value::Object(m) = &mut p {
        m.insert("name".into(), json!(name));
    }
    app.run("file.newPresets.save", p)
}

/// Cards on the left, Preset Details on the right.
#[allow(clippy::too_many_arguments)]
fn body(
    app: &VectorcraftApp,
    ui: &mut egui::Ui,
    t: &Tokens,
    st: &mut State,
    all: &[Card],
    delete: &mut Option<String>,
    add: &mut bool,
    outcome: &mut Option<bool>,
) {
    let details_h_id = Id::unique("hr-new-document-details-h");
    let details_h = ui.ctx().data(|d| d.get_temp::<f32>(details_h_id)).unwrap_or(420.0).clamp(300.0, 900.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.vertical(|ui| {
            ui.set_width(CARDS_W);
            ui.spacing_mut().item_spacing.y = 0.0;
            let rows = all.len().div_ceil(2).clamp(2, 3) as f32;
            let card = vec2((CARDS_W - GAP) / 2.0, ((details_h - GAP * (rows - 1.0)) / rows).floor());
            egui::ScrollArea::vertical().id_salt("hr-nd-cards").max_height(details_h).auto_shrink([false, true]).show(ui, |ui| {
                for (i, row) in all.chunks(2).enumerate() {
                    if i > 0 {
                        ui.add_space(GAP);
                    }
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = GAP;
                        for (j, c) in row.iter().enumerate() {
                            let index = i * 2 + j;
                            let (r, resp) = ui.allocate_exact_size(card, Sense::click());
                            let label = c.label();
                            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, st.picked == Some(index), &label));
                            let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(format!("{label} · {}", c.size_line()));
                            let on = st.picked == Some(index);
                            let fill = if on {
                                t.accent_soft
                            } else if resp.hovered() {
                                t.hover
                            } else {
                                t.field
                            };
                            paint_card(ui, t, r, c, fill, 0.0);
                            if on {
                                ui.painter().rect_stroke(r, t.radius, Stroke::new(1.5, t.accent), StrokeKind::Inside);
                            }
                            delete_menu(&resp, c, delete);
                            if resp.clicked() {
                                st.s = c.settings().clone();
                                st.picked = Some(index);
                                st.error = None;
                            }
                            if resp.double_clicked() {
                                *outcome = Some(true);
                            }
                        }
                    });
                }
            });
        });
        ui.add_space(24.0);
        ui.vertical(|ui| {
            ui.set_width(DETAILS_W);
            let top = ui.min_rect().top();
            details(app, ui, t, st, add);
            let h = ui.min_rect().bottom() - top;
            if (h - details_h).abs() > 0.5 {
                ui.ctx().data_mut(|d| d.insert_temp(details_h_id, h));
                ui.ctx().request_repaint();
            }
        });
    });
}

/// Preset Details: Name + Add, Width/Height + Units, Orientation, Artboards, Color Mode, Raster
/// Effects, Background Contents.
fn details(app: &VectorcraftApp, ui: &mut egui::Ui, t: &Tokens, st: &mut State, add: &mut bool) {
    ui.label(RichText::new(tl!("PRESET DETAILS")).size(11.0).color(t.text_faint));
    ui.add_space(4.0);
    let mut edited = false;
    let (name, add_clicked) = ui
        .horizontal(|ui| {
            let out = egui::TextEdit::singleline(&mut st.title).desired_width(190.0).font(egui::FontId::proportional(15.0)).show(ui);
            let add = button(ui, t, tl!("Add"), false, 52.0).on_hover_text(tl!("Save these settings as a preset with this name")).clicked();
            (out, add)
        })
        .inner;
    let name_resp = name.response.clone();
    // Open with the name selected, so typing replaces it.
    if !st.focused {
        st.focused = true;
        name_resp.request_focus();
        let mut state = name.state;
        let len = st.title.chars().count();
        state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(len))));
        state.store(ui.ctx(), name_resp.id);
    }
    if add_clicked {
        *add = true;
    }
    if let Some(e) = &st.error {
        ui.add(egui::Label::new(RichText::new(e).size(11.0).color(t.warning)).wrap().selectable(true));
    }
    ui.add_space(8.0);
    let unit = st.s.units;
    let side = |ui: &mut egui::Ui, pt: &mut f64, label: &str| -> bool {
        let mut v = unit.from_pt(*pt);
        let r = ui.add_sized(
            vec2(110.0, 26.0),
            egui::DragValue::new(&mut v)
                .range(unit.from_pt(0.01)..=unit.from_pt(16_000.0))
                .speed(1.0)
                .max_decimals(3)
                .suffix(format!(" {}", unit.suffix())),
        );
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::SpinButton, true, label));
        if r.changed() {
            *pt = unit.to_pt(v);
            return true;
        }
        false
    };
    small_label(ui, t, tl!("Width"));
    ui.horizontal(|ui| {
        edited |= side(ui, &mut st.s.width, tl!("Width"));
        let mut u = st.s.units;
        egui::ComboBox::from_id_salt("hr-nd-units").width(120.0).selected_text(tl!(u.label())).show_ui(ui, |ui| {
            for choice in Unit::ALL {
                ui.selectable_value(&mut u, choice, tl!(choice.label()));
            }
        });
        if u != st.s.units {
            st.s.units = u;
            edited = true;
        }
    });
    small_label(ui, t, tl!("Height"));
    ui.horizontal(|ui| {
        edited |= side(ui, &mut st.s.height, tl!("Height"));
        ui.add_space(6.0);
        small_label(ui, t, tl!("Orientation"));
        let (w, h) = (st.s.width, st.s.height);
        for (icon, portrait, tip) in [("orientation_portrait", true, tl!("Portrait")), ("orientation_landscape", false, tl!("Landscape"))] {
            if icon_toggle(ui, t, icon, (h > w) == portrait, tip).clicked() && (h > w) != portrait && w != h {
                std::mem::swap(&mut st.s.width, &mut st.s.height);
                edited = true;
            }
        }
    });
    ui.add_space(4.0);
    small_label(ui, t, tl!("Artboards"));
    let mut boards = st.s.artboards;
    let r = ui.add_sized(vec2(110.0, 26.0), egui::DragValue::new(&mut boards).range(1..=MAX_ARTBOARDS).speed(0.1));
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::SpinButton, true, tl!("Artboards")));
    if r.changed() {
        st.s.artboards = boards;
        edited = true;
    }
    ui.add_space(4.0);
    small_label(ui, t, tl!("Color Mode"));
    let mut mode = st.s.color_mode;
    let mode_label = |m: ColorMode| if m == ColorMode::Cmyk { tl!("CMYK Color") } else { tl!("RGB Color") };
    egui::ComboBox::from_id_salt("hr-nd-mode").width(240.0).selected_text(mode_label(mode)).show_ui(ui, |ui| {
        for m in [ColorMode::Rgb, ColorMode::Cmyk] {
            ui.selectable_value(&mut mode, m, mode_label(m));
        }
    });
    if mode != st.s.color_mode {
        st.s.color_mode = mode;
        edited = true;
    }
    ui.add_space(4.0);
    small_label(ui, t, tl!("Raster Effects"));
    let mut ppi = st.s.raster_effects_ppi;
    let shown = RASTER_PPI.iter().find(|(v, _)| (*v - ppi).abs() < 0.5).map_or_else(|| format!("{ppi} ppi"), |(_, l)| tl!(l).to_string());
    egui::ComboBox::from_id_salt("hr-nd-ppi").width(240.0).selected_text(shown).show_ui(ui, |ui| {
        for (v, l) in RASTER_PPI {
            ui.selectable_value(&mut ppi, v, tl!(l));
        }
    });
    if (ppi - st.s.raster_effects_ppi).abs() > f64::EPSILON {
        st.s.raster_effects_ppi = ppi;
        edited = true;
    }
    ui.add_space(4.0);
    small_label(ui, t, tl!("Background Contents"));
    ui.horizontal(|ui| {
        let mut bg = st.s.background;
        let bg_label = |b: Background| if b == Background::White { tl!("White") } else { tl!("Transparent") };
        egui::ComboBox::from_id_salt("hr-nd-bg").width(240.0 - 28.0).selected_text(bg_label(bg)).show_ui(ui, |ui| {
            for b in [Background::Transparent, Background::White] {
                ui.selectable_value(&mut bg, b, bg_label(b));
            }
        });
        if bg != st.s.background {
            st.s.background = bg;
            edited = true;
        }
        let (r, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
        if bg == Background::White {
            ui.painter().rect_filled(r, 2.0, Color32::WHITE);
        } else {
            checker(ui.painter(), r);
        }
        ui.painter().rect_stroke(r, 2.0, Stroke::new(1.0, t.field_border), StrokeKind::Inside);
    });
    let _ = app;
    if edited {
        st.picked = None;
        st.s.name = "Custom".into();
        st.error = None;
    }
}

/// A transparency checkerboard in `r`.
fn checker(p: &egui::Painter, r: Rect) {
    let cell = 5.5;
    p.rect_filled(r, 2.0, Color32::from_gray(255));
    let (cols, rows) = ((r.width() / cell).ceil() as i32, (r.height() / cell).ceil() as i32);
    for y in 0..rows {
        for x in 0..cols {
            if (x + y) % 2 == 1 {
                let c = Rect::from_min_size(pos2(r.left() + x as f32 * cell, r.top() + y as f32 * cell), vec2(cell, cell)).intersect(r);
                p.rect_filled(c, 0.0, Color32::from_gray(204));
            }
        }
    }
}

/// The cards as a row on the Home screen, under "NEW DOCUMENT": one click creates the document.
pub(crate) fn home_presets(app: &mut VectorcraftApp, ui: &mut egui::Ui, width: f32) {
    let t = Tokens::get(ui.ctx());
    let all = cards(app);
    let mut delete: Option<String> = None;
    ui.label(RichText::new(tl!("NEW DOCUMENT")).size(11.0).color(t.text_faint));
    ui.add_space(8.0);
    let card = vec2(((width - 3.0 * GAP) / 4.0).clamp(140.0, 240.0), 150.0);
    let mut picked: Option<usize> = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(GAP, GAP);
        for (i, c) in all.iter().enumerate() {
            let (r, resp) = ui.allocate_exact_size(card, Sense::click());
            let label = c.label();
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
            let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            paint_card(ui, &t, r, c, if resp.hovered() { t.hover } else { t.field }, 2.0);
            delete_menu(&resp, c, &mut delete);
            if resp.clicked() {
                picked = Some(i);
            }
        }
    });
    if let Some(name) = delete
        && let Err(e) = app.run("file.newPresets.delete", json!({ "name": name }))
    {
        app.status(e);
    }
    if let Some(c) = picked.and_then(|i| all.get(i)) {
        let title = app.session.peek_untitled();
        if let Err(e) = create(app, c.settings(), &title) {
            app.status(e);
        }
    }
}
