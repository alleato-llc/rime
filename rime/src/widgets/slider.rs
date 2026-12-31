//! A labeled horizontal slider with a live readout — the "how much" control
//! (intensities, opacities, volumes). Stateless: it renders `value` within
//! `range` and emits `on_change(new)` as the handle moves; the host owns the
//! value. The sibling of [`stepper`](super::stepper) for continuous amounts.

use std::ops::RangeInclusive;

use crate::typography::text;
use iced::widget::{row, slider as islider};
use iced::{Alignment, Border, Color, Element, Length};

use super::edge::{slider_edge, THUMB};
use crate::theme::{chrome, tokens, Chrome, Edges};

/// `slider` at `fraction` of its range, in the active chrome: iced's own look for the
/// kit's bare sliders (a channel of a color, a player's seek bar) in the house one.
pub(super) fn dressed<'a, M: Clone + 'a>(
    slider: islider::Slider<'a, f32, M>,
    fraction: f32,
) -> Element<'a, M> {
    match retro_style(chrome()) {
        Some(style) => slider_edge(slider.style(style), fraction),
        None => slider.into(),
    }
}

/// The thumb of a chrome other than the house one, and no rail: `slider_edge` draws a
/// groove in its place.
fn retro_style(
    chrome: Chrome,
) -> Option<impl Fn(&iced::Theme, islider::Status) -> islider::Style + Copy> {
    let p = tokens();
    let (radius, border_width, border_color) = match chrome.edges {
        Edges::Soft => return None,
        Edges::Frame(frame) => (frame.button_radius.min(2.0), 1.0, frame.button_line),
        Edges::Bevel(_) => (0.0, 0.0, Color::TRANSPARENT),
    };
    // System 7's window is as white as its thumb, which its line alone tells apart.
    Some(move |_theme: &iced::Theme, _status| islider::Style {
        rail: islider::Rail {
            backgrounds: (Color::TRANSPARENT.into(), Color::TRANSPARENT.into()),
            width: 4.0,
            border: Border::default(),
        },
        handle: islider::Handle {
            shape: islider::HandleShape::Rectangle {
                width: THUMB,
                border_radius: radius.into(),
            },
            background: chrome.face(p.surface).into(),
            border_width,
            border_color,
        },
    })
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
    let p = tokens();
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
    let style = move |_theme: &iced::Theme, _status| islider::Style {
        rail: islider::Rail {
            backgrounds: (p.accent.into(), p.fill(2.2).into()),
            width: 4.0,
            border: Border {
                radius: 2.0.into(),
                ..Border::default()
            },
        },
        handle: islider::Handle {
            shape: islider::HandleShape::Circle { radius: 9.0 },
            background: Color::WHITE.into(),
            border_width: 1.0,
            border_color: if p.is_dark() {
                Color::TRANSPARENT
            } else {
                p.hairline
            },
        },
    };
    let span = range.end() - range.start();
    let fraction = (value - range.start()) / span.max(f32::MIN_POSITIVE);
    r.push(dressed(
        islider::Slider::new(range, value, on_change)
            .step(step)
            .style(style),
        fraction,
    ))
    .push(
        text(readout.into())
            .size(12)
            .color(p.muted)
            .width(Length::Fixed(48.0)),
    )
    .into()
}
