//! fork: a tap of Ctrl+Space (⌘Space on a Mac) opens Search Commands, as in Magnus's Photo
//! (UPSTREAM.md › Search on Ctrl+Space).
//!
//! The same key held is the momentary Zoom tool, so it can't be an ordinary shortcut: that would
//! open Search on every zoom. Instead a tap opens it: the key went down and came up again quickly,
//! with no click, drag, scroll or other key in between. Held while clicking or dragging, it still
//! zooms. Reads events only and consumes nothing. Search's own shortcut stays as upstream has it.

use egui::{Event, Key};

use crate::VectorcraftApp;

/// A press longer than this is a hold (the zoom), not a tap.
const TAP_SECONDS: f64 = 0.5;

#[derive(Clone, Copy, Default)]
struct Armed {
    at: f64,
    used: bool,
}

fn armed_id() -> egui::Id {
    egui::Id::unique("hr-search-tap")
}

/// Watch this frame's input for a tap of Ctrl+Space, and open or close Search on one.
pub(crate) fn tick(app: &mut VectorcraftApp, ctx: &egui::Context) {
    let mut armed: Option<Armed> = ctx.data(|d| d.get_temp(armed_id()));
    let typing = ctx.egui_wants_keyboard_input() && !app.ui.palette_open;
    let mut tapped = false;
    ctx.input(|i| {
        for e in &i.events {
            match e {
                Event::Key { key: Key::Space, pressed: true, repeat: false, modifiers, .. } => {
                    armed = (modifiers.command && !modifiers.alt && !modifiers.shift && !typing).then_some(Armed { at: i.time, used: false });
                }
                Event::Key { key: Key::Space, pressed: false, .. } => {
                    if let Some(a) = armed.take() {
                        tapped |= !a.used && i.time - a.at <= TAP_SECONDS;
                    }
                }
                Event::Key { key: Key::Space, .. } => {}
                Event::PointerButton { pressed: true, .. } | Event::MouseWheel { .. } | Event::Zoom(_) | Event::Key { pressed: true, .. } => {
                    // A click, scroll or another key while held (Alt for Zoom Out, a shortcut): not a tap.
                    if let Some(a) = armed.as_mut() {
                        a.used = true;
                    }
                }
                _ => {}
            }
        }
        if i.pointer.any_down()
            && let Some(a) = armed.as_mut()
        {
            a.used = true;
        }
    });
    ctx.data_mut(|d| match armed {
        Some(a) => _ = d.insert_temp(armed_id(), a),
        None => _ = d.remove_temp::<Armed>(armed_id()),
    });
    if tapped {
        if app.ui.palette_open || !app.any_dialog_open() {
            crate::palette::toggle(app);
        }
    }
}
