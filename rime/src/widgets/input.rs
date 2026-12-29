//! The one text-entry primitive: a rounded, padded text input.

use iced::advanced::widget::Id;
use iced::widget::{text_input, TextInput};
use iced::{alignment, Element, Font, Length, Padding, Pixels, Theme};

use super::edge::{edged, Surface};
use crate::theme::{chrome, field_style};

/// A [`text_field`] under construction. It is iced's text input with the edge
/// the active [`Chrome`](crate::theme::Chrome) gives it, which is why it is its
/// own type; chain the same methods as on iced's, then let it convert into an
/// `Element`.
pub struct TextField<'a, M: Clone> {
    inner: TextInput<'a, M>,
    /// Whether the kit still styles it, and so may put an edge around it.
    kits: bool,
}

/// A rounded, padded text input bound to `value`, emitting `on_input(text)` on
/// every edit.
pub fn text_field<'a, M: Clone + 'a>(
    placeholder: &'a str,
    value: &'a str,
    on_input: impl Fn(String) -> M + 'a,
) -> TextField<'a, M> {
    let field = text_input(placeholder, value)
        .on_input(on_input)
        .padding([8, 10])
        .style(field_style(chrome()));
    TextField {
        inner: match crate::typography::fonts().body {
            Some(font) => field.font(font),
            None => field,
        },
        kits: true,
    }
}

impl<'a, M: Clone + 'a> TextField<'a, M> {
    fn map(mut self, f: impl FnOnce(TextInput<'a, M>) -> TextInput<'a, M>) -> Self {
        self.inner = f(self.inner);
        self
    }

    /// The id to focus it by.
    pub fn id(self, id: impl Into<Id>) -> Self {
        self.map(|i| i.id(id))
    }

    /// Show dots for what is typed. A real password belongs in a
    /// [`secure_input`](super::secure_input), which keeps it out of messages.
    pub fn secure(self, secure: bool) -> Self {
        self.map(|i| i.secure(secure))
    }

    /// What an edit sends, in place of what it was made with.
    pub fn on_input(self, on_input: impl Fn(String) -> M + 'a) -> Self {
        self.map(|i| i.on_input(on_input))
    }

    /// What an edit sends; `None` disables the field.
    pub fn on_input_maybe(self, on_input: Option<impl Fn(String) -> M + 'a>) -> Self {
        self.map(|i| i.on_input_maybe(on_input))
    }

    /// What Enter sends.
    pub fn on_submit(self, message: M) -> Self {
        self.map(|i| i.on_submit(message))
    }

    /// What Enter sends, if anything.
    pub fn on_submit_maybe(self, message: Option<M>) -> Self {
        self.map(|i| i.on_submit_maybe(message))
    }

    /// What a paste sends, in place of what an edit does.
    pub fn on_paste(self, on_paste: impl Fn(String) -> M + 'a) -> Self {
        self.map(|i| i.on_paste(on_paste))
    }

    /// What a paste sends, if anything of its own.
    pub fn on_paste_maybe(self, on_paste: Option<impl Fn(String) -> M + 'a>) -> Self {
        self.map(|i| i.on_paste_maybe(on_paste))
    }

    /// The font, in place of the kit's body font.
    pub fn font(self, font: Font) -> Self {
        self.map(|i| i.font(font))
    }

    /// An icon inside the field.
    pub fn icon(self, icon: text_input::Icon<Font>) -> Self {
        self.map(|i| i.icon(icon))
    }

    /// Set the width.
    pub fn width(self, width: impl Into<Length>) -> Self {
        self.map(|i| i.width(width))
    }

    /// Set the room around the text.
    pub fn padding(self, padding: impl Into<Padding>) -> Self {
        self.map(|i| i.padding(padding))
    }

    /// Set the text size.
    pub fn size(self, size: impl Into<Pixels>) -> Self {
        self.map(|i| i.size(size))
    }

    /// Set the height of a line of text.
    pub fn line_height(self, height: impl Into<iced::widget::text::LineHeight>) -> Self {
        self.map(|i| i.line_height(height))
    }

    /// Set which side the text sits on.
    pub fn align_x(self, alignment: impl Into<alignment::Horizontal>) -> Self {
        self.map(|i| i.align_x(alignment))
    }

    /// A style of the caller's own, in place of the kit's and of any edge the
    /// chrome would add.
    pub fn style(
        mut self,
        style: impl Fn(&Theme, text_input::Status) -> text_input::Style + 'a,
    ) -> Self {
        self.kits = false;
        self.map(|i| i.style(style))
    }
}

impl<'a, M: Clone + 'a> From<TextField<'a, M>> for Element<'a, M> {
    fn from(field: TextField<'a, M>) -> Self {
        if field.kits {
            edged(field.inner, Surface::Sunken)
        } else {
            field.inner.into()
        }
    }
}
