//! An app's icon drawn from one SVG, in every form a desktop app needs it:
//! the window icon (title bar and task switcher on Windows and Linux), a PNG
//! for the macOS Dock ([`native::set_dock_icon`]), and an image handle for a
//! mark beside the app's name. Behind the `app-icon` feature.
//!
//! Keeping the SVG the one source (a host can `include_bytes!` its landing
//! page's favicon) means the site and the app cannot drift apart. The SVG
//! must be one resvg can draw: no CSS, no scripts, no external references.
//!
//! [`native::set_dock_icon`]: crate::native

use iced::widget::image;
use iced::window;

/// Side, in pixels, of the raster handed to the window system by
/// [`window_icon`]: large enough for a high-density task switcher, which
/// scales it down.
pub const WINDOW_ICON_SIZE: u32 = 256;

/// `svg` drawn `size` pixels on a side, as straight (not premultiplied) RGBA,
/// scaled to fit and centred on nothing (its own origin). `None` if it does
/// not parse or `size` is zero.
pub fn rgba(svg: &[u8], size: u32) -> Option<Vec<u8>> {
    let tree = resvg::usvg::Tree::from_data(svg, &resvg::usvg::Options::default()).ok()?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size)?;
    let scale = size as f32 / tree.size().width().max(tree.size().height());
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    // tiny-skia stores premultiplied alpha; window systems want it straight.
    Some(
        pixmap
            .pixels()
            .iter()
            .flat_map(|p| {
                let c = p.demultiply();
                [c.red(), c.green(), c.blue(), c.alpha()]
            })
            .collect(),
    )
}

/// The window icon, or `None` if it could not be drawn: an app without its
/// icon still works.
pub fn window_icon(svg: &[u8]) -> Option<window::Icon> {
    window::icon::from_rgba(
        rgba(svg, WINDOW_ICON_SIZE)?,
        WINDOW_ICON_SIZE,
        WINDOW_ICON_SIZE,
    )
    .ok()
}

/// `svg` as a PNG file, `size` on a side: what AppKit takes for the Dock, and
/// what an iOS home-screen icon is.
pub fn png(svg: &[u8], size: u32) -> Option<Vec<u8>> {
    let pixels = rgba(svg, size)?;
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, size, size);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .ok()?
        .write_image_data(&pixels)
        .ok()?;
    Some(out)
}

/// An image handle for showing the icon `side` logical pixels across,
/// rasterized at three times that so it stays sharp on a high-density
/// display. Draw it once and keep it (a `LazyLock` does): every call uploads
/// a new image.
pub fn handle(svg: &[u8], side: f32) -> Option<image::Handle> {
    let pixels_side = (side * 3.0).round() as u32;
    rgba(svg, pixels_side).map(|pixels| image::Handle::from_rgba(pixels_side, pixels_side, pixels))
}

#[cfg(test)]
#[path = "app_icon_tests.rs"]
mod tests;
