//! A heading that folds away what is under it: a chevron and a label, and,
//! when open, its content below.
//!
//! Reach for it for a list of groups the person opens and closes: playlists
//! in a sidebar, sections of an inspector, categories of settings.
//!
//! Stateless like the rest of the kit: the caller says whether it is open
//! and gets `on_toggle` when the heading is clicked. The heading's trailing
//! slot holds anything small (a count, a badge).
//!
//! Its label is drawn in the heading font, as a section's title. When the
//! disclosures are themselves the items of a list (playlists in a
//! sidebar), [`Disclosure::plain`] draws it in the body font instead.

use crate::typography::{heading, text};
use iced::widget::{button, column, container, row, Space};
use iced::{Alignment, Element, Length};

use crate::icons::{glyph, icon};
use crate::theme::{rounded, tokens};

/// The heading's text size.
pub const LABEL_SIZE: f32 = 13.0;
/// How far the content is indented under the heading.
pub const INDENT: f32 = 18.0;

/// A disclosure being built; see [`disclosure`].
pub struct Disclosure<'a, M> {
    label: String,
    open: bool,
    on_toggle: M,
    content: Element<'a, M>,
    trailing: Option<Element<'a, M>>,
    plain: bool,
}

/// A heading `label`, open or not, sending `on_toggle` when clicked, over
/// `content`.
pub fn disclosure<'a, M: Clone + 'a>(
    label: &str,
    open: bool,
    on_toggle: M,
    content: impl Into<Element<'a, M>>,
) -> Disclosure<'a, M> {
    Disclosure {
        label: label.to_string(),
        open,
        on_toggle,
        content: content.into(),
        trailing: None,
        plain: false,
    }
}

impl<'a, M: Clone + 'a> Disclosure<'a, M> {
    /// Something small at the heading's right end: a count, a badge.
    pub fn trailing(mut self, element: impl Into<Element<'a, M>>) -> Self {
        self.trailing = Some(element.into());
        self
    }

    /// The label in the body font: for a disclosure that is an item of a
    /// list rather than the title of a section.
    pub fn plain(mut self) -> Self {
        self.plain = true;
        self
    }
}

impl<'a, M: Clone + 'a> From<Disclosure<'a, M>> for Element<'a, M> {
    fn from(d: Disclosure<'a, M>) -> Self {
        let pal = tokens();
        let chevron = if d.open {
            glyph::CHEVRON_DOWN
        } else {
            glyph::CHEVRON_RIGHT
        };
        let mut heading = row![
            icon(chevron).size(12).color(pal.muted),
            if d.plain {
                text(d.label)
            } else {
                heading(d.label)
            }
            .size(LABEL_SIZE)
            .color(pal.ink),
            Space::new().width(Length::Fill),
        ]
        .spacing(6)
        .align_y(Alignment::Center);
        if let Some(trailing) = d.trailing {
            heading = heading.push(trailing);
        }
        let heading = button(heading)
            .on_press(d.on_toggle)
            .padding([4, 6])
            .width(Length::Fill)
            .style(rounded(button::text));
        if d.open {
            column![
                heading,
                container(d.content).padding(iced::Padding {
                    left: INDENT,
                    ..iced::Padding::ZERO
                })
            ]
            .into()
        } else {
            heading.into()
        }
    }
}

#[cfg(test)]
#[path = "disclosure_tests.rs"]
mod tests;
