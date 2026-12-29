//! Draws the landing page's pictures (`web/public/screenshots/`) and the frames
//! of its two recordings: small screens composed from the kit, rendered
//! headless on the GPU, so nothing opens a window or needs a screen-recording
//! permission.
//!
//! ```sh
//! scripts/site-shots.sh
//! ```
//!
//! - `screens.rs` has the screens. The dashboard is drawn once in every
//!   built-in palette, from one function that never mentions a theme, and the
//!   article once in each pair of fonts, from one that never mentions a font.
//! - `sheet.rs` has a small spreadsheet app and the script that works it.
//! - `live.rs` works `../live_chart.rs`, an app whose chart is fed by events.
//! - `recording.rs` has what the two recordings share.
//!
//! The page prints some of this source beside the pictures, reading it from
//! these files between the `[page:name]` markers, so the code it shows is the
//! code that drew them. Keep those parts short enough to read there.
//!
//! These are pictures for people, not golden images: nothing compares them.

mod live;
/// The app `live.rs` records, which also runs by itself.
#[path = "../live_chart.rs"]
#[allow(dead_code)]
mod live_chart;
mod recording;
mod screens;
mod sheet;

use std::path::Path;

use iced::font::Weight;
use iced::widget::{column, container, text_editor};
use iced::{Element, Font, Length, Point, Size};
use rime::testing::{gpu_available, simulator_on, Backend};
use rime::theme::{self, tokens, BuiltinTheme, Palette};
use rime::typography::{self, Fonts};
use rime::widgets::{title_bar, SecretHandle};

/// Nothing in the pictures is pressed; the widgets still want something to say.
#[derive(Debug, Clone)]
pub struct Msg;

const DASHBOARD: Size = Size::new(760.0, 500.0);
const PANEL: Size = Size::new(480.0, 420.0);

/// Around a screen that is content, not a whole window's furniture.
const PADDING: f32 = 20.0;

/// A pair of fonts. These come with macOS, which is where the pictures are
/// drawn; an app that ships its own loads them with iced's `.font(..)`.
// [page:fonts]
fn serif() -> Fonts {
    Fonts {
        body: Some(Font::with_name("Avenir Next")),
        heading: Some(Font {
            weight: Weight::Bold,
            ..Font::with_name("Charter")
        }),
    }
}
// [/page:fonts]

fn mono() -> Fonts {
    Fonts {
        body: Some(Font::with_name("Menlo")),
        heading: Some(Font {
            weight: Weight::Bold,
            ..Font::with_name("Futura")
        }),
    }
}

/// `content` as a whole window: the kit's title bar over the palette's
/// background.
pub fn window<'a, M: Clone + 'a>(
    title: &'a str,
    padding: f32,
    nothing: M,
    content: Element<'a, M>,
) -> Element<'a, M> {
    let bg = tokens().bg;
    container(column![
        title_bar(title)
            .on_close(nothing.clone())
            .on_minimize(nothing.clone())
            .on_zoom(nothing),
        container(content)
            .padding(padding)
            .width(Length::Fill)
            .height(Length::Fill),
    ])
    .width(Length::Fill)
    .height(Length::Fill)
    .style(move |_| container::background(bg))
    .into()
}

/// One of macOS's two palettes, which every picture but the dashboard is
/// drawn in: the page shows the one that matches its own theme.
#[derive(Clone, Copy)]
pub struct Mode {
    pub stem: &'static str,
    pub name: &'static str,
    pub palette: Palette,
}

const MODES: [Mode; 2] = [
    Mode {
        stem: "light",
        name: "macOS Light",
        palette: theme::MACOS_LIGHT,
    },
    Mode {
        stem: "dark",
        name: "macOS Dark",
        palette: theme::MACOS_DARK,
    },
];

/// Draw `view` to the PNG at `path`, with the pointer at `pointer`.
fn draw<'a, M>(
    path: &Path,
    (name, palette): (&str, Palette),
    size: Size,
    pointer: Option<Point>,
    view: Element<'a, M>,
) {
    let mut ui = simulator_on(Backend::Gpu, size, view);
    if let Some(at) = pointer {
        ui.point_at(at);
        let _ = ui.simulate([iced::Event::Mouse(iced::mouse::Event::CursorMoved {
            position: at,
        })]);
    }
    save(&mut ui, path, &palette.surface_theme(name));
    println!("{}", path.display());
}

/// Write what `ui` shows to the PNG at `path`.
pub fn save<M>(
    ui: &mut rime::testing::iced_test::Simulator<'_, M>,
    path: &Path,
    theme: &iced::Theme,
) {
    // A snapshot only offers "compare with a file, writing it if absent", and
    // names the file after its renderer.
    let written = path.with_file_name(format!(
        "{}-wgpu.png",
        path.file_stem().expect("a file name").to_string_lossy()
    ));
    let _ = std::fs::remove_file(&written);
    ui.snapshot(theme)
        .expect("the view renders")
        .matches_image(path)
        .expect("the picture is written");
    std::fs::rename(&written, path).expect("the picture is named");
}

/// The component pictures, in one mode.
fn panels(mode: Mode, shots: &Path) {
    // The palette is opened here, once, as a host's `view()` does; the
    // screens only read it.
    let _scope = theme::enter(mode.palette);
    let shoot = |stem: &str, title: &str, padding: f32, at: Option<Point>, screen: Element<Msg>| {
        let path = shots.join(format!("{stem}-{}.png", mode.stem));
        let view = window(title, padding, Msg, screen);
        draw(&path, (mode.name, mode.palette), PANEL, at, view);
    };
    let secret = SecretHandle::new();
    secret.push_str("correct horse");
    let prose = text_editor::Content::with_text(
        "Frost on the pier before sunrise.\nThe ropes are stiff, and the gulls\nare late.",
    );
    let history = screens::sweep();

    shoot("controls", "Export", PADDING, None, screens::controls());
    let export = Some(Point::new(60.0, 382.0));
    shoot("buttons", "Buttons", PADDING, export, screens::buttons());
    shoot("fields", "Details", PADDING, None, screens::fields(&secret));
    shoot("pickers", "Reminder", PADDING, None, screens::pickers());
    shoot("colors", "Colors", PADDING, None, screens::colors());

    shoot("records", "Files", PADDING, None, screens::records());
    shoot("figures", "Today", PADDING, None, screens::figures());
    let script = text_editor::Content::with_text(screens::SCRIPT);
    let diagrams = screens::diagrams(&script);
    shoot("diagrams", "Build", PADDING, None, diagrams);
    shoot("bytes", "Inspector", PADDING, None, screens::bytes());

    let signals = screens::signals(&history);
    shoot("signals", "Signals", PADDING, None, signals);
    shoot("playing", "Dusk", PADDING, None, screens::playing());
    shoot("images", "Frames", PADDING, None, screens::images());

    shoot("workspace", "Notes", 0.0, None, screens::workspace());
    shoot("preferences", "Notes", 0.0, None, screens::preferences());
    shoot("arranging", "Player", PADDING, None, screens::arranging());
    shoot("child", "Files", 0.0, None, screens::child());

    shoot("asking", "Files", 0.0, None, screens::asking());
    shoot("menu", "Files", 0.0, None, screens::menu());
    shoot("messages", "Export", PADDING, None, screens::messages());
    shoot("floating", "Files", 0.0, None, screens::floating());
    shoot("empty", "Photos", 0.0, None, screens::empty());

    // With nothing chosen, iced's default font throughout.
    let pairs = [
        ("default", Fonts::default()),
        ("serif", serif()),
        ("mono", mono()),
    ];
    for (stem, fonts) in pairs {
        // The fonts are opened the same way, beside the palette.
        let _fonts = typography::enter(fonts);
        let stem = format!("type-{stem}");
        shoot(&stem, "Journal", PADDING, None, screens::article());
    }
    shoot("palette", mode.name, PADDING, None, screens::palette());
    shoot("accents", "Accents", PADDING, None, screens::accents());
    shoot("icons", "Icons", PADDING, None, screens::icons());
    shoot("plain", "Plain iced", PADDING, None, screens::plain(&prose));
}

fn main() {
    assert!(
        gpu_available(),
        "the pictures need a GPU: charts and signals are not drawn in software"
    );
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let public = root.join("web/public");
    let shots = public.join("screenshots");
    // `stills` leaves out the recordings, which take most of the time.
    let stills_only = std::env::args().any(|arg| arg == "stills");

    for theme in BuiltinTheme::ALL {
        let (name, palette) = (theme.name(), theme.palette());
        // `macOS Light` becomes `dashboard-macos-light`; the page builds the
        // same names from its list of palettes.
        let stem = name.to_lowercase().replace(' ', "-");
        let path = shots.join(format!("dashboard-{stem}.png"));
        let _scope = theme.enter();
        let view = window("Load test", PADDING, Msg, screens::dashboard());
        draw(&path, (name, palette), DASHBOARD, None, view);
    }
    for mode in MODES {
        panels(mode, &shots);
    }

    let svg = std::fs::read(public.join("favicon.svg")).expect("the icon's SVG");
    let icon = rime::app_icon::png(&svg, 180).expect("the icon draws");
    std::fs::write(public.join("apple-touch-icon.png"), icon).expect("the icon is written");

    if !stills_only {
        let data = root.join("web/src/data");
        std::fs::create_dir_all(&data).expect("the data folder");
        sheet::record(
            &MODES,
            &root.join("target/site-sheet"),
            &data.join("sheet.json"),
        );
        live::record(
            &MODES,
            &root.join("target/site-live"),
            &data.join("live.json"),
        );
    }
}
