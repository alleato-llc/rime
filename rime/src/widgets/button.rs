//! Rounded buttons in the house style. These are the answer to "I don't want to
//! customize each button" — the corner radius, padding, and label size live here
//! once, so a screen writes `button::primary("Run", Message::Run)` and never
//! repeats `.padding(..).style(rounded(..))`. For a button whose content isn't a
//! plain label (an icon column, a different size) reach for [`crate::theme::rounded`]
//! directly.
//!
//! # Compared to raw iced
//!
//! ```ignore
//! // raw iced — size, padding, and house style re-specified at every call
//! button(text("Run").size(13))
//!     .on_press(Message::Run)
//!     .padding([7, 16])
//!     .style(rounded(button::primary))
//!
//! // rime
//! button::primary("Run", Message::Run)
//! ```
//!
//! Generic over the message type so the set is reusable for any `M`; the press
//! message is cloned by iced on each press, hence the `Clone` bound.

use crate::typography::text;
use iced::widget::{button, Button};
use iced::Theme;

use crate::theme::rounded;

type BaseStyle = fn(&Theme, button::Status) -> button::Style;

fn styled<'a, M: Clone + 'a>(label: &str, on_press: M, base: BaseStyle) -> Button<'a, M> {
    button(text(label.to_string()).size(13))
        .on_press(on_press)
        .padding([7, 16])
        .style(rounded(base))
}

/// The primary call-to-action.
pub fn primary<'a, M: Clone + 'a>(label: &str, on_press: M) -> Button<'a, M> {
    styled(label, on_press, button::primary)
}

/// A neutral secondary action: a quiet gray fill with an `ink` label, drawn
/// from the palette (SwiftUI's default `.bordered` look). The fill is
/// [`Palette::fill`](crate::theme::Palette::fill), so it stays a soft step
/// from `surface` in every theme instead of the heavy mid-gray iced derives.
pub fn secondary<'a, M: Clone + 'a>(label: &str, on_press: M) -> Button<'a, M> {
    let p = crate::theme::tokens();
    button(text(label.to_string()).size(13))
        .on_press(on_press)
        .padding([7, 16])
        .style(move |_theme, status| {
            let weight = match status {
                button::Status::Hovered | button::Status::Pressed => 2.0,
                _ => 1.4,
            };
            button::Style {
                background: Some(p.fill(weight).into()),
                text_color: if matches!(status, button::Status::Disabled) {
                    p.muted
                } else {
                    p.ink
                },
                border: iced::Border {
                    radius: 8.0.into(),
                    ..iced::Border::default()
                },
                ..button::Style::default()
            }
        })
}

/// A standard action that looks like the inputs beside it: a raised fill, a
/// `hairline` border and an `ink` label (an AppKit push button). Reach for it
/// over [`secondary`] when the button sits in a form next to fields, as a
/// browse button does.
pub fn bordered<'a, M: Clone + 'a>(label: &str, on_press: M) -> Button<'a, M> {
    let p = crate::theme::tokens();
    button(text(label.to_string()).size(13))
        .on_press(on_press)
        .padding([7, 16])
        .style(move |_theme, status| {
            let pressed = matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(if pressed { p.fill(2.0) } else { p.raised() }.into()),
                text_color: if matches!(status, button::Status::Disabled) {
                    p.muted
                } else {
                    p.ink
                },
                border: iced::Border {
                    color: p.hairline,
                    width: 1.0,
                    radius: 8.0.into(),
                },
                ..button::Style::default()
            }
        })
}

/// A destructive action (Delete, Stop).
pub fn danger<'a, M: Clone + 'a>(label: &str, on_press: M) -> Button<'a, M> {
    styled(label, on_press, button::danger)
}

/// A quiet, borderless action (Cancel, Back).
pub fn ghost<'a, M: Clone + 'a>(label: &str, on_press: M) -> Button<'a, M> {
    styled(label, on_press, button::text)
}

/// A compact [`ghost`] — same borderless text style, tight padding. For a cluster
/// of single-glyph controls (a card's `+` / `−` / `×`) so they read as one group
/// instead of spaced-out words.
pub fn ghost_compact<'a, M: Clone + 'a>(label: &str, on_press: M) -> Button<'a, M> {
    button(text(label.to_string()).size(13))
        .on_press(on_press)
        .padding([4, 7])
        .style(rounded(button::text))
}

/// A borderless **icon button** — a single [`crate::icons`] glyph in the icon
/// font, ghost-styled (for toolbar affordances, a panel's close ×, …). The host
/// must have loaded [`crate::icons::FONT_BYTES`] at startup for the glyph to
/// resolve. Square-ish padding so it reads as an icon, not a text label.
pub fn icon<'a, M: Clone + 'a>(glyph: char, on_press: M) -> Button<'a, M> {
    button(crate::icons::icon(glyph).size(16))
        .on_press(on_press)
        .padding([6, 8])
        .style(rounded(button::text))
}
