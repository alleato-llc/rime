//! Two panes with a draggable divider between them: side by side
//! ([`Axis::Horizontal`]) or one above the other ([`Axis::Vertical`]).
//!
//! Reach for it whenever the person sizes a pane: a sidebar beside a list,
//! a detail pane under a table, an inspector. Nest splits for more panes.
//!
//! Stateless like the rest of the kit: the caller owns the pane's size and
//! passes it in; a drag reports the size it asks for (kept within the range
//! given) through `on_drag`, and its end through `on_release`, which is the
//! moment to save it. Only the drag in progress lives in the widget tree.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad};
use iced::advanced::widget::{tree, Tree, Widget};
use iced::advanced::{Clipboard, Shell};
use iced::widget::{column, container, row};
use iced::{mouse, Border, Element, Event, Length, Point, Rectangle, Shadow, Size};

use crate::theme::tokens;

/// How wide the divider's grip is, in logical pixels: what the pointer can
/// catch. The line drawn in it is one pixel.
pub const GRIP: f32 = 6.0;

/// Which way the panes sit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    /// Side by side, with an upright divider.
    Horizontal,
    /// One above the other, with a level divider.
    Vertical,
}

/// Which pane has the size the caller holds; the other takes the rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fixed {
    First,
    Second,
}

/// A split being built; see [`split`].
pub struct Split<'a, M> {
    first: Element<'a, M>,
    second: Element<'a, M>,
    axis: Axis,
    fixed: Fixed,
    size: f32,
    range: (f32, f32),
    on_drag: Option<Box<dyn Fn(f32) -> M + 'a>>,
    on_release: Option<M>,
}

/// `first` and `second` with a divider between them along `axis`. The first
/// pane is 240 pixels until [`Split::size`] says otherwise.
pub fn split<'a, M: Clone + 'a>(
    first: impl Into<Element<'a, M>>,
    second: impl Into<Element<'a, M>>,
    axis: Axis,
) -> Split<'a, M> {
    Split {
        first: first.into(),
        second: second.into(),
        axis,
        fixed: Fixed::First,
        size: 240.0,
        range: (0.0, f32::INFINITY),
        on_drag: None,
        on_release: None,
    }
}

impl<'a, M: Clone + 'a> Split<'a, M> {
    /// `pane` is `size` logical pixels along the axis; the other fills the
    /// rest.
    pub fn size(mut self, pane: Fixed, size: f32) -> Self {
        self.fixed = pane;
        self.size = size;
        self
    }

    /// The sizes a drag may ask for.
    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.range = (min, max.max(min));
        self
    }

    /// What a drag reports: the size it asks for, within the range.
    pub fn on_drag(mut self, f: impl Fn(f32) -> M + 'a) -> Self {
        self.on_drag = Some(Box::new(f));
        self
    }

    /// What the end of a drag reports.
    pub fn on_release(mut self, message: M) -> Self {
        self.on_release = Some(message);
        self
    }
}

impl<'a, M: Clone + 'a> From<Split<'a, M>> for Element<'a, M> {
    fn from(s: Split<'a, M>) -> Self {
        let size = s.size.max(0.0);
        let fixed = |e: Element<'a, M>| -> Element<'a, M> {
            match s.axis {
                Axis::Horizontal => container(e).width(size).height(Length::Fill).into(),
                Axis::Vertical => container(e).height(size).width(Length::Fill).into(),
            }
        };
        let fill = |e: Element<'a, M>| -> Element<'a, M> {
            container(e).width(Length::Fill).height(Length::Fill).into()
        };
        let (first, second) = match s.fixed {
            Fixed::First => (fixed(s.first), fill(s.second)),
            Fixed::Second => (fill(s.first), fixed(s.second)),
        };
        let divider: Element<'a, M> = Element::new(Divider {
            axis: s.axis,
            // Dragging toward the second pane grows the first, and shrinks
            // the second.
            sign: if s.fixed == Fixed::First { 1.0 } else { -1.0 },
            size,
            range: s.range,
            on_drag: s.on_drag,
            on_release: s.on_release,
            // Read now: the palette is only open while the view is built.
            color: tokens().hairline,
        });
        match s.axis {
            Axis::Horizontal => row![first, divider, second].height(Length::Fill).into(),
            Axis::Vertical => column![first, divider, second].width(Length::Fill).into(),
        }
    }
}

/// The grip between the panes.
struct Divider<'a, M> {
    axis: Axis,
    sign: f32,
    size: f32,
    range: (f32, f32),
    on_drag: Option<Box<dyn Fn(f32) -> M + 'a>>,
    on_release: Option<M>,
    color: iced::Color,
}

/// A drag in progress: where it started along the axis, and the size then.
#[derive(Debug, Default)]
struct State {
    drag: Option<(f32, f32)>,
}

impl<M> Divider<'_, M> {
    fn along(&self, p: Point) -> f32 {
        match self.axis {
            Axis::Horizontal => p.x,
            Axis::Vertical => p.y,
        }
    }
}

impl<M: Clone, Theme, Renderer: renderer::Renderer> Widget<M, Theme, Renderer> for Divider<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        match self.axis {
            Axis::Horizontal => Size::new(Length::Fixed(GRIP), Length::Fill),
            Axis::Vertical => Size::new(Length::Fill, Length::Fixed(GRIP)),
        }
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = <Self as Widget<M, Theme, Renderer>>::size(self);
        layout::Node::new(limits.resolve(size.width, size.height, Size::ZERO))
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(p) = cursor.position_over(layout.bounds()) {
                    state.drag = Some((self.along(p), self.size));
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                if let Some((from, size)) = state.drag {
                    let wanted = size + self.sign * (self.along(*position) - from);
                    let wanted = wanted.clamp(self.range.0, self.range.1);
                    if let Some(on_drag) = &self.on_drag {
                        shell.publish(on_drag(wanted));
                    }
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                if state.drag.is_some() =>
            {
                state.drag = None;
                if let Some(m) = &self.on_release {
                    shell.publish(m.clone());
                }
                shell.capture_event();
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        let dragging = tree.state.downcast_ref::<State>().drag.is_some();
        if dragging || cursor.is_over(layout.bounds()) {
            match self.axis {
                Axis::Horizontal => mouse::Interaction::ResizingHorizontally,
                Axis::Vertical => mouse::Interaction::ResizingVertically,
            }
        } else {
            mouse::Interaction::None
        }
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let b = layout.bounds();
        let line = match self.axis {
            Axis::Horizontal => Rectangle {
                x: (b.x + b.width / 2.0).floor(),
                width: 1.0,
                ..b
            },
            Axis::Vertical => Rectangle {
                y: (b.y + b.height / 2.0).floor(),
                height: 1.0,
                ..b
            },
        };
        renderer.fill_quad(
            Quad {
                bounds: line,
                border: Border::default(),
                shadow: Shadow::default(),
                snap: true,
            },
            self.color,
        );
    }
}

impl<M> std::fmt::Debug for Divider<'_, M> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Divider")
            .field("axis", &self.axis)
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
#[path = "split_tests.rs"]
mod tests;
