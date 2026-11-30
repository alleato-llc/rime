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

/// Pixels handed to the renderer once, ready to draw on every redraw after.
///
/// Build one when the pixels change, hold it in your state, and pass it to
/// [`image_view`]. That is not an optimisation — it is what makes the image
/// appear at all. `iced`'s `Handle::from_rgba` mints a *fresh* handle id on
/// every call, so constructing one inside `view` re-uploads the whole buffer on
/// every redraw. Past a few hundred kilobytes the atlas churns faster than it
/// can serve and the image intermittently draws as nothing — consistently
/// enough that small thumbnails look fine while a full-size preview stays
/// blank.
///
/// Cloning is cheap: the handle is reference counted, so clones share the one
/// upload.
#[derive(Debug, Clone)]
pub struct Texture {
    handle: Handle,
    width: u32,
    height: u32,
}

impl Texture {
    /// Copies `source` into a handle. Do this when the pixels change, not when
    /// the view is built.
    pub fn new(source: Rgba<'_>) -> Self {
        Self {
            handle: Handle::from_rgba(source.width, source.height, source.pixels.to_vec()),
            width: source.width,
            height: source.height,
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }
}

/// An image scaled to fit its bounds, preserving aspect ratio.
///
/// # Compared to raw iced
///
/// ```ignore
/// // raw iced
/// image(handle.clone())
///     .filter_method(FilterMethod::Nearest)
///     .content_fit(ContentFit::Contain)
///     .width(Length::Fill)
///     .height(Length::Fill)
///
/// // rime
/// image_view(&texture, Scaling::Pixelated)
/// ```
pub fn image_view<'a, M: 'a>(texture: &Texture, scaling: Scaling) -> Element<'a, M> {
    image_widget::Image::new(texture.handle.clone())
        .filter_method(scaling.filter())
        .content_fit(ContentFit::Contain)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// The same image at exactly 1:1 pixel scale, cropped by its container rather
/// than scaled to fit.
pub fn image_view_actual_size<'a, M: 'a>(texture: &Texture, scaling: Scaling) -> Element<'a, M> {
    image_widget::Image::new(texture.handle.clone())
        .filter_method(scaling.filter())
        .content_fit(ContentFit::None)
        .width(Length::Fixed(texture.width as f32))
        .height(Length::Fixed(texture.height as f32))
        .into()
}

/// The size an image of `width` x `height` pixels is drawn at to fit inside
/// `max`, keeping its shape and never enlarged past `max_scale` times its own
/// pixels (so a tiny image is not stretched into a smear). Rounded to whole
/// logical pixels. A zero-sized image fits as zero.
pub fn fit(width: u32, height: u32, max: iced::Size, max_scale: f32) -> iced::Size {
    if width == 0 || height == 0 {
        return iced::Size::ZERO;
    }
    let (w, h) = (width as f32, height as f32);
    let scale = (max.width / w).min(max.height / h).min(max_scale).max(0.0);
    iced::Size::new((w * scale).round(), (h * scale).round())
}

/// The image fitted inside `max` (see [`fit`]), at exactly that size and
/// clipped to it.
///
/// Reach for it when an image shares a pane with other content: a preview in
/// a detail card, a thumbnail beside a title. [`image_view`] fills whatever it
/// is given, and inside a column that does not bound its height it can spill
/// over its neighbours; this one takes a known box and stays in it. Centre it
/// with its container if the box is wider than the image.
pub fn image_view_fitted<'a, M: 'a>(
    texture: &Texture,
    scaling: Scaling,
    max: iced::Size,
    max_scale: f32,
) -> Element<'a, M> {
    let size = fit(texture.width, texture.height, max, max_scale);
    iced::widget::container(image_view(texture, scaling))
        .width(size.width)
        .height(size.height)
        .clip(true)
        .into()
}

#[cfg(test)]
#[path = "image_view_tests.rs"]
mod tests;
