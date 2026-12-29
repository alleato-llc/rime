//! A small rounded status chip (running / queued / done).

use crate::typography::text;
use iced::widget::container;
use iced::{Border, Color, Element};

/// A pill-shaped chip filled with `color`, with a white or near-black label,
/// whichever reads on that fill (see [`crate::theme::on_fill`]). The caller picks
/// the color (usually a [`crate::theme::Palette`] token) so the chip can mean
/// whatever the screen needs.
pub fn pill<'a, M: 'a>(label: &str, color: Color) -> Element<'a, M> {
    let radius = crate::theme::chrome().round(999.0);
    container(
        text(label.to_string())
            .size(12)
            .color(crate::theme::on_fill(color)),
    )
    .padding([3, 10])
    .style(move |_theme| container::Style {
        background: Some(color.into()),
        border: Border {
            radius: radius.into(),
            ..Border::default()
        },
        ..container::Style::default()
    })
    .into()
}
