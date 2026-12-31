//! Content in a window onto it that scrolls, with a scroll bar in the active chrome.
//!
//! Reach for it over iced's `scrollable` when a retro theme is on offer: those had
//! wide gray bars beside the content, where the house look's thin one floats over it.
//! In the house look it is iced's own. For a `scrollable` you need to build yourself,
//! [`scroll_style`](crate::theme::scroll_style) is the style alone, without a bevel
//! around the thumb.

use iced::widget::scrollable::{Direction, Scrollable, Scrollbar, Viewport};
use iced::widget::Id;
use iced::{Element, Length};

use super::edge::{scroll_edge, BAR};
use crate::theme::{chrome, scroll_style, Edges};

/// Content that scrolls. Build it with [`scroll`] and turn it into an element with
/// `.into()`.
pub struct Scroll<'a, M> {
    inner: Scrollable<'a, M>,
    horizontal: bool,
    thickness: Option<f32>,
}

/// `content`, scrolling up and down where it is taller than its room. As tall as its
/// content until [`Scroll::height`] says otherwise.
pub fn scroll<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Scroll<'a, M> {
    Scroll {
        inner: Scrollable::new(content),
        horizontal: false,
        thickness: None,
    }
}

impl<'a, M: 'a> Scroll<'a, M> {
    /// Scroll from side to side instead.
    pub fn horizontal(mut self) -> Self {
        self.horizontal = true;
        self
    }

    /// How thick the bar is in the house look; a retro theme's is its own.
    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = Some(thickness);
        self
    }

    /// Set the width.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.inner = self.inner.width(width);
        self
    }

    /// Set the height.
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.inner = self.inner.height(height);
        self
    }

    /// Its id, to scroll it with iced's operations.
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.inner = self.inner.id(id);
        self
    }

    /// What scrolling sends.
    pub fn on_scroll(mut self, message: impl Fn(Viewport) -> M + 'a) -> Self {
        self.inner = self.inner.on_scroll(message);
        self
    }
}

impl<'a, M: 'a> From<Scroll<'a, M>> for Element<'a, M> {
    fn from(scroll: Scroll<'a, M>) -> Self {
        let chrome = chrome();
        let bar = match (chrome.is_soft(), scroll.thickness) {
            // Beside the content, not over it.
            (false, _) => Scrollbar::new().width(BAR).scroller_width(BAR).spacing(0),
            (true, Some(thickness)) => Scrollbar::new().width(thickness).scroller_width(thickness),
            (true, None) => Scrollbar::new(),
        };
        let inner = scroll.inner.direction(if scroll.horizontal {
            Direction::Horizontal(bar)
        } else {
            Direction::Vertical(bar)
        });
        match chrome.edges {
            Edges::Soft => inner.into(),
            Edges::Frame(_) => inner.style(scroll_style()).into(),
            Edges::Bevel(bevel) => {
                scroll_edge(inner.style(scroll_style()), bevel, scroll.horizontal)
            }
        }
    }
}

#[cfg(test)]
#[path = "scroll_tests.rs"]
mod tests;
