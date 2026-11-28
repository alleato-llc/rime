//! A file-path input with a trailing browse button.
//!
//! Reach for it wherever the user names a file: they can type or paste a path,
//! or press the button and pick one. rime does no I/O, so the button only
//! emits a message; the host opens its own native dialog (iced has none; `rfd`
//! is the usual choice) and writes the chosen path back into `value`.

use iced::widget::row;
use iced::{Alignment, Element, Length};

use super::{button, text_field};

/// A path field bound to `value` (edits arrive via `on_input`) with a
/// bordered button labelled `browse` that emits `on_browse`. Wrap it in
/// [`labeled`](crate::widgets::labeled) for a caption.
///
/// # Compared to raw iced
///
/// ```ignore
/// // raw iced
/// row![
///     text_input("cover.png", &self.cover).on_input(Message::Cover).padding([8, 10]).style(input_style),
///     button(text("Browse…").size(13)).on_press(Message::BrowseCover).padding([7, 16]).style(rounded(button::secondary)),
/// ].spacing(8).align_y(Alignment::Center)
///
/// // rime
/// path_field("cover.png", &self.cover, Message::Cover, "Browse…", Message::BrowseCover)
/// ```
pub fn path_field<'a, M: Clone + 'a>(
    placeholder: &'a str,
    value: &'a str,
    on_input: impl Fn(String) -> M + 'a,
    browse: &str,
    on_browse: M,
) -> Element<'a, M> {
    row![
        text_field(placeholder, value, on_input).width(Length::Fill),
        button::bordered(browse, on_browse),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}
