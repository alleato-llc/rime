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

#[cfg(test)]
mod tests {
    use super::*;

    fn pixels() -> Vec<u8> {
        vec![255; 4 * 4 * 4]
    }

    /// The whole point of [`Texture`]: keeping one and reusing it keeps the
    /// renderer's identity stable, so the image is uploaded once.
    #[test]
    fn clones_share_one_upload() {
        let px = pixels();
        let texture = Texture::new(Rgba::new(4, 4, &px).unwrap());
        assert_eq!(texture.handle.id(), texture.clone().handle.id());
    }

    /// The failure mode this type exists to prevent: rebuilding per redraw mints
    /// a new id every time, so the renderer re-uploads and can fail to draw at
    /// all. If this ever starts passing, `image_view` is safe to call with a
    /// freshly built texture and this whole type can go.
    #[test]
    fn rebuilding_the_same_pixels_does_not_reuse_the_upload() {
        let px = pixels();
        let a = Texture::new(Rgba::new(4, 4, &px).unwrap());
        let b = Texture::new(Rgba::new(4, 4, &px).unwrap());
        assert_ne!(a.handle.id(), b.handle.id());
    }

    #[test]
    fn reports_its_dimensions() {
        let px = pixels();
        let texture = Texture::new(Rgba::new(4, 4, &px).unwrap());
        assert_eq!((texture.width(), texture.height()), (4, 4));
    }
}
