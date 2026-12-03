//! What a window shows before it has anything to show: the app's name, a line
//! saying what it does, the one action that starts it, and a hint, centred.
//!
//! Reach for it for a first launch or an emptied list, where a blank pane would
//! leave someone guessing. Build it with [`empty_state`] and chain what it
//! needs; anything more (a warning, a second button) goes in with
//! [`EmptyState::push`], below the rest.

use crate::typography::{heading, text};
use iced::widget::{center, column};
use iced::{Alignment, Element};

use crate::theme::tokens;
use crate::widgets::caption;

/// Size of the title.
const TITLE_SIZE: f32 = 28.0;
/// Size of the blurb under it.
const BLURB_SIZE: f32 = 14.0;
/// Space between the parts.
const SPACING: f32 = 14.0;

/// An empty state under construction; it becomes an `Element` with `.into()`.
pub struct EmptyState<'a, M> {
    title: String,
    blurb: Option<String>,
    action: Option<Element<'a, M>>,
    hint: Option<String>,
    extra: Vec<Element<'a, M>>,
}

/// An empty state titled `title`.
pub fn empty_state<'a, M: 'a>(title: impl Into<String>) -> EmptyState<'a, M> {
    EmptyState {
        title: title.into(),
        blurb: None,
        action: None,
        hint: None,
        extra: Vec::new(),
    }
}

impl<'a, M: 'a> EmptyState<'a, M> {
    /// One line on what the app does, muted, under the title.
    pub fn blurb(mut self, blurb: impl Into<String>) -> Self {
        self.blurb = Some(blurb.into());
        self
    }

    /// The action that starts things, usually a primary button.
    pub fn action(mut self, action: impl Into<Element<'a, M>>) -> Self {
        self.action = Some(action.into());
        self
    }

    /// A caption under the action: what it accepts, another way in.
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Anything else, below the hint, in the order pushed.
    pub fn push(mut self, element: impl Into<Element<'a, M>>) -> Self {
        self.extra.push(element.into());
        self
    }
}

impl<'a, M: 'a> From<EmptyState<'a, M>> for Element<'a, M> {
    fn from(state: EmptyState<'a, M>) -> Self {
        let p = tokens();
        let mut col = column![heading(state.title).size(TITLE_SIZE).color(p.ink)]
            .spacing(SPACING)
            .align_x(Alignment::Center);
        if let Some(blurb) = state.blurb {
            col = col.push(text(blurb).size(BLURB_SIZE).color(p.muted));
        }
        if let Some(action) = state.action {
            col = col.push(action);
        }
        if let Some(hint) = state.hint {
            col = col.push(caption(&hint));
        }
        for element in state.extra {
            col = col.push(element);
        }
        center(col).into()
    }
}
