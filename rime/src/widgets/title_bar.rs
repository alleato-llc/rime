//! A window's own title bar, drawn in the palette: the window's buttons,
//! its title, and room to drag it by.
//!
//! Reach for it when the system's title bar is hidden and the window should
//! look like the rest of the app in every theme. On macOS that is
//! [`native::window_settings`](crate::native) (the title bar hidden, the
//! content drawn up to the top edge). There the bar keeps the system's own
//! buttons ([`TitleBar::system_buttons`]): the real red, yellow and green
//! ones float over its left end, which it leaves clear, and it is as tall
//! as the system's title bar so they sit on its middle. Elsewhere, or with
//! [`native::hide_window_buttons`](crate::native), it draws its own.
//!
//! Stateless like the rest of the kit: it reports intent, and the host turns
//! it into the window commands (`iced::window::drag`, `close`, `minimize`,
//! `toggle_maximize`). Pressing the bar's empty part asks to drag the window
//! and a double-click asks to zoom, as a system title bar does. The buttons
//! sit on the left, as on macOS, or where a retro theme's system had them
//! ([`TitleLayout`]); a button with no message is left out.

use crate::typography::heading;
use iced::mouse;
use iced::widget::canvas::{self, Frame, Geometry, Path, Stroke};
use iced::widget::{
    button as iced_button, canvas as canvas_widget, container, mouse_area, row, Space,
};
use iced::{Alignment, Border, Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};

use super::edge::{control_border, pressed_edge, title_patch, titled, Surface, STRIPE_INSET};
use crate::theme::{chrome, mix, on_fill, tokens, Edges, TitleLayout, TitlePaint};

/// The bar's height, in logical pixels, when it draws its own buttons.
pub const HEIGHT: f32 = 32.0;
/// Its height with the system's buttons: macOS's title bar's, so they sit
/// on the bar's middle.
pub const SYSTEM_HEIGHT: f32 = 28.0;
/// The room the system's buttons take at the bar's left (macOS).
pub const SYSTEM_BUTTONS: f32 = 70.0;
/// The room kept between the icon at the bar's end and the window's edge,
/// clear of the window's rounded corner.
const END_MARGIN: f32 = 14.0;
/// A window button's diameter in the house look.
const BUTTON: f32 = 14.0;
/// The room between the buttons, and before the first.
const GAP: f32 = 8.0;
const TITLE_SIZE: f32 = 13.0;
/// The icon's side, in logical pixels.
pub const ICON: f32 = 16.0;

/// The buttons' ids, for tests (and assistive tools) to find them by:
/// they show glyphs, not words. One title bar to a window.
pub const CLOSE: &str = "rime-title-bar-close";
pub const MINIMIZE: &str = "rime-title-bar-minimize";
pub const ZOOM: &str = "rime-title-bar-zoom";
/// The part of the bar that drags the window.
pub const DRAG: &str = "rime-title-bar-drag";

/// A window's title bar. Build it with [`title_bar`] and turn it into an
/// element with `.into()`.
pub struct TitleBar<'a, M> {
    title: &'a str,
    icon: Option<iced::widget::image::Handle>,
    icon_place: IconPlace,
    drag: Option<M>,
    close: Option<M>,
    minimize: Option<M>,
    zoom: Option<M>,
    translucent: bool,
    system_buttons: bool,
}

/// A title bar showing `title`, with nothing to press until it is given
/// messages.
pub fn title_bar<'a, M>(title: &'a str) -> TitleBar<'a, M> {
    TitleBar {
        title,
        icon: None,
        icon_place: IconPlace::Title,
        drag: None,
        close: None,
        minimize: None,
        zoom: None,
        translucent: false,
        system_buttons: false,
    }
}

impl<'a, M> TitleBar<'a, M> {
    /// The app's icon, small: just before the title, unless
    /// [`TitleBar::icon_place`] says otherwise (an app's icon drawn once
    /// and kept: `app_icon::handle` at [`ICON`] across).
    pub fn icon(mut self, icon: iced::widget::image::Handle) -> Self {
        self.icon = Some(icon);
        self
    }
    /// Where the icon goes.
    pub fn icon_place(mut self, place: IconPlace) -> Self {
        self.icon_place = place;
        self
    }

    /// What pressing the bar's empty part sends: drag the window.
    pub fn on_drag(mut self, message: M) -> Self {
        self.drag = Some(message);
        self
    }
    /// The close button, and what it sends.
    pub fn on_close(mut self, message: M) -> Self {
        self.close = Some(message);
        self
    }
    /// The minimize button, and what it sends.
    pub fn on_minimize(mut self, message: M) -> Self {
        self.minimize = Some(message);
        self
    }
    /// Paint no background, so the window's material
    /// ([`native::apply_material`](crate::native)) shows through the bar
    /// as it does through the rest of the window, with no seam between.
    pub fn translucent(mut self, translucent: bool) -> Self {
        self.translucent = translucent;
        self
    }

    /// Leave the window's buttons to the system (macOS's traffic lights,
    /// kept by not calling `native::hide_window_buttons`): none are drawn,
    /// their room at the left is left clear, and the bar is the system
    /// title bar's height ([`SYSTEM_HEIGHT`]). The messages given for close
    /// and minimize go unused; zoom's still answers a double-click.
    pub fn system_buttons(mut self, system: bool) -> Self {
        self.system_buttons = system;
        self
    }

    /// The zoom button, and what it (and a double-click on the bar) sends.
    pub fn on_zoom(mut self, message: M) -> Self {
        self.zoom = Some(message);
        self
    }
}

/// Where a title bar's icon goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IconPlace {
    /// Just before the title, the two centred together.
    #[default]
    Title,
    /// At the bar's far right, the title centred on its own. Where a retro theme
    /// has the window's buttons there, it goes before the title.
    End,
}

/// What a window button shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Glyph {
    Close,
    Minimize,
    Zoom,
}

impl<'a, M: Clone + 'a> From<TitleBar<'a, M>> for Element<'a, M> {
    fn from(bar: TitleBar<'a, M>) -> Self {
        let p = tokens();
        // A bar that lets the window's material through is not painted over.
        let paint = chrome().title.filter(|_| !bar.translucent);
        let layout = chrome().title_layout();
        let (mut left, mut right) = (Vec::new(), Vec::new());
        if !bar.system_buttons {
            let mut add = |glyph, id, message: Option<M>| {
                if let Some(message) = message {
                    match (layout, glyph) {
                        (TitleLayout::Leading, _) | (TitleLayout::Split, Glyph::Close) => &mut left,
                        _ => &mut right,
                    }
                    .push((id, glyph, message));
                }
            };
            if layout == TitleLayout::Leading {
                add(Glyph::Close, CLOSE, bar.close.clone());
            }
            add(Glyph::Minimize, MINIMIZE, bar.minimize);
            add(Glyph::Zoom, ZOOM, bar.zoom.clone());
            if layout != TitleLayout::Leading {
                add(Glyph::Close, CLOSE, bar.close);
            }
        }
        let (height, left_width) = if bar.system_buttons {
            (SYSTEM_HEIGHT, SYSTEM_BUTTONS)
        } else {
            (HEIGHT, buttons_width(&left))
        };
        let place = match bar.icon_place {
            IconPlace::End if right.is_empty() => IconPlace::End,
            _ => IconPlace::Title,
        };
        let at_end = bar.icon.is_some() && place == IconPlace::End;
        let end_width = if at_end { ICON + 2.0 * END_MARGIN } else { 0.0 };
        let right_width = buttons_width(&right).max(end_width);
        // A centred title has as much room kept on both sides, so it is centred on
        // the window, not on what is left of it.
        let (left_width, right_width) = if layout == TitleLayout::Trailing {
            (left_width, right_width)
        } else {
            (left_width.max(right_width), left_width.max(right_width))
        };
        let image = |icon| {
            iced::widget::image(icon)
                .width(Length::Fixed(ICON))
                .height(Length::Fixed(ICON))
        };
        let (beside, end) = match (bar.icon, place) {
            (Some(icon), IconPlace::Title) => (Some(image(icon)), None),
            (Some(icon), IconPlace::End) => (None, Some(image(icon))),
            (None, _) => (None, None),
        };
        let mut middle = mouse_area(title_text(bar.title, beside.map(Into::into), paint));
        if let Some(drag) = bar.drag {
            middle = middle.on_press(drag);
        }
        if let Some(zoom) = bar.zoom {
            middle = middle.on_double_click(zoom);
        }
        let middle = container(middle)
            .id(iced::widget::Id::new(DRAG))
            .width(Length::Fill)
            .height(Length::Fill);
        let content = row![
            container(window_buttons(left))
                .width(Length::Fixed(left_width))
                .center_y(Length::Fill),
            middle,
            match end {
                Some(icon) => container(icon).padding(iced::Padding::ZERO.right(END_MARGIN)),
                None => container(window_buttons(right)),
            }
            .align_right(Length::Fixed(right_width))
            .center_y(Length::Fill),
        ]
        .height(Length::Fixed(height));
        let (background, hairline) = (p.bg, p.hairline);
        // A line under it, in the palette's hairline, parts it from the
        // window's content.
        let content = container(content).width(Length::Fill);
        let content: Element<'a, M> = match paint {
            Some(title) => titled(content, title, 0.0, STRIPE_INSET),
            None => content
                .style(move |_| {
                    if bar.translucent {
                        container::Style::default()
                    } else {
                        container::background(background)
                    }
                })
                .into(),
        };
        iced::widget::column![
            content,
            container(Space::new())
                .width(Length::Fill)
                .height(Length::Fixed(1.0))
                .style(move |_| container::background(hairline)),
        ]
        .into()
    }
}

/// A bar's title, after the icon if one goes beside it: centred, or at the left where
/// the theme's system had it, and filling the room it is given.
pub(super) fn title_text<'a, M: 'a>(
    title: &'a str,
    icon: Option<Element<'a, M>>,
    paint: Option<TitlePaint>,
) -> Element<'a, M> {
    let mut name = row![].spacing(6).align_y(Alignment::Center);
    if let Some(icon) = icon {
        name = name.push(icon);
    }
    let name = name.push(
        heading(title)
            .size(TITLE_SIZE)
            .color(paint.map_or(tokens().muted, |title| title.ink)),
    );
    let name = container(title_patch(name, paint, 8.0)).center_y(Length::Fill);
    if chrome().title_layout() == TitleLayout::Trailing {
        name.align_left(Length::Fill)
            .padding(iced::Padding::ZERO.left(GAP))
            .into()
    } else {
        name.center_x(Length::Fill).into()
    }
}

/// A window button to be: its id, what it shows and what it sends.
pub(super) type WindowButton<M> = (&'static str, Glyph, M);

/// The size of the active chrome's window buttons.
fn button_size() -> Size {
    let chrome = chrome();
    match (chrome.title_layout(), chrome.edges) {
        (TitleLayout::Leading, _) => Size::new(BUTTON, BUTTON),
        (TitleLayout::Split, _) => Size::new(13.0, 13.0),
        (TitleLayout::Trailing, Edges::Bevel(_)) => Size::new(16.0, 14.0),
        (TitleLayout::Trailing, _) => Size::new(21.0, 21.0),
    }
}

/// The room before `glyph`, which is not the first of its row. Classic Windows has
/// minimize and maximize touch, and close stand apart.
fn room_before(glyph: Glyph) -> f32 {
    let chrome = chrome();
    match (chrome.title_layout(), chrome.edges) {
        (TitleLayout::Trailing, Edges::Bevel(_)) if glyph != Glyph::Close => 0.0,
        (TitleLayout::Trailing, _) => 2.0,
        _ => GAP,
    }
}

/// The room between the buttons and the bar's end.
fn end_room() -> f32 {
    match chrome().title_layout() {
        TitleLayout::Trailing => 5.0,
        _ => GAP,
    }
}

/// How wide [`window_buttons`] are, with room at both ends.
pub(super) fn buttons_width<M>(buttons: &[WindowButton<M>]) -> f32 {
    if buttons.is_empty() {
        // The title starts at the bar's own end where it is not centred.
        return match chrome().title_layout() {
            TitleLayout::Trailing => 0.0,
            _ => GAP,
        };
    }
    let between: f32 = buttons.iter().skip(1).map(|b| room_before(b.1)).sum();
    2.0 * end_room() + buttons.len() as f32 * button_size().width + between
}

/// Window buttons in a row, with room at both ends.
pub(super) fn window_buttons<'a, M: Clone + 'a>(buttons: Vec<WindowButton<M>>) -> Element<'a, M> {
    let paint = chrome().title;
    let mut out = row![].align_y(Alignment::Center);
    for (i, (id, glyph, message)) in buttons.into_iter().enumerate() {
        if i > 0 {
            out = out.push(Space::new().width(Length::Fixed(room_before(glyph))));
        }
        out = out.push(window_button(id, glyph, message));
    }
    // The stripes stop a little short of the buttons.
    let striped = paint.is_some_and(|title| title.stripes);
    let patch = if striped { 2.0 } else { 0.0 };
    container(title_patch(out, paint, patch))
        .padding(iced::Padding::ZERO.horizontal(end_room() - patch))
        .into()
}

/// One of the window's buttons. In the house look a round one, the palette's quiet
/// fill with its glyph; close turns to the palette's danger colour under the pointer.
fn window_button<'a, M: Clone + 'a>(id: &'static str, glyph: Glyph, on_press: M) -> Element<'a, M> {
    let (p, c) = (tokens(), chrome());
    let danger = glyph == Glyph::Close;
    let painted = c.title.and_then(|title| title.buttons);
    let size = button_size();
    let icon = canvas_widget(Drawn {
        glyph,
        layout: c.title_layout(),
        color: match painted {
            Some(buttons) => buttons.ink,
            None if c.is_soft() => p.muted,
            None => p.ink,
        },
    })
    .width(Length::Fixed(size.width))
    .height(Length::Fixed(size.height));
    let button = iced_button(icon)
        .on_press(on_press)
        .width(Length::Fixed(size.width))
        .height(Length::Fixed(size.height))
        .padding(0)
        .style(move |_theme, status| {
            let hovered = matches!(
                status,
                iced_button::Status::Hovered | iced_button::Status::Pressed
            );
            if let Some(buttons) = painted {
                let face = if danger { buttons.close } else { buttons.face };
                return iced_button::Style {
                    background: Some(
                        mix(face, buttons.ink, if hovered { 0.2 } else { 0.0 }).into(),
                    ),
                    border: Border {
                        color: buttons.ink,
                        width: 1.0,
                        radius: c.button_corner(3.0).into(),
                    },
                    ..iced_button::Style::default()
                };
            }
            let background = match (danger, hovered) {
                // The classic systems' buttons did not light up.
                _ if !c.is_soft() => c.face(p.surface),
                (true, true) => p.danger,
                (false, true) => p.fill(2.6),
                (_, false) => p.fill(1.6),
            };
            iced_button::Style {
                background: Some(background.into()),
                text_color: if danger && hovered {
                    on_fill(p.danger)
                } else {
                    p.muted
                },
                border: Border {
                    radius: c.round(BUTTON / 2.0).into(),
                    ..control_border(c, p, 0.0)
                },
                ..iced_button::Style::default()
            }
        });
    let button = pressed_edge(button, Surface::Raised, true);
    container(button).id(iced::widget::Id::new(id)).into()
}

/// A window button's glyph, in the middle of it.
struct Drawn {
    glyph: Glyph,
    layout: TitleLayout,
    color: Color,
}

impl<M> canvas::Program<M> for Drawn {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        match self.layout {
            TitleLayout::Leading => self.strokes(&mut frame),
            TitleLayout::Trailing | TitleLayout::Split => {
                for [x, y, width, height] in self.pixels(bounds.size()) {
                    frame.fill_rectangle(Point::new(x, y), Size::new(width, height), self.color);
                }
            }
        }
        vec![frame.into_geometry()]
    }
}

impl Drawn {
    /// The house look's: small, thin and round-ended.
    fn strokes(&self, frame: &mut Frame) {
        let c = frame.center();
        let r = frame.width().min(frame.height()) * 0.22;
        let line = |a: Point, b: Point| Path::line(a, b);
        let paths = match self.glyph {
            Glyph::Close => vec![
                line(Point::new(c.x - r, c.y - r), Point::new(c.x + r, c.y + r)),
                line(Point::new(c.x - r, c.y + r), Point::new(c.x + r, c.y - r)),
            ],
            Glyph::Minimize => vec![line(Point::new(c.x - r, c.y), Point::new(c.x + r, c.y))],
            Glyph::Zoom => vec![
                line(Point::new(c.x - r, c.y), Point::new(c.x + r, c.y)),
                line(Point::new(c.x, c.y - r), Point::new(c.x, c.y + r)),
            ],
        };
        let stroke = Stroke::default()
            .with_color(self.color)
            .with_width(1.2)
            .with_line_cap(canvas::LineCap::Round);
        for path in paths {
            frame.stroke(&path, stroke);
        }
    }

    /// The old systems', as whole pixels: `[x, y, width, height]` of each block in a
    /// button of `size`.
    fn pixels(&self, size: Size) -> Vec<[f32; 4]> {
        if self.layout == TitleLayout::Split {
            // Close is an empty box, and zoom one with a smaller box in its corner.
            return match self.glyph {
                Glyph::Close => vec![],
                Glyph::Zoom => vec![[7.0, 1.0, 1.0, 7.0], [1.0, 7.0, 7.0, 1.0]],
                Glyph::Minimize => vec![[1.0, 5.0, 11.0, 1.0], [1.0, 7.0, 11.0, 1.0]],
            };
        }
        // Drawn on nine by nine, in the middle, a pixel up where it does not divide.
        let x = ((size.width - 9.0) / 2.0).floor();
        let y = ((size.height - 9.0) / 2.0).floor();
        match self.glyph {
            Glyph::Close => (0..7u8)
                .flat_map(|i| {
                    let row = y + 1.0 + f32::from(i);
                    [i, 6 - i].map(|at| [x + f32::from(at), row, 2.0, 1.0])
                })
                .collect(),
            Glyph::Minimize => vec![[x + 1.0, y + 7.0, 6.0, 2.0]],
            Glyph::Zoom => vec![
                [x, y, 9.0, 2.0],
                [x, y + 2.0, 1.0, 7.0],
                [x + 8.0, y + 2.0, 1.0, 7.0],
                [x, y + 8.0, 9.0, 1.0],
            ],
        }
    }
}

#[cfg(test)]
#[path = "title_bar_tests.rs"]
mod tests;
