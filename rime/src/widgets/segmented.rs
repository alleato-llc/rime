//! A segmented control: a short row of mutually exclusive choices, one lit.
//!
//! Reach for it when there are two to four options and seeing them all at once
//! matters (Hide / Reveal, Text / File). Past that, or when the labels are
//! long, a [`select`](crate::widgets::select) dropdown reads better.

use crate::typography::text;
use iced::widget::{button, container, Row};
use iced::{Border, Color, Element, Shadow, Vector};

use super::edge::{control_border, pressed_edge, Surface};
use crate::theme::{chrome, on_fill, tokens, Edges};

/// Outer corner radius; the segments inside are inset by [`INSET`].
const RADIUS: f32 = 8.0;
/// Gap between the track's edge and the segments.
const INSET: f32 = 2.0;

/// A row of `(label, value)` segments with `selected` lit. Pressing a segment
/// emits `on_select(value)`, including for the one already selected (the
/// caller's update is idempotent, and it keeps the control stateless).
///
/// # Compared to raw iced
///
/// ```ignore
/// // raw iced — one styled button per option, and the selected/unselected
/// // styles kept in step by hand
/// row![
///     button("Hide").style(if hide { primary } else { secondary }).on_press(Message::Tab(Tab::Hide)),
///     button("Reveal").style(if !hide { primary } else { secondary }).on_press(Message::Tab(Tab::Reveal)),
/// ]
///
/// // rime
/// segmented(&[("Hide", Tab::Hide), ("Reveal", Tab::Reveal)], self.tab, Message::Tab)
/// ```
pub fn segmented<'a, V, M>(
    options: &[(&str, V)],
    selected: V,
    on_select: impl Fn(V) -> M,
) -> Element<'a, M>
where
    V: Copy + PartialEq,
    M: Clone + 'a,
{
    let (p, c) = (tokens(), chrome());
    // The lit segment is a raised lozenge on a recessed track, not an accent
    // fill: the control states a setting, it is not a call to action. Light
    // palettes lift the lozenge with a shadow; dark ones lighten it.
    let dark = p.is_dark();
    let lozenge = if dark { p.fill(2.6) } else { p.surface };
    let mut row = Row::new().spacing(2);
    for &(label, value) in options {
        let active = value == selected;
        let segment = button(text(label.to_string()).size(13))
            .on_press(on_select(value))
            .padding([4, 14])
            .style(move |_theme, status| {
                let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
                // Classic Windows shows the choice as a button left
                // pressed; System 7 inverts it.
                let (lozenge, lit_ink) = match c.edges {
                    Edges::Soft => (lozenge, p.ink),
                    Edges::Bevel(bevel) => (bevel.light, p.ink),
                    Edges::Frame(frame) if frame.invert => (p.accent, on_fill(p.accent)),
                    Edges::Frame(frame) => (frame.field, p.ink),
                };
                button::Style {
                    background: if active {
                        Some(lozenge.into())
                    } else if hovered {
                        Some(p.fill(1.8).into())
                    } else {
                        None
                    },
                    text_color: if active {
                        lit_ink
                    } else if hovered {
                        p.ink
                    } else {
                        p.muted
                    },
                    border: Border {
                        radius: c.corner(RADIUS - INSET).into(),
                        ..Border::default()
                    },
                    shadow: if active && !dark && c.is_soft() {
                        Shadow {
                            color: Color {
                                a: 0.18,
                                ..Color::BLACK
                            },
                            offset: Vector::new(0.0, 1.0),
                            blur_radius: 2.5,
                        }
                    } else {
                        Shadow::default()
                    },
                    ..button::Style::default()
                }
            });
        let edge = if active {
            Surface::Sunken
        } else {
            Surface::Raised
        };
        row = row.push(pressed_edge(segment, edge, true));
    }
    container(row)
        .padding(INSET)
        .style(move |_theme| container::Style {
            background: Some(p.fill(1.0).into()),
            border: control_border(c, p, RADIUS),
            ..container::Style::default()
        })
        .into()
}
