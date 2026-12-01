//! The transport's drawn glyphs, as the GPU paints them (software renders
//! leave canvases blank). Skips without a GPU.

#![cfg(feature = "testing")]

use iced::widget::container;
use iced::{Color, Element, Length, Size, Theme};
use rime::testing::{gpu_available, render_on, Backend, Image};
use rime::widgets::transport::PLAY_SIZE;
use rime::widgets::{transport, Readout, TransportControls};

const SIZE: Size = Size::new(300.0, 80.0);

fn draw(playing: bool) -> Image {
    let controls = TransportControls::new((), (), ());
    let view: Element<'_, ()> = container(transport(
        playing,
        0.5,
        Readout::new("1 / 2", "0:01", "0:02"),
        controls,
    ))
    .width(Length::Fill)
    .height(Length::Fill)
    .style(|_| container::background(Color::WHITE))
    .into();
    render_on(Backend::Gpu, view, &Theme::Light, SIZE)
}

/// The colour at logical pixel (x, y).
fn at(image: &Image, x: f32, y: f32) -> [u8; 3] {
    let scale = image.width as f32 / SIZE.width;
    let (x, y) = ((x * scale) as u32, (y * scale) as u32);
    let i = ((y * image.width + x) * 4) as usize;
    [image.pixels[i], image.pixels[i + 1], image.pixels[i + 2]]
}

/// How many of the play button's pixels are light (the glyph, on the
/// accent).
fn glyph_pixels(image: &Image) -> usize {
    // The play button follows the 32-wide back button and 8 of spacing.
    let (cx, cy) = (32.0 + 8.0 + PLAY_SIZE / 2.0, PLAY_SIZE / 2.0);
    let mut n = 0;
    for dy in -8..=8 {
        for dx in -8..=8 {
            let [r, g, b] = at(image, cx + dx as f32, cy + dy as f32);
            if r > 200 && g > 200 && b > 200 {
                n += 1;
            }
        }
    }
    n
}

#[test]
fn the_play_and_pause_glyphs_are_drawn_on_the_button() {
    if !gpu_available() {
        eprintln!("skipping: no GPU adapter");
        return;
    }
    let (play, pause) = (draw(false), draw(true));
    let (a, b) = (glyph_pixels(&play), glyph_pixels(&pause));
    assert!(a > 20 && b > 20, "glyphs drawn: play {a}, pause {b}");
    // Pause's gap between its bars is the accent; play's middle is glyph.
    let middle = |img: &Image| at(img, 32.0 + 8.0 + PLAY_SIZE / 2.0, PLAY_SIZE / 2.0);
    assert!(middle(&play)[0] > 200, "play's middle is the glyph");
    assert!(middle(&pause)[0] < 100, "pause's middle is the gap");
}
