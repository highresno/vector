//! fork: Alt used for the wheel (zoom) leaves the menu bar alone, as in Magnus's Photo
//! (UPSTREAM.md › Alt+wheel leaves the menu bar alone).
//!
//! On Windows a lone Alt tap focuses the menu bar. craft's key stage ends a lone tap on another
//! key, a click or a modifier chord, but not on a wheel turn, so letting go of Alt after zooming
//! with Alt+wheel put the keyboard on the menu bar. While Alt is held after a wheel turn this
//! claims the next lone Alt tap (the hook craft gives tool hosts) and drops it. A tool host that
//! claims the tap itself comes first and still gets it.

use craft::ui::runtime::keys;
use egui::{Event, Key};

fn id() -> egui::Id {
    egui::Id::unique("hr-alt-wheel")
}

/// Watch this frame's input for a wheel turn with Alt held, and keep the Alt release from the menu bar.
pub(crate) fn tick(ctx: &egui::Context) {
    let owner = id();
    // A tap claimed in the previous frame lands here: drop it.
    _ = keys::take_alt_tap(ctx, owner);
    let (alt, wheel) = ctx.input(|i| {
        let alt = i.modifiers.alt || i.key_down(Key::AltLeft) || i.key_down(Key::AltRight);
        let wheel = i.raw.events.iter().any(|e| matches!(e, Event::MouseWheel { .. }));
        (alt, wheel)
    });
    let spent = alt && (wheel || ctx.data(|d| d.get_temp::<bool>(owner)).unwrap_or(false));
    ctx.data_mut(|d| {
        if spent {
            d.insert_temp(owner, true);
        } else {
            d.remove_temp::<bool>(owner);
        }
    });
    if spent {
        keys::claim_alt_tap(ctx, owner);
    }
}
