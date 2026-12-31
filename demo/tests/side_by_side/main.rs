//! The code the landing page shows for each component: written with the kit in
//! `kit.rs`, and in plain iced in `plain.rs`. The page reads both files
//! between their `[page:name]` markers, so what it prints compiles; and the
//! test here draws each pair and insists on the same pixels, so the plain
//! half is what the kit saves you, not a straw man.
//!
//! The comparison is in one palette, `macOS Light`, at rest and with the
//! pointer over the middle. The kit's half follows any palette; the plain half
//! has only the shades it names.
//!
//! A component that is a widget of its own, or many lines put together, has
//! only the kit's half; the page gives the size of the kit's source instead.

mod kit;
mod plain;

use iced::widget::{column, container};
use iced::{Element, Length, Point, Size};
use rime::testing::{self, simulator};
use rime::theme::{self, tokens};
use rime::widgets::spectrogram::History;
use rime::widgets::{Rgba, SecretHandle, Texture, Ymd};

/// The app both halves are written for.
pub struct App {
    name: String,
    path: String,
    format: Option<&'static str>,
    mode: Mode,
    quality: f32,
    strength: i32,
    replace: bool,
    open: bool,
    due: String,
    month: (i32, u32),
    today: Option<Ymd>,
    highlight: iced::Color,
    secret: SecretHandle,
    query: String,
    files: Vec<[String; 3]>,
    selected: Option<usize>,
    bits: u16,
    bytes: Vec<u8>,
    latency: Vec<f64>,
    history: History,
    wave: Vec<(f32, f32)>,
    spectrum: Vec<f32>,
    playing: bool,
    progress: f32,
    volume: f32,
    photo: Texture,
    frames: Vec<Texture>,
    tab: usize,
    menu: Option<usize>,
    sidebar: f32,
    look: rime::widgets::graph::View,
    script: iced::widget::text_editor::Content,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    Lossless,
    Lossy,
}

/// What the components report. Nothing here is acted on.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum Message {
    Name(String),
    Path(String),
    Browse,
    Format(&'static str),
    Mode(Mode),
    Quality(f32),
    Strength(i32),
    Replace,
    Toggle,
    Due(String),
    Calendar,
    Month(i32, u32),
    Pick(Ymd),
    Highlight(iced::Color),
    SecretEdited,
    Submit,
    Query(String),
    Accept(usize),
    Select(usize),
    Step(Option<usize>),
    Look(rime::widgets::graph::View),
    Write(iced::widget::text_editor::Action),
    Flip(usize),
    Play,
    Back,
    Forward,
    Seek(f32),
    Volume(f32),
    Tab(usize),
    CloseTab(usize),
    HoverTab(Option<usize>),
    TabMenu(usize),
    Menu(Option<usize>),
    Section(usize),
    Sidebar(f32),
    Edit(rime::widgets::BoardEdit),
    Drag,
    Resize(rime::widgets::ResizeEdge),
    Save,
    Export,
    Delete,
    Undo,
    Close,
    Minimize,
    Zoom,
    Noop,
}

impl App {
    fn new() -> Self {
        let photo =
            || Texture::new(Rgba::new(2, 1, &[200, 80, 40, 255, 40, 80, 200, 255]).unwrap());
        let mut history = History::new(8, 16);
        history.push(&[0.5; 8]);
        Self {
            name: "lake-copy".into(),
            path: "~/Pictures/lake.jpg".into(),
            format: Some("WebP"),
            mode: Mode::Lossy,
            quality: 0.7,
            strength: 2,
            replace: true,
            open: true,
            due: "2026-03-18".into(),
            month: (2026, 3),
            today: Ymd::new(2026, 3, 11),
            highlight: iced::Color::from_rgb8(0x30, 0xb0, 0xc7),
            secret: SecretHandle::new(),
            query: "s".into(),
            files: vec![["lake.webp", "Photo", "1.1 MB"].map(String::from)],
            selected: Some(0),
            bits: 0b1011_0110,
            bytes: b"\x89PNG\r\n\x1a\n".to_vec(),
            latency: vec![22.0, 31.0, 27.0, 44.0],
            history,
            wave: vec![(-0.5, 0.5); 20],
            spectrum: vec![0.5; 20],
            playing: true,
            progress: 0.42,
            volume: 0.6,
            photo: photo(),
            frames: vec![photo(), photo()],
            tab: 0,
            menu: None,
            sidebar: 120.0,
            look: Default::default(),
            script: iced::widget::text_editor::Content::with_text("step compile"),
        }
    }
}

type Draw = for<'a> fn(&'a App) -> Element<'a, Message>;

/// `(name, kit, plain)` for each component written both ways.
macro_rules! pairs {
    ($($name:ident),* $(,)?) => {
        [$((stringify!($name), kit::$name as Draw, plain::$name as Draw)),*]
    };
}

/// The components with only the kit's half.
macro_rules! alone {
    ($($name:ident),* $(,)?) => { [$((stringify!($name), kit::$name as Draw)),*] };
}

const SIZE: Size = Size::new(420.0, 260.0);

/// `view` on the palette's background, at rest or with the pointer over it.
fn shot(app: &App, draw: Draw, pointer: Option<Point>) -> testing::Image {
    let palette = tokens();
    let view = container(column![draw(app)])
        .padding(20)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::background(palette.bg));
    let mut ui = simulator(SIZE, view);
    if let Some(at) = pointer {
        ui.point_at(at);
        let moved = iced::mouse::Event::CursorMoved { position: at };
        let _ = ui.simulate([iced::Event::Mouse(moved)]);
    }
    let file = std::env::temp_dir().join(format!("rime-side-by-side-{}", std::process::id()));
    let written = file.with_file_name(format!(
        "{}-tiny-skia.png",
        file.file_name().unwrap().to_string_lossy()
    ));
    let _ = std::fs::remove_file(&written);
    ui.snapshot(&palette.surface_theme("macOS Light"))
        .expect("it renders")
        .matches_image(&file)
        .expect("it is written");
    let image = testing::read_png(&written);
    let _ = std::fs::remove_file(&written);
    image
}

#[test]
fn both_halves_draw_the_same_picture() {
    let _palette = theme::enter(theme::MACOS_LIGHT);
    let app = App::new();
    let blank = shot(&app, |_| column![].into(), None);
    let mut wrong = Vec::new();
    for (name, kit, plain) in pairs![
        show_primary,
        show_secondary,
        show_bordered,
        show_danger,
        show_ghost,
        show_ghost_compact,
        show_icon,
        show_tooltip,
        show_labeled,
        show_text_field,
        show_path_field,
        show_select,
        show_segmented,
        show_slider,
        show_stepper,
        show_checkbox,
        show_toggle,
        show_form_row,
        show_form_switch,
        show_form_group,
        show_section,
        show_caption,
        show_header_row,
        show_stat,
        show_meter,
        show_pill,
        show_card,
        show_shortcut_row,
        show_status_bar,
        show_banner,
        show_notice,
        show_empty_state,
        show_dialog,
        show_modal,
        show_rename_bar,
        show_disclosure,
        show_image_view,
    ] {
        // Over the first thing drawn, and over the middle of the box.
        for pointer in [
            None,
            Some(Point::new(40.0, 34.0)),
            Some(Point::new(210.0, 130.0)),
        ] {
            let (a, b) = (shot(&app, kit, pointer), shot(&app, plain, pointer));
            if a == blank {
                wrong.push(format!("{name}: draws nothing"));
            }
            if let Some((pixels, area)) = testing::difference(&a.pixels, &b.pixels, a.width) {
                wrong.push(format!(
                    "{name}, pointer {pointer:?}: {pixels} pixels in {area:?}"
                ));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "the halves differ:\n  {}",
        wrong.join("\n  ")
    );
}

/// Without a plain half there is nothing to compare; that they build and lay
/// out is worth knowing before the page prints them.
#[test]
fn the_rest_of_the_code_runs() {
    let _palette = theme::enter(theme::MACOS_LIGHT);
    let app = App::new();
    for (_, draw) in alone![
        show_secure_input,
        show_autocomplete_field,
        show_suggestion_list,
        show_date_field,
        show_calendar,
        show_color_field,
        show_table,
        show_line_chart,
        show_sparkline,
        show_hex_view,
        show_bit_grid,
        show_spectrogram,
        show_graph,
        show_code_editor,
        show_waveform,
        show_bars,
        show_level_meters,
        show_player,
        show_transport,
        show_transport_buttons,
        show_seek_bar,
        show_volume_control,
        show_image_view_fitted,
        show_checkerboard,
        show_filmstrip,
        show_title_bar,
        show_menu_bar,
        show_tabs,
        show_split,
        show_scroll,
        show_trimmed,
        show_window_shell,
        show_board,
        show_settings,
        show_child_window,
        show_context_menu,
        show_popover,
        show_icons,
        show_tokens,
        show_accent,
        show_rounded,
        show_input_style,
        show_pick_style,
        show_heading,
    ] {
        let theme = tokens().surface_theme("macOS Light");
        testing::render(container(draw(&app)).padding(20), &theme, SIZE);
    }
}
