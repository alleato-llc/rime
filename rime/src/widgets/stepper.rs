//! A small numeric stepper row: the value, then a joined `− +` control.
//! Stateless — the host owns the value and gets `on_dec` / `on_inc` when the
//! halves are pressed.

use crate::typography::text;
use iced::widget::{button, container, row, Space};
use iced::{Border, Element, Length};

use super::edge::{control_border, pressed_edge, Surface};
use crate::theme::{chrome, tokens};

/// Corner radius of the joined control.
const RADIUS: f32 = 7.0;

/// A `label … value [− | +]` row. `value` is pre-formatted by the host (e.g.
/// `"14"` or `"4 spaces"`). The two halves share one capsule with a divider,
/// so they read as a single control acting on the value beside it.
pub fn stepper<'a, M: Clone + 'a>(
    label: &str,
    value: impl Into<String>,
    on_dec: M,
    on_inc: M,
) -> Element<'a, M> {
    let (p, c) = (tokens(), chrome());
    let corner = c.button_corner(RADIUS);
    let half = |glyph: &str, msg: M, left: bool| {
        let half = button(text(glyph.to_string()).size(15).color(p.ink))
            .on_press(msg)
            .padding([0, 11])
            .style(move |_, status| {
                let pressed = matches!(status, button::Status::Hovered | button::Status::Pressed);
                // Round only the outer corners, so the halves meet flat.
                let radius = if left {
                    iced::border::Radius::default().left(corner)
                } else {
                    iced::border::Radius::default().right(corner)
                };
                button::Style {
                    background: pressed.then(|| p.fill(2.2).into()),
                    text_color: p.ink,
                    border: Border {
                        radius,
                        ..Border::default()
                    },
                    ..Default::default()
                }
            });
        pressed_edge(half, Surface::Raised, true)
    };
    let divider = container(Space::new().width(1).height(14)).style(move |_| container::Style {
        background: Some(p.fill(3.0).into()),
        ..Default::default()
    });
    let control = container(
        row![half("−", on_dec, true), divider, half("+", on_inc, false)]
            .align_y(iced::Alignment::Center),
    )
    .style(move |_| container::Style {
        background: Some(c.face(p.fill(1.4)).into()),
        border: Border {
            radius: corner.into(),
            ..control_border(c, p, 0.0)
        },
        ..Default::default()
    });
    row![
        text(label.to_string()).size(13).color(p.ink),
        Space::new().width(Length::Fill),
        text(value.into()).size(13).color(p.ink),
        control,
    ]
    .spacing(10)
    .align_y(iced::Alignment::Center)
    .into()
}
