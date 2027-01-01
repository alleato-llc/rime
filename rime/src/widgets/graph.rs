//! A diagram of cards joined by curves, that zooms and pans: a query plan, a
//! build's dependencies, a pipeline.
//!
//! Reach for it when what connects to what is the point. Rows that only
//! nest read better as a list.
//!
//! The caller lays it out: each [`Card`] has its bounds and each [`Edge`]
//! its ends, in the diagram's own coordinates. The widget draws them,
//! says what was pressed and what the pointer is over, and works out where
//! a drag, a scroll or a zoom leads.
//!
//! Stateless like the rest of the kit: the caller keeps the [`View`], which
//! starts as [`View::Fit`] (all of it, whatever the size of the pane), and
//! takes the next one from [`Graph::on_view`].
//!
//! Dragging the background or scrolling pans. Scrolling with the command
//! key (ctrl elsewhere) zooms about the pointer, and so do the buttons in
//! the corner about the middle.
//!
//! Drawn on a `canvas`, which iced's software renderer does not paint
//! faithfully: test it on the GPU (`rime::testing::render_on(Backend::Gpu,
//! ...)`).

use std::rc::Rc;

use iced::alignment::Vertical;
use iced::widget::canvas::{self, Frame, LineDash, Path, Stroke, Text};
use iced::widget::{container, responsive, row, stack};
use iced::{
    keyboard, mouse, Color, Element, Event, Font, Length, Pixels, Point, Rectangle, Renderer, Size,
    Theme, Vector,
};

use super::button;
use super::table::{fit_at, width_at};
use crate::theme::{self, chrome, mix, tokens, Chrome, Palette};
use crate::typography::{self, fonts, Fonts};

/// The least and the most a graph can be zoomed.
pub const ZOOM: std::ops::RangeInclusive<f32> = 0.2..=2.0;
/// How much a press of a zoom button changes it.
const ZOOM_STEP: f32 = 1.2;
/// How far the pointer moves before a press is a drag, in logical pixels.
const DRAG_SLOP: f32 = 4.0;
/// Below this zoom an edge's label is too small to read, and is left out.
const LABELS_FROM: f32 = 0.6;
const DASHES: LineDash<'_> = LineDash {
    segments: &[5.0, 4.0],
    offset: 0,
};
const RADIUS: f32 = 10.0;
/// The coloured stripe down a card's left edge.
const STRIPE: f32 = 5.0;
const PAD: f32 = 10.0;
const TITLE: f32 = 13.0;
const SMALL: f32 = 11.0;

/// A box on the graph.
#[derive(Debug, Clone)]
pub struct Card {
    /// What the messages call it.
    pub id: usize,
    /// Where it is, in the graph's coordinates. The text wants about 200 by
    /// 90; what does not fit is cut short.
    pub bounds: Rectangle,
    pub title: String,
    /// A quieter line under the title.
    pub subtitle: String,
    /// Figures along the bottom, each in its colour.
    pub readouts: Vec<(String, Color)>,
    /// A small tag at the bottom right.
    pub badge: Option<(String, Color)>,
    /// The colour of the stripe down the left edge and of the level.
    pub tint: Color,
    /// A coloured outline, to mark the card out. The hairline without one.
    pub outline: Option<Color>,
    /// How far the bar along the bottom reaches, from 0 to 1.
    pub level: f32,
    /// Drawn back into the background, so that others stand out.
    pub faded: bool,
}

/// A curve between two points, leaving and arriving vertically, with an
/// arrowhead where it ends.
#[derive(Debug, Clone)]
pub struct Edge {
    pub from: Point,
    pub to: Point,
    pub width: f32,
    pub color: Color,
    pub dashed: bool,
    /// Drawn at the middle, unless the graph is zoomed too far out.
    pub label: Option<String>,
    pub faded: bool,
}

/// A frame around some of the cards, with a name on top: what they have in
/// common, such as a network or a team.
#[derive(Debug, Clone)]
pub struct Region {
    /// What the messages call it. Cards and regions share their numbers.
    pub id: usize,
    /// Where it is. The name takes the top 44.
    pub bounds: Rectangle,
    pub title: String,
    pub subtitle: String,
    /// Of the outline.
    pub color: Color,
    pub dashed: bool,
}

/// What part of the graph shows. It does not depend on the size of the
/// pane, so it can be kept, and set to go somewhere.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum View {
    /// All of it, and never larger than life.
    #[default]
    Fit,
    /// `center`, in the graph's coordinates, in the middle of the pane.
    At { zoom: f32, center: Point },
}

impl View {
    /// The zoom and the centre in a pane of this size.
    fn resolve(self, content: Size, pane: Size) -> (f32, Point) {
        match self {
            View::At { zoom, center } => (zoom.clamp(*ZOOM.start(), *ZOOM.end()), center),
            View::Fit => {
                let fits = |pane: f32, content: f32| pane / content.max(1.0);
                let zoom = fits(pane.width, content.width).min(fits(pane.height, content.height));
                (
                    zoom.clamp(*ZOOM.start(), 1.0),
                    Point::new(content.width / 2.0, content.height / 2.0),
                )
            }
        }
    }
}

/// A graph being built; see [`graph`].
pub struct Graph<'a, M> {
    scene: Scene,
    view: View,
    selected: Option<usize>,
    hovered: Option<usize>,
    on: Handlers<'a, M>,
}

struct Scene {
    regions: Vec<Region>,
    has_levels: bool,
    cards: Vec<Card>,
    edges: Vec<Edge>,
    size: Size,
}

struct Handlers<'a, M> {
    view: Option<Rc<dyn Fn(View) -> M + 'a>>,
    select: Option<Rc<dyn Fn(Option<usize>) -> M + 'a>>,
    hover: Option<Rc<dyn Fn(Option<usize>) -> M + 'a>>,
}

impl<M> Clone for Handlers<'_, M> {
    fn clone(&self) -> Self {
        Self {
            view: self.view.clone(),
            select: self.select.clone(),
            hover: self.hover.clone(),
        }
    }
}

/// `cards` joined by `edges`, on a graph of this `size`. It fills the space
/// it is given.
pub fn graph<'a, M: Clone + 'a>(cards: Vec<Card>, edges: Vec<Edge>, size: Size) -> Graph<'a, M> {
    Graph {
        scene: Scene {
            regions: Vec::new(),
            has_levels: true,
            cards,
            edges,
            size,
        },
        view: View::Fit,
        selected: None,
        hovered: None,
        on: Handlers {
            view: None,
            select: None,
            hover: None,
        },
    }
}

impl<'a, M: Clone + 'a> Graph<'a, M> {
    /// Frames, drawn behind the cards and the edges.
    pub fn regions(mut self, regions: Vec<Region>) -> Self {
        self.scene.regions = regions;
        self
    }

    /// Leaves out the bar along the bottom of each card, for cards that have
    /// nothing to measure. Their figures move down into its place.
    pub fn without_levels(mut self) -> Self {
        self.scene.has_levels = false;
        self
    }

    /// The part to show.
    pub fn view(mut self, view: View) -> Self {
        self.view = view;
        self
    }

    /// Lets it be panned and zoomed: `f` gets the view that asks for.
    pub fn on_view(mut self, f: impl Fn(View) -> M + 'a) -> Self {
        self.on.view = Some(Rc::new(f));
        self
    }

    /// The card to outline in the accent.
    pub fn selected(mut self, id: Option<usize>) -> Self {
        self.selected = id;
        self
    }

    /// `f` gets the card that was pressed, or `None` for the background.
    pub fn on_select(mut self, f: impl Fn(Option<usize>) -> M + 'a) -> Self {
        self.on.select = Some(Rc::new(f));
        self
    }

    /// The card to lift a little: the one the pointer is on, here or
    /// wherever else the same things are listed.
    pub fn hovered(mut self, id: Option<usize>) -> Self {
        self.hovered = id;
        self
    }

    /// `f` gets the card the pointer has moved onto, or `None`.
    pub fn on_hover(mut self, f: impl Fn(Option<usize>) -> M + 'a) -> Self {
        self.on.hover = Some(Rc::new(f));
        self
    }
}

impl<'a, M: Clone + 'a> From<Graph<'a, M>> for Element<'a, M> {
    fn from(graph: Graph<'a, M>) -> Self {
        let Graph {
            scene,
            view,
            selected,
            hovered,
            on,
        } = graph;
        let scene = Rc::new(scene);
        // The contents are built during layout, when the host's scopes have
        // closed, so they are opened again with what was in force here.
        let (palette, shape, fonts) = (tokens(), chrome(), fonts());
        responsive(move |pane| {
            let _palette = theme::enter(palette);
            let _chrome = theme::enter_chrome(shape);
            let _fonts = typography::enter(fonts);
            let (zoom, center) = view.resolve(scene.size, pane);
            let canvas = iced::widget::canvas(Painter {
                scene: scene.clone(),
                zoom,
                center,
                selected,
                hovered,
                on: on.clone(),
                palette,
                chrome: shape,
                fonts,
            })
            .width(Length::Fill)
            .height(Length::Fill);
            let mut layers = stack![container(canvas).clip(true)];
            if let Some(on_view) = &on.view {
                layers = layers.push(
                    container(controls(zoom, center, on_view.as_ref()))
                        .align_right(Length::Fill)
                        .align_bottom(Length::Fill)
                        .padding(12),
                );
            }
            layers.into()
        })
        .into()
    }
}

fn controls<'a, M: Clone + 'a>(
    zoom: f32,
    center: Point,
    on_view: &dyn Fn(View) -> M,
) -> Element<'a, M> {
    let at = |zoom: f32| {
        on_view(View::At {
            zoom: zoom.clamp(*ZOOM.start(), *ZOOM.end()),
            center,
        })
    };
    let (palette, corner) = (tokens(), chrome().corner(8.0));
    let percent = format!("{:.0}%", zoom * 100.0);
    container(
        row![
            button::ghost_compact("\u{2212}", at(zoom / ZOOM_STEP)),
            button::ghost_compact(&percent, at(1.0)),
            button::ghost_compact("+", at(zoom * ZOOM_STEP)),
            button::ghost_compact("Fit", on_view(View::Fit)),
        ]
        .align_y(Vertical::Center),
    )
    .padding([2, 6])
    .style(move |_| container::Style {
        background: Some(palette.surface.into()),
        border: iced::border::rounded(corner)
            .color(palette.hairline)
            .width(1),
        ..Default::default()
    })
    .into()
}

/// The left edge of a card, which is narrower than its corners are round.
fn stripe(card: Rectangle, radius: f32) -> Path {
    let (left, right) = (card.x, card.x + STRIPE);
    let (top, bottom) = (card.y, card.y + card.height);
    // Where the corner's circle is `STRIPE` in, and where the tangent there
    // meets the card's side, both from the card's top.
    let across = radius - STRIPE;
    let up = (radius * radius - across * across).sqrt();
    let edge = radius - up;
    let bend = edge + STRIPE * across / up;
    Path::new(|path| {
        path.move_to(Point::new(right, top + edge));
        path.quadratic_curve_to(Point::new(left, top + bend), Point::new(left, top + radius));
        path.line_to(Point::new(left, bottom - radius));
        path.quadratic_curve_to(
            Point::new(left, bottom - bend),
            Point::new(right, bottom - edge),
        );
        path.close();
    })
}

struct Painter<'a, M> {
    scene: Rc<Scene>,
    zoom: f32,
    center: Point,
    selected: Option<usize>,
    hovered: Option<usize>,
    on: Handlers<'a, M>,
    palette: Palette,
    chrome: Chrome,
    fonts: Fonts,
}

/// The gesture in progress, and the modifier keys, which events do not carry.
#[derive(Default)]
struct Gesture {
    press: Option<Press>,
    modifiers: keyboard::Modifiers,
}

struct Press {
    at: Point,
    center: Point,
    is_drag: bool,
}

impl<M> Painter<'_, M> {
    /// A point of the pane, in the graph's coordinates.
    fn to_graph(&self, point: Point, pane: Size) -> Point {
        self.center + (point - Point::new(pane.width / 2.0, pane.height / 2.0)) * (1.0 / self.zoom)
    }

    fn card_at(&self, point: Point, pane: Size) -> Option<usize> {
        let point = self.to_graph(point, pane);
        let on_it = |card: &&Card| card.bounds.contains(point);
        self.scene
            .cards
            .iter()
            .rev()
            .find(on_it)
            .map(|card| card.id)
            .or_else(|| {
                let mut regions = self.scene.regions.iter().rev();
                let on_it = regions.find(|region| region.bounds.contains(point));
                on_it.map(|region| region.id)
            })
    }

    /// The message for looking at `center`, which stays on the graph.
    fn look(&self, zoom: f32, center: Point) -> Option<M> {
        let on_view = self.on.view.as_ref()?;
        Some(on_view(View::At {
            zoom,
            center: Point::new(
                center.x.clamp(0.0, self.scene.size.width),
                center.y.clamp(0.0, self.scene.size.height),
            ),
        }))
    }

    fn scroll(&self, by: Vector, zooms: bool, pointer: Point, pane: Size) -> Option<M> {
        if !zooms {
            return self.look(self.zoom, self.center - by * (1.0 / self.zoom));
        }
        let zoom = (self.zoom * (by.y * 0.005).exp()).clamp(*ZOOM.start(), *ZOOM.end());
        // What is under the pointer stays under it.
        let fixed = self.to_graph(pointer, pane);
        self.look(zoom, fixed + (self.center - fixed) * (self.zoom / zoom))
    }
}

impl<M> canvas::Program<M> for Painter<'_, M> {
    type State = Gesture;

    fn update(
        &self,
        state: &mut Gesture,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<M>> {
        let pane = bounds.size();
        let publish = |message: M| canvas::Action::publish(message).and_capture();
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                state.modifiers = *modifiers;
                None
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                state.press = Some(Press {
                    at: cursor.position_in(bounds)?,
                    center: self.center,
                    is_drag: false,
                });
                Some(canvas::Action::capture())
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if let Some(press) = &mut state.press {
                    // Followed outside the pane too, until the button is up.
                    let moved = cursor.position()? - Vector::new(bounds.x, bounds.y) - press.at;
                    press.is_drag |= moved.x.hypot(moved.y) > DRAG_SLOP;
                    if !press.is_drag {
                        return None;
                    }
                    let center = press.center - moved * (1.0 / self.zoom);
                    return self.look(self.zoom, center).map(publish);
                }
                let over = cursor
                    .position_in(bounds)
                    .and_then(|point| self.card_at(point, pane));
                // Not captured: others follow the pointer too.
                (over != self.hovered)
                    .then_some(self.on.hover.as_ref())
                    .flatten()
                    .map(|on_hover| canvas::Action::publish(on_hover(over)))
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                let press = state.press.take()?;
                if press.is_drag {
                    return None;
                }
                let on_select = self.on.select.as_ref()?;
                Some(publish(on_select(self.card_at(press.at, pane))))
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                let pointer = cursor.position_in(bounds)?;
                let by = match *delta {
                    mouse::ScrollDelta::Lines { x, y } => Vector::new(x, y) * 40.0,
                    mouse::ScrollDelta::Pixels { x, y } => Vector::new(x, y),
                };
                self.scroll(by, state.modifiers.command(), pointer, pane)
                    .map(publish)
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        _state: &Gesture,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        frame.translate(Vector::new(bounds.width / 2.0, bounds.height / 2.0));
        frame.scale(self.zoom);
        frame.translate(Vector::new(-self.center.x, -self.center.y));

        for region in &self.scene.regions {
            self.draw_region(&mut frame, region);
        }
        // Those that stand out go over the others.
        for is_faded in [true, false] {
            let edges = self.scene.edges.iter();
            for edge in edges.filter(|edge| edge.faded == is_faded) {
                self.draw_edge(&mut frame, edge);
            }
        }
        let shown = Rectangle::new(
            self.to_graph(Point::ORIGIN, bounds.size()),
            bounds.size() * (1.0 / self.zoom),
        );
        for card in &self.scene.cards {
            if card.bounds.intersects(&shown) {
                self.draw_card(&mut frame, card);
            }
        }
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        state: &Gesture,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if state.press.as_ref().is_some_and(|press| press.is_drag) {
            return mouse::Interaction::Grabbing;
        }
        let over = cursor
            .position_in(bounds)
            .and_then(|point| self.card_at(point, bounds.size()));
        match over {
            Some(_) if self.on.select.is_some() => mouse::Interaction::Pointer,
            _ => mouse::Interaction::default(),
        }
    }
}

impl<M> Painter<'_, M> {
    /// `color`, or most of the way to the background if it is `faded`.
    fn shade(&self, color: Color, faded: bool) -> Color {
        mix(color, self.palette.bg, if faded { 0.7 } else { 0.0 })
    }

    fn text(&self, content: String, position: Point, size: f32, color: Color) -> Text {
        Text {
            content,
            position,
            size: Pixels(size),
            color,
            font: self.fonts.body_or(Font::DEFAULT),
            align_y: Vertical::Center,
            ..Text::default()
        }
    }

    fn draw_region(&self, frame: &mut Frame, region: &Region) {
        let palette = &self.palette;
        let bounds = region.bounds;
        let radius = self.chrome.corner(RADIUS);
        let body = Path::rounded_rectangle(bounds.position(), bounds.size(), radius.into());
        let is_hovered = self.hovered == Some(region.id);
        let share = if is_hovered { 0.75 } else { 0.5 };
        frame.fill(&body, mix(palette.bg, palette.surface, share));
        let (outline, width) = if self.selected == Some(region.id) {
            (palette.accent, 2.5)
        } else {
            (region.color, 1.0)
        };
        let mut stroke = Stroke::default()
            .with_color(outline)
            .with_width((width * self.zoom).max(0.75));
        if region.dashed {
            stroke.line_dash = DASHES;
        }
        frame.stroke(&body, stroke);
        let inset = RADIUS + 4.0;
        let room = bounds.width - 2.0 * inset;
        let font = self.fonts.body_or(Font::DEFAULT);
        let mut line = |content: &str, y: f32, size: f32, color: Color, font: Font| {
            let content = fit_at::<Renderer>(content, room, font, size);
            let at = Point::new(bounds.x + inset, bounds.y + y);
            let mut text = self.text(content, at, size, color);
            text.font = font;
            frame.fill_text(text);
        };
        line(&region.title, 16.0, TITLE, palette.ink, self.title_font());
        line(&region.subtitle, 33.0, SMALL, palette.muted, font);
    }

    fn title_font(&self) -> Font {
        let font = self.fonts.body_or(Font::DEFAULT);
        Font {
            weight: iced::font::Weight::Semibold,
            ..self.fonts.heading().unwrap_or(font)
        }
    }

    fn draw_edge(&self, frame: &mut Frame, edge: &Edge) {
        let color = self.shade(edge.color, edge.faded);
        let bend = (edge.to.y - edge.from.y) * 0.45;
        // Which way it is going when it arrives.
        let down = if bend < 0.0 { -1.0 } else { 1.0 };
        let head = 3.0 + edge.width * 0.8;
        let end = Point::new(edge.to.x, edge.to.y - down * head);
        let curve = Path::new(|path| {
            path.move_to(edge.from);
            path.bezier_curve_to(
                Point::new(edge.from.x, edge.from.y + bend),
                Point::new(end.x, end.y - bend),
                end,
            );
        });
        let mut stroke = Stroke::default()
            .with_color(color)
            .with_width(edge.width * self.zoom);
        if edge.dashed {
            stroke.line_dash = DASHES;
        }
        frame.stroke(&curve, stroke);
        let arrow = Path::new(|path| {
            path.move_to(edge.to);
            path.line_to(Point::new(edge.to.x - head, edge.to.y - down * head * 1.5));
            path.line_to(Point::new(edge.to.x + head, edge.to.y - down * head * 1.5));
            path.close();
        });
        frame.fill(&arrow, color);

        let Some(label) = &edge.label else { return };
        if self.zoom < LABELS_FROM || edge.faded {
            return;
        }
        let middle = Point::new(
            (edge.from.x + edge.to.x) / 2.0,
            (edge.from.y + edge.to.y) / 2.0,
        );
        let font = self.fonts.body_or(Font::DEFAULT);
        let size = Size::new(width_at::<Renderer>(label, font, SMALL) + 10.0, SMALL * 1.5);
        let corner = middle - Vector::new(size.width / 2.0, size.height / 2.0);
        frame.fill(
            &Path::rounded_rectangle(corner, size, 4.0.into()),
            self.palette.bg,
        );
        let at = Point::new(corner.x + 5.0, middle.y);
        frame.fill_text(self.text(label.clone(), at, SMALL, self.palette.muted));
    }

    fn draw_card(&self, frame: &mut Frame, card: &Card) {
        let palette = &self.palette;
        let shade = |color| self.shade(color, card.faded);
        let bounds = card.bounds;
        let (is_selected, is_hovered) = (
            self.selected == Some(card.id),
            self.hovered == Some(card.id),
        );

        // A corner as tight as the stripe is wide has nothing to follow: the
        // stripe is a plain bar.
        let radius = self.chrome.corner(RADIUS);
        let (body, edge) = if radius > STRIPE {
            (
                Path::rounded_rectangle(bounds.position(), bounds.size(), radius.into()),
                stripe(bounds, radius),
            )
        } else {
            (
                Path::rectangle(bounds.position(), bounds.size()),
                Path::rectangle(bounds.position(), iced::Size::new(STRIPE, bounds.height)),
            )
        };
        let fill = if is_selected || is_hovered {
            palette.raised()
        } else {
            palette.surface
        };
        frame.fill(&body, shade(fill));
        frame.fill(&edge, shade(card.tint));
        let (outline, width) = match (is_selected, card.outline) {
            (true, _) => (palette.accent, 2.5),
            (false, Some(color)) => (shade(color), 1.5),
            (false, None) => (shade(palette.hairline), 1.0),
        };
        // A stroke does not scale with the frame.
        let stroke = Stroke::default()
            .with_color(outline)
            .with_width((width * self.zoom).max(0.75));
        frame.stroke(&body, stroke);

        let left = bounds.x + STRIPE + PAD;
        let right = bounds.x + bounds.width - PAD;
        let room = right - left;
        let font = self.fonts.body_or(Font::DEFAULT);
        let line = |content: &str, y: f32, size: f32, color: Color| {
            let content = fit_at::<Renderer>(content, room, font, size);
            self.text(content, Point::new(left, bounds.y + y), size, shade(color))
        };
        let mut title = line(&card.title, 18.0, TITLE, palette.ink);
        title.font = self.title_font();
        frame.fill_text(title);
        frame.fill_text(line(&card.subtitle, 36.0, SMALL, palette.muted));

        let bottom = bounds.y + bounds.height;
        let figures = bottom - if self.scene.has_levels { 24.0 } else { 14.0 };
        let mut x = left;
        for (text, color) in &card.readouts {
            frame.fill_text(self.text(text.clone(), Point::new(x, figures), SMALL, shade(*color)));
            x += width_at::<Renderer>(text, font, SMALL) + 10.0;
        }
        if let Some((text, color)) = &card.badge {
            let size = Size::new(width_at::<Renderer>(text, font, SMALL) + 10.0, 17.0);
            let corner = Point::new(right - size.width, figures - size.height / 2.0);
            frame.fill(
                &Path::rounded_rectangle(corner, size, 8.5.into()),
                shade(mix(palette.surface, *color, 0.2)),
            );
            let at = Point::new(corner.x + 5.0, figures);
            frame.fill_text(self.text(text.clone(), at, SMALL, shade(*color)));
        }

        if !self.scene.has_levels {
            return;
        }
        let track = Point::new(left, bottom - 10.0);
        let mut bar = |width: f32, color| {
            let bar = Path::rounded_rectangle(track, Size::new(width, 3.0), 1.5.into());
            frame.fill(&bar, shade(color));
        };
        bar(room, palette.fill(1.0));
        bar((room * card.level.clamp(0.0, 1.0)).max(3.0), card.tint);
    }
}

#[cfg(test)]
#[path = "graph_tests.rs"]
mod tests;
