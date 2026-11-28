//! The small style functions that give every built-in iced widget the house
//! corner radius. A "style" in iced is `fn(&Theme, Status) -> SomeStyle`; these
//! wrap the iced defaults so the one knob — radius — lives in one place.

use iced::widget::{button, pick_list, text_editor, text_input};
use iced::Theme;

/// The house corner radius, in logical pixels.
const RADIUS: f32 = 8.0;

/// Wrap a built-in button style so its corners are softly rounded — the one knob
/// that makes every button feel consistent.
pub fn rounded(
    base: fn(&Theme, button::Status) -> button::Style,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let mut s = base(theme, status);
        s.border.radius = RADIUS.into();
        s
    }
}

/// A rounded text-input style.
pub fn input_style(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let mut s = text_input::default(theme, status);
    s.border.radius = RADIUS.into();
    s
}

/// A rounded pick-list (dropdown) style.
pub fn pick_style(theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    let mut s = pick_list::default(theme, status);
    s.border.radius = RADIUS.into();
    s
}

/// A rounded text-editor style.
pub fn editor_style(theme: &Theme, status: text_editor::Status) -> text_editor::Style {
    let mut s = text_editor::default(theme, status);
    s.border.radius = RADIUS.into();
    s
}

/// The label color for text drawn on a filled shape of color `fill`: white on
/// a deep fill, near-black on a bright one.
///
/// The cut is by relative luminance, placed so that saturated mid-tone fills
/// (system blue, a strong red) take **white**, the way native toolkits label
/// them, while pastel or bright fills (a light purple, a vivid green) take
/// dark text. A pure best-contrast rule would put black on system blue.
pub fn on_fill(fill: iced::Color) -> iced::Color {
    /// Relative luminance above which a fill is too bright for a white label.
    const BRIGHT: f32 = 0.3;
    let linear = |c: f32| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let luminance = 0.2126 * linear(fill.r) + 0.7152 * linear(fill.g) + 0.0722 * linear(fill.b);
    if luminance > BRIGHT {
        iced::Color::from_rgb8(0x1d, 0x1d, 0x1f)
    } else {
        iced::Color::WHITE
    }
}

/// Blend `t` of `b` into `a` (`0.0` is all `a`, `1.0` all `b`), per channel.
pub fn mix(a: iced::Color, b: iced::Color, t: f32) -> iced::Color {
    let t = t.clamp(0.0, 1.0);
    iced::Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}
