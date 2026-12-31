//! Every rime component on one screen — the visual smoke test. A GUI can't be
//! verified headlessly, so this is how you *look* at the kit:
//!
//! ```sh
//! cargo run --example gallery
//! ```
//!
//! Pick another theme to confirm every component re-colors from the palette and
//! takes the chrome's shape.

mod shot;
mod windowing;

use iced::widget::{column, container, row, Space};
use iced::{Element, Length, Point, Theme, Vector};
use rime::theme::{self, BuiltinTheme};
use rime::typography;
use rime::widgets::spectrogram::{spectrogram, Gradient, History};
use rime::widgets::{
    autocomplete_field, bit_grid, button, caption, card, checkbox, checkerboard, context_menu,
    filmstrip, grid, header_row, image_view, labeled, line_chart, meter, path_field, pill, player,
    rename_bar, scroll, section, secure_input, segmented, select, shortcut_row, slider, stat,
    stepper, text_field, title_strip, toggle, tooltip, window_shell, BitBand, CellAlign,
    FilmstripItem, FilmstripState, GridCell, GridSelection, LineChart, MenuItem, Readout, Rgba,
    Scaling, SecretHandle, Series, Suggestion, Texture, TooltipPosition, TransportControls,
};
use rime::widgets::{
    banner, disclosure, empty_state, hex_view, image_view_fitted, notice, split, Axis, Fixed, Tone,
};
use rime::widgets::{bars, board, level_meters, waveform, Level, Placement};
use rime::widgets::{child_window, form_group, form_row, form_switch};

// The demo grid's logical size — big enough to show virtualization + scroll.
const GRID_ROWS: usize = 200;
const GRID_COLS: usize = 26;

// A stand-in "completion engine" for the autocomplete demo: a fixed function
// vocabulary the host prefix-matches (a real host would ask its engine).
const FUNCTIONS: &[(&str, &str)] = &[
    ("sum", "sum(range)"),
    ("product", "product(range)"),
    ("average", "average(range)"),
    ("median", "median(range)"),
    ("min", "min(a, b, …)"),
    ("max", "max(a, b, …)"),
    ("round", "round(x, places)"),
    ("sqrt", "sqrt(x)"),
    ("stdev", "stdev(range)"),
];

fn completions(prefix: &str) -> Vec<Suggestion> {
    if prefix.is_empty() {
        return Vec::new();
    }
    let needle = prefix.to_lowercase();
    FUNCTIONS
        .iter()
        .filter(|(name, _)| name.starts_with(&needle) && *name != needle)
        .map(|(name, signature)| Suggestion::with_hint(*name, *signature))
        .collect()
}

/// The themes the gallery offers. An app lists the few it wants people to pick
/// from; the gallery is where rime itself is looked at, so it offers them all.
const OFFERED: &[BuiltinTheme] = BuiltinTheme::ALL;

#[derive(Default)]
struct Gallery {
    /// The theme picked (`RIME_DEMO_THEME` names the one to start in, see
    /// `shot.rs`), or the first offered.
    picked: Option<BuiltinTheme>,
    /// `RIME_DEMO_SURFACE`: build the iced theme with `surface_theme`.
    on_surface: bool,
    name: String,
    /// Which segment of the segmented control is lit.
    segment: usize,
    /// The path field's text.
    path: String,
    /// The toggle's state.
    switch_on: bool,
    /// The stepper's value.
    count: i32,
    /// The dropdown's selection.
    pick: Option<&'static str>,
    amount: f32,
    grid_offset: Vector,
    grid_selection: Option<GridSelection>,
    ac_value: String,
    ac_highlight: Option<usize>,
    // The secure input's secret lives in this handle, never in a Message.
    secret: SecretHandle,
    // A 16-bit register shown as RGB565 (R[15:11], G[10:5], B[4:0]).
    color565: u16,
    // The context-menu showcase: whether it's open, and whether its submenu
    // flyout is expanded (host-owned state, the rime rule).
    menu_open: bool,
    submenu_expanded: bool,
    // The filmstrip is stateless, so which frame is current lives here.
    strip_current: usize,
    // The transport is stateless, so playing and position live here.
    playing: bool,
    progress: f32,
    // The transport's volume.
    volume: f32,
    // The split is stateless: the sidebar's width lives here.
    split_width: f32,
    // Which disclosures are folded.
    folded: [bool; 2],
    // The graph's view and selection, and the editor's text.
    graph_view: rime::widgets::graph::View,
    graph_selected: Option<usize>,
    code: iced::widget::text_editor::Content,
    // The spectrogram's columns, filled once with a made-up sweep.
    history: History,
    // Uploaded once. Building these in `view` would re-upload every frame on
    // every redraw, which is exactly what Texture's docs warn about.
    frames: Vec<Texture>,
    /// The second half: records, pickers, windows and overlays.
    windowing: windowing::Windowing,
    shot: Option<shot::Shot>,
    /// Whether a retro theme's text is in its system's typeface.
    period_fonts: bool,
}

/// Synthetic frames for the filmstrip and image showcases: a soft-edged disc
/// sliding across a gradient, with real partial alpha so the checkerboard behind
/// it has something to show through.
fn demo_frames() -> Vec<(Vec<u8>, u32, u32)> {
    const W: u32 = 40;
    const H: u32 = 30;
    (0..5)
        .map(|step| {
            let mut px = vec![0u8; (W * H * 4) as usize];
            for y in 0..H {
                for x in 0..W {
                    let i = ((y * W + x) * 4) as usize;
                    px[i] = (x * 255 / (W - 1)) as u8;
                    px[i + 1] = (y * 255 / (H - 1)) as u8;
                    px[i + 2] = (step * 48) as u8;
                    let dx = x as f32 - 6.0 - step as f32 * 7.0;
                    let dy = y as f32 - H as f32 / 2.0;
                    let d = (dx * dx + dy * dy).sqrt();
                    px[i + 3] = ((8.0 - d) * 70.0).clamp(0.0, 255.0) as u8;
                }
            }
            (px, W, H)
        })
        .collect()
}

/// Three panels on a two by two board.
fn demo_board(editing: bool) -> Element<'static, Message> {
    let panel = |name: &'static str| -> Element<'static, Message> {
        container(iced::widget::text(name))
            .padding(8)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_| container::Style {
                background: Some(theme::tokens().surface.into()),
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
    container(
        board(
            vec![1.0, 1.0],
            vec![1.0, 2.0],
            [
                (at(0, 0, 1, 1), panel("Lists")),
                (at(1, 0, 1, 1), panel("Art")),
                (at(0, 1, 2, 1), panel("Tracks")),
            ],
        )
        .editing(editing),
    )
    .width(Length::Fill)
    .height(160)
    .into()
}

/// A made-up spectrum for the bars: a bump over a falling floor.
fn demo_bars() -> Vec<f32> {
    (0..48)
        .map(|i| {
            let x = i as f32 / 48.0;
            (0.75 - 0.6 * x).max(0.0) + 0.3 * (-(x - 0.3).powi(2) * 60.0).exp()
        })
        .collect()
}

/// Three steps of a made-up build.
fn demo_graph<'a>() -> rime::widgets::Graph<'a, Message> {
    use rime::widgets::graph::{graph, Card, Edge};
    let t = theme::tokens();
    let size = iced::Size::new(190.0, 88.0);
    let step = |id, x: f32, y: f32, title: &str, time: &str, level: f32, tint| Card {
        id,
        bounds: iced::Rectangle::new(iced::Point::new(x, y), size),
        title: title.into(),
        subtitle: format!("step {id}"),
        readouts: vec![(time.into(), tint)],
        badge: None,
        tint,
        outline: None,
        level,
        faded: false,
    };
    let mut cards = vec![
        step(0, 125.0, 20.0, "Package", "2.1 s", 0.05, t.success),
        step(1, 20.0, 168.0, "Compile", "41 s", 0.72, t.danger),
        step(2, 230.0, 168.0, "Draw icons", "9.4 s", 0.18, t.success),
    ];
    cards[1].outline = Some(t.danger);
    cards[1].badge = Some(("slow".into(), t.danger));
    cards[2].faded = true;
    let edges = [(1, 6.0, "38 MB"), (2, 1.5, "120 kB")].map(|(from, width, label)| Edge {
        from: iced::Point::new(cards[from].bounds.center_x(), cards[from].bounds.y),
        to: iced::Point::new(cards[0].bounds.center_x(), 108.0),
        width,
        color: cards[from].tint,
        dashed: from == 2,
        label: Some(label.into()),
        faded: from == 2,
    });
    graph(cards, edges.into(), iced::Size::new(440.0, 276.0))
}

/// The word before the first space of each line in the accent, and the
/// second line's rest marked.
fn demo_code(content: &iced::widget::text_editor::Content) -> Element<'_, Message> {
    use rime::widgets::code_editor::{code_editor, Ink, Mark};
    let t = theme::tokens();
    let text = content.text();
    let mut start = 0;
    let (mut inks, mut marks) = (Vec::new(), Vec::new());
    for (number, line) in text.split('\n').enumerate() {
        let word = line.find(' ').unwrap_or(line.len());
        inks.push(Ink {
            range: start..start + word,
            color: t.accent,
            bold: true,
        });
        if number == 1 && word < line.len() {
            marks.push(Mark {
                range: start + word + 1..start + line.len(),
                color: t.fill(2.0),
            });
        }
        start += line.len() + 1;
    }
    code_editor(content)
        .inks(inks)
        .marks(marks)
        .on_action(Message::Code)
        .into()
}

/// A made-up signal for the waveform: two sines beating, a slice each.
fn demo_wave() -> Vec<(f32, f32)> {
    (0..160)
        .map(|i| {
            let t = i as f32 / 160.0;
            let a = 0.8 * (t * std::f32::consts::TAU * 2.0).sin().abs() + 0.05;
            let centre = 0.1 * (t * std::f32::consts::TAU * 9.0).sin();
            (centre - a, centre + a)
        })
        .collect()
}

/// A sweep rising and falling over a soft floor, for the spectrogram.
fn demo_history() -> History {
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

impl Gallery {
    fn new() -> Self {
        let gallery = Self {
            // An arbitrary starting color so the bit fields are lit on launch
            // (RGB565 = R:10110 G:101010 B:01011, written in nibbles).
            color565: 0b1011_0101_0100_1011,
            // The screenshot harness can seed the context menu open with its
            // submenu flown out, so the review image shows the flyout.
            menu_open: std::env::var("RIME_DEMO_SHOT_MENU").is_ok(),
            submenu_expanded: std::env::var("RIME_DEMO_SHOT_MENU").is_ok(),
            shot: shot::configure(),
            picked: std::env::var("RIME_DEMO_THEME")
                .ok()
                .map(|name| BuiltinTheme::saved(&name, OFFERED)),
            on_surface: std::env::var_os("RIME_DEMO_SURFACE").is_some(),
            period_fonts: std::env::var_os("RIME_DEMO_PERIOD_FONTS").is_some(),
            // Not the first frame, so the strip shows the accent outline and the
            // tinted fill landing on different cells.
            strip_current: 2,
            progress: 0.35,
            volume: 0.6,
            split_width: 160.0,
            folded: [false, true],
            graph_view: Default::default(),
            graph_selected: Some(0),
            code: iced::widget::text_editor::Content::with_text(
                "step compile\nneeds icons, sources\nstep package",
            ),
            history: demo_history(),
            frames: demo_frames()
                .iter()
                .map(|(pixels, w, h)| Texture::new(Rgba::new(*w, *h, pixels).expect("sized")))
                .collect(),
            ..Self::default()
        };
        // Pre-fill the secure input so its mask bullets show on launch.
        gallery.secret.push_str("hunter2");
        gallery
    }
}

#[derive(Debug, Clone)]
enum Message {
    Theme(BuiltinTheme),
    PeriodFonts,
    Name(String),
    Amount(f32),
    GridScrolled(Vector),
    GridSelected(usize, usize, bool),
    AcInput(String),
    AcAccept(usize),
    // Unit messages: the secure input's edits carry no text by design.
    SecretEdited,
    SecretSubmitted,
    BitToggled(usize),
    OpenMenu,
    CloseMenu,
    ExpandSubmenu(bool),
    MenuPick,
    StripSelected(usize),
    PlayPause,
    SplitDrag(f32),
    Fold(usize),
    GraphView(rime::widgets::graph::View),
    GraphSelect(Option<usize>),
    Code(iced::widget::text_editor::Action),
    Seek(f32),
    Volume(f32),
    Step(i32),
    Segment(usize),
    Path(String),
    Flip,
    Count(i32),
    Pick(&'static str),
    Windowing(windowing::Msg),
    Shot(shot::Event),
    Noop,
}

impl Gallery {
    fn update(&mut self, message: Message) -> iced::Task<Message> {
        match message {
            Message::Theme(theme) => self.picked = Some(theme),
            Message::PeriodFonts => self.period_fonts = !self.period_fonts,
            Message::Name(s) => self.name = s,
            Message::Amount(v) => self.amount = v,
            Message::SplitDrag(width) => self.split_width = width,
            Message::GraphView(view) => self.graph_view = view,
            Message::GraphSelect(id) => self.graph_selected = id,
            Message::Code(action) => self.code.perform(action),
            Message::Fold(i) => self.folded[i] = !self.folded[i],
            Message::GridScrolled(offset) => self.grid_offset = offset,
            Message::GridSelected(row, col, extend) => {
                // The caller owns selection: extend keeps the anchor and moves
                // the opposite corner; a plain click starts fresh.
                self.grid_selection = Some(match (extend, self.grid_selection) {
                    (true, Some(current)) => GridSelection {
                        anchor: current.anchor,
                        extent: (row, col),
                    },
                    _ => GridSelection::cell(row, col),
                });
            }
            Message::AcInput(value) => {
                self.ac_value = value;
                // Reset the highlight to the first row whenever the query
                // changes (the host owns this; a real app might keep it).
                self.ac_highlight = (!completions(&self.ac_value).is_empty()).then_some(0);
            }
            Message::AcAccept(index) => {
                if let Some(picked) = completions(&self.ac_value).get(index) {
                    self.ac_value = picked.text.clone();
                }
                self.ac_highlight = None;
            }
            // The handle already holds the edit; a view rebuild is all that's
            // needed (the char-count stat below the field proves it fired).
            Message::SecretEdited | Message::SecretSubmitted => {}
            Message::BitToggled(bit) => self.color565 ^= 1 << bit,
            Message::OpenMenu => self.menu_open = true,
            Message::CloseMenu => {
                self.menu_open = false;
                self.submenu_expanded = false;
            }
            Message::ExpandSubmenu(open) => self.submenu_expanded = open,
            Message::StripSelected(index) => self.strip_current = index,
            Message::PlayPause => self.playing = !self.playing,
            Message::Seek(value) => self.progress = value,
            Message::Volume(value) => self.volume = value,
            Message::Step(delta) => {
                self.progress = (self.progress + delta as f32 * 0.2).clamp(0.0, 1.0)
            }
            Message::MenuPick => {
                self.menu_open = false;
                self.submenu_expanded = false;
            }
            Message::Shot(event) => {
                if let Some(shot) = &mut self.shot {
                    return shot::handle(shot, event);
                }
            }
            Message::Windowing(message) => self.windowing.update(message),
            Message::Segment(index) => self.segment = index,
            Message::Path(path) => self.path = path,
            Message::Flip => self.switch_on = !self.switch_on,
            Message::Count(count) => self.count = count,
            Message::Pick(pick) => self.pick = Some(pick),
            Message::Noop => {}
        }
        iced::Task::none()
    }

    fn subscription(&self) -> iced::Subscription<Message> {
        match &self.shot {
            Some(shot) => shot::subscription(shot),
            None => iced::Subscription::none(),
        }
    }

    fn theme(&self) -> Theme {
        let theme = self.look();
        if self.on_surface {
            theme.palette().surface_theme(theme.name())
        } else {
            theme.iced_theme()
        }
    }

    /// The theme in force.
    fn look(&self) -> BuiltinTheme {
        self.picked.unwrap_or(OFFERED[0])
    }

    fn view(&self) -> Element<'_, Message> {
        let frames = &self.frames;
        let strip_captions: Vec<String> = (1..=frames.len()).map(|n| n.to_string()).collect();
        let strip_badges = ["40", "40", "200", "40", "120"];
        let strip_items: Vec<FilmstripItem<'_>> = frames
            .iter()
            .enumerate()
            .map(|(index, texture)| {
                FilmstripItem::new(texture, &strip_captions[index])
                    .badge(strip_badges[index])
                    // The held frames read as an advisory, exercising the warn tint.
                    .warn(strip_badges[index] != "40")
            })
            .collect();
        // Open the theme, its palette and its chrome, once for the whole
        // render pass.
        let palette = self.look().palette();
        let _scope = self.look().enter();
        let _fonts = self
            .period_fonts
            .then(|| typography::enter(typography::retro::fonts_for(self.look())));
        let t = theme::tokens();

        let body = card(
            column![
                header_row("rime gallery", "every component, one screen"),
                labeled(
                    "Theme",
                    select(OFFERED, Some(self.look()), Message::Theme).width(220),
                ),
                checkbox(
                    "In the typefaces of the time, for a retro theme",
                    self.period_fonts,
                    Message::PeriodFonts,
                ),
                section("Buttons"),
                row![
                    button::primary("Primary", Message::Noop),
                    button::secondary("Secondary", Message::Noop),
                    button::bordered("Bordered", Message::Noop),
                    button::danger("Danger", Message::Noop),
                    button::ghost("Ghost", Message::Noop),
                ]
                .spacing(8),
                section("Icons"),
                row![
                    button::icon(rime::icons::glyph::SETTINGS, Message::Noop),
                    button::icon(rime::icons::glyph::COPY, Message::Noop),
                    button::icon(rime::icons::glyph::CUT, Message::Noop),
                    button::icon(rime::icons::glyph::PASTE, Message::Noop),
                    button::icon(rime::icons::glyph::CLOSE, Message::Noop),
                ]
                .spacing(8),
                section("Pills"),
                row![
                    pill("running", t.accent),
                    pill("done", t.success),
                    pill("queued", t.muted),
                    pill("failed", t.danger),
                ]
                .spacing(8),
                section("Tooltip"),
                row![
                    tooltip(
                        pill("hover me", t.accent),
                        "A tooltip explains the thing under the cursor — pairs with a pill.",
                        TooltipPosition::Top,
                    ),
                    tooltip(
                        button::secondary("or me", Message::Noop),
                        "Works on any element, not just pills.",
                        TooltipPosition::Right,
                    ),
                ]
                .spacing(8),
                section("Field + input"),
                labeled("Name", text_field("type here…", &self.name, Message::Name)),
                section("Segmented"),
                caption("TWO TO FOUR EXCLUSIVE CHOICES, ALL VISIBLE"),
                row![segmented(
                    &[("Lossless", 0), ("Lossy", 1), ("Container", 2)],
                    self.segment,
                    Message::Segment,
                )],
                section("Checkbox, toggle, stepper, slider, select"),
                row![
                    checkbox("Checked", true, Message::Noop),
                    checkbox("Not checked", false, Message::Noop),
                ]
                .spacing(16),
                toggle("Replace existing file", self.switch_on, Message::Flip),
                toggle("Follow system appearance", !self.switch_on, Message::Flip),
                stepper(
                    "Strength",
                    self.count.to_string(),
                    Message::Count(self.count - 1),
                    Message::Count(self.count + 1),
                ),
                slider(
                    "Quality",
                    0.0..=1.0,
                    0.7,
                    "70",
                    |_| Message::Noop,
                ),
                labeled(
                    "Cipher",
                    select(
                        &["AES-256-GCM", "XChaCha20-Poly1305", "Threefish-512"][..],
                        Some(self.pick.unwrap_or("AES-256-GCM")),
                        Message::Pick,
                    ),
                ),
                section("Path field"),
                labeled(
                    "Cover image",
                    path_field("photo.png", &self.path, Message::Path, "Browse…", Message::Noop),
                ),
                section("Meter"),
                caption("USED OF A FIXED BUDGET — THE CALLER PICKS THE COLOR"),
                meter("Capacity", "84 of 28,800 bytes", 0.003, t.accent),
                meter("Nearly full", "26,100 of 28,800 bytes", 0.906, t.warn),
                meter("Over", "31,000 of 28,800 bytes (2,200 too many)", 1.08, t.danger),
                section("Secure input"),
                caption("MASKED PASSWORD ENTRY — THE SECRET NEVER ENTERS A MESSAGE"),
                labeled(
                    "Password",
                    secure_input(
                        "password…",
                        &self.secret,
                        Message::SecretEdited,
                        Message::SecretSubmitted,
                    ),
                ),
                stat("chars held", self.secret.len().to_string()),
                section("Autocomplete"),
                caption("TYPE A FUNCTION PREFIX, e.g. \"s\" or \"m\""),
                autocomplete_field(
                    "formula…",
                    &self.ac_value,
                    completions(&self.ac_value),
                    self.ac_highlight,
                    Message::AcInput,
                    Message::AcAccept,
                ),
                section("Rename bar"),
                rename_bar(
                    "Rename tab",
                    "Tab name…",
                    &self.name,
                    Message::Name,
                    Message::Noop
                ),
                section("Slider"),
                slider(
                    "Amount",
                    0.0..=1.0,
                    self.amount,
                    format!("{}%", (self.amount * 100.0).round() as i32),
                    Message::Amount,
                ),
                section("Stats"),
                row![
                    stat("p50", "12 ms".to_string()),
                    stat("p99", "84 ms".to_string()),
                    stat("rps", "1.2k".to_string()),
                ]
                .spacing(32),
                section("Shortcuts"),
                caption("BINDINGS"),
                shortcut_row("⌘T / ⌘N", "New tab"),
                shortcut_row("⌥⌘ + arrows", "Split the focused pane"),
                shortcut_row("right-click / ⌃-click", "Context menu"),
                section("Window shell"),
                caption("A WINDOW'S OWN TITLE BAR, FOR A HIDDEN SYSTEM ONE"),
                iced::widget::container(
                    rime::widgets::title_bar("detached.rs")
                        .on_drag(Message::Noop)
                        .on_close(Message::Noop)
                        .on_minimize(Message::Noop)
                        .on_zoom(Message::Noop),
                )
                .width(Length::Fill),
                iced::widget::container(title_strip(
                    "title_strip.rs",
                    vec![button::ghost("Reattach", Message::Noop).into()],
                ))
                .width(Length::Fill),
                iced::widget::container(window_shell(
                    "detached.rs",
                    vec![button::ghost("Reattach", Message::Noop).into()],
                    iced::widget::container(iced::widget::text("…window body…").color(t.muted),)
                        .padding(12),
                    "detached.rs",
                    "120×40",
                ))
                .height(Length::Fixed(160.0)),
                section("Child window + form"),
                caption("A WINDOW OF THE APP OVER IT, ITS SETTINGS IN ROWS"),
                iced::widget::container(
                    child_window(
                        iced::widget::container(iced::widget::text("…the parent window…").color(t.muted))
                            .padding(12)
                            .width(Length::Fill)
                            .height(Length::Fill),
                        "Settings",
                        form_group(
                            Some("Output"),
                            vec![
                                form_row(
                                    "Cipher",
                                    select(
                                        &["AES-256-GCM", "XChaCha20-Poly1305"][..],
                                        Some(self.pick.unwrap_or("AES-256-GCM")),
                                        Message::Pick,
                                    )
                                    .text_size(13)
                                    .width(Length::Fill),
                                ),
                                form_switch("Replace existing file", self.switch_on, Message::Flip),
                            ],
                        ),
                        Message::Noop,
                    )
                    .toolbar(segmented(
                        &[("General", 0), ("Output", 1)],
                        1,
                        |_| Message::Noop,
                    ))
                    .width(440.0),
                )
                .height(Length::Fixed(300.0)),
                section("Grid"),
                caption("SCROLL · CLICK TO SELECT · SHIFT-CLICK TO EXTEND"),
                container(
                    grid(GRID_ROWS, GRID_COLS, |r, c| {
                        // A multiplication table: right-aligned numbers, with
                        // the first column tinted as a row label.
                        if c == 0 {
                            GridCell::new(format!("row {}", r + 1)).align(CellAlign::Left)
                        } else {
                            GridCell::right(((r + 1) * (c + 1)).to_string())
                        }
                    })
                    .offset(self.grid_offset)
                    .selection(self.grid_selection)
                    .on_scroll(Message::GridScrolled)
                    .on_select(Message::GridSelected),
                )
                .width(Length::Fill)
                .height(Length::Fixed(200.0)),
                section("Bit grid"),
                caption("RGB565 — CLICK A BIT; SET BITS LIGHT UP IN THEIR FIELD"),
                bit_grid(
                    (0..16).map(|i| (self.color565 >> i) & 1 == 1).collect(),
                    vec![
                        BitBand::new("R", 11, 5),
                        BitBand::new("G", 5, 6),
                        BitBand::new("B", 0, 5),
                    ],
                    Message::BitToggled,
                ),
                section("Chart"),
                line_chart(
                    LineChart {
                        title: "demo series".to_string(),
                        series: vec![
                            Series {
                                points: vec![
                                    (0.0, 2.0),
                                    (1.0, 5.0),
                                    (2.0, 3.0),
                                    (3.0, 8.0),
                                    (4.0, 6.0)
                                ],
                                color: t.accent,
                            },
                            Series {
                                points: vec![
                                    (0.0, 1.0),
                                    (1.0, 2.0),
                                    (2.0, 4.0),
                                    (3.0, 3.0),
                                    (4.0, 5.0)
                                ],
                                color: t.success,
                            },
                        ],
                        y_max: None,
                        y_max_label: None,
                        hover_format: None,
                    },
                    160.0,
                ),
                section("Notices"),
                caption("A one-line banner, and a notice: several lines in a tone, with Dismiss."),
                banner("Settings saved.", Message::Noop),
                notice(Tone::Info, &["Saved 3 changes to lake.jpg.", "The original is kept as lake.jpg.bak."], Message::Noop),
                notice(Tone::Success, &["Built 1 executable."], Message::Noop),
                notice(Tone::Warning, &["Unchanged: already as small as it gets."], Message::Noop),
                notice(Tone::Error, &["Not saved: the value is too long (64 bytes at most)."], Message::Noop),

                section("Empty state"),
                caption("What a window shows before it has anything to show."),
                iced::widget::container(Element::from(
                    empty_state("gallery")
                        .blurb("Open something to see every component at work.")
                        .action(button::primary("Open…", Message::Noop))
                        .hint("Or drop files on the window."),
                ))
                .height(220),

                section("Hex view"),
                caption("Bytes as offset, hex and ASCII, capped: here at the first 24."),
                hex_view(b"Exif\0\0MM\0*\0\0\0\x08\0\x0b\x01\x0f\0\x02\0\0\0\x08\0\0\0\x92Canon\0\0\0rime!", 24),

                section("Image + checkerboard"),
                caption("Decoded RGBA on the transparency chequer. Smooth on the left, pixelated on the right \u{2014} the same 40\u{00D7}30 buffer."),
                iced::widget::row![
                    iced::widget::container(checkerboard::behind(image_view(&frames[2], Scaling::Smooth)))
                    .width(Length::Fill)
                    .height(120),
                    iced::widget::container(checkerboard::behind(image_view(&frames[2], Scaling::Pixelated)))
                    .width(Length::Fill)
                    .height(120),
                ]
                .spacing(12),
                caption("Fitted: the same buffer inside a 200\u{00D7}80 box, never past 4\u{00D7} its pixels."),
                iced::widget::container(image_view_fitted(&frames[2], Scaling::Smooth, iced::Size::new(200.0, 80.0), 4.0))
                    .center_x(Length::Fill),

                section("Player"),
                caption("A transport over any content: play/pause, stepping, a seek bar, and time details."),
                iced::widget::container(player(
                    checkerboard::behind(image_view(&frames[1], Scaling::Smooth)),
                    self.playing,
                    self.progress,
                    Readout::new("2 / 5", "160 ms", "480 ms").detail("~12.5 fps"),
                    TransportControls::new(Message::PlayPause, Message::Step(-1), Message::Step(1))
                        .seekable(Message::Seek)
                        .volume(self.volume, Message::Volume),
                ))
                .height(220),

                section("Split"),
                caption("Two panes and a divider: drag it. The host keeps the size."),
                iced::widget::container(Element::from(
                    split(
                        iced::widget::container(iced::widget::text("Sidebar")).padding(8),
                        iced::widget::container(iced::widget::text("Content")).padding(8),
                        Axis::Horizontal,
                    )
                    .size(Fixed::First, self.split_width)
                    .range(80.0, 400.0)
                    .on_drag(Message::SplitDrag),
                ))
                .height(80),

                section("Disclosure"),
                caption("Headings that fold what is under them. The host keeps which are open."),
                iced::widget::column![
                    Element::from(
                        disclosure(
                            "Jazz",
                            !self.folded[0],
                            Message::Fold(0),
                            iced::widget::column![iced::widget::text("So What"), iced::widget::text("Freddie Freeloader")],
                        )
                        .trailing(iced::widget::text("2").size(12)),
                    ),
                    Element::from(
                        disclosure("Classical", !self.folded[1], Message::Fold(1), iced::widget::text("Aria"))
                            .trailing(iced::widget::text("1").size(12)),
                    ),
                ]
                .width(260),

                section("Graph"),
                caption("Cards joined by curves. Drag or scroll to pan, command and scroll to zoom. A canvas: test it on the GPU."),
                iced::widget::container(
                    demo_graph()
                        .view(self.graph_view)
                        .on_view(Message::GraphView)
                        .selected(self.graph_selected)
                        .on_select(Message::GraphSelect),
                )
                .height(260),

                section("Code editor"),
                caption("iced's text editor with parts of the text coloured and parts marked. The host says which."),
                iced::widget::container(demo_code(&self.code)).height(90),

                section("Spectrogram"),
                caption("Columns of levels scrolling in from the right, through a colour map. A GPU shader: blank in software renders."),
                iced::widget::container(spectrogram(&self.history, &Gradient::magma())).height(120),

                section("Bars"),
                caption("A level per band, now, each bar coloured by its height. A canvas: test it on the GPU."),
                iced::widget::container(bars(&demo_bars(), &Gradient::viridis())).height(80),

                section("Waveform"),
                caption("A signal's low and high in each slice of time, about a centre line."),
                iced::widget::container(waveform(&demo_wave(), theme::tokens().accent)).height(80),

                section("Board"),
                caption("Children on a grid of weighted rows and columns, each spanning cells. Editing (right), they freeze and drag to rearrange."),
                row![demo_board(false), demo_board(true)].spacing(16),

                section("Level meters"),
                caption("How loud each channel is, with a mark at its peak."),
                iced::widget::container(level_meters(
                    &[Level { level: 0.62, peak: 0.8 }, Level { level: 0.55, peak: 0.71 }],
                    &Gradient::new(vec![[0x3f, 0xb9, 0x50], [0xe3, 0xb3, 0x41], [0xf8, 0x51, 0x49]]),
                ))
                .height(30),

                section("Filmstrip"),
                caption("An ordered sequence to pick from. Selection and current live with the host; click a frame."),
                filmstrip(
                    &strip_items,
                    |index| FilmstripState {
                        // Two frames pre-selected so the tinted fill is visible
                        // alongside the accent outline on the current one.
                        selected: index == 1 || index == self.strip_current,
                        current: index == self.strip_current,
                    },
                    Message::StripSelected,
                ),

                self.windowing.view().map(Message::Windowing),

                section("Scroll"),
                caption("A WINDOW ONTO CONTENT, ITS BAR IN THE THEME'S SHAPE"),
                scroll(
                    column((1..=12).map(|n| {
                        typography::text(format!("Line {n} of 12"))
                            .size(13)
                            .color(t.ink)
                            .into()
                    }))
                    .spacing(4)
                    .width(Length::Fill),
                )
                .height(110),
                section("Context menu (with submenu)"),
                caption("Open a right-click menu whose \"More…\" row flies out a submenu."),
                button::secondary("Open context menu", Message::OpenMenu),
                Space::new().height(8),
            ]
            .spacing(16),
        );

        let content = iced::widget::container(
            scroll(
                iced::widget::container(body)
                    .padding(24)
                    .max_width(720)
                    .center_x(Length::Fill),
            )
            .height(Length::Fill),
        )
        .height(Length::Fill)
        // Paint the window from the palette: `surface_theme` gives iced's own
        // background slot to the fields, so it cannot be left to the theme.
        .style(move |_theme| iced::widget::container::Style {
            background: Some(palette.bg.into()),
            ..Default::default()
        });

        // The context menu is a full-window overlay; a submenu row flies out
        // to its right when expanded (host-owned state).
        if self.menu_open {
            let items = vec![
                MenuItem::action("Copy", Message::MenuPick),
                MenuItem::action("Paste", Message::MenuPick),
                // What exists but cannot be done now: shown muted.
                MenuItem::disabled("Undo"),
                MenuItem::separator(),
                MenuItem::submenu(
                    "More…",
                    vec![
                        MenuItem::action("Duplicate", Message::MenuPick),
                        MenuItem::action("Rename", Message::MenuPick),
                        MenuItem::action("Delete", Message::MenuPick),
                    ],
                    self.submenu_expanded,
                    Message::ExpandSubmenu(!self.submenu_expanded),
                ),
            ];
            context_menu(
                content,
                &items,
                Point::new(220.0, 260.0),
                Message::CloseMenu,
            )
        } else {
            content.into()
        }
    }
}

// The gallery is rime's visual test; this pins what it looks like. Sibling
// file, per the kit's no-inline-test-modules rule.
#[cfg(test)]
#[path = "golden_tests.rs"]
mod golden_tests;

fn main() -> iced::Result {
    let mut app = iced::application(Gallery::new, Gallery::update, Gallery::view)
        .title("rime gallery")
        .theme(Gallery::theme)
        .subscription(Gallery::subscription)
        .font(rime::icons::FONT_BYTES)
        .window_size(shot::window_size().unwrap_or(iced::Size::new(760.0, 640.0)));
    for font in typography::retro::FONT_BYTES {
        app = app.font(*font);
    }
    app.run()
}
