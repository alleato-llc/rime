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
    align: alignment::Horizontal,
    /// The typography's body font, captured when built.
    font: Option<iced::Font>,
}

/// `content` on one line at `size`, in `color`, trimmed to fit.
pub fn trimmed(content: impl Into<String>, size: f32, color: Color) -> Trimmed {
    Trimmed {
        content: content.into(),
        size,
        color,
        align: alignment::Horizontal::Left,
        font: crate::typography::fonts().body,
    }
}

impl Trimmed {
    /// Drawn in the typography's heading font, as a title is.
    pub fn heading(mut self) -> Self {
        self.font = crate::typography::fonts().heading();
        self
    }

    /// Where the line sits across its room: from the left (the default),
    /// centred, or against the right. Trimmed, it fills the room whichever.
    pub fn align_x(mut self, align: alignment::Horizontal) -> Self {
        self.align = align;
        self
    }

    fn height(&self) -> f32 {
        (self.size * 1.3).ceil()
    }
}

impl<M, Theme, Renderer> Widget<M, Theme, Renderer> for Trimmed
where
    Renderer: text::Renderer<Font = iced::Font>,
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
        let font = self.font.unwrap_or_else(|| renderer.default_font());
        let content = fit_at::<Renderer>(&self.content, bounds.width, font, self.size);
        renderer.fill_text(
            Text {
                content,
                bounds: bounds.size(),
                size: Pixels(self.size),
                line_height: text::LineHeight::default(),
                font,
                align_x: self.align.into(),
                align_y: alignment::Vertical::Center,
                shaping: text::Shaping::Advanced,
                wrapping: text::Wrapping::None,
            },
            // The point the text is aligned to.
            Point::new(
                match self.align {
                    alignment::Horizontal::Left => bounds.x,
                    alignment::Horizontal::Center => bounds.center_x(),
                    alignment::Horizontal::Right => bounds.x + bounds.width,
                },
                bounds.center_y(),
            ),
            self.color,
            *viewport,
        );
    }
}

impl<'a, M, Theme, Renderer> From<Trimmed> for Element<'a, M, Theme, Renderer>
where
    Renderer: text::Renderer<Font = iced::Font> + 'a,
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

    /// Where the ink of a short line falls, as (leftmost, rightmost) columns
    /// of a 300-wide render.
    #[cfg(feature = "testing")]
    fn ink(align: alignment::Horizontal) -> (u32, u32) {
        let line: Element<'_, ()> = trimmed("Short", 13.0, Color::BLACK).align_x(align).into();
        let image = crate::testing::render(line, &iced::Theme::Light, Size::new(300.0, 20.0));
        let (w, h) = (image.width, image.height);
        let dark = |x: u32, y: u32| image.pixels[((y * w + x) * 4) as usize] < 128;
        let inked: Vec<u32> = (0..w).filter(|&x| (0..h).any(|y| dark(x, y))).collect();
        (inked[0] * 300 / w, inked[inked.len() - 1] * 300 / w)
    }

    #[cfg(feature = "testing")]
    #[test]
    fn a_short_line_sits_left_centred_or_right() {
        use alignment::Horizontal::*;
        let (l0, _) = ink(Left);
        let (c0, c1) = ink(Center);
        let (_, r1) = ink(Right);
        assert!(l0 < 10, "left starts at the left: {l0}");
        assert!(r1 > 290, "right ends at the right: {r1}");
        assert!((c0 + c1).abs_diff(300) < 10, "centred: {c0}..{c1}");
    }
}
