//! fork: Photo's tool pointers (UPSTREAM.md › Tool icon cursors). On the canvas a tool shows a
//! small modern arrow (or, with General › Crosshair Pointer with Tool Icon, a small crosshair)
//! with the tool's toolbar icon in a white box below and to the right of it. The click lands on
//! the arrow's tip (the crosshair's centre). It is handed to the OS as one cursor bitmap, so it
//! moves with the hardware pointer instead of being painted a frame late. Pointers that say
//! something (Pen +/−, copy, resize and rotate, type, hand, zoom, eyedropper, brush outlines)
//! keep upstream's.
//!
//! How it gets out: the canvas asks for [`MARKER`] in place of its cursor and notes the bitmap it
//! wants; a plugin's output hook, which runs after the framework has settled the frame's cursor,
//! swaps the marker for the bitmap. When anything else (a panel, a resize handle) wins the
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

/// What the canvas wants this pass: the icon, the crosshair lead, and the pass it was asked in.
#[derive(Clone, Copy)]
struct Wanted {
    icon: &'static str,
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

/// The SVG of an app icon, as registered.
fn raw_svg(name: &str) -> Option<&'static [u8]> {
    crate::icon_huge::ICONS.iter().find(|(n, _)| *n == name).map(|(_, svg)| *svg)
}

/// The canvas's cursor for `tool` showing the engine cursor `c`: the marker for the boxed
/// pointer when `c` is plain and the tool has an icon, else `None` (upstream's cursor).
pub(crate) fn boxed(ctx: &egui::Context, tool: &str, c: Cursor, crosshair: bool) -> Option<cb::Cursor> {
    if cfg!(target_arch = "wasm32") || !plain(c) {
        return None;
    }
    let icon = crate::icons::tool_icon(vectorcraft_tools::tool_info(tool)?.icon);
    raw_svg(icon)?;
    ensure_plugin(ctx);
    let w = Wanted { icon, cross: crosshair, pass: ctx.cumulative_pass_nr() };
    ctx.data_mut(|d| d.insert_temp(wanted_id(), w));
    Some(cb::Cursor::System(cb::CursorIcon::Cell))
}

/// Swaps the marker for the bitmap once the frame's cursor is settled.
struct Swap;

impl egui::Plugin for Swap {
    fn debug_name(&self) -> &'static str {
        "hr-cursor"
    }

    fn output_hook(&mut self, ctx: &egui::Context, output: &mut egui::FullOutput) {
        if output.platform_output.cursor_icon != MARKER {
            return;
        }
        let wanted = ctx.data(|d| d.get_temp::<Wanted>(wanted_id())).filter(|w| w.pass == ctx.cumulative_pass_nr());
        let scale = if ctx.os() == egui::os::OperatingSystem::Mac { ctx.zoom_factor() } else { ctx.pixels_per_point() };
        match wanted.and_then(|w| cached(ctx, w.icon, w.cross, scale)) {
            Some(image) => {
                output.platform_output.cursor_image = Some(image);
                output.platform_output.cursor_icon = CursorIcon::None;
            }
            None => output.platform_output.cursor_icon = CursorIcon::Crosshair,
        }
    }
}

fn ensure_plugin(ctx: &egui::Context) {
    if ctx.plugin_opt::<Swap>().is_none() {
        ctx.add_plugin(Swap);
    }
}

#[derive(Clone, Default)]
struct Cache(Vec<(&'static str, bool, u32, Option<CustomCursorImage>)>);

/// One bitmap per icon, lead and density, failures included so a broken SVG isn't retried.
fn cached(ctx: &egui::Context, name: &'static str, cross: bool, scale: f32) -> Option<CustomCursorImage> {
    let id = egui::Id::unique("hr-cursor-cache");
    let key = scale.to_bits();
    if let Some(hit) = ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Cache>(id).0.iter().find(|(n, c, k, _)| *n == name && *c == cross && *k == key).map(|(.., i)| i.clone())
    }) {
        return hit;
    }
    let image = rasterize(name, cross, scale);
    ctx.data_mut(|d| {
        let cache = d.get_temp_mut_or_default::<Cache>(id);
        if cache.0.len() >= 128 {
            cache.0.clear();
        }
        cache.0.push((name, cross, key, image.clone()));
    });
    image
}

/// The click point and the box's top-left corner, in points from the bitmap's origin.
fn layout(cross: bool) -> (Vec2, Vec2) {
    if cross {
        (CROSS_CENTRE, CROSS_CENTRE + Vec2::splat(8.0 + BOX_DISTANCE))
    } else {
        (ARROW_TIP, ARROW_TIP + vec2(10.0, 12.0) + Vec2::splat(BOX_DISTANCE))
    }
}

/// The tool icon's SVG as a nested, positioned element in black.
fn nested_icon(name: &str, x: f32, y: f32, side: f32) -> Option<String> {
    let svg = std::str::from_utf8(raw_svg(name)?).ok()?;
    let svg = svg.get(svg.find("<svg")?..)?;
    let end = svg.find('>')?;
    let (root, rest) = svg.split_at(end);
    let mut root = root.to_string();
    for attr in ["width=\"24\"", "height=\"24\""] {
        root = root.replacen(attr, "", 1);
    }
    let root = root.replacen("<svg", &format!("<svg x=\"{x:.3}\" y=\"{y:.3}\" width=\"{side:.3}\" height=\"{side:.3}\""), 1);
    Some(format!("{root}{rest}").replace("currentColor", INK).replace("stroke-width=\"2\"", "stroke-width=\"1.75\""))
}

/// The pointer as a cursor bitmap at `scale` pixels per point, hotspot on the click point.
pub(crate) fn rasterize(name: &str, cross: bool, scale: f32) -> Option<CustomCursorImage> {
    if !scale.is_finite() || scale <= 0.0 || scale > 16.0 {
        return None;
    }
    let (hot, corner) = layout(cross);
    let (w_pt, h_pt) = (corner.x + BOX + 2.0, corner.y + BOX + 2.0);
    let (w, h) = ((w_pt * scale).ceil(), (h_pt * scale).ceil());
    if w < 1.0 || h < 1.0 || w > MAX_SIDE || h > MAX_SIDE {
        return None;
    }
    let inset = (BOX - BOX_ICON) / 2.0;
    let icon = nested_icon(name, corner.x + inset, corner.y + inset, BOX_ICON)?;
    let lead = if cross {
        format!(
            "<path d=\"{CROSS}\" stroke=\"#ffffff\" stroke-width=\"3\" stroke-linecap=\"round\" fill=\"none\"/><path d=\"{CROSS}\" stroke=\"{INK}\" stroke-width=\"1.2\" stroke-linecap=\"round\" fill=\"none\"/><circle cx=\"7\" cy=\"7\" r=\"0.9\" fill=\"{INK}\"/>"
        )
    } else {
        format!("<path d=\"{ARROW}\" fill=\"#ffffff\" stroke=\"{INK}\" stroke-width=\"1.5\" stroke-linejoin=\"round\"/>")
    };
    let (bx, by) = (corner.x, corner.y);
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w_pt:.3} {h_pt:.3}\">{lead}\
         <rect x=\"{:.3}\" y=\"{:.3}\" width=\"{:.3}\" height=\"{:.3}\" rx=\"{:.3}\" fill=\"none\" stroke=\"#ffffff\" stroke-opacity=\"0.6\" stroke-width=\"1\"/>\
         <rect x=\"{:.3}\" y=\"{:.3}\" width=\"{:.3}\" height=\"{:.3}\" rx=\"{:.3}\" fill=\"#ffffff\" stroke=\"#000000\" stroke-opacity=\"0.55\" stroke-width=\"1\"/>{icon}</svg>",
        bx - 0.5,
        by - 0.5,
        BOX + 1.0,
        BOX + 1.0,
        BOX_RADIUS + 0.5,
        bx + 0.5,
        by + 0.5,
        BOX - 1.0,
        BOX - 1.0,
        BOX_RADIUS - 0.5,
    );
    let (wp, hp) = (w as u32, h as u32);
    let image = egui_extras::image::load_svg_bytes_with_size(
        svg.as_bytes(),
        egui::load::SizeHint::Size { width: wp, height: hp, maintain_aspect_ratio: false },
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

    /// Every tool whose icon the box shows makes a bitmap, its hotspot near the top-left, away from
    /// the box.
    #[test]
    fn every_tool_pointer_rasterizes_with_its_hotspot_on_the_pointer() {
        for tool in vectorcraft_tools::catalog::all_tools() {
            let name = crate::icons::tool_icon(tool.icon);
            if raw_svg(name).is_none() {
                continue;
            }
            for cross in [false, true] {
                for scale in [1.0, 1.5, 2.0] {
                    let img = rasterize(name, cross, scale).unwrap_or_else(|| panic!("{} at {scale}", tool.id));
                    let [hx, hy] = img.hotspot;
                    assert!(hx < img.size[0] / 3 && hy < img.size[1] / 3, "{}", tool.id);
                }
            }
        }
    }
}
