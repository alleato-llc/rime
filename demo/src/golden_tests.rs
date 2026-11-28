//! Golden-image tests: render the whole gallery headlessly and compare it,
//! pixel for pixel, with a committed picture.
//!
//! Unit tests cover the logic under the pixels; nothing covered the pixels.
//! A change to a token, a radius or a widget's shape now fails here until the
//! picture is deliberately updated, and the picture it produces is the review:
//! look at what changed before accepting it.
//!
//! ```sh
//! cargo test -p rime-demo                         # compare
//! RIME_UPDATE_GOLDENS=1 cargo test -p rime-demo   # accept the current look
//! ```
//!
//! On a mismatch the test writes `<name>.actual.png` beside the golden (git
//! ignores it) and says how many pixels differ and where.
//!
//! Two things keep the render reproducible:
//!
//! - It uses iced's software renderer (tiny-skia), not the GPU, so the output
//!   does not depend on a graphics driver.
//! - It runs on macOS only. The gallery shows a few glyphs the bundled fonts
//!   lack (the command key in the shortcuts section), and those fall back to
//!   whatever the system has. The goldens are macOS's answer; another
//!   platform would render other glyphs and fail for no real reason.
//!
//! One blind spot, the price of the software renderer: it does not draw
//! `canvas` content faithfully when run headless. The chart and the
//! transparency chequer come out empty, and the chart's legend text lands out
//! of place. Those two are pinned as the renderer draws them, not as they
//! look in a window, so a change to how they are *painted* is not caught
//! here. Their layout and everything else is.

// The comparison itself runs on macOS only; elsewhere its helpers are unused.
#![cfg_attr(not(target_os = "macos"), allow(dead_code, unused_imports))]

use std::path::{Path, PathBuf};

use iced_test::Simulator;

use super::*;

/// Logical size of the render: the gallery's column width, and tall enough to
/// hold every section without scrolling (anything below the fold would not be
/// drawn, and so not tested).
const SIZE: iced::Size = iced::Size::new(760.0, 3900.0);

/// The themes pinned. The two macOS palettes use `surface_theme`, as a host
/// going for the native look would; Dracula is the kit's default, drawn with
/// the plain `iced_theme`, so both theme constructors are covered.
const CASES: [(&str, bool); 3] = [
    ("macOS Light", true),
    ("macOS Dark", true),
    ("Dracula", false),
];

fn golden_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("golden")
}

/// A file-name stem for a theme: `macOS Light` becomes `gallery-macos-light`.
fn stem(theme: &str) -> String {
    format!("gallery-{}", theme.to_lowercase().replace(' ', "-"))
}

/// Render the gallery in `theme` and return the pixels (RGBA) and size.
fn render(theme: &'static str, on_surface: bool) -> (Vec<u8>, u32, u32) {
    let palette = theme::builtin_themes()
        .iter()
        .find(|(name, _, _)| *name == theme)
        .map(|(_, palette, _)| *palette)
        .unwrap_or_else(|| panic!("{theme} is not a built-in theme"));
    let mut gallery = Gallery::new();
    gallery.named = Some((theme, palette));
    gallery.on_surface = on_surface;
    // The harness seeds these from the environment; pin them so a stray
    // variable cannot change the picture.
    gallery.menu_open = false;
    gallery.submenu_expanded = false;

    let settings = iced::Settings {
        // Without rime's icon font every icon is a missing-glyph box.
        fonts: vec![rime::icons::FONT_BYTES.into()],
        ..iced::Settings::default()
    };
    let iced_theme = gallery.theme();
    let mut ui = Simulator::with_size(settings, SIZE, gallery.view());
    let snapshot = ui.snapshot(&iced_theme).expect("the gallery renders");

    // A snapshot only offers "compare with a file, creating it if absent", so
    // have it write a scratch PNG and read the pixels back from that.
    let scratch = std::env::temp_dir().join(format!(
        "rime-golden-{}-{}",
        std::process::id(),
        stem(theme)
    ));
    let written = scratch.with_file_name(format!(
        "{}-tiny-skia.png",
        scratch.file_name().unwrap().to_string_lossy()
    ));
    let _ = std::fs::remove_file(&written);
    snapshot
        .matches_image(&scratch)
        .expect("the snapshot is written");
    assert!(
        written.exists(),
        "expected the software renderer (tiny-skia) to have written {}",
        written.display()
    );
    let (pixels, width, height) = read_png(&written);
    let _ = std::fs::remove_file(&written);

    // The gallery scrolls. If it grows past SIZE the extra sections are
    // simply not drawn, and would go untested without anyone noticing. So
    // insist on a margin of plain window background at the bottom: content
    // reaching the last rows means the render has been outgrown.
    let row = |y: u32| &pixels[(y * width * 4) as usize..((y + 1) * width * 4) as usize];
    let blank = |y: u32| {
        let pixels = row(y).as_chunks::<4>().0;
        pixels.iter().all(|p| *p == pixels[0])
    };
    assert!(
        (height - 16..height).all(blank),
        "{theme}: the gallery reaches the bottom of the {}x{} render; raise SIZE's height in golden_tests.rs",
        SIZE.width,
        SIZE.height
    );
    (pixels, width, height)
}

fn read_png(path: &Path) -> (Vec<u8>, u32, u32) {
    let file = std::fs::File::open(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut reader = png::Decoder::new(std::io::BufReader::new(file))
        .read_info()
        .expect("a PNG");
    let mut pixels = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut pixels).expect("PNG pixels");
    assert_eq!(
        (info.color_type, info.bit_depth),
        (png::ColorType::Rgba, png::BitDepth::Eight),
        "{} is not 8-bit RGBA",
        path.display()
    );
    pixels.truncate(info.buffer_size());
    (pixels, info.width, info.height)
}

fn write_png(path: &Path, pixels: &[u8], width: u32, height: u32) {
    std::fs::create_dir_all(path.parent().expect("a parent")).expect("golden directory");
    let file = std::fs::File::create(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    // The goldens are committed; spend the time to make them small.
    encoder.set_compression(png::Compression::Best);
    encoder
        .write_header()
        .expect("PNG header")
        .write_image_data(pixels)
        .expect("PNG pixels");
}

/// How two same-sized images differ: the number of differing pixels and the
/// box that contains them all, or `None` if they are identical.
fn difference(a: &[u8], b: &[u8], width: u32) -> Option<(usize, [u32; 4])> {
    let mut count = 0;
    let (mut left, mut top, mut right, mut bottom) = (u32::MAX, u32::MAX, 0, 0);
    let (a, b) = (a.as_chunks::<4>().0, b.as_chunks::<4>().0);
    for (i, (p, q)) in a.iter().zip(b).enumerate() {
        if p != q {
            count += 1;
            let (x, y) = (i as u32 % width, i as u32 / width);
            left = left.min(x);
            top = top.min(y);
            right = right.max(x);
            bottom = bottom.max(y);
        }
    }
    (count > 0).then_some((count, [left, top, right, bottom]))
}

// One test for all themes, not one each: the renderer is chosen through a
// process-wide environment variable, which must be set before any render and
// must not race another test doing the same.
#[cfg(target_os = "macos")]
#[test]
fn the_gallery_matches_its_golden_images() {
    std::env::set_var("ICED_TEST_BACKEND", "tiny-skia");
    let update = std::env::var_os("RIME_UPDATE_GOLDENS").is_some();
    let mut failures = Vec::new();

    for (theme, on_surface) in CASES {
        let (pixels, width, height) = render(theme, on_surface);
        let golden = golden_dir().join(format!("{}.png", stem(theme)));
        let actual = golden.with_extension("actual.png");
        let _ = std::fs::remove_file(&actual);

        if update || !golden.exists() {
            write_png(&golden, &pixels, width, height);
            eprintln!("wrote {}", golden.display());
            continue;
        }
        let (expected, expected_width, expected_height) = read_png(&golden);
        let problem = if (width, height) != (expected_width, expected_height) {
            Some(format!(
                "is {width}x{height}, the golden is {expected_width}x{expected_height}"
            ))
        } else {
            difference(&pixels, &expected, width).map(|(count, [left, top, right, bottom])| {
                let share = count as f64 * 100.0 / f64::from(width * height);
                format!("{count} pixels differ ({share:.3}%), within x {left}..={right}, y {top}..={bottom}")
            })
        };
        if let Some(problem) = problem {
            write_png(&actual, &pixels, width, height);
            failures.push(format!(
                "{theme}: {problem}\n    golden: {}\n    actual: {}",
                golden.display(),
                actual.display()
            ));
        }
    }

    assert!(
        failures.is_empty(),
        "the gallery no longer matches its golden images:\n  {}\n\nLook at the actual images. If the change is intended, accept it with\n  RIME_UPDATE_GOLDENS=1 cargo test -p rime-demo",
        failures.join("\n  ")
    );
}

#[test]
fn the_comparison_reports_where_images_differ() {
    // 4x2 image; change the pixels at (1,0) and (3,1).
    let a = vec![0u8; 4 * 2 * 4];
    let mut b = a.clone();
    b[4] = 255;
    b[(4 + 3) * 4 + 2] = 9;
    assert_eq!(difference(&a, &a, 4), None);
    assert_eq!(difference(&a, &b, 4), Some((2, [1, 0, 3, 1])));
    assert_eq!(stem("macOS Light"), "gallery-macos-light");
}
