//! fork: Photo's tool pointers (UPSTREAM.md › Tool icon cursors). On the canvas a tool shows a
//! small modern arrow (or, with General › Crosshair Pointer with Tool Icon, a small crosshair)
//! with the tool's toolbar icon in a white box below and to the right of it. The click lands on
//! the arrow's tip (the crosshair's centre). As in Photo the arrow is an OS cursor bitmap, so it
//! moves with the hardware pointer, and the icon box is painted by the app beside it, fading out
//! while a mouse button is held and back in on release. Pointers that say
//! something (Pen +/−, copy, resize and rotate, type, hand, zoom, eyedropper, brush outlines)
//! keep upstream's.
//!
//! How it gets out: the canvas asks for [`MARKER`] in place of its cursor and notes the bitmap it
//! wants; a plugin's output hook, which runs after the framework has settled the frame's cursor,
//! swaps the marker for the arrow bitmap. When anything else (a panel, a resize handle) wins the
//! cursor, the marker is not in the output and nothing is swapped.

use std::sync::Arc;

use craft::behavior as cb;
use egui::{CursorIcon, CustomCursorImage, Vec2, vec2};
use vectorcraft_tools::Cursor;

/// The system cursor the canvas asks for while it wants the boxed pointer (`Cell`, which nothing
/// else here uses), as it reaches the output.
const MARKER: CursorIcon = CursorIcon::Cell;

/// The lead pointer, in points: a rounded arrowhead (no tail) with its tip at `ARROW_TIP`, or a
/// crosshair centred on `CROSS_CENTRE` (Photo's, picked by Magnus in the cursor lab).
const ARROW: &str =
    "M3.1 2.3C2.5 2 1.9 2.6 2.2 3.2L8.3 17.6C8.6 18.3 9.6 18.2 9.8 17.5L11.4 11.9C11.5 11.5 11.8 11.2 12.2 11.1L17.8 9.5C18.5 9.3 18.6 8.3 17.9 8Z";
const ARROW_TIP: Vec2 = vec2(2.4, 2.4);
const CROSS: &str = "M7 0.8V5M7 9V13.2M0.8 7H5M9 7H13.2";
const CROSS_CENTRE: Vec2 = vec2(7.0, 7.0);
/// The icon box: side, corner radius, the icon inside it, and how far it sits from the pointer.
const BOX: f32 = 28.0;
const BOX_RADIUS: f32 = 6.0;
const BOX_ICON: f32 = 19.0;
const BOX_DISTANCE: f32 = 6.0;
const INK: &str = "#111111";
/// The largest cursor bitmap side the OS takes.
const MAX_SIDE: f32 = 256.0;

/// How long the icon box takes to fade out on a press and back in on release, in seconds.
const FADE: f32 = 0.12;

/// What the canvas wants: the crosshair lead or the arrow, and the pass it was asked in.
#[derive(Clone, Copy)]
struct Wanted {
    cross: bool,
    pass: u64,
}

fn wanted_id() -> egui::Id {
    egui::Id::unique("hr-cursor-wanted")
}

/// Whether the engine cursor `c` is a plain one the boxed pointer replaces.
fn plain(c: Cursor) -> bool {
    matches!(
        c,
        Cursor::Arrow
            | Cursor::ArrowHollow
            | Cursor::Crosshair
            | Cursor::Pen
            | Cursor::PenDrawing
            | Cursor::Curvature
            | Cursor::Knife
            | Cursor::Slice
            | Cursor::SliceSelect
            | Cursor::Width
            | Cursor::Blend
            | Cursor::ShapeBuilder
            | Cursor::LivePaintBucket
            | Cursor::SmartPen
    ) || c.stand_in() == Some(Cursor::Crosshair)
}

/// Whether `name` is a registered app icon.
fn has_icon(name: &str) -> bool {
    crate::icon_huge::ICONS.iter().any(|(n, _)| *n == name)
}

/// The canvas's cursor for `tool` showing the engine cursor `c`: the marker for the arrow bitmap
/// when `c` is plain and the tool has an icon, with the icon box painted beside the pointer; else
/// `None` (upstream's cursor).
pub(crate) fn boxed(ctx: &egui::Context, tool: &str, c: Cursor, crosshair: bool) -> Option<cb::Cursor> {
    if cfg!(target_arch = "wasm32") || ctx.viewport_id() != egui::ViewportId::ROOT || !plain(c) {
        return None;
    }
    let icon = crate::icons::tool_icon(vectorcraft_tools::tool_info(tool)?.icon);
    if !has_icon(icon) {
        return None;
    }
    let at = ctx.input(|i| i.pointer.hover_pos())?;
    ensure_plugin(ctx);
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(wanted_id(), Wanted { cross: crosshair, pass }));
    // Once a pass, however often the canvas asks.
    let painted = egui::Id::unique("hr-cursor-painted");
    if ctx.data(|d| d.get_temp::<u64>(painted)) != Some(pass) {
        ctx.data_mut(|d| d.insert_temp(painted, pass));
        paint_box(ctx, icon, crosshair, at);
    }
    Some(cb::Cursor::System(cb::CursorIcon::Cell))
}

/// The icon box, painted above everything beside the click point `at`. It fades out while any
/// mouse button is down (a drag, a marquee, a move) and back in on release, as in Photo.
fn paint_box(ctx: &egui::Context, name: &'static str, cross: bool, at: egui::Pos2) {
    let shown = ctx.animate_bool_with_time(egui::Id::unique("hr-cursor-box"), !ctx.input(|i| i.pointer.any_down()), FADE);
    if shown <= 0.0 {
        return;
    }
    let (hot, corner) = layout(cross);
    let origin = at - hot;
    let area = egui::Area::new(egui::Id::unique("hr-cursor-area")).order(egui::Order::Tooltip).fixed_pos(origin).constrain(false).interactable(false);
    area.show(ctx, |ui| {
        ui.multiply_opacity(shown);
        let r = egui::Rect::from_min_size(origin + corner, Vec2::splat(BOX));
        let painter = ui.painter();
        painter.rect_stroke(r.expand(0.5), BOX_RADIUS + 0.5, egui::Stroke::new(1.0, egui::Color32::from_white_alpha(150)), egui::StrokeKind::Outside);
        painter.rect(r, BOX_RADIUS, egui::Color32::WHITE, egui::Stroke::new(1.0, egui::Color32::from_black_alpha(140)), egui::StrokeKind::Inside);
        crate::hr_look::paint_icon(ui, r, name, BOX_ICON, egui::Color32::from_rgb(0x11, 0x11, 0x11));
    });
}

/// Swaps the marker for the arrow bitmap once the frame's cursor is settled.
struct Swap;

impl egui::Plugin for Swap {
    fn debug_name(&self) -> &'static str {
        "hr-cursor"
    }

    fn output_hook(&mut self, ctx: &egui::Context, output: &mut egui::FullOutput) {
        if output.platform_output.cursor_icon != MARKER {
            return;
        }
        // The hook runs after the pass has ended, which has already counted it.
        let now = ctx.cumulative_pass_nr();
        let wanted = ctx.data(|d| d.get_temp::<Wanted>(wanted_id())).filter(|w| w.pass + 1 >= now);
        let scale = if ctx.os() == egui::os::OperatingSystem::Mac { ctx.zoom_factor() } else { ctx.pixels_per_point() };
        match wanted.and_then(|w| cached(ctx, w.cross, scale)) {
            Some(image) => {
                output.platform_output.cursor_image = Some(image);
                output.platform_output.cursor_icon = CursorIcon::Default;
            }
            None => output.platform_output.cursor_icon = CursorIcon::Default,
        }
    }
}

fn ensure_plugin(ctx: &egui::Context) {
    if ctx.plugin_opt::<Swap>().is_none() {
        ctx.add_plugin(Swap);
    }
}

#[derive(Clone, Default)]
struct Cache(Vec<(bool, u32, Option<CustomCursorImage>)>);

/// One arrow (or crosshair) bitmap per style and density, failures included so a broken SVG isn't
/// retried every frame.
fn cached(ctx: &egui::Context, cross: bool, scale: f32) -> Option<CustomCursorImage> {
    let id = egui::Id::unique("hr-cursor-cache");
    let key = scale.to_bits();
    if let Some(hit) = ctx.data_mut(|d| d.get_temp_mut_or_default::<Cache>(id).0.iter().find(|(c, k, _)| *c == cross && *k == key).map(|(.., i)| i.clone())) {
        return hit;
    }
    let image = rasterize(cross, scale);
    ctx.data_mut(|d| {
        let cache = d.get_temp_mut_or_default::<Cache>(id);
        if cache.0.len() >= 16 {
            cache.0.clear();
        }
        cache.0.push((cross, key, image.clone()));
    });
    image
}

/// The click point and the box's top-left corner, in points from the pointer's origin.
fn layout(cross: bool) -> (Vec2, Vec2) {
    if cross { (CROSS_CENTRE, CROSS_CENTRE + Vec2::splat(8.0 + BOX_DISTANCE)) } else { (ARROW_TIP, ARROW_TIP + vec2(10.0, 12.0) + Vec2::splat(BOX_DISTANCE)) }
}

/// The arrow (or crosshair) as a cursor bitmap at `scale` pixels per point, hotspot on its tip
/// (centre).
pub(crate) fn rasterize(cross: bool, scale: f32) -> Option<CustomCursorImage> {
    if !scale.is_finite() || scale <= 0.0 || scale > 16.0 {
        return None;
    }
    let (hot, _) = layout(cross);
    let side_pt: f32 = if cross { 14.0 } else { 20.0 };
    let side = (side_pt * scale).ceil();
    if side < 1.0 || side > MAX_SIDE {
        return None;
    }
    let lead = if cross {
        format!(
            "<path d=\"{CROSS}\" stroke=\"#ffffff\" stroke-width=\"3\" stroke-linecap=\"round\" fill=\"none\"/><path d=\"{CROSS}\" stroke=\"{INK}\" stroke-width=\"1.2\" stroke-linecap=\"round\" fill=\"none\"/><circle cx=\"7\" cy=\"7\" r=\"0.9\" fill=\"{INK}\"/>"
        )
    } else {
        format!("<path d=\"{ARROW}\" fill=\"#ffffff\" stroke=\"{INK}\" stroke-width=\"1.5\" stroke-linejoin=\"round\"/>")
    };
    let svg = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{side}\" height=\"{side}\" viewBox=\"0 0 {side_pt} {side_pt}\">{lead}</svg>");
    let px = side as u32;
    let image = egui_extras::image::load_svg_bytes_with_size(
        svg.as_bytes(),
        egui::load::SizeHint::Size { width: px, height: px, maintain_aspect_ratio: false },
        &Default::default(),
    )
    .ok()?;
    let [iw, ih] = image.size;
    if iw == 0 || ih == 0 {
        return None;
    }
    let rgba: Vec<u8> = image.pixels.iter().flat_map(|p| p.to_srgba_unmultiplied()).collect();
    let hotspot = [((hot.x * scale).round() as u16).min(iw as u16 - 1), ((hot.y * scale).round() as u16).min(ih as u16 - 1)];
    Some(CustomCursorImage { rgba: Arc::from(rgba), size: [iw as u16, ih as u16], hotspot })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrow_and_crosshair_bitmaps_put_the_hotspot_on_the_pointer() {
        for cross in [false, true] {
            for scale in [1.0, 1.5, 2.0] {
                let img = rasterize(cross, scale).unwrap_or_else(|| panic!("cross {cross} at {scale}"));
                let [hx, hy] = img.hotspot;
                let i = (usize::from(hy) * usize::from(img.size[0]) + usize::from(hx)) * 4;
                assert!(img.rgba.get(i + 3).is_some_and(|a| *a > 0), "cross {cross} at {scale}");
            }
        }
    }
}
