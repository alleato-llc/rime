//! A child window drawn over its parent: the parent's title strip (a close
//! button and the title), an optional toolbar under it, and a body, on the
//! window's own background, rounded and shadowed like a window, over a
//! light scrim.
//!
//! Reach for it when an overlay should read as a window of the app rather
//! than a dialog: settings, an inspector, a track's or file's details. Its
//! chrome matches [`title_bar`](super::title_bar) so it looks like the
//! window it sits over. A click on the scrim does nothing, as a window's
//! sheet does not close by clicking beside it; the close button sends
//! `on_close`, and Escape is the host's to map to the same message.
//!
//! ```ignore
//! child_window(page, "Settings", body, Msg::Close)
//!     .toolbar(segmented(&tabs, active, Msg::Tab))
//!     .size(560.0, 520.0)
//!     .into()
//! ```

use iced::widget::{center, column, container, opaque, row, stack, Space};
use iced::{border, Alignment, Border, Color, Element, Length, Shadow, Vector};

use super::edge::{edged, titled, Surface, STRIPE_INSET};
use super::title_bar::{buttons_width, title_text, window_buttons, Glyph, HEIGHT};
use crate::theme::{chrome, tokens, Edges, TitleLayout};

/// The close button's id, for tests to find it by: it shows a glyph, not
/// a word. One child window open at a time.
pub const CLOSE: &str = "rime-child-window-close";

/// The window's corner radius, as macOS draws a window's.
const RADIUS: f32 = 10.0;
/// Room kept between the window and the parent's edges.
const MARGIN: f32 = 24.0;

/// A child window over `base`. Build it with [`child_window`] and turn it
/// into an element with `.into()`.
pub struct ChildWindow<'a, M> {
    base: Element<'a, M>,
    title: &'a str,
    toolbar: Option<Element<'a, M>>,
    body: Element<'a, M>,
    on_close: M,
    width: f32,
    height: Option<f32>,
}

/// A child window titled `title` showing `body` over `base`; its close
/// button sends `on_close`. 480 wide and as tall as its body until
/// [`ChildWindow::size`] says otherwise.
pub fn child_window<'a, M>(
    base: impl Into<Element<'a, M>>,
    title: &'a str,
    body: impl Into<Element<'a, M>>,
    on_close: M,
) -> ChildWindow<'a, M> {
    ChildWindow {
        base: base.into(),
        title,
        toolbar: None,
        body: body.into(),
        on_close,
        width: 480.0,
        height: None,
    }
}

impl<'a, M> ChildWindow<'a, M> {
    /// A toolbar under the title, centred, as a settings window's tabs
    /// are; part of the chrome, so a line parts it from the body.
    pub fn toolbar(mut self, toolbar: impl Into<Element<'a, M>>) -> Self {
        self.toolbar = Some(toolbar.into());
        self
    }

    /// The window's width and its height, chrome included: a fixed height
    /// keeps the window still when its body changes.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = Some(height);
        self
    }

    /// The window's width, its height following its body.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

impl<'a, M: Clone + 'a> From<ChildWindow<'a, M>> for Element<'a, M> {
    fn from(w: ChildWindow<'a, M>) -> Self {
        let (p, c) = (tokens(), chrome());
        // The strip as the parent's title bar lays it out: the button at the end
        // the theme has it, and a centred title centred on the window, as much room
        // on the one side as the button takes on the other.
        let button = vec![(CLOSE, Glyph::Close, w.on_close)];
        let side = Length::Fixed(buttons_width(&button));
        let button = container(window_buttons(button))
            .width(side)
            .center_y(Length::Fill);
        let title = title_text(w.title, None, c.title);
        let strip = if c.title_layout() == TitleLayout::Trailing {
            row![title, button]
        } else {
            row![button, title, Space::new().width(side)]
        }
        .height(Length::Fixed(HEIGHT))
        .align_y(Alignment::Center);
        // Its top corners, and all four in the house look.
        let corners = match c.title {
            Some(title) => border::top(title.radius),
            None => border::radius(c.corner(RADIUS)),
        };
        let bevelled = matches!(c.edges, Edges::Bevel(_));
        let strip: Element<'a, M> = match c.title {
            // Inside the window's own edge: a bevel and a line of gray, or one line.
            Some(title) => {
                let edge = if bevelled { 3.0 } else { 1.0 };
                let radius = (title.radius - edge).max(0.0);
                container(titled(strip, title, radius, STRIPE_INSET))
                    .padding(iced::Padding::new(edge).bottom(0))
                    .into()
            }
            None => strip.into(),
        };
        // A window under a colored title has its frame in that color.
        let line = match c.title {
            Some(title) if !title.stripes => title.from,
            _ => p.hairline,
        };
        let mut chrome = column![strip];
        if let Some(toolbar) = w.toolbar {
            chrome = chrome.push(
                container(toolbar).center_x(Length::Fill).padding(
                    iced::Padding::ZERO
                        .top(if c.title.is_some() { 10 } else { 0 })
                        .bottom(10)
                        .left(16)
                        .right(16),
                ),
            );
        }
        let hairline = p.hairline;
        let rule = container(Space::new())
            .width(Length::Fill)
            .height(Length::Fixed(1.0))
            .style(move |_| container::background(hairline));
        let body = container(w.body)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(20);
        // No child paints a background: the window's own, under its
        // rounded border, is the one the chrome and the body show.
        let mut window = container(column![chrome, rule, body])
            .width(Length::Fixed(w.width))
            .style(move |_| container::Style {
                background: Some(p.bg.into()),
                border: Border {
                    color: line,
                    width: if bevelled { 0.0 } else { 1.0 },
                    radius: corners,
                },
                shadow: c.shadow(Shadow {
                    color: Color {
                        a: if p.is_dark() { 0.55 } else { 0.3 },
                        ..Color::BLACK
                    },
                    offset: Vector::new(0.0, 12.0),
                    blur_radius: 40.0,
                }),
                ..container::Style::default()
            });
        window = match w.height {
            Some(h) => window.height(Length::Fixed(h)),
            None => window.height(Length::Shrink),
        };
        // A light scrim: the parent stays readable behind, but is plainly
        // not the one taking input.
        let scrim = center(opaque(edged(window, Surface::Raised)))
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(MARGIN)
            .style(|_| container::Style {
                background: Some(
                    Color {
                        a: 0.22,
                        ..Color::BLACK
                    }
                    .into(),
                ),
                ..container::Style::default()
            });
        stack![w.base, opaque(scrim)].into()
    }
}

#[cfg(test)]
#[path = "child_window_tests.rs"]
mod tests;
