//! A labeled horizontal slider with a live readout — the "how much" control
//! (intensities, opacities, volumes). Stateless: it renders `value` within
//! `range` and emits `on_change(new)` as the handle moves; the host owns the
//! value. The sibling of [`stepper`](super::stepper) for continuous amounts.

use std::ops::RangeInclusive;

use crate::typography::text;
use iced::widget::{row, slider as islider};
use iced::{Alignment, Border, Color, Element, Length};

use crate::theme::{chrome, tokens, Chrome};

/// iced's own slider style with the active chrome's knob, for the kit's bare
/// sliders (a channel of a color, a player's seek bar).
pub(super) fn plain_style(
    chrome: Chrome,
) -> impl Fn(&iced::Theme, islider::Status) -> islider::Style + Copy {
    move |theme, status| {
        let mut s = islider::default(theme, status);
        if chrome.round(1.0) == 0.0 {
            s.rail.border.radius = 0.0.into();
            s.handle.shape = islider::HandleShape::Rectangle {
                width: 9,
                border_radius: 0.0.into(),
            };
        }
        s
    }
}

/// A `label` + slider over `range` at `value`, with a right-aligned `readout`
/// (e.g. `"60%"`). Dragging the handle emits `on_change` with the new value.
pub fn slider<'a, M, F>(
    label: impl Into<String>,
    range: RangeInclusive<f32>,
    value: f32,
    readout: impl Into<String>,
    on_change: F,
) -> Element<'a, M>
where
    M: Clone + 'a,
    F: Fn(f32) -> M + 'a,
{
    let (p, c) = (tokens(), chrome());
    // A continuous control: default to ~1% granularity across the range. (iced's
    // slider defaults to a step of 1.0, which would snap a 0..=1 range to just its
    // endpoints — only the readout would ever read 0% or 100%.)
    let step = ((range.end() - range.start()) / 100.0).max(f32::MIN_POSITIVE);
    // The label reserves a fixed gutter so stacked sliders align — but only when
    // there IS a label; an empty label collapses the gutter so the slider fits a
    // tight space (e.g. hosted inside a spreadsheet cell).
    let mut r = row![].spacing(10).align_y(Alignment::Center);
    let label = label.into();
    if !label.is_empty() {
        r = r.push(
            text(label)
                .size(13)
                .color(p.ink)
                .width(Length::Fixed(170.0)),
        );
    }
    // A thin rail, accent up to the handle and neutral after it, under a white
    // knob with a hairline edge: the knob stays visible on the accent and on
    // the rail in every theme.
    // Where nothing is round, neither is the knob: an upright thumb, its edge
    // dark enough to hold it (iced draws it, so it cannot be bevelled).
    let square = c.round(1.0) == 0.0;
    let style = move |_theme: &iced::Theme, _status| islider::Style {
        rail: islider::Rail {
            backgrounds: (p.accent.into(), p.fill(2.2).into()),
            width: 4.0,
            border: Border {
                radius: c.round(2.0).into(),
                ..Border::default()
            },
        },
        handle: islider::Handle {
            shape: if square {
                islider::HandleShape::Rectangle {
                    width: 11,
                    border_radius: 0.0.into(),
                }
            } else {
                islider::HandleShape::Circle { radius: 9.0 }
            },
            background: c.face(Color::WHITE).into(),
            border_width: 1.0,
            border_color: if square {
                p.ink
            } else if p.is_dark() {
                Color::TRANSPARENT
            } else {
                p.hairline
            },
        },
    };
    r.push(
        islider::Slider::new(range, value, on_change)
            .step(step)
            .style(style),
    )
    .push(
        text(readout.into())
            .size(12)
            .color(p.muted)
            .width(Length::Fixed(48.0)),
    )
    .into()
}
