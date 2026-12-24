//! Draws the landing page's pictures (`web/public/screenshots/`): a few small
//! screens composed from the kit, rendered headless on the GPU, so nothing
//! opens a window or needs a screen-recording permission.
//!
//! ```sh
//! scripts/site-shots.sh
//! ```
//!
//! The dashboard is drawn once in every built-in palette, from one function
//! that never mentions a theme. The page prints that function's source beside
//! the pictures, reading it from this file between the `[page]` markers, so
//! the code it shows is the code that drew them. Keep it short enough to read
//! there.
//!
//! These are pictures for people, not golden images: nothing compares them.

use std::path::Path;

use iced::widget::{column, container, row};
use iced::{Element, Length, Size};
use rime::testing::{gpu_available, render_on, write_png, Backend};
use rime::theme::{self, tokens, Palette};
use rime::widgets::spectrogram::{spectrogram, Gradient, History};
use rime::widgets::{
    bars, button, caption, card, form_group, form_row, form_switch, header_row, level_meters,
    line_chart, meter, pill, section, segmented, select, slider, stat, stepper, table, text_field,
    title_bar, waveform, Level, LineChart, Series, TableColumn,
};

/// Nothing here is pressed; the widgets still want something to say.
#[derive(Debug, Clone)]
struct Msg;

const DASHBOARD: Size = Size::new(760.0, 500.0);
const PANEL: Size = Size::new(480.0, 420.0);

// [page]
fn dashboard<'a>() -> Element<'a, Msg> {
    let t = tokens();
    card(
        column![
            header_row("Checkout, 50 users", ""),
            row![
                pill("running", t.accent),
                pill("3 passed", t.success),
                pill("1 failed", t.danger),
            ]
            .spacing(8),
            row![
                stat("p50", "12 ms".to_string()),
                stat("p99", "84 ms".to_string()),
                stat("requests/s", "1,240".to_string()),
            ]
            .spacing(40),
            line_chart(latency(), 150.0),
            meter("Error budget", "26 of 30 used", 0.87, t.warn),
            row![
                button::primary("Run again", Msg),
                button::bordered("Export", Msg),
                button::danger("Stop", Msg),
            ]
            .spacing(8),
        ]
        .spacing(18),
    )
}
// [/page]

/// The dashboard's two made-up series, in the palette's own colours.
fn latency() -> LineChart {
    let t = tokens();
    let points = |ys: &[f64]| ys.iter().enumerate().map(|(x, y)| (x as f64, *y)).collect();
    LineChart {
        title: "latency, ms".to_string(),
        series: vec![
            Series {
                points: points(&[22.0, 31.0, 27.0, 44.0, 38.0, 61.0, 52.0, 84.0, 66.0, 71.0]),
                color: t.accent,
            },
            Series {
                points: points(&[9.0, 11.0, 10.0, 14.0, 12.0, 16.0, 13.0, 19.0, 14.0, 12.0]),
                color: t.success,
            },
        ],
        y_max: None,
        y_max_label: None,
        hover_format: None,
    }
}

/// Settings as rows, and the controls that go in them.
fn controls<'a>() -> Element<'a, Msg> {
    column![
        form_group(
            Some("Output"),
            vec![
                form_row(
                    "Name",
                    text_field("untitled", "lake-copy", |_| Msg).width(Length::Fill),
                ),
                form_row(
                    "Format",
                    select(&["PNG", "WebP", "AVIF"][..], Some("WebP"), |_| Msg)
                        .text_size(13)
                        .width(Length::Fill),
                ),
                form_switch("Replace existing file", true, Msg),
            ],
        ),
        row![segmented(
            &[("Lossless", 0), ("Lossy", 1), ("Container", 2)],
            1,
            |_| Msg,
        )],
        slider("Quality", 0.0..=1.0, 0.7, "70", |_| Msg),
        stepper("Strength", "2".to_string(), Msg, Msg),
        row![
            button::primary("Save", Msg),
            button::secondary("Preview", Msg),
            button::ghost("Cancel", Msg),
        ]
        .spacing(8),
    ]
    .spacing(18)
    .into()
}

/// A list of records under a small heading.
fn records<'a>() -> Element<'a, Msg> {
    const ROWS: [[&str; 3]; 9] = [
        ["harbor.jpg", "Photo", "4.2 MB"],
        ["dusk.png", "Photo", "6.8 MB"],
        ["notes.md", "Text", "12 KB"],
        ["budget.csv", "Sheet", "48 KB"],
        ["interview.flac", "Audio", "91 MB"],
        ["lake.webp", "Photo", "1.1 MB"],
        ["outline.md", "Text", "7 KB"],
        ["field-01.wav", "Audio", "33 MB"],
        ["plan.pdf", "Document", "640 KB"],
    ];
    column![
        section("Recent files"),
        container(
            table(
                ROWS.len(),
                vec![
                    TableColumn::fill("Name"),
                    TableColumn::fixed("Kind", 110.0),
                    TableColumn::fixed("Size", 80.0),
                ],
                |r, c| ROWS[r][c].to_string(),
            )
            .selected(Some(3))
            .on_select(|_| Msg),
        )
        .height(Length::Fill),
        meter("Storage", "138 MB of 500 MB", 0.276, tokens().accent),
    ]
    .spacing(14)
    .into()
}

/// Sound-shaped data: what the GPU-drawn components are for.
fn signals<'a>(history: &History) -> Element<'a, Msg> {
    let tau = std::f32::consts::TAU;
    let spectrum: Vec<f32> = (0..40)
        .map(|i| {
            let x = i as f32 / 40.0;
            (0.75 - 0.6 * x).max(0.0) + 0.3 * (-(x - 0.3).powi(2) * 60.0).exp()
        })
        .collect();
    let wave: Vec<(f32, f32)> = (0..140)
        .map(|i| {
            let t = i as f32 / 140.0;
            let a = 0.8 * (t * tau * 2.0).sin().abs() + 0.05;
            let centre = 0.1 * (t * tau * 9.0).sin();
            (centre - a, centre + a)
        })
        .collect();
    let loudness = Gradient::new(vec![
        [0x3f, 0xb9, 0x50],
        [0xe3, 0xb3, 0x41],
        [0xf8, 0x51, 0x49],
    ]);
    let levels = [
        Level {
            level: 0.62,
            peak: 0.8,
        },
        Level {
            level: 0.55,
            peak: 0.71,
        },
    ];
    column![
        caption("SPECTROGRAM"),
        container(spectrogram(history, &Gradient::magma())).height(90),
        caption("WAVEFORM"),
        container(waveform(&wave, tokens().accent)).height(60),
        caption("BARS"),
        container(bars(&spectrum, &Gradient::viridis())).height(50),
        caption("LEVELS"),
        container(level_meters(&levels, &loudness)).height(24),
    ]
    .spacing(9)
    .into()
}

/// A sweep rising and falling over a soft floor.
fn sweep() -> History {
    let (rows, columns) = (48, 160);
    let mut history = History::new(rows, columns);
    for c in 0..columns {
        let t = c as f32 / columns as f32;
        let peak = (0.5 + 0.4 * (t * std::f32::consts::TAU).sin()) * rows as f32;
        let column: Vec<f32> = (0..rows)
            .map(|r| {
                let d = (r as f32 - peak).abs();
                (1.0 - d / 4.0).max(0.25 - 0.15 * r as f32 / rows as f32)
            })
            .collect();
        history.push(&column);
    }
    history
}

/// `content` as a whole window: the kit's title bar over the palette's
/// background.
fn window<'a>(title: &'a str, content: Element<'a, Msg>) -> Element<'a, Msg> {
    let bg = tokens().bg;
    container(column![
        title_bar(title).on_close(Msg).on_minimize(Msg).on_zoom(Msg),
        container(content)
            .padding(20)
            .width(Length::Fill)
            .height(Length::Fill),
    ])
    .width(Length::Fill)
    .height(Length::Fill)
    .style(move |_| container::background(bg))
    .into()
}

/// Draw one screen in one palette. The palette is opened here, once, as a
/// host's `view()` does; the screens only read it.
fn shoot<'a>(
    path: &Path,
    name: &str,
    palette: Palette,
    size: Size,
    title: &'a str,
    screen: impl FnOnce() -> Element<'a, Msg>,
) {
    let _scope = theme::enter(palette);
    let view = window(title, screen());
    let image = render_on(Backend::Gpu, view, &palette.surface_theme(name), size);
    write_png(path, &image);
    println!("{}", path.display());
}

fn main() {
    assert!(
        gpu_available(),
        "the pictures need a GPU: charts and signals are not drawn in software"
    );
    let public = Path::new(env!("CARGO_MANIFEST_DIR")).join("../web/public");
    let shots = public.join("screenshots");
    let history = sweep();

    for (name, palette, _) in theme::builtin_themes() {
        // `macOS Light` becomes `dashboard-macos-light`; the page builds the
        // same names from its list of palettes.
        let stem = name.to_lowercase().replace(' ', "-");
        let path = shots.join(format!("dashboard-{stem}.png"));
        shoot(&path, name, *palette, DASHBOARD, "Load test", dashboard);
    }
    for (mode, name, palette) in [
        ("light", "macOS Light", theme::MACOS_LIGHT),
        ("dark", "macOS Dark", theme::MACOS_DARK),
    ] {
        let path = |screen: &str| shots.join(format!("{screen}-{mode}.png"));
        shoot(
            &path("controls"),
            name,
            palette,
            PANEL,
            "Controls",
            controls,
        );
        shoot(&path("records"), name, palette, PANEL, "Records", records);
        shoot(&path("signals"), name, palette, PANEL, "Signals", || {
            signals(&history)
        });
    }

    let svg = std::fs::read(public.join("favicon.svg")).expect("the icon's SVG");
    let icon = rime::app_icon::png(&svg, 180).expect("the icon draws");
    std::fs::write(public.join("apple-touch-icon.png"), icon).expect("the icon is written");
}
