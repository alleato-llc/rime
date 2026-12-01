//! The spectrogram as the GPU draws it, headless. Skips without a GPU.

#![cfg(feature = "testing")]

use iced::widget::container;
use iced::{Color, Element, Length, Size, Theme};
use rime::testing::{check_golden_within, gpu_available, render_on, Backend, Image, Tolerance};
use rime::widgets::spectrogram::{spectrogram, Gradient, History};

const SIZE: Size = Size::new(80.0, 40.0);

fn draw(history: &History, gradient: &Gradient) -> Image {
    let view: Element<'_, ()> = container(spectrogram(history, gradient))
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

fn skip() -> bool {
    let none = !gpu_available();
    if none {
        eprintln!("skipping: no GPU adapter");
    }
    none
}

#[test]
fn columns_scroll_in_from_the_right_with_the_lowest_row_at_the_bottom() {
    if skip() {
        return;
    }
    // 8 columns of 4 rows in 80 x 40: each cell 10 x 10.
    let mut h = History::new(4, 8);
    let g = Gradient::grayscale();
    h.push(&[1.0, 0.0, 0.0, 0.0]);
    h.push(&[0.0, 1.0, 0.0, 0.0]);
    h.push(&[0.0, 0.0, 0.5, 0.0]);
    let image = draw(&h, &g);
    let white = [255, 255, 255];
    let black = [0, 0, 0];
    // The newest column is the rightmost: row 2 (third from the bottom).
    assert_eq!(at(&image, 75.0, 15.0), g.color(0.5));
    assert_eq!(at(&image, 75.0, 35.0), black);
    // The one before it: row 1.
    assert_eq!(at(&image, 65.0, 25.0), white);
    assert_eq!(at(&image, 65.0, 15.0), black);
    // The oldest: row 0, at the bottom.
    assert_eq!(at(&image, 55.0, 35.0), white);
    // Where nothing was pushed yet: the lowest colour.
    assert_eq!(at(&image, 5.0, 35.0), black);

    // Five more: the ring wraps, and everything moves left.
    for _ in 0..5 {
        h.push(&[0.0, 0.0, 0.0, 1.0]);
    }
    let image = draw(&h, &g);
    assert_eq!(at(&image, 75.0, 5.0), white, "newest, top row");
    assert_eq!(at(&image, 25.0, 15.0), g.color(0.5), "moved five left");
    assert_eq!(
        at(&image, 5.0, 35.0),
        white,
        "the oldest now at the left edge"
    );
}

#[test]
fn it_matches_its_golden_within_a_gpus_tolerance() {
    if skip() {
        return;
    }
    // A rising line over a soft floor, through magma.
    let mut h = History::new(32, 64);
    for c in 0..64 {
        let peak = c * 32 / 64;
        let column: Vec<f32> = (0..32)
            .map(|r| {
                if r == peak {
                    1.0
                } else {
                    0.2 + 0.2 * (r as f32 / 32.0)
                }
            })
            .collect();
        h.push(&column);
    }
    let image = draw(&h, &Gradient::magma());
    let golden =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/spectrogram.png");
    let tolerance = Tolerance {
        channel: 3,
        pixels: 0.001,
        masks: Vec::new(),
    };
    let update = std::env::var_os("RIME_UPDATE_GOLDENS").is_some();
    if let Err(e) = check_golden_within(&golden, &image, update, &tolerance) {
        panic!("{e}");
    }
}
