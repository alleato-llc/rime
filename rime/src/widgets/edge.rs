//! The edge of a surface, in the active [`Chrome`](crate::theme::Chrome): what
//! makes a button stand up from a retro window and a field sink into it.
//!
//! Reach for [`edged`] around a panel or a control of your own that should take
//! the same edge as the kit's. iced draws a border in one color, and a bevel
//! has four, so the bevel is painted here, over the content. In every other
//! chrome an iced border is enough and `edged` hands the content back as it
//! was: pair it with [`Chrome::border`](crate::theme::Chrome::border) in the
//! content's own style, which draws the line where there is one to draw.
//!
//! The edge lies *over* the outer two pixels of the content and changes nothing
//! about its size, so a theme can be switched without the layout moving.

use iced::advanced::widget::{tree, Operation, Tree};
use iced::advanced::Renderer as _;
use iced::advanced::{layout, mouse, overlay, renderer, Clipboard, Layout, Shell, Widget};
use iced::gradient::ColorStop;
use iced::widget::container;
use iced::{
    border, gradient, touch, Background, Border, Color, Element, Event, Length, Padding, Radians,
    Rectangle, Renderer, Size, Theme, Vector,
};

use crate::theme::{chrome, Bevel, Chrome, Edges, Palette, TitlePaint};

/// How a surface sits on the one behind it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    /// Standing up: a button, a window, a menu.
    Raised,
    /// A raised button inside a dark line: the one Enter would press.
    Default,
    /// Let in: a field, the chosen one of a row of buttons.
    Sunken,
    /// A groove around a group.
    Etched,
}

/// `content` with the active chrome's edge as `surface` has it.
pub fn edged<'a, M: 'a>(content: impl Into<Element<'a, M>>, surface: Surface) -> Element<'a, M> {
    paint(content.into(), surface, false)
}

/// [`edged`], sinking while it is pressed when `pressable`.
pub(crate) fn pressed_edge<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    surface: Surface,
    pressable: bool,
) -> Element<'a, M> {
    paint(content.into(), surface, pressable)
}

fn paint<'a, M: 'a>(content: Element<'a, M>, surface: Surface, pressable: bool) -> Element<'a, M> {
    match chrome().edges {
        Edges::Bevel(bevel) => Element::new(Painted {
            content,
            paint: Paint::Edge(bevel, surface),
            pressable,
        }),
        Edges::Soft | Edges::Frame(_) => content,
    }
}

/// `content` on a title bar painted with `title`, its top corners rounded by
/// `radius` and its stripes, if any, `inset` from either end. The content must not
/// paint a background of its own.
pub(crate) fn titled<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    title: TitlePaint,
    radius: f32,
    inset: f32,
) -> Element<'a, M> {
    Element::new(Painted {
        content: content.into(),
        paint: Paint::Title(title, radius, inset),
        pressable: false,
    })
}

/// Something on a title bar (its text, a button) on a patch of the bar's color
/// `room` wider at either side, so the stripes stop short of it.
pub(crate) fn title_patch<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    title: Option<TitlePaint>,
    room: f32,
) -> Element<'a, M> {
    match title {
        Some(title) if title.stripes => container(content)
            .padding(Padding::ZERO.left(room).right(room))
            .style(move |_| container::background(title.from))
            .into(),
        _ => content.into(),
    }
}

/// The border of a control the house look tells apart by its fill alone (a
/// segmented control's track, a stepper): none there or under a bevel, a line
/// where the chrome frames things.
pub(crate) fn control_border(chrome: Chrome, p: Palette, house: f32) -> Border {
    Border {
        color: p.hairline,
        width: if matches!(chrome.edges, Edges::Frame(_)) {
            1.0
        } else {
            0.0
        },
        radius: chrome.corner(house).into(),
    }
}

/// What is painted: over the content, or under it.
#[derive(Debug, Clone, Copy)]
enum Paint {
    Edge(Bevel, Surface),
    Title(TitlePaint, f32, f32),
}

/// Lines across a striped title bar, and the pixels from one to the next.
const STRIPES: usize = 6;
const STRIPE_STEP: f32 = 2.0;
/// The room at either end of the stripes, in a title bar.
pub(crate) const STRIPE_INSET: f32 = 2.0;

struct Painted<'a, M> {
    content: Element<'a, M>,
    paint: Paint,
    pressable: bool,
}

#[derive(Debug, Default)]
struct State {
    pressed: bool,
}

/// The tones of the outer and the inner line of an edge, each as
/// (top and left, bottom and right). `None` is no line.
type Lines = [Option<(Color, Color)>; 2];

fn lines(bevel: Bevel, surface: Surface) -> Lines {
    let Bevel {
        highlight,
        light,
        shadow,
        dark,
        ..
    } = bevel;
    match surface {
        Surface::Raised | Surface::Default => [Some((highlight, dark)), Some((light, shadow))],
        Surface::Sunken => [Some((shadow, highlight)), Some((dark, light))],
        Surface::Etched => [Some((shadow, highlight)), None],
    }
}

fn fill(renderer: &mut Renderer, bounds: Rectangle, background: impl Into<Background>) {
    renderer.fill_quad(
        renderer::Quad {
            bounds,
            snap: true,
            ..renderer::Quad::default()
        },
        background,
    );
}

/// A one-pixel line around the inside of `r`: `lit` along the top and left,
/// `shaded` along the bottom and right, which take the two shared corners.
fn ring(renderer: &mut Renderer, r: Rectangle, lit: Color, shaded: Color) {
    if r.width < 2.0 || r.height < 2.0 {
        return;
    }
    let at = |x, y, width, height| Rectangle {
        x,
        y,
        width,
        height,
    };
    fill(renderer, at(r.x, r.y, r.width - 1.0, 1.0), lit);
    fill(renderer, at(r.x, r.y, 1.0, r.height - 1.0), lit);
    fill(
        renderer,
        at(r.x, r.y + r.height - 1.0, r.width, 1.0),
        shaded,
    );
    fill(
        renderer,
        at(r.x + r.width - 1.0, r.y, 1.0, r.height),
        shaded,
    );
}

impl<M> Widget<M, Theme, Renderer> for Painted<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let child = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        layout::Node::with_children(child.size(), vec![child])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(child) = layout.children().next() {
            self.content
                .as_widget_mut()
                .operate(&mut tree.children[0], child, renderer, operation);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        // The button inside asks for the redraw when its own status changes;
        // this only has to know the same thing by then.
        let state = tree.state.downcast_mut::<State>();
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                state.pressed = self.pressable && cursor.is_over(layout.bounds());
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }) => {
                state.pressed = false;
            }
            _ => {}
        }
        if let Some(child) = layout.children().next() {
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                child,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        layout
            .children()
            .next()
            .map_or_else(Default::default, |child| {
                self.content.as_widget().mouse_interaction(
                    &tree.children[0],
                    child,
                    cursor,
                    viewport,
                    renderer,
                )
            })
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        if let Paint::Title(title, radius, inset) = self.paint {
            let paint = if title.glass.is_empty() {
                gradient::Linear::new(Radians(std::f32::consts::FRAC_PI_2))
                    .add_stop(0.0, title.from)
                    .add_stop(1.0, title.to)
            } else {
                gradient::Linear::new(Radians(std::f32::consts::PI)).add_stops(
                    title
                        .glass
                        .iter()
                        .map(|&(offset, color)| ColorStop { offset, color }),
                )
            };
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border {
                        radius: border::top(radius),
                        ..Border::default()
                    },
                    snap: true,
                    ..renderer::Quad::default()
                },
                Background::Gradient(paint.into()),
            );
            if title.stripes {
                let height = (STRIPES - 1) as f32 * STRIPE_STEP;
                let top = (bounds.y + (bounds.height - height) / 2.0).round();
                for i in 0..STRIPES {
                    let line = Rectangle {
                        x: bounds.x + inset,
                        y: top + i as f32 * STRIPE_STEP,
                        width: (bounds.width - 2.0 * inset).max(0.0),
                        height: 1.0,
                    };
                    fill(renderer, line, title.ink);
                }
            }
        }
        if let Some(child) = layout.children().next() {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                child,
                cursor,
                viewport,
            );
        }
        if let Paint::Edge(bevel, surface) = self.paint {
            let mut r = bounds;
            if surface == Surface::Default {
                ring(renderer, r, bevel.dark, bevel.dark);
                r = r.shrink(1.0);
            }
            let pressed = tree.state.downcast_ref::<State>().pressed && cursor.is_over(bounds);
            let shown = if pressed { Surface::Sunken } else { surface };
            for (lit, shaded) in lines(bevel, shown).into_iter().flatten() {
                ring(renderer, r, lit, shaded);
                r = r.shrink(1.0);
            }
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout.children().next()?,
            renderer,
            viewport,
            translation,
        )
    }
}

#[cfg(test)]
#[path = "edge_tests.rs"]
mod tests;
