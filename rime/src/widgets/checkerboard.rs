//! The transparency backdrop — the grey chequer that says "nothing here" rather
//! than "white here".
//!
//! Reach for it behind anything with an alpha channel: an image preview, a
//! colour swatch, a thumbnail. Without it a transparent region and an opaque
//! white one look identical, and those export very differently.

use iced::widget::{canvas, container, stack};
use iced::{mouse, Color, Element, Length, Rectangle, Renderer, Theme};

use crate::theme::tokens;

/// Side of one square, in points. Small enough to read as a texture rather than
/// a pattern competing with the content.
pub const DEFAULT_SQUARE: f32 = 8.0;

/// A checkerboard filling the available space.
///
/// Usually you want [`behind`] instead; this is the bare backdrop for when you
/// are composing the stack yourself.
pub fn checkerboard<'a, M: 'a>() -> Element<'a, M> {
    checkerboard_sized(DEFAULT_SQUARE)
}

/// A checkerboard with an explicit square size — larger for big surfaces, smaller
/// for thumbnails where the default would read as noise.
pub fn checkerboard_sized<'a, M: 'a>(square: f32) -> Element<'a, M> {
    canvas(Checkerboard {
        square: square.max(1.0),
        palette: Palette::from_tokens(),
    })
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

/// `content` drawn over a checkerboard.
///
/// # Compared to raw iced
///
/// ```ignore
/// // raw iced: a Canvas program, a Program impl, a stack, and two colours
/// // you have to derive from the palette yourself.
///
/// // rime
/// checkerboard::behind(image_view(&frame))
/// ```
pub fn behind<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    behind_sized(DEFAULT_SQUARE, content)
}

pub fn behind_sized<'a, M: 'a>(square: f32, content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    stack![
        checkerboard_sized(square),
        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    ]
    .into()
}

/// The two square colours, derived once so the draw closure does not depend on
/// when iced calls back.
#[derive(Debug, Clone, Copy)]
struct Palette {
    light: Color,
    dark: Color,
}

impl Palette {
    fn from_tokens() -> Self {
        let p = tokens();
        // Derived from the surface rather than hardcoded, so the chequer sits a
        // consistent step away from whatever the theme's background is. A light
        // theme darkens; a dark theme lightens, because darkening near-black
        // produces no visible contrast.
        let is_light = p.surface.r + p.surface.g + p.surface.b > 1.5;
        let shift = if is_light { -0.07 } else { 0.06 };
        Self {
            light: p.surface,
            dark: Color {
                r: (p.surface.r + shift).clamp(0.0, 1.0),
                g: (p.surface.g + shift).clamp(0.0, 1.0),
                b: (p.surface.b + shift).clamp(0.0, 1.0),
                a: 1.0,
            },
        }
    }
}

struct Checkerboard {
    square: f32,
    palette: Palette,
}

impl<M> canvas::Program<M> for Checkerboard {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        frame.fill_rectangle(iced::Point::ORIGIN, bounds.size(), self.palette.light);

        let columns = (bounds.width / self.square).ceil() as usize;
        let rows = (bounds.height / self.square).ceil() as usize;
        for row in 0..rows {
            for column in 0..columns {
                if (row + column) % 2 == 0 {
                    continue;
                }
                frame.fill_rectangle(
                    iced::Point::new(column as f32 * self.square, row as f32 * self.square),
                    iced::Size::new(self.square, self.square),
                    self.palette.dark,
                );
            }
        }

        vec![frame.into_geometry()]
    }
}
