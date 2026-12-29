//! The rounded, padded surface every screen is built from — one container
//! primitive so cards look identical everywhere.

use iced::widget::container;
use iced::{Border, Color, Element, Length, Shadow, Vector};

use super::edge::{edged, Surface};
use crate::theme::{chrome, tokens};

/// A raised surface around `content`: padded, hairline-bordered, softly shadowed.
///
/// # Compared to raw iced
///
/// The raw version is a style closure you'd copy onto every container:
///
/// ```ignore
/// // raw iced
/// container(content).padding(16).style(|_| container::Style {
///     background: Some(surface.into()),
///     border: Border { color: hairline, width: 1.0, radius: 12.0.into() },
///     shadow: Shadow { /* offset, blur, palette-aware alpha … */ },
///     ..Default::default()
/// })
///
/// // rime
/// card(content)
/// ```
pub fn card<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    // Capture the palette now, so the draw-time style closure is independent of
    // the thread-local.
    let (p, c) = (tokens(), chrome());
    // A soft shadow lifts a light card. On a dark palette a shadow is nearly
    // invisible against the dark window, so the card also gets a slightly
    // brighter edge, the way native dark surfaces catch light.
    let dark = p.is_dark();
    let shadow_alpha = if dark { 0.45 } else { 0.06 };
    let edge = if dark {
        crate::theme::mix(p.hairline, p.ink, 0.10)
    } else {
        p.hairline
    };
    let card = container(content)
        .padding(16)
        .width(Length::Fill)
        .style(move |_theme| container::Style {
            background: Some(p.surface.into()),
            border: c.border(Border {
                color: edge,
                width: 1.0,
                radius: 12.0.into(),
            }),
            shadow: c.shadow(Shadow {
                color: Color {
                    a: shadow_alpha,
                    ..Color::BLACK
                },
                offset: Vector::new(0.0, if dark { 3.0 } else { 1.0 }),
                blur_radius: if dark { 16.0 } else { 8.0 },
            }),
            ..container::Style::default()
        });
    edged(card, Surface::Etched)
}
