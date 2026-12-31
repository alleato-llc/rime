//! The small screens the landing page shows, one function each. Together they
//! put every component in the kit on the page.

use iced::widget::{column, container, row, stack, text_editor, themer, Space};
use iced::{Alignment, Color, Element, Length, Point, Rectangle, Size};
use rime::icons::{glyph, icon};
use rime::theme::{self, color_hex, mix, tokens, Accent, PALETTE_KEYS};
use rime::typography::{heading, text};
use rime::widgets::code_editor::{Ink, Mark};
use rime::widgets::graph::{Card, Edge};
use rime::widgets::menu::BAR_HEIGHT;
use rime::widgets::spectrogram::{spectrogram, Gradient, History};
use rime::widgets::{
    autocomplete_field, banner, bars, bit_grid, board, button, calendar, caption, card, checkbox,
    checkerboard, child_window, code_editor, color_field, context_menu, date_field, dialog,
    disclosure, empty_state, filmstrip, form_group, form_row, form_switch, graph, header_row,
    hex_view, image_view, labeled, level_meters, line_chart, menu_bar, meter, notice, path_field,
    pill, player, popover, rename_bar, scroll, section, secure_input, segmented, select, settings,
    shortcut_row, slider, sparkline, split, stat, status_bar, stepper, table, tabs, text_field,
    toggle, tooltip, trimmed, waveform, Axis, BitBand, FilmstripItem, FilmstripState, Fixed, Level,
    LineChart, Menu, MenuItem, Placement, Readout, Rgba, Scaling, SecretHandle, Series, Sparkline,
    Suggestion, Tab, TabBarStyle, TableColumn, Texture, Tone, TooltipPosition, TransportControls,
    Ymd,
};

use crate::Msg;

// [page:dashboard]
pub fn dashboard<'a>() -> Element<'a, Msg> {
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
            line_chart(latency(), 140.0),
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
// [/page:dashboard]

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
pub fn controls<'a>() -> Element<'a, Msg> {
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
pub fn records<'a>() -> Element<'a, Msg> {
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
pub fn signals<'a>(history: &History) -> Element<'a, Msg> {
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

/// What builds what, and the script that says so, with the part the chosen
/// step comes from marked.
pub fn diagrams<'a>(script: &'a text_editor::Content) -> Element<'a, Msg> {
    let palette = tokens();
    let step = |id, x: f32, y: f32, title: &str, subtitle: &str, time: &str, level: f32| {
        let tint = mix(palette.success, palette.warn, level * 1.6);
        Card {
            id,
            bounds: Rectangle::new(Point::new(x, y), Size::new(140.0, 86.0)),
            title: title.into(),
            subtitle: subtitle.into(),
            readouts: vec![(time.into(), tint)],
            badge: None,
            tint,
            outline: None,
            level,
            faded: false,
        }
    };
    let mut cards = vec![
        step(0, 80.0, 6.0, "Package", "app.dmg", "2.1 s", 0.05),
        step(1, 6.0, 134.0, "Compile", "src/**", "41 s", 0.72),
        step(2, 154.0, 134.0, "Draw icons", "icon.svg", "9.4 s", 0.18),
    ];
    cards[1].badge = Some(("cached".into(), palette.success));
    let flow = |from: usize, to: usize, width: f32, label: &str| Edge {
        from: Point::new(cards[from].bounds.center_x(), cards[from].bounds.y),
        to: Point::new(cards[to].bounds.center_x(), cards[to].bounds.y + 86.0),
        width,
        color: cards[from].tint,
        dashed: false,
        label: Some(label.into()),
        faded: false,
    };
    let edges = vec![flow(1, 0, 5.0, "38 MB"), flow(2, 0, 1.5, "120 kB")];
    let diagram = graph(cards, edges, Size::new(440.0, 226.0))
        .selected(Some(1))
        .on_view(|_| Msg)
        .on_select(|_| Msg);

    let source = script.text();
    let ink = |word: &'static str, color| {
        source.match_indices(word).map(move |(at, word)| Ink {
            range: at..at + word.len(),
            color,
            bold: color == palette.accent,
        })
    };
    let mut inks: Vec<Ink> = ink("step", palette.accent)
        .chain(ink("needs", palette.accent))
        .chain(ink("\"src/**\"", palette.warn))
        .chain(ink("\"icon.svg\"", palette.warn))
        .collect();
    inks.sort_by_key(|ink| ink.range.start);
    let compile = source.find("compile \"").map_or(0..0, |at| at..at + 16);
    let marks = vec![Mark {
        range: compile,
        color: mix(palette.surface, palette.accent, 0.3),
    }];
    column![
        container(diagram).height(226),
        container(
            code_editor(script)
                .inks(inks)
                .marks(marks)
                .on_action(|_| Msg)
        )
        .height(104)
        .style(move |_| container::Style {
            background: Some(palette.surface.into()),
            border: iced::border::rounded(8).color(palette.hairline).width(1),
            ..Default::default()
        }),
    ]
    .spacing(12)
    .into()
}

/// The script behind [`diagrams`].
pub const SCRIPT: &str =
    "step compile \"src/**\"\nstep icons   \"icon.svg\"\nstep package\n    needs compile, icons\n";

/// A sweep rising and falling over a soft floor.
pub fn sweep() -> History {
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

/// Every button style, the icon buttons, and a segmented control. The pointer
/// rests on `Export`, so its tooltip shows.
pub fn buttons<'a>() -> Element<'a, Msg> {
    let icons = [
        glyph::UNDO,
        glyph::REDO,
        glyph::CUT,
        glyph::COPY,
        glyph::PASTE,
        glyph::SETTINGS,
    ];
    column![
        section("Styles"),
        row![
            button::primary("Primary", Msg),
            button::secondary("Secondary", Msg),
            button::bordered("Bordered", Msg),
        ]
        .spacing(8),
        row![
            button::danger("Danger", Msg),
            button::ghost("Ghost", Msg),
            button::ghost_compact("Compact", Msg),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        section("Icons"),
        row(icons.map(|g| button::icon(g, Msg).into())).spacing(6),
        section("One of a few"),
        row![segmented(
            &[("Day", 0), ("Week", 1), ("Month", 2), ("Year", 3)],
            1,
            |_| Msg,
        )],
        section("With a tooltip"),
        row![tooltip(
            button::bordered("Export", Msg),
            "Writes a CSV beside the original",
            TooltipPosition::Right,
        )],
    ]
    .spacing(14)
    .into()
}

/// The fields that take text, one with its suggestions open.
pub fn fields<'a>(secret: &SecretHandle) -> Element<'a, Msg> {
    column![
        labeled("Title", text_field("untitled", "Harbor at dusk", |_| Msg)),
        labeled(
            "Cover",
            path_field(
                "photo.png",
                "~/Pictures/harbor.jpg",
                |_| Msg,
                "Browse\u{2026}",
                Msg,
            ),
        ),
        labeled("Password", secure_input("password", secret, Msg, Msg)),
        labeled(
            "Formula",
            autocomplete_field(
                "formula",
                "s",
                vec![
                    Suggestion::with_hint("sum", "sum(range)"),
                    Suggestion::with_hint("sqrt", "sqrt(x)"),
                    Suggestion::with_hint("stdev", "stdev(range)"),
                ],
                Some(0),
                |_| Msg,
                |_| Msg,
            ),
        ),
    ]
    .spacing(12)
    .into()
}

/// A date with its calendar open, and a color.
pub fn pickers<'a>() -> Element<'a, Msg> {
    column![
        labeled(
            "Due",
            date_field(
                "YYYY-MM-DD",
                "2026-03-18",
                |_| Msg,
                Msg,
                Some(calendar(
                    (2026, 3),
                    Ymd::new(2026, 3, 18),
                    Ymd::new(2026, 3, 11),
                    |_, _| Msg,
                    |_| Msg,
                )),
            ),
        ),
        checkbox("Remind me the day before", true, Msg),
    ]
    .spacing(16)
    .into()
}

/// Colors, each mixed by its channels.
pub fn colors<'a>() -> Element<'a, Msg> {
    let field = |label, [r, g, b]: [u8; 3]| color_field(label, Color::from_rgb8(r, g, b), |_| Msg);
    column![
        section("Highlights"),
        field("Comment", [0x8e, 0x8e, 0x93]),
        field("Keyword", [0x78, 0x51, 0xa9]),
        field("Text", [0x30, 0xb0, 0xc7]),
        field("Number", [0xff, 0x95, 0x00]),
        field("Error", [0xff, 0x3b, 0x30]),
        toggle("Follow the system's accent", true, Msg),
        row![
            button::bordered("Reset", Msg),
            button::primary("Apply", Msg)
        ]
        .spacing(8),
    ]
    .spacing(18)
    .into()
}

/// Numbers to read at a glance.
pub fn figures<'a>() -> Element<'a, Msg> {
    let t = tokens();
    let spark = |label: &'static str, values: [f64; 12], color: Color| {
        row![
            text(label).size(13).color(t.muted).width(70),
            sparkline(Sparkline::single(values.to_vec(), 10.0, color), 350.0, 28.0),
        ]
        .align_y(Alignment::Center)
    };
    column![
        row![
            stat("visits", "18,204".to_string()),
            stat("signups", "312".to_string()),
            stat("refunds", "4".to_string()),
        ]
        .spacing(36),
        line_chart(latency(), 120.0),
        spark(
            "cpu",
            [2.0, 3.0, 3.0, 5.0, 4.0, 6.0, 8.0, 7.0, 5.0, 6.0, 4.0, 5.0],
            t.accent
        ),
        spark(
            "memory",
            [4.0, 4.0, 5.0, 5.0, 5.0, 6.0, 6.0, 6.0, 7.0, 7.0, 8.0, 8.0],
            t.warn
        ),
        row![
            pill("healthy", t.success),
            pill("2 queued", t.muted),
            pill("1 failing", t.danger),
        ]
        .spacing(8),
        meter("Disk", "412 of 500 GB", 0.824, t.warn),
    ]
    .spacing(14)
    .into()
}

/// Bytes and bits, for the apps that look inside files.
pub fn bytes<'a>() -> Element<'a, Msg> {
    // Four bits each of red, green and blue.
    let color: u16 = 0b1011_0110_1001;
    column![
        section("A file's first bytes"),
        hex_view(
            b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\x05\xf0\0\0\x03\xe8\x08\x06\0\0\0rime kit",
            48,
        ),
        meter("Read", "37 of 1,204 bytes", 0.031, tokens().accent),
        section("A 12-bit color, by field"),
        bit_grid(
            (0..12).map(|i| (color >> i) & 1 == 1).collect(),
            vec![
                BitBand::new("R", 8, 4),
                BitBand::new("G", 4, 4),
                BitBand::new("B", 0, 4),
            ],
            |_| Msg,
        ),
    ]
    .spacing(14)
    .into()
}

/// A made-up scene, `w` by `h`: a sun at `sun` (0 to 1, left to right) over
/// two ridges.
fn scene(w: u32, h: u32, sun: f32) -> Texture {
    let mut px = Vec::with_capacity((w * h * 4) as usize);
    let (sx, sy) = (sun, 0.62 - 0.42 * (sun * std::f32::consts::PI).sin());
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (x as f32 / w as f32, y as f32 / h as f32);
            let d = (((u - sx) * w as f32 / h as f32).powi(2) + (v - sy).powi(2)).sqrt();
            let glow = (1.0 - d / 0.7).max(0.0).powi(2);
            let far = 0.66 + 0.05 * (u * 9.0).sin() + 0.03 * (u * 23.0 + 1.0).sin();
            let near = 0.8 + 0.06 * (u * 6.0 + 2.0).sin();
            let c = if v > near {
                [22.0, 44.0, 58.0]
            } else if v > far {
                [52.0, 84.0, 104.0]
            } else if d < 0.075 {
                [255.0, 238.0, 196.0]
            } else {
                [
                    96.0 + 130.0 * v + 90.0 * glow,
                    132.0 + 40.0 * v + 60.0 * glow,
                    176.0 - 40.0 * v,
                ]
            };
            px.extend(c.map(|c: f32| c.clamp(0.0, 255.0) as u8));
            px.push(255);
        }
    }
    Texture::new(Rgba::new(w, h, &px).expect("sized"))
}

/// A soft-edged disc, `n` pixels square, for the transparency chequer.
fn disc(n: u32) -> Texture {
    let half = n as f32 / 2.0;
    let mut px = Vec::with_capacity((n * n * 4) as usize);
    for y in 0..n {
        for x in 0..n {
            let (dx, dy) = (x as f32 + 0.5 - half, y as f32 + 0.5 - half);
            let d = (dx * dx + dy * dy).sqrt() / half;
            px.extend([
                56 + (140.0 * y as f32 / n as f32) as u8,
                150,
                232,
                ((0.95 - d) * 3.0 * 255.0).clamp(0.0, 255.0) as u8,
            ]);
        }
    }
    Texture::new(Rgba::new(n, n, &px).expect("sized"))
}

/// Something playing, with its transport.
pub fn playing<'a>() -> Element<'a, Msg> {
    player(
        image_view(&scene(640, 400, 0.42), Scaling::Smooth),
        true,
        0.42,
        Readout::new("18 / 43", "0:42", "1:40").detail("24 fps"),
        TransportControls::new(Msg, Msg, Msg)
            .seekable(|_| Msg)
            .volume(0.6, |_| Msg),
    )
}

/// Frames to pick from, and one buffer scaled two ways.
pub fn images<'a>() -> Element<'a, Msg> {
    let frames: Vec<Texture> = (0..5)
        .map(|i| scene(160, 100, 0.12 + 0.19 * i as f32))
        .collect();
    let items: Vec<FilmstripItem<'_>> = frames
        .iter()
        .zip(["1", "2", "3", "4", "5"])
        .map(|(frame, n)| FilmstripItem::new(frame, n))
        .collect();
    let small = disc(18);
    let on_chequer = |scaling| {
        container(checkerboard::behind(image_view(&small, scaling)))
            .width(Length::Fill)
            .height(130)
    };
    column![
        section("Frames"),
        filmstrip(
            &items,
            |i| FilmstripState {
                selected: i == 1 || i == 2,
                current: i == 2,
            },
            |_| Msg,
        ),
        section("The same 18 pixels, smooth and pixelated"),
        row![on_chequer(Scaling::Smooth), on_chequer(Scaling::Pixelated)].spacing(12),
    ]
    .spacing(12)
    .into()
}

/// A whole window's furniture: menus, tabs, a sidebar and a status bar.
pub fn workspace<'a>() -> Element<'a, Msg> {
    let t = tokens();
    let file = |name: &'static str| text(name).size(13).color(t.ink);
    let sidebar = container(
        column![
            Element::from(
                disclosure(
                    "Drafts",
                    true,
                    Msg,
                    column![file("harbor.md"), file("winter.md")].spacing(6),
                )
                .trailing(text("2").size(12).color(t.muted)),
            ),
            Element::from(
                disclosure("Published", false, Msg, Space::new())
                    .trailing(text("14").size(12).color(t.muted)),
            ),
            trimmed("A title too long for a narrow pane", 13.0, t.muted),
        ]
        .spacing(12),
    )
    .padding(12);
    let sidebar = scroll(sidebar).height(Length::Fill);
    let page =
        container(
            column![
            heading("Harbor").size(20).color(t.ink),
            text("The boats come in with the light behind them, and the ropes are stiff with rime.")
                .size(14)
                .color(t.ink),
        ]
            .spacing(10),
        )
        .padding(16);
    let menus = vec![
        Menu::new(
            "File",
            vec![
                MenuItem::shortcut("New", "\u{2318}N", Msg),
                MenuItem::shortcut("Save", "\u{2318}S", Msg),
            ],
        ),
        Menu::new("Edit", vec![MenuItem::action("Undo", Msg)]),
        Menu::new("View", vec![MenuItem::action("Zoom in", Msg)]),
    ];
    column![
        // It opens its menus over what is under it, so it takes all the room
        // it is given; closed, it needs only the bar.
        container(menu_bar(menus, None, |_| Msg)).height(BAR_HEIGHT),
        tabs(
            vec![
                Tab::new("harbor.md").dirty(true),
                Tab::new("winter.md"),
                Tab::new("notes.md"),
            ],
            0,
            None,
            |_| Msg,
            |_| Msg,
            |_| Msg,
            |_| Msg,
            Msg,
            TabBarStyle {
                highlight_active: true,
                text_size: 13.0,
                filled: true,
            },
        ),
        container(Element::from(
            split(sidebar, page, Axis::Horizontal)
                .size(Fixed::First, 170.0)
                .on_drag(|_| Msg),
        ))
        .height(Length::Fill),
        rename_bar("Rename tab", "name", "harbor.md", |_| Msg, Msg),
        status_bar("2 drafts", "Ln 3, Col 18"),
    ]
    .into()
}

/// A settings panel over an app, on its shortcuts.
pub fn preferences<'a>() -> Element<'a, Msg> {
    settings(
        backdrop(),
        &["General", "Appearance", "Shortcuts"],
        2,
        |_| Msg,
        column![
            section("Files"),
            shortcut_row("\u{2318}N", "New"),
            shortcut_row("\u{2318}S", "Save"),
            section("Tabs"),
            shortcut_row("\u{2318}T", "Open"),
            shortcut_row("\u{2318}W", "Close"),
        ]
        .spacing(10),
        None,
        Msg,
    )
}

/// Panels on a board, being rearranged.
pub fn arranging<'a>() -> Element<'a, Msg> {
    let t = tokens();
    let panel = |name: &'static str| -> Element<'a, Msg> {
        container(text(name).size(13).color(t.ink))
            .padding(12)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(t.surface.into()),
                border: iced::border::rounded(8),
                ..container::Style::default()
            })
            .into()
    };
    let at = |row, col, rows, cols| Placement {
        row,
        col,
        rows,
        cols,
    };
    column![
        row![
            section("Layout"),
            Space::new().width(Length::Fill),
            button::ghost("Reset", Msg),
            button::primary("Done", Msg),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        container(
            board(
                vec![1.0, 1.0, 1.0],
                vec![1.0, 1.0, 1.0],
                [
                    (at(0, 0, 2, 1), panel("Library")),
                    (at(0, 1, 2, 2), panel("Now playing")),
                    (at(2, 0, 1, 2), panel("Queue")),
                    (at(2, 2, 1, 1), panel("Levels")),
                ],
            )
            .editing(true),
        )
        .height(Length::Fill),
    ]
    .spacing(12)
    .into()
}

/// A window of the app over it.
pub fn child<'a>() -> Element<'a, Msg> {
    child_window(
        backdrop(),
        "Export",
        form_group(
            None,
            vec![
                form_row(
                    "Format",
                    select(&["PNG", "WebP"][..], Some("WebP"), |_| Msg)
                        .text_size(13)
                        .width(Length::Fill),
                ),
                form_switch("Keep metadata", false, Msg),
                form_switch("Open when done", true, Msg),
            ],
        ),
        Msg,
    )
    .toolbar(segmented(&[("Image", 0), ("Contact sheet", 1)], 0, |_| Msg))
    .width(420.0)
    .into()
}

/// What an overlay is drawn over: a list, going about its business.
fn backdrop<'a>() -> Element<'a, Msg> {
    container(records()).padding(20).into()
}

/// A question before something that cannot be undone.
pub fn asking<'a>() -> Element<'a, Msg> {
    dialog(
        backdrop(),
        "Delete lake.webp?",
        "It is removed from the disk, not moved to the trash.",
        vec![
            button::ghost("Cancel", Msg).into(),
            button::danger("Delete", Msg).into(),
        ],
        Msg,
    )
}

/// A right-click menu with its submenu out.
pub fn menu<'a>() -> Element<'a, Msg> {
    context_menu(
        backdrop(),
        &[
            MenuItem::shortcut("Open", "\u{2318}O", Msg),
            MenuItem::shortcut("Copy", "\u{2318}C", Msg),
            MenuItem::disabled("Paste"),
            MenuItem::separator(),
            MenuItem::submenu(
                "Convert to",
                vec![
                    MenuItem::action("PNG", Msg),
                    MenuItem::action("WebP", Msg),
                    MenuItem::action("AVIF", Msg),
                ],
                true,
                Msg,
            ),
            MenuItem::action("Delete", Msg),
        ],
        Point::new(70.0, 110.0),
        Msg,
    )
}

/// Telling the person something, in each tone.
pub fn messages<'a>() -> Element<'a, Msg> {
    column![
        banner("Settings saved.", Msg),
        notice(
            Tone::Info,
            &["Saved 3 changes to lake.jpg.", "The original is beside it."],
            Msg
        ),
        notice(Tone::Success, &["Exported 12 images."], Msg),
        notice(
            Tone::Warning,
            &["Unchanged: already as small as it gets."],
            Msg
        ),
        notice(Tone::Error, &["Not saved: the disk is full."], Msg),
    ]
    .spacing(12)
    .into()
}

/// A window with nothing in it yet.
pub fn empty<'a>() -> Element<'a, Msg> {
    empty_state("No photos yet")
        .blurb("Open a folder to see what is in it.")
        .action(button::primary("Open\u{2026}", Msg))
        .hint("Or drop files on the window.")
        .into()
}

/// A card floating over the screen, above the status bar it came from.
pub fn floating<'a>() -> Element<'a, Msg> {
    let t = tokens();
    let details = container(popover(
        card(
            column![
                caption("SYNC"),
                row![
                    stat("sent", "138 MB".to_string()),
                    stat("left", "12 MB".to_string()),
                ]
                .spacing(28),
                meter("Upload", "92%", 0.92, t.accent),
            ]
            .spacing(12),
        ),
        Msg,
        |_| Msg,
    ))
    .width(270);
    column![
        stack![
            backdrop(),
            container(details)
                .align_right(Length::Fill)
                .align_bottom(Length::Fill)
                .padding(12),
        ]
        .height(Length::Fill),
        status_bar("9 files", "Syncing\u{2026}"),
    ]
    .into()
}

/// The same page in whatever fonts are open.
pub fn article<'a>() -> Element<'a, Msg> {
    let t = tokens();
    column![
        header_row("Field notes", "3 entries"),
        text("Frost on the pier before sunrise. The ropes are stiff, and the gulls are late.")
            .size(16)
            .color(t.ink),
        row![
            stat("lowest", "\u{2212}4 \u{b0}C".to_string()),
            stat("wind", "12 kn".to_string()),
            stat("sunrise", "07:42".to_string()),
        ]
        .spacing(40),
        section("Tomorrow"),
        text_field("a note", "Bring the long lens", |_| Msg),
        row![
            button::primary("Save entry", Msg),
            button::bordered("Share", Msg),
        ]
        .spacing(8),
    ]
    .spacing(18)
    .into()
}

/// The nine colors by name and use, and the shades made from them.
pub fn palette<'a>() -> Element<'a, Msg> {
    let t = tokens();
    let swatch = move |color: Color, w: f32, h: f32| {
        container(Space::new())
            .width(w)
            .height(h)
            .style(move |_| container::Style {
                background: Some(color.into()),
                border: iced::Border {
                    color: t.hairline,
                    width: 1.0,
                    radius: 6.0.into(),
                },
                ..container::Style::default()
            })
    };
    let named = PALETTE_KEYS.iter().map(|key| {
        let color = t.color(key).expect("every key names a color");
        row![
            swatch(color, 34.0, 22.0),
            text(*key).size(13).color(t.ink).width(80),
            text(color_hex(color)).size(12).color(t.muted),
        ]
        .spacing(10)
        .align_y(Alignment::Center)
        .into()
    });
    let made = |label: &'static str, color: Color| {
        column![
            swatch(color, 84.0, 34.0),
            text(label).size(12).color(t.muted)
        ]
        .spacing(4)
    };
    row![
        column![section("Nine colors"), column(named).spacing(9)].spacing(14),
        column![
            section("Made from them"),
            made("raised", t.raised()),
            made("fill, light", t.fill(1.0)),
            made("fill, heavy", t.fill(2.0)),
            made("mix", theme::mix(t.accent, t.bg, 0.6)),
        ]
        .spacing(10),
    ]
    .spacing(44)
    .into()
}

/// One row of controls in each accent.
pub fn accents<'a>() -> Element<'a, Msg> {
    let base = tokens();
    column(Accent::ALL.map(|accent| {
        // A nested scope: only this row sees the accent. The button follows
        // iced's theme, so that is made from the same palette.
        let mut palette = base;
        palette.accent = accent.color();
        let _scope = theme::enter(palette);
        let line = row![
            button::primary("Save", Msg),
            pill("new", palette.accent),
            container(meter(accent.name(), "60%", 0.6, palette.accent)).width(180),
            toggle("", true, Msg),
        ]
        .spacing(16)
        .align_y(Alignment::Center);
        themer(Some(palette.surface_theme(accent.name())), line).into()
    }))
    .spacing(7)
    .into()
}

/// Every icon in the embedded font, by name.
pub fn icons<'a>() -> Element<'a, Msg> {
    let t = tokens();
    let all = [
        (glyph::CLOSE, "close"),
        (glyph::MENU, "menu"),
        (glyph::SETTINGS, "settings"),
        (glyph::GRID, "grid"),
        (glyph::LOG, "log"),
        (glyph::REFERENCE, "reference"),
        (glyph::BITS, "bits"),
        (glyph::NAMES, "names"),
        (glyph::UNDO, "undo"),
        (glyph::REDO, "redo"),
        (glyph::CUT, "cut"),
        (glyph::COPY, "copy"),
        (glyph::PASTE, "paste"),
        (glyph::FUNCTION, "function"),
        (glyph::VARIABLE, "variable"),
        (glyph::CHEVRON_LEFT, "left"),
        (glyph::CHEVRON_RIGHT, "right"),
        (glyph::CHEVRON_UP, "up"),
        (glyph::CHEVRON_DOWN, "down"),
        (glyph::CHEVRONS_UP_DOWN, "up-down"),
    ];
    column(all.chunks(5).map(|line| {
        row(line.iter().map(|(g, name)| {
            column![
                icon(*g).size(24).color(t.ink),
                text(*name).size(12).color(t.muted),
            ]
            .spacing(8)
            .align_x(Alignment::Center)
            .width(Length::Fill)
            .into()
        }))
        .into()
    }))
    .spacing(26)
    .into()
}

/// iced's own widgets, dressed by the kit's style functions.
pub fn plain<'a>(content: &'a text_editor::Content) -> Element<'a, Msg> {
    column![
        section("iced's text editor"),
        text_editor(content)
            .height(130)
            .padding(12)
            .style(theme::editor_style),
        section("iced's pick list and button"),
        row![
            iced::widget::pick_list(&["Weekly", "Monthly"][..], Some("Weekly"), |_| Msg)
                .text_size(13)
                .style(theme::pick_style),
            iced::widget::button(iced::widget::text("Apply").size(13))
                .on_press(Msg)
                .padding([7, 16])
                .style(theme::rounded(iced::widget::button::primary)),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
        section("iced's text input"),
        iced::widget::text_input("search", "frost")
            .on_input(|_| Msg)
            .padding(10)
            .size(14)
            .style(theme::input_style),
    ]
    .spacing(14)
    .into()
}
