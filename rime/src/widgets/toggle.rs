//! A labelled on/off switch row. Stateless — the host owns the `value` and gets
//! `on_toggle` when the row is clicked. Screens write
//! `toggle("Format on save", on, Msg::Flip)` instead of restyling a checkbox. In a
//! retro theme it is one: a box before the label.

use crate::typography::text;
use iced::widget::{button, container, row, Space};
use iced::{border, Color, Element, Length, Shadow, Vector};

/// Knob diameter, in logical pixels. The track is sized around it.
const KNOB: f32 = 18.0;

use super::checkbox::check_row;
use crate::theme::{chrome, tokens};

/// A full-width row: `label` on the left, a switch on the right reflecting
/// `value`. Clicking anywhere on the row emits `on_toggle`.
pub fn toggle<'a, M: Clone + 'a>(label: &str, value: bool, on_toggle: M) -> Element<'a, M> {
    let p = tokens();
    if !chrome().is_soft() {
        // No system of that time had a switch.
        return check_row(label, value, on_toggle, KNOB + 4.0, Length::Fill);
    }

    // The switch: a capsule track with a knob pushed to one side by a flexible
    // spacer (no pixel math — alignment does the work).
    // A white knob in every theme: on the accent track and on the gray one it
    // is the one element that must always read as "the thing that moves".
    let knob = container(
        Space::new()
            .width(Length::Fixed(KNOB))
            .height(Length::Fixed(KNOB)),
    )
    .style(move |_| container::Style {
        background: Some(Color::WHITE.into()),
        border: border::rounded(KNOB / 2.0),
        shadow: Shadow {
            color: Color {
                a: 0.25,
                ..Color::BLACK
            },
            offset: Vector::new(0.0, 1.0),
            blur_radius: 2.0,
        },
        ..Default::default()
    });
    let track_inner = if value {
        row![Space::new().width(Length::Fill), knob]
    } else {
        row![knob, Space::new().width(Length::Fill)]
    };
    // A filled capsule: accent when on, a neutral gray when off. No outline;
    // the fill is strong enough to hold the shape on any surface.
    let track = container(track_inner)
        .width(Length::Fixed(KNOB * 2.0 + 6.0))
        .height(Length::Fixed(KNOB + 4.0))
        .padding(2)
        .style(move |_| container::Style {
            background: Some(if value { p.accent } else { p.fill(2.6) }.into()),
            border: border::rounded((KNOB + 4.0) / 2.0),
            ..Default::default()
        });

    button(
        row![
            text(label.to_string()).size(13).color(p.ink),
            Space::new().width(Length::Fill),
            track,
        ]
        .align_y(iced::Alignment::Center),
    )
    .on_press(on_toggle)
    .style(button::text)
    .padding([6, 4])
    .width(Length::Fill)
    .into()
}
