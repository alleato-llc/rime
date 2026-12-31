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
//! `canvas` content faithfully when run headless. The chart, the graph and the
//! transparency chequer come out empty, and the text of the first two lands
//! out of place. Those three are pinned as the renderer draws them, not as they
//! look in a window, so a change to how they are *painted* is not caught
//! here. Their layout and everything else is.

// The comparison itself runs on macOS only; elsewhere its helpers are unused.
#![cfg_attr(not(target_os = "macos"), allow(dead_code, unused_imports))]

use std::path::{Path, PathBuf};

use rime::testing::{self, Image};

use super::*;

/// Logical size of the render: the gallery's column width, and tall enough to
/// hold every section without scrolling (anything below the fold would not be
/// drawn, and so not tested).
const SIZE: iced::Size = iced::Size::new(760.0, 10200.0);

/// The themes pinned. The two macOS palettes use `surface_theme`, as a host
/// going for the native look would; Dracula is the kit's default, drawn with
/// the plain `iced_theme`, so both theme constructors are covered. The retro
/// three are one of each shape: bevels, soft frames, and hard ones.
const CASES: [(BuiltinTheme, bool); 6] = [
    (BuiltinTheme::MacOsLight, true),
    (BuiltinTheme::MacOsDark, true),
    (BuiltinTheme::Dracula, false),
    (BuiltinTheme::Windows95, true),
    (BuiltinTheme::WindowsXp, true),
    (BuiltinTheme::System7, true),
];

fn golden_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("golden")
}

/// A file-name stem for a theme: `macOS Light` becomes `gallery-macos-light`.
fn stem(theme: &str) -> String {
    format!("gallery-{}", theme.to_lowercase().replace(' ', "-"))
}

/// Render the gallery in `theme` and return the pixels (RGBA) and size.
fn render(theme: BuiltinTheme, on_surface: bool) -> Image {
    let mut gallery = Gallery::new();
    gallery.picked = Some(theme);
    gallery.on_surface = on_surface;
    // The harness seeds these from the environment; pin them so a stray
    // variable cannot change the picture.
    gallery.menu_open = false;
    gallery.submenu_expanded = false;

    let image = testing::render(gallery.view(), &gallery.theme(), SIZE);
    let (pixels, width, height) = (&image.pixels, image.width, image.height);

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
    image
}

// One test for all themes, which draws them at the same time: each on a thread
// of its own, since the palette and the chrome are the thread's. They all ask for
// the software renderer, so the process-wide variable that chooses it never
// changes under one of them.
#[cfg(target_os = "macos")]
#[test]
fn the_gallery_matches_its_golden_images() {
    let update = std::env::var_os("RIME_UPDATE_GOLDENS").is_some();
    let check = |(theme, on_surface): (BuiltinTheme, bool)| {
        let golden = golden_dir().join(format!("{}.png", stem(theme.name())));
        testing::check_golden(&golden, &render(theme, on_surface), update)
            .err()
            .map(|problem| format!("{theme}: {problem}"))
    };
    let failures: Vec<String> = std::thread::scope(|scope| {
        let drawn = CASES.map(|case| scope.spawn(move || check(case)));
        drawn
            .into_iter()
            .filter_map(|thread| thread.join().expect("the gallery renders"))
            .collect()
    });

    assert!(
        failures.is_empty(),
        "the gallery no longer matches its golden images:\n  {}\n\nLook at the actual images. If the change is intended, accept it with\n  RIME_UPDATE_GOLDENS=1 cargo test -p rime-demo",
        failures.join("\n  ")
    );
}

#[test]
fn theme_names_make_file_names() {
    assert_eq!(stem("macOS Light"), "gallery-macos-light");
}
