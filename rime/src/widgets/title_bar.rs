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
//! sit on the left, as on macOS; a button with no message is left out.

use crate::typography::heading;
use iced::mouse;
use iced::widget::canvas::{self, Frame, Geometry, Path, Stroke};
use iced::widget::{
    button as iced_button, canvas as canvas_widget, container, mouse_area, row, Space,
};
use iced::{Alignment, Border, Color, Element, Length, Point, Rectangle, Renderer, Theme};

use super::edge::{control_border, pressed_edge, title_patch, titled, Surface};
use crate::theme::{chrome, on_fill, tokens};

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
/// A window button's diameter.
pub(super) const BUTTON: f32 = 14.0;
/// The room between the buttons, and before the first.
pub(super) const GAP: f32 = 8.0;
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
    /// At the bar's far right, the title centred on its own.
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
        let mut buttons = row![].spacing(GAP).align_y(Alignment::Center);
        let mut count = 0;
        if !bar.system_buttons {
            for (glyph, id, message) in [
                (Glyph::Close, CLOSE, bar.close),
                (Glyph::Minimize, MINIMIZE, bar.minimize),
                (Glyph::Zoom, ZOOM, bar.zoom.clone()),
            ] {
                if let Some(message) = message {
                    buttons = buttons.push(window_button(id, glyph, message));
                    count += 1;
                }
            }
        }
        let (height, buttons_width) = if bar.system_buttons {
            (SYSTEM_HEIGHT, SYSTEM_BUTTONS)
        } else {
            (HEIGHT, GAP + count as f32 * (BUTTON + GAP))
        };
        // As wide as the buttons, on the right too, so the title is centred
        // on the window, not on what is left of it.
        let at_end = bar.icon.is_some() && bar.icon_place == IconPlace::End;
        let side = buttons_width.max(if at_end { ICON + 2.0 * END_MARGIN } else { 0.0 });
        let image = |icon| {
            iced::widget::image(icon)
                .width(Length::Fixed(ICON))
                .height(Length::Fixed(ICON))
        };
        let (beside, end) = match (bar.icon, bar.icon_place) {
            (Some(icon), IconPlace::Title) => (Some(image(icon)), None),
            (Some(icon), IconPlace::End) => (None, Some(image(icon))),
            (None, _) => (None, None),
        };
        let mut name = row![].spacing(6).align_y(Alignment::Center);
        if let Some(icon) = beside {
            name = name.push(icon);
        }
        let name = name.push(
            heading(bar.title)
                .size(TITLE_SIZE)
                .color(paint.map_or(p.muted, |title| title.ink)),
        );
        let title = container(title_patch(name, paint))
            .center_x(Length::Fill)
            .center_y(Length::Fill);
        let mut middle = mouse_area(title);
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
            container(buttons)
                .padding(iced::Padding::ZERO.left(GAP))
                .width(Length::Fixed(side))
                .center_y(Length::Fill),
            middle,
            match end {
                Some(icon) => Element::from(
                    container(icon)
                        .padding(iced::Padding::ZERO.right(END_MARGIN))
                        .width(Length::Fixed(side))
                        .align_right(Length::Fixed(side))
                        .center_y(Length::Fill),
                ),
                None => Space::new().width(Length::Fixed(side)).into(),
            },
        ]
        .height(Length::Fixed(height));
        let (background, hairline) = (p.bg, p.hairline);
        // A line under it, in the palette's hairline, parts it from the
        // window's content.
        let content = container(content).width(Length::Fill);
        let content: Element<'a, M> = match paint {
            Some(title) => titled(content, title),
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

/// One of the window's round buttons: the palette's quiet fill with its
/// glyph; close turns to the palette's danger colour under the pointer.
pub(super) fn window_button<'a, M: Clone + 'a>(
    id: &'static str,
    glyph: Glyph,
    on_press: M,
) -> Element<'a, M> {
    let (p, c) = (tokens(), chrome());
    let danger = glyph == Glyph::Close;
    let icon = canvas_widget(Drawn {
        glyph,
        color: if c.is_soft() { p.muted } else { p.ink },
    })
    .width(Length::Fixed(BUTTON))
    .height(Length::Fixed(BUTTON));
    let button = iced_button(icon)
        .on_press(on_press)
        .width(Length::Fixed(BUTTON))
        .height(Length::Fixed(BUTTON))
        .padding(0)
        .style(move |_theme, status| {
            let hovered = matches!(
                status,
                iced_button::Status::Hovered | iced_button::Status::Pressed
            );
            let background = match (danger, hovered) {
                (true, true) => p.danger,
                (false, true) => p.fill(2.6),
                (_, false) => c.face(p.fill(1.6)),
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

/// A window button's glyph, drawn small and thin in the middle of it.
struct Drawn {
    glyph: Glyph,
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
        let c = Point::new(bounds.width / 2.0, bounds.height / 2.0);
        let r = bounds.width.min(bounds.height) * 0.22;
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
        vec![frame.into_geometry()]
    }
}

#[cfg(test)]
#[path = "title_bar_tests.rs"]
mod tests;
