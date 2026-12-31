//! The small style functions that give every built-in iced widget the house
//! corner radius. A "style" in iced is `fn(&Theme, Status) -> SomeStyle`; these
//! wrap the iced defaults so the one knob — radius — lives in one place.

use iced::widget::{button, pick_list, scrollable, text_editor, text_input};
use iced::Theme;

use super::{chrome, Chrome, Edges};

/// The house corner radius, in logical pixels.
const RADIUS: f32 = 8.0;

/// Wrap a built-in button style so its corners are softly rounded — the one knob
/// that makes every button feel consistent. The corners are the active
/// [`Chrome`]'s, read now rather than when iced draws.
pub fn rounded(
    base: fn(&Theme, button::Status) -> button::Style,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    let radius = chrome().button_corner(RADIUS);
    move |theme, status| {
        let mut s = base(theme, status);
        s.border.radius = radius.into();
        s
    }
}

/// A rounded text-input style. Always the house shape: iced calls it when it
/// draws, when the active [`Chrome`] can no longer be read. [`field_style`]
/// follows the chrome.
pub fn input_style(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let mut s = text_input::default(theme, status);
    s.border.radius = RADIUS.into();
    s
}

/// A rounded pick-list (dropdown) style; like [`input_style`], always the house
/// shape. [`dropdown_style`] follows the chrome.
pub fn pick_style(theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    let mut s = pick_list::default(theme, status);
    s.border.radius = RADIUS.into();
    s
}

/// [`input_style`] in the shape of `chrome`: its corners and its white fill, and
/// no line of its own under a bevel, which
/// [`edged`](crate::widgets::edged) draws around it.
pub fn field_style(
    chrome: Chrome,
) -> impl Fn(&Theme, text_input::Status) -> text_input::Style + Copy {
    move |theme, status| {
        let mut s = input_style(theme, status);
        let quiet = !matches!(status, text_input::Status::Focused { .. });
        s.border = chrome.field_border(s.border, quiet);
        if let (false, iced::Background::Color(fill)) = (chrome.is_soft(), s.background) {
            s.background = chrome.field(fill).into();
        }
        s
    }
}

/// [`pick_style`] in the shape of `chrome`, as [`field_style`] is for inputs.
pub fn dropdown_style(
    chrome: Chrome,
) -> impl Fn(&Theme, pick_list::Status) -> pick_list::Style + Copy {
    move |theme, status| {
        let mut s = pick_style(theme, status);
        let quiet = !matches!(status, pick_list::Status::Opened { .. });
        s.border = chrome.field_border(s.border, quiet);
        if let (false, iced::Background::Color(fill)) = (chrome.is_soft(), s.background) {
            s.background = chrome.field(fill).into();
        }
        s
    }
}

/// iced's `scrollable` style in the active palette and [`Chrome`], read now: iced's
/// own in the house look, a solid bar in a retro one. The kit's
/// [`scroll`](crate::widgets::scroll) uses it, and gives the thumb its bevel.
pub fn scroll_style() -> impl Fn(&Theme, scrollable::Status) -> scrollable::Style + Copy {
    let (p, chrome) = (super::tokens(), chrome());
    move |theme, status| {
        let mut s = scrollable::default(theme, status);
        let (track, line, thumb) = match chrome.edges {
            Edges::Soft => return s,
            // Windows chequered the track in the face's gray and white.
            Edges::Bevel(bevel) => (mix(bevel.face, bevel.highlight, 0.5), None, bevel.face),
            // System 7's gray track, or XP's pale blue thumb.
            Edges::Frame(frame) if frame.invert => {
                (mix(p.bg, p.ink, 0.2), Some(p.ink), frame.field)
            }
            Edges::Frame(frame) => (
                mix(p.bg, frame.field, 0.6),
                Some(mix(p.accent, frame.field, 0.45)),
                mix(p.accent, frame.field, 0.72),
            ),
        };
        let border = |radius: f32| iced::Border {
            color: line.unwrap_or(iced::Color::TRANSPARENT),
            width: if line.is_some() { 1.0 } else { 0.0 },
            radius: chrome.button_corner(radius).into(),
        };
        let square = matches!(chrome.edges, Edges::Frame(frame) if frame.invert);
        let rail = scrollable::Rail {
            background: Some(track.into()),
            border: if square {
                border(0.0)
            } else {
                iced::Border::default()
            },
            scroller: scrollable::Scroller {
                background: thumb.into(),
                border: border(if square { 0.0 } else { 2.0 }),
            },
        };
        s.vertical_rail = rail;
        s.horizontal_rail = rail;
        s
    }
}

/// A row of a menu: the quiet text button of the house look, or, in a retro
/// chrome, a bar in the accent under the pointer. The row's text must leave its
/// color to the style, or it will not turn light on the bar.
pub(crate) fn menu_row(
    palette: super::Palette,
    chrome: Chrome,
) -> impl Fn(&Theme, button::Status) -> button::Style + Copy {
    move |theme, status| {
        if chrome.edges == Edges::Soft {
            return button::text(theme, status);
        }
        let lit = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: lit.then(|| palette.accent.into()),
            text_color: if lit {
                on_fill(palette.accent)
            } else {
                palette.ink
            },
            ..button::Style::default()
        }
    }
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
