//! A capacity meter: how much of a fixed budget is used.
//!
//! Reach for it when a number only means something against its limit: bytes
//! of a quota, characters of a maximum, slots of a pool. For a task's
//! progress over time, or a value with no ceiling, use something else (a
//! [`stat`](crate::widgets::stat) for the latter).

use crate::typography::text;
use iced::widget::{column, container, row, Space};
use iced::{Border, Color, Element, Length};

use super::edge::progress;
use crate::theme::{chrome, tokens};

/// Track thickness, in logical pixels. A retro theme's bar is thicker, to have room
/// for its blocks.
const THICKNESS: f32 = 6.0;

/// A `label` and right-aligned `readout` over a thin bar filled to `fraction`
/// (clamped to `0..=1`) in `color`.
///
/// The caller formats the readout and picks the color, usually a
/// [`Palette`](crate::theme::Palette) token: `accent` while there is room,
/// `warn` when nearly full, `danger` when over. The meter cannot know where
/// "nearly" starts for the caller's quantity. Over-budget values simply draw
/// full; say by how much in the readout.
///
/// # Compared to raw iced
///
/// ```ignore
/// // raw iced — iced's progress_bar has no label or readout and takes its
/// // colors from the five-slot theme, so each call restyles it
/// column![
///     row![text("Capacity").size(12).color(muted), horizontal_space(), text("84 of 28,800 bytes").size(12).color(ink)],
///     progress_bar(0.0..=1.0, used).girth(6).style(|_| progress_bar::Style { /* track, bar, radius … */ }),
/// ].spacing(5)
///
/// // rime
/// meter("Capacity", "84 of 28,800 bytes", used, theme::tokens().accent)
/// ```
pub fn meter<'a, M: 'a>(label: &str, readout: &str, fraction: f32, color: Color) -> Element<'a, M> {
    let (p, c) = (tokens(), chrome());
    let head = row![
        text(label.to_string()).size(12).color(p.muted),
        Space::new().width(Length::Fill),
        text(readout.to_string()).size(12).color(p.ink),
    ];
    if !c.is_soft() {
        // NaN is an empty bar there too: it is neither above nothing nor full.
        return column![head, progress(fraction, color)]
            .spacing(5)
            .width(Length::Fill)
            .into();
    }
    let radius = THICKNESS / 2.0;
    // FillPortion takes whole parts; a thousand of them is finer than a pixel.
    // NaN (0/0 from an empty budget) clamps to an empty bar.
    let filled = if fraction.is_nan() {
        0
    } else {
        (fraction.clamp(0.0, 1.0) * 1000.0).round() as u16
    };
    let part = |portion: u16, fill: Option<Color>| {
        container(Space::new().height(THICKNESS))
            .width(Length::FillPortion(portion))
            .style(move |_theme| container::Style {
                background: fill.map(Into::into),
                border: Border {
                    radius: radius.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            })
    };
    let mut bar = row![];
    if filled > 0 {
        bar = bar.push(part(filled, Some(color)));
    }
    if filled < 1000 {
        bar = bar.push(part(1000 - filled, None));
    }
    let track = container(bar)
        .width(Length::Fill)
        .style(move |_theme| container::Style {
            background: Some(p.hairline.into()),
            border: Border {
                radius: radius.into(),
                ..Border::default()
            },
            ..container::Style::default()
        });
    column![head, track].spacing(5).width(Length::Fill).into()
}
