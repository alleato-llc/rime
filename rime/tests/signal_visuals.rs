//! Bars, the waveform and the level meters as the GPU draws them (their
//! canvases are not painted faithfully in software). Skips without a GPU.

#![cfg(feature = "testing")]

use iced::widget::container;
use iced::{Color, Element, Length, Size, Theme};
use rime::testing::{gpu_available, render_on, Backend, Image};
use rime::widgets::spectrogram::Gradient;
use rime::widgets::{bars, level_meters, waveform, Level};

const SIZE: Size = Size::new(80.0, 40.0);
const WHITE: [u8; 3] = [255, 255, 255];

fn draw(view: Element<'_, ()>) -> Image {
    let view: Element<'_, ()> = container(view)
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

fn near(a: [u8; 3], b: [u8; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 3)
}

fn skip() -> bool {
    let none = !gpu_available();
    if none {
        eprintln!("skipping: no GPU adapter");
    }
    none
}

#[test]
fn bars_rise_from_the_bottom_to_their_level_in_its_colour() {
    if skip() {
        return;
    }
    let g = Gradient::new(vec![[0, 0, 255], [255, 0, 0]]);
    // Four bars of 20 x 40.
    let image = draw(bars(&[0.25, 1.0, 0.0, 2.0], &g));
    assert!(
        near(at(&image, 10.0, 35.0), g.color(0.25)),
        "low bar's foot"
    );
    assert_eq!(at(&image, 10.0, 25.0), WHITE, "above the low bar");
    assert!(
        near(at(&image, 30.0, 2.0), g.color(1.0)),
        "the full bar's top"
    );
    assert_eq!(at(&image, 50.0, 38.0), WHITE, "an empty bar draws nothing");
    assert!(
        near(at(&image, 70.0, 2.0), g.color(1.0)),
        "over full is full"
    );
}

#[test]
fn a_waveform_spans_each_slice_from_its_low_to_its_high() {
    if skip() {
        return;
    }
    let red = Color::from_rgb8(255, 0, 0);
    // Two slices of 40 x 40; the middle is y = 20.
    let image = draw(waveform(&[(-0.5, 0.5), (0.8, 0.0)], red));
    let r = [255, 0, 0];
    assert!(near(at(&image, 20.0, 12.0), r), "inside the first slice");
    assert_eq!(at(&image, 20.0, 5.0), WHITE, "above its high");
    assert_eq!(at(&image, 20.0, 35.0), WHITE, "below its low");
    // The second was given high first: drawn from 0.0 up to 0.8.
    assert!(
        near(at(&image, 60.0, 8.0), r),
        "a swapped pair is put right"
    );
    assert_eq!(at(&image, 60.0, 28.0), WHITE);
}

#[test]
fn a_meter_fills_to_its_level_and_marks_its_peak() {
    if skip() {
        return;
    }
    let g = Gradient::new(vec![[0, 160, 0], [0, 160, 0]]);
    // Two channels: each 17 tall, 6 apart.
    let levels = [
        Level {
            level: 0.5,
            peak: 0.75,
        },
        Level {
            level: 1.0,
            peak: 1.0,
        },
    ];
    let image = draw(level_meters(&levels, &g));
    let green = [0, 160, 0];
    assert!(near(at(&image, 20.0, 8.0), green), "filled");
    assert!(
        !near(at(&image, 50.0, 8.0), green),
        "past the level: the track"
    );
    assert!(near(at(&image, 59.0, 8.0), green), "the peak mark");
    assert!(near(at(&image, 78.0, 32.0), green), "the second, full");
    assert_eq!(at(&image, 20.0, 20.0), WHITE, "the space between");
}

#[test]
fn they_match_their_golden_within_a_gpus_tolerance() {
    use iced::widget::column;
    use rime::testing::{check_golden_within, Tolerance};
    if skip() {
        return;
    }
    let size = Size::new(240.0, 150.0);
    let levels: Vec<f32> = (0..32)
        .map(|i| {
            let x = i as f32 / 32.0;
            (0.75 - 0.6 * x).max(0.0) + 0.3 * (-(x - 0.3).powi(2) * 60.0).exp()
        })
        .collect();
    let slices: Vec<(f32, f32)> = (0..120)
        .map(|i| {
            let a = 0.8 * (i as f32 / 120.0 * std::f32::consts::TAU * 2.0).sin().abs() + 0.05;
            (-a, a)
        })
        .collect();
    let meters = [
        Level {
            level: 0.62,
            peak: 0.8,
        },
        Level {
            level: 0.4,
            peak: 0.5,
        },
    ];
    let view: Element<'_, ()> = container(
        column![
            container(bars(&levels, &Gradient::viridis())).height(60),
            container(waveform(&slices, Color::from_rgb8(0x58, 0x6e, 0xd6))).height(50),
            container(level_meters(&meters, &Gradient::magma())).height(30),
        ]
        .spacing(5),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(|_| container::background(Color::WHITE))
    .into();
    let image = render_on(Backend::Gpu, view, &Theme::Light, size);
    let golden =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/signal_visuals.png");
    let tolerance = Tolerance {
        channel: 3,
        pixels: 0.002,
        masks: Vec::new(),
    };
    let update = std::env::var_os("RIME_UPDATE_GOLDENS").is_some();
    if let Err(e) = check_golden_within(&golden, &image, update, &tolerance) {
        panic!("{e}");
    }
}
