//! A small spreadsheet app on the kit's `grid`, and a recording of it being
//! used: ten thousand orders, a total worked out per row, and the sum of
//! whatever is selected in the status bar.
//!
//! Nothing is staged past the pointer drawn on top. Each step sends real
//! pointer, wheel and key events to the grid; what the grid reports goes
//! through [`Sheet::update`], and the next frame is [`Sheet::view`] again.

use std::path::{Path, PathBuf};

use iced::keyboard::key::Named;
use iced::mouse::{self, Button, Event as Mouse, ScrollDelta};
use iced::widget::{canvas, column, container, stack, text_input};
use iced::{Color, Element, Event, Length, Point, Rectangle, Size, Vector};
use rime::format::grouped;
use rime::testing::iced_test::simulator::click;
use rime::testing::{click_at, simulator_on, Backend};
use rime::theme::{self, tokens, Palette};
use rime::widgets::title_bar::HEIGHT as TITLE;
use rime::widgets::{grid, status_bar, CellAlign, GridCell, GridMetrics, GridSelection};

use crate::{save, window, Mode};

const SIZE: Size = Size::new(760.0, 500.0);
const FPS: f64 = 30.0;

const METRICS: GridMetrics = GridMetrics {
    row_height: 28.0,
    column_width: 100.0,
    header_height: 26.0,
    header_width: 52.0,
};

const ROWS: usize = 10_000;
/// The heading row's labels; the columns are A to E.
const COLUMNS: [&str; 5] = ["Item", "Qty", "Price", "Total", "Status"];
const QTY: usize = 1;
const PRICE: usize = 2;
const TOTAL: usize = 3;

const GOODS: [(&str, &str, u64); 8] = [
    ("Rope", "10 m", 18),
    ("Lantern", "brass", 42),
    ("Anchor", "7 kg", 96),
    ("Chart", "1:50,000", 15),
    ("Fender", "pair", 34),
    ("Compass", "", 58),
    ("Oilskin", "large", 120),
    ("Pump", "manual", 65),
];

#[derive(Clone)]
struct Order {
    item: usize,
    qty: u64,
}

#[derive(Clone)]
struct Sheet {
    orders: Vec<Order>,
    offset: Vector,
    selection: Option<GridSelection>,
    widths: Vec<f32>,
    /// The quantity being typed, and its row.
    editing: Option<(usize, String)>,
}

#[derive(Debug, Clone)]
enum Message {
    Scroll(Vector),
    Select(usize, usize, bool),
    Resize(usize, f32),
    Edit(usize, usize),
    Typed(String),
    Commit,
    Nothing,
}

impl Sheet {
    fn new() -> Self {
        Self {
            // Made up, and the same every time.
            orders: (0..ROWS - 1)
                .map(|i| Order {
                    item: (i * 5 + i / 7) % GOODS.len(),
                    qty: 1 + (i as u64 * 7 + i as u64 / 3) % 9,
                })
                .collect(),
            offset: Vector::ZERO,
            selection: None,
            widths: vec![120.0, 80.0, 110.0, 130.0, 218.0],
            editing: None,
        }
    }

    /// The number in a cell, if it has one.
    fn number(&self, row: usize, col: usize) -> Option<u64> {
        let order = self.orders.get(row.checked_sub(1)?)?;
        let price = GOODS[order.item].2;
        match col {
            QTY => Some(order.qty),
            PRICE => Some(price),
            TOTAL => Some(order.qty * price),
            _ => None,
        }
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Scroll(offset) => self.offset = offset,
            Message::Select(row, col, extend) => {
                self.selection = Some(match self.selection {
                    Some(current) if extend => GridSelection {
                        anchor: current.anchor,
                        extent: (row, col),
                    },
                    _ => GridSelection::cell(row, col),
                });
            }
            Message::Resize(col, width) => self.widths[col] = width,
            Message::Edit(row, QTY) if row > 0 => {
                self.editing = Some((row, self.orders[row - 1].qty.to_string()));
            }
            Message::Typed(value) => {
                if let Some((_, typed)) = &mut self.editing {
                    *typed = value;
                }
            }
            Message::Commit => {
                if let Some((row, typed)) = self.editing.take() {
                    if let Ok(qty) = typed.parse() {
                        self.orders[row - 1].qty = qty;
                    }
                }
            }
            Message::Edit(..) | Message::Nothing => {}
        }
    }

    // [page:sheet]
    fn view(&self) -> Element<'_, Message> {
        // Read here: the grid asks for its cells later, as it draws.
        let t = tokens();
        let mut sheet = grid(ROWS, COLUMNS.len(), move |row, col| self.cell(t, row, col))
            .metrics(METRICS)
            .offset(self.offset)
            .selection(self.selection)
            .column_widths(self.widths.clone())
            .on_scroll(Message::Scroll)
            .on_select(Message::Select)
            .on_resize_column(Message::Resize)
            .on_activate(Message::Edit);

        if let Some((row, typed)) = &self.editing {
            sheet = sheet.editor(*row, QTY, editor(typed));
        }
        column![
            container(Element::from(sheet)).height(Length::Fill),
            status_bar("9,999 orders", &self.summary()),
        ]
        .into()
    }
    // [/page:sheet]

    /// What one cell shows; only the cells in view are asked for.
    fn cell(&self, t: Palette, row: usize, col: usize) -> GridCell {
        if row == 0 {
            let cell = GridCell::from(COLUMNS[col])
                .text_color(t.muted)
                .background(t.surface);
            return match col {
                QTY | PRICE | TOTAL => cell.align(CellAlign::Right),
                _ => cell,
            };
        }
        let order = &self.orders[row - 1];
        let (name, detail, _) = GOODS[order.item];
        match (col, self.number(row, col)) {
            (TOTAL, Some(n)) if n >= 500 => {
                GridCell::right(format!("${}.00", grouped(n))).text_color(t.success)
            }
            (PRICE | TOTAL, Some(n)) => GridCell::right(format!("${}.00", grouped(n))),
            (_, Some(n)) => GridCell::right(n.to_string()),
            (0, None) => GridCell::from(name).detail(detail),
            _ if row % 11 == 6 => GridCell::from("Late").text_color(t.danger),
            _ if row % 3 == 1 => GridCell::from("Packed").text_color(t.accent),
            _ => GridCell::from("Sent").text_color(t.muted),
        }
    }

    /// What the status bar says of the selection.
    fn summary(&self) -> String {
        let Some(selection) = self.selection else {
            return String::new();
        };
        let (r0, r1, c0, c1) = selection.bounds();
        let numbers: Vec<u64> = (r0..=r1)
            .flat_map(|r| (c0..=c1).filter_map(move |c| self.number(r, c)))
            .collect();
        match numbers.len() {
            0 => String::new(),
            n => {
                let sum: u64 = numbers.iter().sum();
                format!("Sum {}   Count {}", grouped(sum), grouped(n as u64))
            }
        }
    }
}

/// The field a quantity is typed in, laid over its cell.
fn editor(typed: &str) -> Element<'_, Message> {
    text_input("", typed)
        .on_input(Message::Typed)
        .on_submit(Message::Commit)
        .size(13)
        .padding([5, 6])
        .into()
}

/// What the pointer looks like.
#[derive(Clone, Copy, PartialEq)]
enum Pointer {
    Arrow,
    Resize,
}

/// One picture of the recording, and how many ticks of the clock it lasts.
struct Frame {
    sheet: Sheet,
    at: Point,
    pointer: Pointer,
    ticks: u32,
}

/// Works the sheet, keeping a frame for each thing that changes.
struct Script {
    sheet: Sheet,
    at: Point,
    pointer: Pointer,
    frames: Vec<Frame>,
    /// Where each part starts, in seconds, for the page's chapter buttons.
    chapters: Vec<(&'static str, f64)>,
}

impl Script {
    fn hold(&mut self, ticks: u32) {
        self.frames.push(Frame {
            sheet: self.sheet.clone(),
            at: self.at,
            pointer: self.pointer,
            ticks,
        });
    }

    fn chapter(&mut self, name: &'static str) {
        let ticks: u32 = self.frames.iter().map(|f| f.ticks).sum();
        self.chapters.push((name, f64::from(ticks) / FPS));
    }

    /// The centre of a cell, in the window.
    fn cell(&self, row: usize, col: usize) -> Point {
        let left: f32 = self.sheet.widths[..col].iter().sum();
        Point::new(
            METRICS.header_width + left + self.sheet.widths[col] / 2.0 - self.sheet.offset.x,
            self.row_y(row),
        )
    }

    fn row_y(&self, row: usize) -> f32 {
        let below = (row as f32 + 0.5) * METRICS.row_height - self.sheet.offset.y;
        TITLE + METRICS.header_height + below
    }

    /// The column headers' height, over `x`.
    fn header(&self, x: f32) -> Point {
        Point::new(x, TITLE + METRICS.header_height / 2.0)
    }

    /// Points on the way from here to `to`, easing in and out.
    fn path(&self, to: Point, ticks: u32) -> Vec<Point> {
        let from = self.at;
        (1..=ticks)
            .map(|i| from + (to - from) * ease(i as f32 / ticks as f32))
            .collect()
    }

    fn glide(&mut self, to: Point, ticks: u32) {
        for at in self.path(to, ticks) {
            self.at = at;
            self.hold(1);
        }
    }

    /// Act on the view as it stands, and return what it says happened.
    fn emitted(
        &self,
        act: impl FnOnce(&mut rime::testing::iced_test::Simulator<'_, Message>),
    ) -> Vec<Message> {
        let mut ui = simulator_on(Backend::Software, SIZE, framed(&self.sheet));
        act(&mut ui);
        ui.into_messages().collect()
    }

    fn apply(&mut self, messages: Vec<Message>) {
        assert!(!messages.is_empty(), "the sheet did not react");
        for message in messages {
            self.sheet.update(message);
        }
    }

    /// Press here, drag to `to`, and let go. The grid keeps a drag in its own
    /// state, so one view takes the whole of it; how far the messages have
    /// got at each point comes from dragging that far and looking.
    fn drag(&mut self, to: Point, ticks: u32) {
        let path = self.path(to, ticks);
        let steps: Vec<Vec<Message>> = (0..=path.len())
            .map(|n| {
                self.emitted(|ui| {
                    ui.point_at(self.at);
                    let _ = ui.simulate([Event::Mouse(Mouse::ButtonPressed(Button::Left))]);
                    for position in &path[..n] {
                        ui.point_at(*position);
                        let moved = Mouse::CursorMoved {
                            position: *position,
                        };
                        let _ = ui.simulate([Event::Mouse(moved)]);
                    }
                    let _ = ui.simulate([Event::Mouse(Mouse::ButtonReleased(Button::Left))]);
                })
            })
            .collect();
        assert!(!steps[path.len()].is_empty(), "the drag did nothing");
        let mut seen = 0;
        for (n, messages) in steps.into_iter().enumerate() {
            let so_far = messages.len();
            for message in messages.into_iter().skip(seen) {
                self.sheet.update(message);
            }
            seen = so_far;
            if n > 0 {
                self.at = path[n - 1];
            }
            self.hold(1);
        }
    }

    fn click(&mut self) {
        let at = self.at;
        let messages = self.emitted(|ui| click_at(ui, at));
        self.apply(messages);
    }

    fn double_click(&mut self) {
        let at = self.at;
        let messages = self.emitted(|ui| {
            click_at(ui, at);
            let _ = ui.simulate(click());
        });
        self.apply(messages);
    }

    /// One key in the cell's editor, on a fresh view, as the event loop has it.
    fn key(&mut self, press: impl FnOnce(&mut rime::testing::iced_test::Simulator<'_, Message>)) {
        let field = self.editor_at().expect("a cell is being edited");
        let messages = self.emitted(|ui| {
            click_at(ui, field);
            ui.tap_key(Named::End);
            press(ui);
        });
        self.apply(messages);
    }

    fn editor_at(&self) -> Option<Point> {
        self.sheet
            .editing
            .as_ref()
            .map(|(row, _)| self.cell(*row, QTY))
    }

    fn wheel(&mut self, pixels: f32) {
        let at = self.at;
        let messages = self.emitted(|ui| {
            ui.point_at(at);
            let delta = ScrollDelta::Pixels { x: 0.0, y: -pixels };
            let _ = ui.simulate([Event::Mouse(Mouse::WheelScrolled { delta })]);
        });
        self.apply(messages);
        self.hold(1);
    }
}

fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// The session: select, edit, resize, take a whole column, scroll.
fn script() -> Script {
    let mut s = Script {
        sheet: Sheet::new(),
        at: Point::new(610.0, 330.0),
        pointer: Pointer::Arrow,
        frames: Vec::new(),
        chapters: Vec::new(),
    };

    s.chapter("Select");
    s.hold(12);
    s.glide(s.cell(2, 0), 20);
    s.hold(4);
    s.drag(s.cell(7, QTY), 30);
    s.hold(40);

    s.chapter("Edit");
    s.glide(s.cell(4, QTY), 18);
    s.double_click();
    s.hold(16);
    s.key(|ui| {
        ui.tap_key(Named::Backspace);
    });
    s.hold(7);
    for digit in ["1", "2"] {
        s.key(|ui| {
            ui.typewrite(digit);
        });
        s.hold(9);
    }
    s.hold(8);
    s.key(|ui| {
        ui.tap_key(Named::Enter);
    });
    s.hold(45);

    s.chapter("Resize");
    let border = METRICS.header_width + s.sheet.widths[0];
    s.glide(s.header(border), 18);
    s.pointer = Pointer::Resize;
    s.hold(8);
    s.drag(s.header(border + 48.0), 22);
    s.pointer = Pointer::Arrow;
    s.hold(24);

    s.chapter("Whole column");
    s.glide(s.header(s.cell(0, TOTAL).x), 18);
    s.click();
    s.hold(45);

    s.chapter("Scroll");
    s.glide(s.cell(8, PRICE), 14);
    let ticks = 80;
    for i in 1..=ticks {
        let t = i as f32 / ticks as f32;
        s.wheel(4.0 + 2_600.0 * (t * std::f32::consts::PI).sin().powi(2));
    }
    s.hold(50);
    s
}

/// The sheet in its window.
fn framed(sheet: &Sheet) -> Element<'_, Message> {
    window("Orders", 0.0, Message::Nothing, sheet.view())
}

/// The pointer, drawn over everything: a headless render has none.
struct Cursor(Point, Pointer);

impl<M> canvas::Program<M> for Cursor {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let outline: &[(f32, f32)] = match self.1 {
            Pointer::Arrow => &[
                (0.0, 0.0),
                (0.0, 16.0),
                (3.8, 12.6),
                (6.4, 18.4),
                (9.0, 17.2),
                (6.5, 11.6),
                (11.4, 11.4),
            ],
            Pointer::Resize => &[
                (-10.0, 0.0),
                (-5.0, -5.0),
                (-5.0, -1.5),
                (5.0, -1.5),
                (5.0, -5.0),
                (10.0, 0.0),
                (5.0, 5.0),
                (5.0, 1.5),
                (-5.0, 1.5),
                (-5.0, 5.0),
            ],
        };
        let shape = canvas::Path::new(|path| {
            for (i, (x, y)) in outline.iter().enumerate() {
                let point = self.0 + Vector::new(*x, *y);
                if i == 0 {
                    path.move_to(point);
                } else {
                    path.line_to(point);
                }
            }
            path.close();
        });
        frame.stroke(
            &shape,
            canvas::Stroke::default()
                .with_color(Color::WHITE)
                .with_width(2.5),
        );
        frame.fill(&shape, Color::BLACK);
        vec![frame.into_geometry()]
    }
}

/// Draw the session's frames in each mode under `frames`, with a list of how
/// long each lasts (`scripts/site-shots.sh` has ffmpeg join them), and write where its parts start to `chapters`.
pub fn record(modes: &[Mode], frames: &Path, chapters: &Path) {
    let script = script();

    let parts: Vec<String> = script
        .chapters
        .iter()
        .map(|(name, at)| format!("  {{ \"name\": \"{name}\", \"at\": {at:.3} }}"))
        .collect();
    std::fs::create_dir_all(chapters.parent().expect("a folder")).expect("the data folder");
    std::fs::write(chapters, format!("[\n{}\n]\n", parts.join(",\n"))).expect("the chapters");

    // The palette channel is per thread, so the modes can be drawn at once.
    std::thread::scope(|threads| {
        for mode in modes {
            let (script, folder) = (&script, frames.join(mode.stem));
            threads.spawn(move || draw(script, *mode, &folder));
        }
    });
}

fn draw(script: &Script, mode: Mode, folder: &Path) {
    let _ = std::fs::remove_dir_all(folder);
    std::fs::create_dir_all(folder).expect("the frames' folder");
    let _scope = theme::enter(mode.palette);
    let theme = mode.palette.surface_theme(mode.name);
    let mut list = String::new();
    for (i, frame) in script.frames.iter().enumerate() {
        let name = PathBuf::from(format!("{i:04}.png"));
        let pointer = canvas(Cursor(frame.at, frame.pointer))
            .width(Length::Fill)
            .height(Length::Fill);
        let view: Element<'_, Message> = stack![framed(&frame.sheet), pointer].into();
        let mut ui = simulator_on(Backend::Gpu, SIZE, view);
        if let Some((row, _)) = &frame.sheet.editing {
            // Focus it, so its caret shows.
            let x = METRICS.header_width + frame.sheet.widths[0] + 20.0;
            let y = TITLE + METRICS.header_height + (*row as f32 + 0.5) * METRICS.row_height;
            click_at(&mut ui, Point::new(x, y));
            ui.tap_key(Named::End);
        }
        save(&mut ui, &folder.join(&name), &theme);
        let seconds = f64::from(frame.ticks) / FPS;
        list += &format!("file '{}'\nduration {seconds:.4}\n", name.display());
        if i + 1 == script.frames.len() {
            // ffmpeg drops the last duration unless the file is named again.
            list += &format!("file '{}'\n", name.display());
        }
    }
    std::fs::write(folder.join("frames.txt"), list).expect("the list of frames");
    println!("{}: {} frames", folder.display(), script.frames.len());
}
