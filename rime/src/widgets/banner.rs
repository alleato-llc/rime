//! A full-width dismissible banner — a transient notification strip with a message
//! and a close (✕) button on a surface background. Hosts drop it at the top of their
//! layout; the ✕ emits `on_dismiss`.
//!
//! [`notice`] is its fuller sibling, for the result of an action: several lines
//! in a [`Tone`]'s color and a "Dismiss" button. Reach for it when a save, a run
//! or a failure has more to say than one line.

use crate::typography::text;
use iced::widget::{button, column, container, row, Space};
use iced::{Alignment, Element, Font, Length};

use crate::theme::tokens;

/// A notification strip showing `message`, with a trailing ✕ that emits `on_dismiss`.
pub fn banner<'a, M: Clone + 'a>(message: &str, on_dismiss: M) -> Element<'a, M> {
    let p = tokens();
    let close = button(text("✕").font(Font::MONOSPACE).size(12).color(p.muted))
        .on_press(on_dismiss)
        .style(button::text);
    let content = row![
        text(message.to_string()).size(13).color(p.ink),
        Space::new().width(Length::Fill),
        close,
    ]
    .spacing(8)
    .padding([4, 8]);
    container(content)
        .width(Length::Fill)
        .style(move |_| container::background(p.surface))
        .into()
}

/// What a [`notice`] reports, which decides the color of its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tone {
    /// Something happened as asked: ink.
    #[default]
    Info,
    /// Something finished well and is worth marking: `success`.
    Success,
    /// It worked, with a caveat: `warn`.
    Warning,
    /// It did not work: `danger`.
    Error,
}

/// Size of a notice's text.
const NOTICE_TEXT: f32 = 13.0;

/// A full-width strip of `lines` in `tone`'s color, with a "Dismiss" button
/// that emits `on_dismiss`. The lines are shown as given: text that came from
/// a file or another program should be escaped by the caller first.
pub fn notice<'a, M: Clone + 'a>(
    tone: Tone,
    lines: &[impl AsRef<str>],
    on_dismiss: M,
) -> Element<'a, M> {
    let p = tokens();
    let color = match tone {
        Tone::Info => p.ink,
        Tone::Success => p.success,
        Tone::Warning => p.warn,
        Tone::Error => p.danger,
    };
    let lines: Vec<Element<'a, M>> = lines
        .iter()
        .map(|l| {
            text(l.as_ref().to_string())
                .size(NOTICE_TEXT)
                .color(color)
                .into()
        })
        .collect();
    container(
        row![
            column(lines).spacing(2).width(Length::Fill),
            crate::widgets::button::ghost_compact("Dismiss", on_dismiss),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding([8, 12])
    .width(Length::Fill)
    .style(move |_| container::background(p.surface))
    .into()
}
