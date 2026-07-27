//! Raw RGBA pixels on screen, with the scaling behaviour spelled out.
//!
//! Reach for it when you hold a decoded buffer rather than a file: a frame from
//! a decoder, a generated preview, a thumbnail you rasterized yourself.
//!
//! The one decision it forces is [`Scaling`]. Smooth is right for photographs
//! and rendered art; pixelated is right for pixel art, where bilinear filtering
//! invents colours that are not in the source. Getting it wrong is not subtle,
//! and iced's default (linear) is the wrong one half the time.

use iced::widget::image as image_widget;
use iced::widget::image::{FilterMethod, Handle};
use iced::{ContentFit, Element, Length};

/// How pixels are interpolated when the image is not shown at 1:1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Scaling {
    /// Bilinear. Correct for photographs, screenshots, and rendered art.
    #[default]
    Smooth,
    /// Nearest neighbour. Keeps hard pixel edges instead of blurring them.
    Pixelated,
}

impl Scaling {
    fn filter(self) -> FilterMethod {
        match self {
            Self::Smooth => FilterMethod::Linear,
            Self::Pixelated => FilterMethod::Nearest,
        }
    }
}

/// Straight (non-premultiplied) RGBA8 pixels, `width * height * 4` bytes.
///
/// A borrowed view rather than an owned buffer: callers usually already hold the
/// pixels and should not have to clone them to display them.
#[derive(Debug, Clone, Copy)]
pub struct Rgba<'a> {
    pub width: u32,
    pub height: u32,
    pub pixels: &'a [u8],
}

impl<'a> Rgba<'a> {
    /// Returns `None` when the buffer length does not match the dimensions,
    /// rather than panicking inside a view function where the backtrace would be
    /// useless.
    pub fn new(width: u32, height: u32, pixels: &'a [u8]) -> Option<Self> {
        (pixels.len() == width as usize * height as usize * 4).then_some(Self {
            width,
            height,
            pixels,
        })
    }
}

/// An image scaled to fit its bounds, preserving aspect ratio.
///
/// # Compared to raw iced
///
/// ```ignore
/// // raw iced
/// image(Handle::from_rgba(w, h, pixels.to_vec()))
///     .filter_method(FilterMethod::Nearest)
///     .content_fit(ContentFit::Contain)
///     .width(Length::Fill)
///     .height(Length::Fill)
///
/// // rime
/// image_view(pixels, Scaling::Pixelated)
/// ```
pub fn image_view<'a, M: 'a>(source: Rgba<'_>, scaling: Scaling) -> Element<'a, M> {
    // from_rgba takes ownership, so the copy happens here regardless of the
    // borrowed input. Keeping the argument borrowed at least lets callers hold
    // their buffer however they like.
    image_widget::Image::new(Handle::from_rgba(
        source.width,
        source.height,
        source.pixels.to_vec(),
    ))
    .filter_method(scaling.filter())
    .content_fit(ContentFit::Contain)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

/// The same image at exactly 1:1 pixel scale, cropped by its container rather
/// than scaled to fit.
pub fn image_view_actual_size<'a, M: 'a>(source: Rgba<'_>, scaling: Scaling) -> Element<'a, M> {
    image_widget::Image::new(Handle::from_rgba(
        source.width,
        source.height,
        source.pixels.to_vec(),
    ))
    .filter_method(scaling.filter())
    .content_fit(ContentFit::None)
    .width(Length::Fixed(source.width as f32))
    .height(Length::Fixed(source.height as f32))
    .into()
}
