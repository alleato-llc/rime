//! One line of text that is cut short with `…` when its room is narrower,
//! rather than wrapping or running past its edge: a title in a narrow pane.
//!
//! It takes the width it is given (it fills) and one line's height, and is
//! drawn in the renderer's own font, so it trims where it is drawn. It
//! reports its whole text to operations, so tests and assistive tools find
//! it by what it says, not by what fits.

use iced::advanced::layout::{Layout, Limits, Node};
use iced::advanced::text::{self, Text};
use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{renderer, Widget};
use iced::{alignment, mouse, Color, Element, Length, Pixels, Point, Rectangle, Size};

use super::table::fit_at;

/// The line. Build it with [`trimmed`].
pub struct Trimmed {
    content: String,
    size: f32,
    color: Color,
}

/// `content` on one line at `size`, in `color`, trimmed to fit.
pub fn trimmed(content: impl Into<String>, size: f32, color: Color) -> Trimmed {
    Trimmed {
        content: content.into(),
        size,
        color,
    }
}

impl Trimmed {
    fn height(&self) -> f32 {
        (self.size * 1.3).ceil()
    }
}

impl<M, Theme, Renderer> Widget<M, Theme, Renderer> for Trimmed
where
    Renderer: text::Renderer,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(&mut self, _tree: &mut Tree, _renderer: &Renderer, limits: &Limits) -> Node {
        Node::new(limits.resolve(Length::Fill, Length::Fixed(self.height()), Size::ZERO))
    }

    fn operate(
        &mut self,
        _tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.text(None, layout.bounds(), &self.content);
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let font = renderer.default_font();
        let content = fit_at::<Renderer>(&self.content, bounds.width, font, self.size);
        renderer.fill_text(
            Text {
                content,
                bounds: bounds.size(),
                size: Pixels(self.size),
                line_height: text::LineHeight::default(),
                font,
                align_x: text::Alignment::Left,
                align_y: alignment::Vertical::Center,
                shaping: text::Shaping::Advanced,
                wrapping: text::Wrapping::None,
            },
            Point::new(bounds.x, bounds.center_y()),
            self.color,
            *viewport,
        );
    }
}

impl<'a, M, Theme, Renderer> From<Trimmed> for Element<'a, M, Theme, Renderer>
where
    Renderer: text::Renderer + 'a,
{
    fn from(t: Trimmed) -> Self {
        Element::new(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_line_is_cut_short_and_a_short_one_kept() {
        type R = iced::Renderer;
        let font = iced::Font::DEFAULT;
        let long = "A title far too long to fit in a narrow pane at all";
        let cut = fit_at::<R>(long, 120.0, font, 13.0);
        assert!(cut.ends_with('…') && cut.len() < long.len(), "{cut}");
        assert!(super::super::table::width_at::<R>(&cut, font, 13.0) <= 120.0);
        assert_eq!(fit_at::<R>("Short", 120.0, font, 13.0), "Short");
    }
}
