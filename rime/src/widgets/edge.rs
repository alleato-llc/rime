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

use iced::advanced::widget::{operation, tree, Operation, Tree};
use iced::advanced::Renderer as _;
use iced::advanced::{layout, mouse, overlay, renderer, Clipboard, Layout, Shell, Widget};
use iced::gradient::ColorStop;
use iced::widget::container;
use iced::{
    border, gradient, touch, window, Background, Border, Color, Element, Event, Length, Padding,
    Radians, Rectangle, Renderer, Size, Theme, Vector,
};

use crate::theme::{chrome, tokens, Bevel, Chrome, Edges, Palette, TitlePaint};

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
    /// Let in by one line: a status bar, a progress bar.
    Inset,
    /// A tab, open at the bottom to the page it belongs to.
    Tab,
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
    /// The thumb of the slider inside, at this fraction of its way, and the groove
    /// it runs in.
    Slider(Chrome, Color, f32),
    /// The thumb of the scroll bar inside, which is `true` for one along the bottom.
    Scroll(Bevel, bool),
}

/// `slider`, whose thumb is [`THUMB`] wide and at `fraction` of its way, in a retro
/// chrome: its groove under it, and its thumb's edge over it.
pub(crate) fn slider_edge<'a, M: 'a>(
    slider: impl Into<Element<'a, M>>,
    fraction: f32,
) -> Element<'a, M> {
    Element::new(Painted {
        content: slider.into(),
        paint: Paint::Slider(chrome(), tokens().hairline, fraction.clamp(0.0, 1.0)),
        pressable: false,
    })
}

/// `scrollable`, whose bar is [`BAR`] thick, with a bevel around the bar's thumb.
pub(crate) fn scroll_edge<'a, M: 'a>(
    scrollable: impl Into<Element<'a, M>>,
    bevel: Bevel,
    horizontal: bool,
) -> Element<'a, M> {
    Element::new(Painted {
        content: scrollable.into(),
        paint: Paint::Scroll(bevel, horizontal),
        pressable: false,
    })
}

/// How wide a retro slider's thumb is, and how thick its groove.
pub(crate) const THUMB: u16 = 11;
const GROOVE: f32 = 4.0;
/// How thick a retro scroll bar is.
pub(crate) const BAR: f32 = 16.0;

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
    /// How far the scrollable inside has scrolled.
    scrolled: Vector,
}

/// Finds out how far a scrollable has scrolled, which only it knows.
struct Scrolled(Option<Vector>);

impl Operation for Scrolled {
    // The first one asked is the one wrapped; those inside it are not looked at.
    fn traverse(&mut self, _operate: &mut dyn FnMut(&mut dyn Operation)) {}

    fn scrollable(
        &mut self,
        _id: Option<&iced::widget::Id>,
        _bounds: Rectangle,
        _content: Rectangle,
        translation: Vector,
        _state: &mut dyn operation::Scrollable,
    ) {
        self.0 = Some(translation);
    }
}

/// Where a scroll bar's thumb is, as iced lays it out: `None` if everything fits.
fn scroll_thumb(
    bounds: Rectangle,
    content: Rectangle,
    scrolled: Vector,
    horizontal: bool,
) -> Option<Rectangle> {
    if horizontal {
        let ratio = bounds.width / content.width;
        (ratio < 1.0).then(|| Rectangle {
            x: bounds.x + scrolled.x * ratio,
            y: bounds.y + bounds.height - BAR,
            width: (bounds.width * ratio).max(2.0),
            height: BAR,
        })
    } else {
        let ratio = bounds.height / content.height;
        (ratio < 1.0).then(|| Rectangle {
            x: bounds.x + bounds.width - BAR,
            y: bounds.y + scrolled.y * ratio,
            width: BAR,
            height: (bounds.height * ratio).max(2.0),
        })
    }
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
        Surface::Raised | Surface::Default | Surface::Tab => {
            [Some((highlight, dark)), Some((light, shadow))]
        }
        Surface::Sunken => [Some((shadow, highlight)), Some((dark, light))],
        Surface::Etched => [Some((shadow, highlight)), Some((highlight, shadow))],
        Surface::Inset => [Some((shadow, highlight)), None],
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

/// The lines of an edge around the inside of `r`.
fn rings(renderer: &mut Renderer, mut r: Rectangle, bevel: Bevel, surface: Surface) {
    if surface == Surface::Tab {
        // Its foot is the page's: past what is drawn.
        return renderer.with_layer(r, |renderer| {
            r.height += 2.0;
            rings(renderer, r, bevel, Surface::Raised);
        });
    }
    for (lit, shaded) in lines(bevel, surface).into_iter().flatten() {
        ring(renderer, r, lit, shaded);
        r = r.shrink(1.0);
    }
}

/// The groove a slider's thumb runs in, across the middle of `bounds`.
fn groove(renderer: &mut Renderer, bounds: Rectangle, chrome: Chrome, line: Color) {
    let r = Rectangle {
        y: (bounds.y + (bounds.height - GROOVE) / 2.0).round(),
        height: GROOVE,
        ..bounds
    };
    match chrome.edges {
        Edges::Bevel(bevel) => rings(renderer, r, bevel, Surface::Sunken),
        Edges::Frame(frame) => {
            ring(renderer, r, line, line);
            fill(renderer, r.shrink(1.0), frame.field);
        }
        Edges::Soft => {}
    }
}

/// Something small drawn in whole pixels (a check mark, an arrow, a progress bar's
/// blocks), which a `canvas` would do as well but not in a software render.
struct Pixels<F> {
    size: Size<Length>,
    draw: F,
}

/// An element of `size` that `draw` fills in, given where it is.
pub(crate) fn pixels<'a, M: 'a>(
    size: Size<Length>,
    draw: impl Fn(&mut Renderer, Rectangle) + 'a,
) -> Element<'a, M> {
    Element::new(Pixels { size, draw })
}

impl<M, F: Fn(&mut Renderer, Rectangle)> Widget<M, Theme, Renderer> for Pixels<F> {
    fn size(&self) -> Size<Length> {
        self.size
    }

    fn layout(&mut self, _: &mut Tree, _: &Renderer, limits: &layout::Limits) -> layout::Node {
        layout::atomic(limits, self.size.width, self.size.height)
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
        (self.draw)(renderer, layout.bounds());
    }
}

/// The side of a check box, in a retro chrome.
const BOX: f32 = 13.0;

/// A check box in a retro chrome, without its label.
pub(crate) fn check_box<'a, M: 'a>(checked: bool) -> Element<'a, M> {
    let (chrome, ink) = (chrome(), tokens().ink);
    pixels(Size::new(BOX.into(), BOX.into()), move |renderer, r| {
        let mut dot = |x: u8, y: u8, height: u8, color| {
            let dot = Rectangle {
                x: r.x + f32::from(x),
                y: r.y + f32::from(y),
                width: 1.0,
                height: f32::from(height),
            };
            fill(renderer, dot, color);
        };
        // The check mark of Windows: seven columns, each three high.
        const CHECK: [u8; 7] = [5, 6, 7, 6, 5, 4, 3];
        match chrome.edges {
            Edges::Frame(frame) if frame.invert => {
                // System 7 crosses its boxes.
                if checked {
                    for i in 1..12 {
                        dot(i, i, 1, ink);
                        dot(i, 12 - i, 1, ink);
                    }
                }
                ring(renderer, r, frame.button_line, frame.button_line);
            }
            Edges::Frame(frame) => {
                fill(renderer, r, frame.field);
                ring(renderer, r, frame.button_line, frame.button_line);
                if checked {
                    marks(renderer, r, &CHECK, 3.0, frame.mark);
                }
            }
            Edges::Bevel(bevel) => {
                fill(renderer, r, bevel.field);
                rings(renderer, r, bevel, Surface::Sunken);
                if checked {
                    marks(renderer, r, &CHECK, 3.0, ink);
                }
            }
            Edges::Soft => {}
        }
    })
}

/// Columns three from the left of `r`, one pixel wide and `height` high, each from its
/// row in `tops`.
fn marks(renderer: &mut Renderer, r: Rectangle, tops: &[u8], height: f32, color: Color) {
    for (i, top) in tops.iter().enumerate() {
        let column = Rectangle {
            x: r.x + 3.0 + i as f32,
            y: r.y + f32::from(*top),
            width: 1.0,
            height,
        };
        fill(renderer, column, color);
    }
}

/// The arrow on a retro dropdown: seven pixels wide, pointing down.
pub(crate) fn down_arrow<'a, M: 'a>(color: Color) -> Element<'a, M> {
    pixels(Size::new(7.0.into(), 4.0.into()), move |renderer, r| {
        for i in 0..4u8 {
            let i = f32::from(i);
            let row = Rectangle {
                x: r.x + i,
                y: r.y + i,
                width: 7.0 - 2.0 * i,
                height: 1.0,
            };
            fill(renderer, row, color);
        }
    })
}

/// A retro progress bar's height, and a block's width and the room after it.
const PROGRESS: f32 = 14.0;
const BLOCK: f32 = 8.0;
const BLOCK_GAP: f32 = 2.0;

/// How many of `count` blocks show `fraction`: none only for nothing at all, and all
/// of them only when it is full.
fn blocks_lit(fraction: f32, count: usize) -> usize {
    if fraction >= 1.0 {
        count
    } else if fraction > 0.0 {
        let lit = (fraction * count as f32).round() as usize;
        lit.clamp(1, count.saturating_sub(1).max(1))
    } else {
        0
    }
}

/// A progress bar in a retro chrome, filled to `fraction`: Windows' in blocks, System
/// 7's solid.
pub(crate) fn progress<'a, M: 'a>(fraction: f32, color: Color) -> Element<'a, M> {
    let (chrome, p) = (chrome(), tokens());
    let size = Size::new(Length::Fill, PROGRESS.into());
    pixels(size, move |renderer, r| {
        fill(renderer, r, chrome.field(p.bg));
        let solid = match chrome.edges {
            Edges::Bevel(bevel) => {
                rings(renderer, r, bevel, Surface::Inset);
                false
            }
            Edges::Frame(frame) => {
                ring(renderer, r, p.hairline, p.hairline);
                frame.invert
            }
            Edges::Soft => true,
        };
        let color = match chrome.edges {
            Edges::Frame(frame) if color == p.accent => frame.mark,
            _ => color,
        };
        let inside = r.shrink(if solid { 1.0 } else { 2.0 });
        if solid {
            let width = inside.width * fraction.clamp(0.0, 1.0);
            fill(renderer, Rectangle { width, ..inside }, color);
            return;
        }
        // The last block may be cut short by the end of the bar.
        let count = (inside.width / (BLOCK + BLOCK_GAP)).ceil() as usize;
        for i in 0..blocks_lit(fraction, count) {
            let x = i as f32 * (BLOCK + BLOCK_GAP);
            let block = Rectangle {
                x: inside.x + x,
                width: BLOCK.min(inside.width - x),
                ..inside
            };
            if block.width > 0.0 {
                fill(renderer, block, color);
            }
        }
    })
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
            if let (Paint::Scroll(..), Event::Window(window::Event::RedrawRequested(_))) =
                (self.paint, event)
            {
                let mut scrolled = Scrolled(None);
                self.content.as_widget_mut().operate(
                    &mut tree.children[0],
                    child,
                    renderer,
                    &mut scrolled,
                );
                let state = tree.state.downcast_mut::<State>();
                state.scrolled = scrolled.0.unwrap_or_default();
            }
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
        if let Paint::Slider(chrome, line, _) = self.paint {
            groove(renderer, bounds, chrome, line);
        }
        let state = tree.state.downcast_ref::<State>();
        let pressed = state.pressed && cursor.is_over(bounds);
        if let Some(child) = layout.children().next() {
            let draw = |renderer: &mut Renderer| {
                self.content.as_widget().draw(
                    &tree.children[0],
                    renderer,
                    theme,
                    style,
                    child,
                    cursor,
                    viewport,
                );
            };
            if pressed {
                // What is pressed in moves in, its label with it.
                renderer.with_layer(bounds, |renderer| {
                    renderer.with_translation(Vector::new(1.0, 1.0), draw);
                });
            } else {
                draw(renderer);
            }
            if let Paint::Scroll(bevel, horizontal) = self.paint {
                let content = child.children().next().map(|content| content.bounds());
                if let Some(thumb) = content
                    .and_then(|content| scroll_thumb(bounds, content, state.scrolled, horizontal))
                {
                    // iced draws its bars in a layer of their own.
                    renderer.with_layer(bounds, |renderer| {
                        rings(renderer, thumb, bevel, Surface::Raised);
                    });
                }
            }
        }
        if let Paint::Slider(chrome, _, fraction) = self.paint {
            if let Edges::Bevel(bevel) = chrome.edges {
                let width = f32::from(THUMB);
                let thumb = Rectangle {
                    x: bounds.x + (bounds.width - width) * fraction,
                    width,
                    ..bounds
                };
                rings(renderer, thumb, bevel, Surface::Raised);
            }
        }
        if let Paint::Edge(bevel, surface) = self.paint {
            let mut r = bounds;
            if surface == Surface::Default {
                ring(renderer, r, bevel.dark, bevel.dark);
                r = r.shrink(1.0);
            }
            let shown = if pressed { Surface::Sunken } else { surface };
            if pressed {
                // Over the layer the moved content is in.
                renderer.with_layer(bounds, |renderer| rings(renderer, r, bevel, shown));
            } else {
                rings(renderer, r, bevel, shown);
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
