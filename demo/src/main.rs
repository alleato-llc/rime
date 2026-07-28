//! Every rime component on one screen — the visual smoke test. A GUI can't be
//! verified headlessly, so this is how you *look* at the kit:
//!
//! ```sh
//! cargo run --example gallery
//! ```
//!
//! Toggle the theme to confirm every component re-colors from the palette alone.

mod shot;

use iced::widget::{column, container, row, Space};
use iced::{Element, Length, Point, Theme, Vector};
use rime::theme::{self, ThemeChoice};
use rime::widgets::{
    autocomplete_field, bit_grid, button, caption, card, checkerboard, context_menu, filmstrip,
    grid, header_row, image_view, labeled, line_chart, pill, player, rename_bar, section,
    secure_input, shortcut_row, slider, stat, text_field, title_strip, tooltip, window_shell,
    BitBand, CellAlign, FilmstripItem, FilmstripState, GridCell, GridSelection, LineChart,
    MenuItem, Readout, Rgba, Scaling, SecretHandle, Series, Suggestion, TooltipPosition,
    TransportControls,
};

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

#[derive(Default)]
struct Gallery {
    choice: ThemeChoice,
    name: String,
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
    shot: Option<shot::Shot>,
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
            // Not the first frame, so the strip shows the accent outline and the
            // tinted fill landing on different cells.
            strip_current: 2,
            progress: 0.35,
            ..Self::default()
        };
        // Pre-fill the secure input so its mask bullets show on launch.
        gallery.secret.push_str("hunter2");
        gallery
    }
}

#[derive(Debug, Clone)]
enum Message {
    ToggleTheme,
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
    Seek(f32),
    Step(i32),
    Shot(shot::Event),
    Noop,
}

impl Gallery {
    fn update(&mut self, message: Message) -> iced::Task<Message> {
        match message {
            Message::ToggleTheme => self.choice = self.choice.toggled(),
            Message::Name(s) => self.name = s,
            Message::Amount(v) => self.amount = v,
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
        self.choice.theme()
    }

    fn view(&self) -> Element<'_, Message> {
        // Owned here so the borrowed `Rgba` views below outlive the body.
        let frames = demo_frames();
        let (frame_w, frame_h) = (frames[0].1, frames[0].2);
        let strip_captions: Vec<String> = (1..=frames.len()).map(|n| n.to_string()).collect();
        let strip_badges = ["40", "40", "200", "40", "120"];
        let strip_items: Vec<FilmstripItem<'_>> = frames
            .iter()
            .enumerate()
            .map(|(index, (pixels, w, h))| {
                FilmstripItem::new(Rgba::new(*w, *h, pixels).unwrap(), &strip_captions[index])
                    .badge(strip_badges[index])
                    // The held frames read as an advisory, exercising the warn tint.
                    .warn(strip_badges[index] != "40")
            })
            .collect();
        // Open the palette once for the whole render pass.
        let _scope = theme::enter(self.choice.palette());
        let t = theme::tokens();

        let body = card(
            column![
                header_row("rime gallery", "every component, one screen"),
                section("Buttons"),
                row![
                    button::primary("Primary", Message::Noop),
                    button::secondary("Secondary", Message::Noop),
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
                section("Image + checkerboard"),
                caption("Decoded RGBA on the transparency chequer. Smooth on the left, pixelated on the right \u{2014} the same 40\u{00D7}30 buffer."),
                iced::widget::row![
                    iced::widget::container(checkerboard::behind(image_view(
                        Rgba::new(frame_w, frame_h, &frames[2].0).unwrap(),
                        Scaling::Smooth,
                    )))
                    .width(Length::Fill)
                    .height(120),
                    iced::widget::container(checkerboard::behind(image_view(
                        Rgba::new(frame_w, frame_h, &frames[2].0).unwrap(),
                        Scaling::Pixelated,
                    )))
                    .width(Length::Fill)
                    .height(120),
                ]
                .spacing(12),

                section("Player"),
                caption("A transport over any content: play/pause, stepping, a seek bar, and time details."),
                iced::widget::container(player(
                    checkerboard::behind(image_view(
                        Rgba::new(frame_w, frame_h, &frames[1].0).unwrap(),
                        Scaling::Smooth,
                    )),
                    self.playing,
                    self.progress,
                    Readout::new("2 / 5", "160 ms", "480 ms").detail("~12.5 fps"),
                    TransportControls::new(Message::PlayPause, Message::Step(-1), Message::Step(1))
                        .seekable(Message::Seek),
                ))
                .height(220),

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

                section("Context menu (with submenu)"),
                caption("Open a right-click menu whose \"More…\" row flies out a submenu."),
                button::secondary("Open context menu", Message::OpenMenu),
                Space::new().height(8),
                button::secondary("Toggle theme", Message::ToggleTheme),
            ]
            .spacing(16),
        );

        let content = iced::widget::container(
            iced::widget::scrollable(
                iced::widget::container(body)
                    .padding(24)
                    .max_width(720)
                    .center_x(Length::Fill),
            )
            .height(Length::Fill),
        )
        .height(Length::Fill);

        // The context menu is a full-window overlay; a submenu row flies out
        // to its right when expanded (host-owned state).
        if self.menu_open {
            let items = vec![
                MenuItem::action("Copy", Message::MenuPick),
                MenuItem::action("Paste", Message::MenuPick),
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

fn main() -> iced::Result {
    iced::application(Gallery::new, Gallery::update, Gallery::view)
        .title("rime gallery")
        .theme(Gallery::theme)
        .subscription(Gallery::subscription)
        .font(rime::icons::FONT_BYTES)
        .window_size(iced::Size::new(760.0, 640.0))
        .run()
}
