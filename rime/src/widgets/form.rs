//! A grouped form, as macOS lays out its settings: each row a label on the
//! left and its control on the right, rows grouped in a rounded box with a
//! line between them, and a caption over a group when it needs one.
//!
//! Reach for it for settings and inspectors, where many short choices are
//! read down one column of labels. For a form whose fields are typed into
//! at length, a [`labeled`](super::labeled) field over its input reads
//! better.
//!
//! ```ignore
//! form_group(Some("Playback"), vec![
//!     form_row("Order", select(orders, Some(order), Msg::Order)),
//!     form_switch("Gapless", on, Msg::Gapless),
//! ])
//! ```

use crate::typography::text;
use iced::widget::{column, container, row, Space};
use iced::{Alignment, Border, Element, Length};

use super::edge::{edged, Surface};
use super::toggle;
use crate::theme::{chrome, tokens};

/// How wide a row's control is, so the controls of a group line up.
pub const CONTROL_WIDTH: f32 = 220.0;
/// A row's padding: inside the group's border, above and below its line.
const ROW_PADDING: [u16; 2] = [6, 12];
/// The group's corner radius.
const RADIUS: f32 = 8.0;

/// A row: `label` on the left, `control` on the right at
/// [`CONTROL_WIDTH`] (a control that should fill it is given
/// `Length::Fill`).
pub fn form_row<'a, M: 'a>(label: &str, control: impl Into<Element<'a, M>>) -> Element<'a, M> {
    row_of(label, control, false)
}

/// A row for a setting that does not apply just now: its label greyed.
/// Grey its control too (a [`select`](super::select) is
/// `.disabled(true)`), so it is seen and not changed.
pub fn form_row_disabled<'a, M: 'a>(
    label: &str,
    control: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    row_of(label, control, true)
}

fn row_of<'a, M: 'a>(
    label: &str,
    control: impl Into<Element<'a, M>>,
    disabled: bool,
) -> Element<'a, M> {
    let p = tokens();
    let ink = if disabled { p.muted } else { p.ink };
    // The label is inset, not the row, so the row starts left of its
    // label: the next row, under this label, does not line up with it and
    // is not taken for its control (see `testing::control_under`).
    container(
        row![
            container(text(label.to_string()).size(13).color(ink))
                .padding(iced::Padding::ZERO.left(f32::from(ROW_PADDING[1])))
                .width(Length::Fill),
            container(control).width(Length::Fixed(CONTROL_WIDTH)),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    )
    .padding(iced::Padding {
        top: f32::from(ROW_PADDING[0]),
        bottom: f32::from(ROW_PADDING[0]),
        right: f32::from(ROW_PADDING[1]),
        left: 0.0,
    })
    .width(Length::Fill)
    .into()
}

/// A row of a switch: [`toggle`](super::toggle) laid out as a form row, so
/// a click anywhere on it flips it.
pub fn form_switch<'a, M: Clone + 'a>(label: &str, on: bool, on_toggle: M) -> Element<'a, M> {
    // The toggle pads itself [6, 4]; this makes up the form row's, and a
    // little more, so a switch's row is as tall as a dropdown's (a switch
    // is shorter than a dropdown's cap) and a group mixing them is even.
    container(toggle(label, on, on_toggle))
        .padding([ROW_PADDING[0] - 2, ROW_PADDING[1] - 4])
        .width(Length::Fill)
        .into()
}

/// A group of `rows` in a rounded box, a line between each two, under
/// `caption` when there is one.
pub fn form_group<'a, M: 'a>(caption: Option<&str>, rows: Vec<Element<'a, M>>) -> Element<'a, M> {
    let (p, c) = (tokens(), chrome());
    let hairline = p.hairline;
    let mut list = column![];
    for (i, r) in rows.into_iter().enumerate() {
        if i > 0 {
            // Inset on the left, as macOS's are, so the rows read as one
            // group rather than as separate boxes.
            list = list.push(
                container(
                    container(Space::new())
                        .width(Length::Fill)
                        .height(Length::Fixed(1.0))
                        .style(move |_| container::background(hairline)),
                )
                .padding(iced::Padding::ZERO.left(f32::from(ROW_PADDING[1]))),
            );
        }
        list = list.push(r);
    }
    let group = container(list)
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(p.surface.into()),
            border: c.border(Border {
                color: p.hairline,
                width: 1.0,
                radius: RADIUS.into(),
            }),
            ..container::Style::default()
        });
    let group = edged(group, Surface::Etched);
    match caption {
        Some(caption) => column![
            container(text(caption.to_string()).size(12).color(p.muted))
                .padding(iced::Padding::ZERO.left(f32::from(ROW_PADDING[1]))),
            group,
        ]
        .spacing(6)
        .width(Length::Fill)
        .into(),
        None => group,
    }
}
