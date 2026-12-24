//! The gallery's second half: records, pickers, and the parts a window is made
//! of. A module with its own state and messages, so `main.rs` stays readable;
//! the gallery maps [`Msg`] into its own message and appends [`Windowing::view`].
//!
//! Overlays (a dialog, a menu, settings) are drawn over a stand-in screen in a
//! box of fixed height, open from the start, so the golden images show them.

use iced::font::{Family, Weight};
use iced::widget::{column, container, row, stack};
use iced::{Color, Element, Font, Length};
use rime::theme::tokens;
use rime::typography::{self, Fonts};
use rime::widgets::{
    button, calendar, caption, card, color_field, date_field, dialog, header_row, labeled,
    menu_bar, meter, modal, popover, reorder_slice, section, settings, shortcut_row, sparkline,
    stat, status_bar, suggestion_list, table, tabs, text_field, trimmed, Menu, MenuItem, Reorder,
    SparkSeries, Sparkline, Suggestion, Tab, TabBarStyle, TableColumn, Ymd,
};

/// Enough rows that the table has to scroll.
const ROWS: usize = 500;

pub struct Windowing {
    row: Option<usize>,
    offset: f32,
    widths: [f32; 2],
    date: String,
    month: (i32, u32),
    calendar_open: bool,
    color: Color,
    suggestion: usize,
    tabs: Vec<(String, bool)>,
    tab: usize,
    hovered: Option<usize>,
    reorder: Reorder,
    menu: Option<usize>,
    section: usize,
    dialog_open: bool,
    modal_open: bool,
}

#[derive(Debug, Clone)]
pub enum Msg {
    Row(usize),
    Scroll(f32),
    Width(usize, f32),
    Date(String),
    Month(i32, u32),
    Pick(Ymd),
    ToggleCalendar,
    Color(Color),
    Suggest(usize),
    Tab(usize),
    CloseTab(usize),
    HoverTab(Option<usize>),
    DropTab,
    Menu(Option<usize>),
    Section(usize),
    Dialog(bool),
    Modal(bool),
    Nothing,
}

impl Default for Windowing {
    fn default() -> Self {
        Self {
            row: Some(2),
            offset: 0.0,
            widths: [110.0, 90.0],
            date: "2026-03-18".to_string(),
            month: (2026, 3),
            calendar_open: true,
            color: Color::from_rgb8(0x30, 0xb0, 0xc7),
            suggestion: 0,
            tabs: [("main.rs", true), ("theme.rs", false), ("grid.rs", false)]
                .map(|(name, dirty)| (name.to_string(), dirty))
                .to_vec(),
            tab: 0,
            hovered: None,
            reorder: Reorder::default(),
            menu: Some(0),
            section: 1,
            dialog_open: true,
            modal_open: true,
        }
    }
}

impl Windowing {
    pub fn update(&mut self, message: Msg) {
        match message {
            Msg::Row(row) => self.row = Some(row),
            Msg::Scroll(offset) => self.offset = offset,
            // Column 0 fills; the two after it are fixed.
            Msg::Width(col, width) => self.widths[col - 1] = width,
            Msg::Date(text) => {
                if let Some(day) = Ymd::parse_iso(&text) {
                    self.month = (day.year, day.month);
                }
                self.date = text;
            }
            Msg::Month(year, month) => self.month = (year, month),
            Msg::Pick(day) => self.date = day.iso(),
            Msg::ToggleCalendar => self.calendar_open = !self.calendar_open,
            Msg::Color(color) => self.color = color,
            Msg::Suggest(index) => self.suggestion = index,
            Msg::Tab(index) => {
                self.tab = index;
                self.reorder.begin(index);
            }
            Msg::CloseTab(index) => {
                // The last tab stays: a strip with none has nothing to show.
                if self.tabs.len() > 1 {
                    self.tabs.remove(index);
                    if self.tab > index || self.tab == self.tabs.len() {
                        self.tab -= 1;
                    }
                }
            }
            Msg::HoverTab(over) => {
                self.hovered = over;
                // A tab dragged onto another takes its place.
                if let Some((from, to)) = over.and_then(|i| self.reorder.drag_to(i)) {
                    reorder_slice(&mut self.tabs, from, to);
                    self.tab = to;
                }
            }
            Msg::DropTab => {
                self.reorder.end();
            }
            Msg::Menu(open) => self.menu = open,
            Msg::Section(index) => self.section = index,
            Msg::Dialog(open) => self.dialog_open = open,
            Msg::Modal(open) => self.modal_open = open,
            Msg::Nothing => {}
        }
    }

    /// The sections, in order, for the gallery's column.
    pub fn view(&self) -> Element<'_, Msg> {
        column![
            self.records(),
            self.pickers(),
            self.window_parts(),
            self.overlays(),
            fonts(),
        ]
        .spacing(16)
        .into()
    }

    fn records(&self) -> Element<'_, Msg> {
        let t = tokens();
        const KINDS: [&str; 4] = ["Photo", "Text", "Audio", "Sheet"];
        column![
            section("Table"),
            caption("SCROLL · CLICK A ROW · DRAG A HEADER'S EDGE"),
            container(
                table(
                    ROWS,
                    vec![
                        TableColumn::fill("Name"),
                        TableColumn::fixed("Kind", self.widths[0]),
                        TableColumn::fixed("Size", self.widths[1]),
                    ],
                    |row, col| match col {
                        0 => format!("file-{:03}", row + 1),
                        1 => KINDS[row % KINDS.len()].to_string(),
                        _ => format!("{} KB", (row * 37) % 900 + 12),
                    },
                )
                .offset(self.offset)
                .selected(self.row)
                .on_scroll(Msg::Scroll)
                .on_select(Msg::Row)
                .on_resize(Msg::Width),
            )
            .height(170),
            section("Sparkline"),
            caption("A trend the size of a word. A canvas: test it on the GPU."),
            sparkline(
                Sparkline {
                    series: vec![
                        SparkSeries::new(vec![2.0, 3.0, 5.0, 4.0, 7.0, 6.0, 8.0], t.accent),
                        SparkSeries::new(vec![1.0, 1.0, 2.0, 2.0, 3.0, 2.0, 3.0], t.success),
                    ],
                    max: 10.0,
                },
                220.0,
                32.0,
            ),
            section("Trimmed"),
            caption("One line, cut short where its room ends."),
            container(trimmed(
                "A title that is much too long for the pane it is in",
                13.0,
                t.ink,
            ))
            .width(220),
        ]
        .spacing(16)
        .into()
    }

    fn pickers(&self) -> Element<'_, Msg> {
        let open = self.calendar_open.then(|| {
            calendar(
                self.month,
                Ymd::parse_iso(&self.date),
                // A fixed day, not the clock's, so the golden images hold.
                Ymd::new(2026, 3, 11),
                Msg::Month,
                Msg::Pick,
            )
        });
        let functions = [
            ("sum", "sum(range)"),
            ("sqrt", "sqrt(x)"),
            ("stdev", "stdev(range)"),
        ];
        column![
            section("Date field + calendar"),
            caption("TYPE A DATE OR PICK ONE; TODAY IS RINGED"),
            labeled(
                "Due",
                date_field(
                    "YYYY-MM-DD",
                    &self.date,
                    Msg::Date,
                    Msg::ToggleCalendar,
                    open,
                ),
            ),
            section("Color field"),
            color_field("Highlight", self.color, Msg::Color),
            section("Suggestion list"),
            caption("The autocomplete's list by itself, for a host that places it."),
            container(
                suggestion_list(
                    functions
                        .iter()
                        .map(|(name, hint)| Suggestion::with_hint(*name, *hint))
                        .collect(),
                    Some(self.suggestion),
                    Msg::Suggest,
                )
                .expect("there are suggestions"),
            )
            .width(320),
        ]
        .spacing(16)
        .into()
    }

    fn window_parts(&self) -> Element<'_, Msg> {
        let t = tokens();
        let menus = vec![
            Menu::new(
                "File",
                vec![
                    MenuItem::shortcut("New", "Ctrl N", Msg::Menu(None)),
                    MenuItem::shortcut("Save", "Ctrl S", Msg::Menu(None)),
                    MenuItem::separator(),
                    MenuItem::disabled("Revert"),
                ],
            ),
            Menu::new("Edit", vec![MenuItem::action("Undo", Msg::Menu(None))]),
        ];
        let names = self
            .tabs
            .iter()
            .map(|(name, dirty)| Tab::new(name.clone()).dirty(*dirty))
            .collect();
        // Released anywhere over the strip, a dragged tab is dropped.
        let strip = iced::widget::mouse_area(tabs(
            names,
            self.tab,
            self.hovered,
            Msg::Tab,
            Msg::CloseTab,
            Msg::HoverTab,
            |_| Msg::Nothing,
            Msg::Nothing,
            TabBarStyle {
                highlight_active: true,
                text_size: 13.0,
                filled: true,
            },
        ))
        .on_release(Msg::DropTab);
        let body = container(
            typography::text(format!("…{}…", self.tabs[self.tab].0))
                .size(13)
                .color(t.muted),
        )
        .padding(12)
        .center_x(Length::Fill)
        .height(Length::Fill);
        column![
            section("Menu bar"),
            caption("CLICK A TITLE; CLICK AWAY TO CLOSE"),
            // The bar is a layer over the window, so its panels can hang
            // over what is under it.
            container(menu_bar(menus, self.menu, Msg::Menu)).height(150),
            section("Tabs, status bar"),
            caption("CLICK A TAB · DRAG IT OVER ANOTHER TO REORDER"),
            container(column![strip, body, status_bar("3 files", "Ln 12, Col 4")]).height(120),
        ]
        .spacing(16)
        .into()
    }

    fn overlays(&self) -> Element<'_, Msg> {
        let t = tokens();
        let asked: Element<'_, Msg> = if self.dialog_open {
            dialog(
                screen("Ask again", Msg::Dialog(true)),
                "Delete file-003?",
                "It is removed from the disk, not moved to the trash.",
                vec![
                    button::ghost("Cancel", Msg::Dialog(false)).into(),
                    button::danger("Delete", Msg::Dialog(false)).into(),
                ],
                Msg::Dialog(false),
            )
        } else {
            screen("Ask again", Msg::Dialog(true))
        };
        let shown: Element<'_, Msg> = if self.modal_open {
            modal(
                screen("Show again", Msg::Modal(true)),
                column![
                    section("Exporting"),
                    meter("12 images", "60%", 0.6, t.accent),
                    button::secondary("Hide", Msg::Modal(false)),
                ]
                .spacing(14)
                .width(260),
                Msg::Modal(false),
            )
        } else {
            screen("Show again", Msg::Modal(true))
        };
        let page: Element<'_, Msg> = match self.section {
            0 => labeled("Theme", typography::text("Follow the system").size(13)),
            _ => column![
                shortcut_row("Ctrl N", "New file"),
                shortcut_row("Ctrl S", "Save"),
            ]
            .spacing(10)
            .into(),
        };
        let floating = container(popover(
            card(
                column![
                    caption("SYNC"),
                    row![
                        stat("sent", "138 MB".to_string()),
                        stat("left", "12 MB".to_string()),
                    ]
                    .spacing(28),
                ]
                .spacing(10),
            ),
            Msg::Nothing,
            |_| Msg::Nothing,
        ))
        .width(240);
        column![
            section("Dialog"),
            container(asked).height(200),
            section("Modal"),
            container(shown).height(200),
            section("Settings"),
            container(settings(
                screen("Behind", Msg::Nothing),
                &["Appearance", "Shortcuts"],
                self.section,
                Msg::Section,
                page,
                None,
                Msg::Nothing,
            ))
            .height(260),
            section("Popover"),
            caption("A card over the screen. The host moves and resizes it."),
            container(stack![
                screen("Behind", Msg::Nothing),
                container(floating)
                    .align_right(Length::Fill)
                    .align_bottom(Length::Fill)
                    .padding(12),
            ])
            .height(180),
        ]
        .spacing(16)
        .into()
    }
}

/// What the overlays are drawn over.
fn screen<'a>(label: &str, message: Msg) -> Element<'a, Msg> {
    let edge = tokens().hairline;
    container(button::bordered(label, message))
        .padding(12)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            border: iced::Border {
                color: edge,
                width: 1.0,
                radius: 8.0.into(),
            },
            ..container::Style::default()
        })
        .into()
}

/// Two fonts opened for one part of the screen: iced's generic families, so
/// it depends on none by name.
fn fonts<'a>() -> Element<'a, Msg> {
    let title = section("Typography");
    let _fonts = typography::enter(Fonts {
        body: Some(Font::MONOSPACE),
        heading: Some(Font {
            family: Family::Serif,
            weight: Weight::Bold,
            ..Font::DEFAULT
        }),
    });
    column![
        title,
        header_row("A heading font", "and a body font"),
        labeled(
            "Every component follows",
            text_field("a note", "Bring the long lens", |_| Msg::Nothing),
        ),
        button::primary("Save entry", Msg::Nothing),
    ]
    .spacing(16)
    .into()
}

#[cfg(test)]
#[path = "windowing_tests.rs"]
mod tests;
