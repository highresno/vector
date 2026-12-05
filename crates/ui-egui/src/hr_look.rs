//! fork: Photo's look in Vector (UPSTREAM.md › Photo's theme and brightness slider). Magnus's Photo
//! (highresno/photocraft) is the reference for his app family: one dark theme, Photo's lightened
//! Studio, with a UI Brightness slider from 1 (darker grey) to 10 (mid-dark grey) that moves every
//! surface, border and text colour together. The colours are Photo's `theme::studio_tokens`, copied
//! as they are; [`theme_def`] turns them into a craft theme for the whole app, and [`Tokens`] hands
//! them to the fork's own painted controls (update button, layout switcher, canvas info), which
//! copy Photo's code.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use craft::theme::ThemeDef;
use egui::{Color32, FontFamily, FontId};

/// UI Brightness when nothing is saved (Photo's `STUDIO_DEFAULT_LEVEL`).
pub const DEFAULT_LEVEL: u32 = 5;

static LEVEL: AtomicU32 = AtomicU32::new(DEFAULT_LEVEL);

/// The UI Brightness the tokens are built at.
pub fn level() -> u32 {
    LEVEL.load(Ordering::Relaxed)
}

/// Sets the UI Brightness (clamped to 1..=10).
pub fn set_level(level: u32) {
    LEVEL.store(level.clamp(1, 10), Ordering::Relaxed);
}

/// Photo's colour and shape tokens (the fields the fork's painted controls use).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    pub chrome: Color32,
    pub canvas: Color32,
    pub canvas_dot: Color32,
    pub dock: Color32,
    pub card: Color32,
    pub card_border: Color32,
    pub field: Color32,
    pub field_border: Color32,
    pub hover: Color32,
    pub pressed: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub text_faint: Color32,
    pub icon: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub accent_border: Color32,
    pub accent_text: Color32,
    pub separator: Color32,
    pub shadow: Color32,
    pub primary_bg: Color32,
    pub primary_text: Color32,
    pub danger: Color32,
    pub warning: Color32,
    pub radius_sm: f32,
    pub radius: f32,
    pub radius_lg: f32,
}

impl Tokens {
    /// The tokens at the current UI Brightness.
    pub fn get(_ctx: &egui::Context) -> Self {
        Self::at(level())
    }

    /// Photo's Studio at UI Brightness `level`: every colour mixed between step 1 and step 10.
    pub fn at(level: u32) -> Self {
        let light = lightest();
        let dark = Tokens {
            chrome: Color32::from_rgb(28, 28, 30),
            canvas: Color32::from_rgb(22, 22, 24),
            canvas_dot: Color32::from_rgb(56, 56, 61),
            dock: Color32::from_rgb(25, 25, 27),
            card: Color32::from_rgb(35, 35, 38),
            card_border: Color32::from_rgb(52, 52, 57),
            field: Color32::from_rgb(45, 45, 49),
            field_border: Color32::from_rgb(66, 66, 72),
            hover: Color32::from_rgb(58, 58, 63),
            pressed: Color32::from_rgb(70, 70, 77),
            text: Color32::from_rgb(236, 236, 240),
            text_dim: Color32::from_rgb(165, 165, 173),
            text_faint: Color32::from_rgb(112, 112, 120),
            icon: Color32::from_rgb(196, 196, 204),
            separator: Color32::from_rgb(50, 50, 55),
            ..light
        };
        let f = (level.clamp(1, 10) - 1) as f32 / 9.0;
        let mix = |a: Color32, b: Color32| {
            let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * f).round().clamp(0.0, 255.0) as u8;
            Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
        };
        Tokens {
            chrome: mix(dark.chrome, light.chrome),
            canvas: mix(dark.canvas, light.canvas),
            canvas_dot: mix(dark.canvas_dot, light.canvas_dot),
            dock: mix(dark.dock, light.dock),
            card: mix(dark.card, light.card),
            card_border: mix(dark.card_border, light.card_border),
            field: mix(dark.field, light.field),
            field_border: mix(dark.field_border, light.field_border),
            hover: mix(dark.hover, light.hover),
            pressed: mix(dark.pressed, light.pressed),
            text: mix(dark.text, light.text),
            text_dim: mix(dark.text_dim, light.text_dim),
            text_faint: mix(dark.text_faint, light.text_faint),
            icon: mix(dark.icon, light.icon),
            separator: mix(dark.separator, light.separator),
            ..light
        }
    }
}

/// Photo's Studio at UI Brightness 10 (`studio_lightest`).
fn lightest() -> Tokens {
    Tokens {
        chrome: Color32::from_rgb(46, 46, 49),
        canvas: Color32::from_rgb(38, 38, 41),
        canvas_dot: Color32::from_rgb(72, 72, 78),
        dock: Color32::from_rgb(40, 40, 43),
        card: Color32::from_rgb(54, 54, 58),
        card_border: Color32::from_rgb(70, 70, 76),
        field: Color32::from_rgb(64, 64, 69),
        field_border: Color32::from_rgb(86, 86, 93),
        hover: Color32::from_rgb(78, 78, 84),
        pressed: Color32::from_rgb(92, 92, 99),
        text: Color32::from_rgb(242, 242, 245),
        text_dim: Color32::from_rgb(190, 190, 198),
        text_faint: Color32::from_rgb(140, 140, 148),
        icon: Color32::from_rgb(214, 214, 222),
        accent: Color32::from_rgb(139, 124, 246),
        accent_soft: Color32::from_rgba_unmultiplied(139, 124, 246, 46),
        accent_border: Color32::from_rgba_unmultiplied(160, 148, 255, 110),
        accent_text: Color32::from_rgb(214, 208, 255),
        separator: Color32::from_rgb(68, 68, 74),
        shadow: Color32::from_black_alpha(140),
        primary_bg: Color32::from_rgb(246, 246, 248),
        primary_text: Color32::from_rgb(12, 12, 14),
        danger: Color32::from_rgb(240, 96, 96),
        warning: Color32::from_rgb(240, 190, 90),
        radius_sm: 6.0,
        radius: 8.0,
        radius_lg: 12.0,
    }
}

fn hex(c: Color32) -> String {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    if a == 255 { format!("#{r:02x}{g:02x}{b:02x}") } else { format!("#{r:02x}{g:02x}{b:02x}{a:02x}") }
}

/// The theme file for UI Brightness `level`: Photo's tokens on craft's colour roles.
fn theme_json(level: u32) -> String {
    let t = Tokens::at(level);
    let h = hex;
    let selected = Color32::from_rgba_unmultiplied(139, 124, 246, 72);
    format!(
        r##"{{
  "schema": "craft-design-theme",
  "schema_version": 1,
  "id": "vector.photo-studio-{level}",
  "name": "Photo Studio {level}",
  "version": 1,
  "variants": "dark",
  "contrast_intent": "standard",
  "seeds": {{
    "accent": "{accent}",
    "neutral": "{card}",
    "status": {{ "bad": "{danger}", "good": "#85dc6a", "info": "{accent}", "warn": "{warning}" }}
  }},
  "dark": {{
    "accent.border": "{accent_border}",
    "accent.soft": "{accent_soft}",
    "accent.solid": "{accent}",
    "accent.strong": "{primary_bg}",
    "accent.text": "{accent_text}",
    "caption.close_hover": "#c42b1c",
    "caption.close_text": "#ffffff",
    "line.border": "{card_border}",
    "line.control_edge": "{field_border}",
    "line.divider": "{separator}",
    "state.hover": "{hover}",
    "state.pressed": "{pressed}",
    "state.selected": "{selected}",
    "state.selected_hover": "{selected}",
    "status.bad.fg": "{danger}",
    "status.warn.fg": "{warning}",
    "surface.background": "{dock}",
    "surface.canvas": "{canvas}",
    "surface.canvas_pattern": "{canvas_dot}",
    "surface.chrome": "{chrome}",
    "surface.control": "{field}",
    "surface.page": "{dock}",
    "surface.panel": "{card}",
    "surface.shadow": "{shadow}",
    "surface.sunken": "{field}",
    "text.faint": "{text_faint}",
    "text.muted": "{text_dim}",
    "text.normal": "{text}",
    "text.on_strong": "{primary_text}"
  }}
}}"##,
        accent = h(t.accent),
        card = h(t.card),
        danger = h(t.danger),
        warning = h(t.warning),
        accent_border = h(t.accent_border),
        accent_soft = h(t.accent_soft),
        primary_bg = h(t.primary_bg),
        accent_text = h(t.accent_text),
        card_border = h(t.card_border),
        field_border = h(t.field_border),
        separator = h(t.separator),
        hover = h(t.hover),
        pressed = h(t.pressed),
        selected = h(selected),
        dock = h(t.dock),
        canvas = h(t.canvas),
        canvas_dot = h(t.canvas_dot),
        chrome = h(t.chrome),
        field = h(t.field),
        shadow = h(t.shadow),
        text_faint = h(t.text_faint),
        text_dim = h(t.text_dim),
        text = h(t.text),
        primary_text = h(t.primary_text),
    )
}

/// The craft theme for UI Brightness `level`, one shared value per level: the token cache keys a
/// theme by its `Arc`, so the same level must hand back the same `Arc`. `None` if the file is
/// refused (a build defect the test below catches); the app then keeps upstream's theme.
pub fn theme_def(level: u32) -> Option<Arc<ThemeDef>> {
    static CACHE: Mutex<Vec<(u32, Arc<ThemeDef>)>> = Mutex::new(Vec::new());
    let level = level.clamp(1, 10);
    let mut cache = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((_, def)) = cache.iter().find(|(l, _)| *l == level) {
        return Some(def.clone());
    }
    match craft::theme::format::parse(theme_json(level).as_bytes()) {
        Ok(file) => {
            let def = Arc::new(file.theme);
            cache.push((level, def.clone()));
            Some(def)
        }
        Err(e) => {
            log::warn!("Photo theme refused: {e:?}");
            None
        }
    }
}

/// Photo's medium weight (Vector has regular and semibold faces; regular stands in).
pub fn medium(size: f32) -> FontId {
    FontId::proportional(size)
}

/// Photo's semibold.
pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(craft::ui::fonts::SEMIBOLD.into()))
}

pub fn mono(size: f32) -> FontId {
    FontId::monospace(size)
}

/// Paints the app icon `name` centred in `rect` at `size` points in `color`, as Photo's
/// `icons::paint` does.
pub fn paint_icon(ui: &egui::Ui, rect: egui::Rect, name: &'static str, size: f32, color: Color32) {
    use craft::behavior::IconId;
    use craft::ui::primitives::{IconSpec, paint_icon};
    use craft::ui::runtime::env::Env;
    use craft::ui::style::StyleColor;
    let env = Env::of(ui);
    let square = egui::Rect::from_center_size(rect.center(), egui::vec2(size, size));
    paint_icon(
        ui.painter(),
        &env.tokens,
        craft::ui::runtime::env::Direction::Ltr,
        square,
        &IconSpec::svg(IconId::new(name)).color(StyleColor(color)),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every UI Brightness step makes a theme craft accepts; a refused one would silently leave
    /// upstream's look.
    #[test]
    fn every_level_is_a_valid_theme() {
        for level in 1..=10 {
            assert!(theme_def(level).is_some(), "level {level}");
        }
    }

    /// The slider moves every surface lighter, step by step.
    #[test]
    fn brighter_levels_are_lighter() {
        for level in 1..10 {
            let (a, b) = (Tokens::at(level), Tokens::at(level + 1));
            assert!(b.card.r() >= a.card.r() && b.chrome.r() >= a.chrome.r());
        }
        assert!(Tokens::at(10).card.r() > Tokens::at(1).card.r());
    }
}
