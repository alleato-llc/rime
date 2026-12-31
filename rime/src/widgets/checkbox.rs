//! A check box and its label. Stateless: the host owns the `value` and gets
//! `on_toggle` when the box or the label is clicked.
//!
//! Reach for it when a choice is one of several to tick, or waits for an OK. For a
//! setting that takes effect at once, [`toggle`](super::toggle) says so better.

use iced::widget::{button, checkbox as icheckbox, container, row, Space};
use iced::{Alignment, Border, Element, Length};

use super::edge::check_box;
use crate::theme::{chrome, on_fill, tokens};
use crate::typography::{fonts, shaping, text};

/// The box's side in the house look, and the room before the label.
const BOX: f32 = 16.0;
const GAP: f32 = 8.0;
const LABEL_SIZE: f32 = 13.0;

/// A box, checked when `value` is, with `label` after it.
pub fn checkbox<'a, M: Clone + 'a>(label: &str, value: bool, on_toggle: M) -> Element<'a, M> {
    let p = tokens();
    if !chrome().is_soft() {
        return check_row(label, value, on_toggle, BOX, Length::Shrink);
    }
    let field = icheckbox(value)
        .label(label.to_string())
        .on_toggle(move |_| on_toggle.clone())
        .size(BOX)
        .spacing(GAP)
        .text_size(LABEL_SIZE)
        .style(move |_theme, status| {
            let hovered = matches!(status, icheckbox::Status::Hovered { .. });
            icheckbox::Style {
                background: if value {
                    p.accent
                } else if hovered {
                    p.fill(1.0)
                } else {
                    p.raised()
                }
                .into(),
                icon_color: on_fill(p.accent),
                border: Border {
                    color: if value { p.accent } else { p.hairline },
                    width: 1.0,
                    radius: 4.0.into(),
                },
                text_color: Some(p.ink),
            }
        });
    match fonts().body {
        Some(font) => field.font(font).text_shaping(shaping(font)).into(),
        None => field.into(),
    }
}

/// A retro theme's check box and its label, in a row at least `height` tall.
pub(super) fn check_row<'a, M: Clone + 'a>(
    label: &str,
    value: bool,
    on_toggle: M,
    height: f32,
    width: Length,
) -> Element<'a, M> {
    let p = tokens();
    let line = row![
        check_box(value),
        text(label.to_string()).size(LABEL_SIZE).color(p.ink),
        // Holds the row open.
        Space::new().height(Length::Fixed(height)),
    ]
    .spacing(6)
    .align_y(Alignment::Center);
    button(container(line).width(width))
        .on_press(on_toggle)
        .style(button::text)
        .padding(if width == Length::Fill {
            [6, 4]
        } else {
            [0, 0]
        })
        .width(width)
        .into()
}

#[cfg(test)]
#[path = "checkbox_tests.rs"]
mod tests;
