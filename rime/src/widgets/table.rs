//! A plain, virtualized data table — a header row + a scrolling body, with
//! whole-*row* selection/highlight. The general-purpose "list of records"
//! counterpart to [`grid`](super::grid)'s spreadsheet semantics (per-cell
//! selection, an inline cell editor, resizable columns, column-letter/
//! row-number chrome). Reach for `table` for anything that reads as rows of
//! text — logs, search results, file lists — and `grid` only when you
//! actually need spreadsheet behavior.
//!
//! Virtualized like `grid` (cost bounded by the viewport, not the row count)
//! since a table can reasonably hold thousands of rows (e.g. terminal
//! scrollback). **State stays with the caller** (the rime rule): `offset` and
//! `selected` are inputs, not fields the widget mutates — a click reports the
//! row via `on_select`, a double-click via `on_activate` (on a column's
//! header, via `on_header_activate`), a right-click via
//! `on_right_click` (e.g. to anchor a copy/clear context menu); the host
//! stores whatever it needs and passes it back next render.
//!
//! **Resizing.** With [`Table::on_resize`], a column's right edge in the
//! header drags: the table reports the width asked for (never under
//! [`MIN_COLUMN_WIDTH`]) as the pointer moves. A fill column's edge drags
//! too: it takes its width from what the fixed columns leave, so the column
//! after it is the one resized, the other way, and [`Table::on_resize_end`]
//! when it is let go, so the host can show the width live and keep it
//! once. The widths stay the host's: it passes them back in the columns.
//!
//! **Reordering.** With [`Table::on_move`], a row pressed and dragged more
//! than [`DRAG_THRESHOLD`] up or down shows where it would go, and dropped
//! reports `(from, to)`: the row, and the place it should take. The table
//! moves nothing itself; the host reorders its rows and passes them back.

use std::time::Instant;

use iced::advanced::layout::{Layout, Limits, Node};
use iced::advanced::text::{self, Text};
use iced::advanced::widget::{tree, Tree};
use iced::advanced::{renderer, Clipboard, Shell, Widget};
use iced::{
    alignment, keyboard, mouse, Background, Border, Color, Element, Event, Font, Length, Pixels,
    Point, Rectangle, Shadow, Size,
};

use super::grid::CellAlign;

/// The window (in seconds) within which a second click on the same row counts
/// as a double-click and fires `on_activate`, not another `on_select`.
const DOUBLE_CLICK_SECS: f32 = 0.4;
const TEXT_SIZE: f32 = 13.0;
const CELL_PAD: f32 = 8.0;
/// How far either side of a column's edge, in the header, starts a resize.
pub const RESIZE_GRIP: f32 = 4.0;
/// How far a pressed row moves before it is being dragged, not clicked.
pub const DRAG_THRESHOLD: f32 = 4.0;
/// How far every other row is shaded toward the ink.
const STRIPE: f32 = 0.045;
/// The width of the accent mark at the start of the selected row.
const SELECTED_MARK: f32 = 3.0;

/// The least a fill column keeps, when fixed columns crowd it.
pub const FILL_MIN: f32 = 80.0;
/// The narrowest a resize makes a column.
pub const MIN_COLUMN_WIDTH: f32 = 24.0;

/// A column's width: a fixed pixel width, or a share of whatever's left after
/// the fixed columns (evenly split among every `Fill` column — typically
/// there's just one, stretching to the table's width).
#[derive(Debug, Clone, Copy)]
pub enum ColumnWidth {
    Fixed(f32),
    Fill,
}

#[derive(Debug, Clone)]
pub struct TableColumn {
    pub header: String,
    pub width: ColumnWidth,
    pub align: CellAlign,
}

impl TableColumn {
    pub fn fixed(header: impl Into<String>, width: f32) -> Self {
        Self {
            header: header.into(),
            width: ColumnWidth::Fixed(width),
            align: CellAlign::Left,
        }
    }

    /// A column that stretches to fill the width left over after the fixed
    /// columns — the common case for a single "the rest of the row" column.
    pub fn fill(header: impl Into<String>) -> Self {
        Self {
            header: header.into(),
            width: ColumnWidth::Fill,
            align: CellAlign::Left,
        }
    }

    pub fn align(mut self, align: CellAlign) -> Self {
        self.align = align;
        self
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TableMetrics {
    pub row_height: f32,
    /// The header row's height; `0.0` omits the header entirely.
    pub header_height: f32,
}

impl Default for TableMetrics {
    fn default() -> Self {
        Self {
            row_height: 22.0,
            header_height: 26.0,
        }
    }
}

/// Widget-internal transient state: the last click's time + row (for double-click
/// detection, mirrors `grid`'s `State`) and the live keyboard modifiers (so a
/// Ctrl+click — macOS's secondary-click convention, which arrives as a *left*
/// press with Control held, never a real right button — can be treated as a
/// right-click; see the `ButtonPressed(Left)` arm in `update`).
#[derive(Default)]
struct State {
    last_click: Option<(Instant, usize)>,
    /// The last click on a header: when, and which column.
    last_header: Option<(Instant, usize)>,
    modifiers: keyboard::Modifiers,
    /// A column being resized: which, where the press was, its width then,
    /// and which way it grows as the pointer goes right (-1 for the column
    /// after a fill column's edge).
    resizing: Option<(usize, f32, f32, f32)>,
    /// A row pressed: which, the pointer's height then (in the body's
    /// content, scroll included), and once it moves, the row it would
    /// take.
    pressed: Option<(usize, f32, Option<usize>)>,
}

type CellFn<'a> = Box<dyn Fn(usize, usize) -> String + 'a>;
type CellColorFn<'a> = Box<dyn Fn(usize, usize) -> Option<Color> + 'a>;
type ScrollFn<'a, Message> = Box<dyn Fn(f32) -> Message + 'a>;
type SelectFn<'a, Message> = Box<dyn Fn(usize) -> Message + 'a>;
type ActivateFn<'a, Message> = Box<dyn Fn(usize) -> Message + 'a>;
type ResizeFn<'a, Message> = Box<dyn Fn(usize, f32) -> Message + 'a>;
type ResizeEndFn<'a, Message> = Box<dyn Fn() -> Message + 'a>;
type MoveFn<'a, Message> = Box<dyn Fn(usize, usize) -> Message + 'a>;

/// The table widget. Build it with [`table`] and chain the setters; it
/// converts into an [`Element`] via `From`.
pub struct Table<'a, Message> {
    rows: usize,
    columns: Vec<TableColumn>,
    cell: CellFn<'a>,
    cell_color: Option<CellColorFn<'a>>,
    metrics: TableMetrics,
    offset: f32,
    selected: Option<usize>,
    palette: crate::theme::Palette,
    font: Option<Font>,
    /// The column headings' font (the typography's heading font).
    heading_font: Option<Font>,
    on_scroll: Option<ScrollFn<'a, Message>>,
    on_select: Option<SelectFn<'a, Message>>,
    on_activate: Option<ActivateFn<'a, Message>>,
    on_header_activate: Option<ActivateFn<'a, Message>>,
    on_right_click: Option<SelectFn<'a, Message>>,
    on_resize: Option<ResizeFn<'a, Message>>,
    on_resize_end: Option<ResizeEndFn<'a, Message>>,
    on_move: Option<MoveFn<'a, Message>>,
    background: Option<Color>,
    width: Length,
    height: Length,
}

/// A virtualized table of `rows` × `columns.len()`, drawing each visible cell's
/// text from `cell(row, col)`. Captures the palette at build time (per the
/// rime rule), so its colors are fixed the moment `view()` runs.
pub fn table<'a, Message>(
    rows: usize,
    columns: Vec<TableColumn>,
    cell: impl Fn(usize, usize) -> String + 'a,
) -> Table<'a, Message> {
    Table {
        rows,
        columns,
        cell: Box::new(cell),
        cell_color: None,
        metrics: TableMetrics::default(),
        offset: 0.0,
        selected: None,
        palette: ground(),
        // The typography's fonts, captured now: iced draws later.
        font: crate::typography::fonts().body,
        heading_font: crate::typography::fonts().heading(),
        on_scroll: None,
        on_select: None,
        on_activate: None,
        on_header_activate: None,
        on_right_click: None,
        on_resize: None,
        on_resize_end: None,
        on_move: None,
        background: None,
        width: Length::Fill,
        height: Length::Fill,
    }
}

impl<'a, Message> Table<'a, Message> {
    pub fn metrics(mut self, metrics: TableMetrics) -> Self {
        self.metrics = metrics;
        self
    }

    /// The vertical scroll offset in pixels (caller-owned).
    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = offset;
        self
    }

    /// An optional per-cell text color. Return `Some(color)` to override a cell's
    /// text color (e.g. to grade a value by threshold), or `None` to leave it the
    /// default `ink`. Called for each visible cell at draw time.
    pub fn cell_color(mut self, f: impl Fn(usize, usize) -> Option<Color> + 'a) -> Self {
        self.cell_color = Some(Box::new(f));
        self
    }

    /// The selected row, highlighted with an accent tint.
    pub fn selected(mut self, row: Option<usize>) -> Self {
        self.selected = row;
        self
    }

    /// Override the default UI font — e.g. a monospace face for tabular data
    /// where columns need to line up (log lines, code, numbers).
    pub fn font(mut self, font: Font) -> Self {
        self.font = Some(font);
        self
    }

    /// Fires with the new clamped offset when the wheel scrolls over the table.
    pub fn on_scroll(mut self, f: impl Fn(f32) -> Message + 'a) -> Self {
        self.on_scroll = Some(Box::new(f));
        self
    }

    /// Fires `row` on a single click.
    pub fn on_select(mut self, f: impl Fn(usize) -> Message + 'a) -> Self {
        self.on_select = Some(Box::new(f));
        self
    }

    /// Fires `row` on a double-click (the host's cue to e.g. copy that row).
    pub fn on_activate(mut self, f: impl Fn(usize) -> Message + 'a) -> Self {
        self.on_activate = Some(Box::new(f));
        self
    }

    /// Fires `column` on a double-click on its header, off its resize
    /// edge (the host's cue to e.g. sort by that column).
    pub fn on_header_activate(mut self, f: impl Fn(usize) -> Message + 'a) -> Self {
        self.on_header_activate = Some(Box::new(f));
        self
    }

    /// Fires `row` on a right-click (the host's cue to open a context menu
    /// anchored at that row, e.g. copy/clear).
    pub fn on_right_click(mut self, f: impl Fn(usize) -> Message + 'a) -> Self {
        self.on_right_click = Some(Box::new(f));
        self
    }

    /// Let fixed columns be resized by dragging their right edge in the
    /// header: `f(column, width)` as the pointer moves.
    pub fn on_resize(mut self, f: impl Fn(usize, f32) -> Message + 'a) -> Self {
        self.on_resize = Some(Box::new(f));
        self
    }

    /// What to say when a resize is let go.
    pub fn on_resize_end(mut self, f: impl Fn() -> Message + 'a) -> Self {
        self.on_resize_end = Some(Box::new(f));
        self
    }

    /// Let rows be dragged to another place: `f(from, to)` when one is
    /// dropped somewhere new.
    pub fn on_move(mut self, f: impl Fn(usize, usize) -> Message + 'a) -> Self {
        self.on_move = Some(Box::new(f));
        self
    }

    /// What the table is drawn on: the palette's background unless said;
    /// a table inside a raised pane passes the pane's colour.
    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// Resolved `(left_x, width)` per column for `available_width` — fixed
    /// columns keep their width; the rest splits evenly among `Fill` columns.
    fn column_layout(&self, available_width: f32) -> Vec<(f32, f32)> {
        let fixed_total: f32 = self
            .columns
            .iter()
            .filter_map(|c| match c.width {
                ColumnWidth::Fixed(w) => Some(w),
                ColumnWidth::Fill => None,
            })
            .sum();
        let fill_count = self
            .columns
            .iter()
            .filter(|c| matches!(c.width, ColumnWidth::Fill))
            .count();
        // When the fixed columns would leave a fill column less than its
        // least (or run past the edge), they give way in proportion, never
        // under MIN_COLUMN_WIDTH, so every column stays in view.
        let reserved = FILL_MIN * fill_count as f32;
        let room = (available_width - reserved).max(0.0);
        let scale = if fixed_total > room && fixed_total > 0.0 {
            room / fixed_total
        } else {
            1.0
        };
        let fixed_drawn: f32 = self
            .columns
            .iter()
            .filter_map(|c| match c.width {
                ColumnWidth::Fixed(w) => Some((w * scale).max(MIN_COLUMN_WIDTH)),
                ColumnWidth::Fill => None,
            })
            .sum();
        let fill_width = if fill_count > 0 {
            ((available_width - fixed_drawn) / fill_count as f32).max(0.0)
        } else {
            0.0
        };
        let mut x = 0.0;
        self.columns
            .iter()
            .map(|c| {
                let w = match c.width {
                    ColumnWidth::Fixed(w) => (w * scale).max(MIN_COLUMN_WIDTH),
                    ColumnWidth::Fill => fill_width,
                };
                let left = x;
                x += w;
                (left, w)
            })
            .collect()
    }

    /// The edge in the header under bounds-relative `position`, when
    /// resizing is on: the fixed column it resizes, and which way (1.0 for
    /// a fixed column's own edge, -1.0 for the column after a fill
    /// column's edge, which gives the room the fill column takes).
    fn grip_at(&self, bounds: Rectangle, position: Point) -> Option<(usize, f32)> {
        if self.on_resize.is_none() || position.y < 0.0 || position.y > self.metrics.header_height {
            return None;
        }
        let layout = self.column_layout(bounds.width);
        let i = layout
            .iter()
            .position(|(left, width)| (position.x - (left + width)).abs() <= RESIZE_GRIP)?;
        match self.columns[i].width {
            ColumnWidth::Fixed(_) => Some((i, 1.0)),
            ColumnWidth::Fill => match self.columns.get(i + 1).map(|c| c.width) {
                Some(ColumnWidth::Fixed(_)) => Some((i + 1, -1.0)),
                _ => None,
            },
        }
    }

    /// The scrolling body — below the header strip, full width.
    fn body(&self, bounds: Rectangle) -> Rectangle {
        Rectangle {
            x: bounds.x,
            y: bounds.y + self.metrics.header_height,
            width: bounds.width,
            height: (bounds.height - self.metrics.header_height).max(0.0),
        }
    }

    fn max_offset(&self, body: Rectangle) -> f32 {
        (self.rows as f32 * self.metrics.row_height - body.height).max(0.0)
    }

    fn clamped_offset(&self, body: Rectangle) -> f32 {
        self.offset.clamp(0.0, self.max_offset(body))
    }

    /// The half-open row range to draw for the body window at `offset`, plus a
    /// 2-row trailing overscan so a fast scroll never flashes an unpainted edge.
    fn visible_rows(&self, body: Rectangle, offset: f32) -> (usize, usize) {
        let first = (offset / self.metrics.row_height).floor() as usize;
        let count = (body.height / self.metrics.row_height).ceil() as usize + 2;
        (first.min(self.rows), (first + count).min(self.rows))
    }

    /// The row under body-relative `position`, if any (clamps to `None` above
    /// the body, at the bottom overscan, or past the last row).
    fn row_at(&self, offset: f32, position: Point) -> Option<usize> {
        if position.y < 0.0 {
            return None;
        }
        let row = ((position.y + offset) / self.metrics.row_height).floor() as usize;
        (row < self.rows).then_some(row)
    }
}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer> for Table<'_, Message>
where
    Renderer: text::Renderer<Font = Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, self.height)
    }

    fn layout(&mut self, _tree: &mut Tree, _renderer: &Renderer, limits: &Limits) -> Node {
        Node::new(limits.resolve(self.width, self.height, Size::ZERO))
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let body = self.body(bounds);
        let state = tree.state.downcast_mut::<State>();

        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                state.modifiers = *modifiers;
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                if !cursor.is_over(bounds) {
                    return;
                }
                let Some(on_scroll) = &self.on_scroll else {
                    return;
                };
                let dy = match delta {
                    mouse::ScrollDelta::Lines { y, .. } => y * self.metrics.row_height,
                    mouse::ScrollDelta::Pixels { y, .. } => *y,
                };
                let current = self.clamped_offset(body);
                let max = self.max_offset(body);
                let next = (current - dy).clamp(0.0, max);
                if next != current {
                    shell.publish(on_scroll(next));
                    shell.request_redraw();
                }
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::CursorMoved { position })
                if self.on_move.is_some() && state.pressed.is_some() =>
            {
                let offset = self.clamped_offset(body);
                let y = position.y - body.y + offset;
                if let Some((_, from, target)) = &mut state.pressed {
                    if target.is_some() || (y - *from).abs() > DRAG_THRESHOLD {
                        let over = (y / self.metrics.row_height).floor().max(0.0) as usize;
                        *target = Some(over.min(self.rows.saturating_sub(1)));
                        shell.request_redraw();
                        shell.capture_event();
                    }
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                if let (Some((column, from, width, sign)), Some(on_resize)) =
                    (state.resizing, &self.on_resize)
                {
                    let wanted = (width + sign * (position.x - from)).max(MIN_COLUMN_WIDTH);
                    shell.publish(on_resize(column, wanted));
                    shell.request_redraw();
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if let Some((row, _, Some(to))) = state.pressed.take() {
                    if let (true, Some(on_move)) = (row != to, &self.on_move) {
                        shell.publish(on_move(row, to));
                    }
                    shell.request_redraw();
                    shell.capture_event();
                }
                if state.resizing.take().is_some() {
                    if let Some(on_end) = &self.on_resize_end {
                        shell.publish(on_end());
                    }
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                if cursor
                    .position_in(bounds)
                    .and_then(|p| self.grip_at(bounds, p))
                    .is_some() =>
            {
                let at = cursor.position_in(bounds).unwrap_or_default();
                if let (Some((column, sign)), Some(position)) =
                    (self.grip_at(bounds, at), cursor.position())
                {
                    let width = self.column_layout(bounds.width)[column].1;
                    state.resizing = Some((column, position.x, width, sign));
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                if cursor
                    .position_in(bounds)
                    .is_some_and(|p| p.y < self.metrics.header_height) =>
            {
                let at = cursor.position_in(bounds).unwrap_or_default();
                let Some(column) = self
                    .column_layout(bounds.width)
                    .iter()
                    .position(|(left, width)| at.x >= *left && at.x < left + width)
                else {
                    return;
                };
                let now = Instant::now();
                let is_double = state.last_header.is_some_and(|(when, c)| {
                    c == column && now.duration_since(when).as_secs_f32() < DOUBLE_CLICK_SECS
                });
                if is_double {
                    state.last_header = None;
                    if let Some(on_header_activate) = &self.on_header_activate {
                        shell.publish(on_header_activate(column));
                        shell.request_redraw();
                        shell.capture_event();
                    }
                } else {
                    state.last_header = Some((now, column));
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let Some(position) = cursor.position_in(body) else {
                    return;
                };
                let offset = self.clamped_offset(body);
                let Some(row) = self.row_at(offset, position) else {
                    return;
                };
                // Ctrl+click is macOS's secondary-click gesture (Control held on a
                // *left* press, never a real right button) — treat it exactly like
                // `ButtonPressed(Right)` below rather than also selecting/toggling.
                if state.modifiers.control() {
                    if let Some(on_right_click) = &self.on_right_click {
                        shell.publish(on_right_click(row));
                        shell.request_redraw();
                        shell.capture_event();
                    }
                    return;
                }
                let now = Instant::now();
                let is_double = state.last_click.is_some_and(|(when, r)| {
                    r == row && now.duration_since(when).as_secs_f32() < DOUBLE_CLICK_SECS
                });
                if is_double {
                    state.last_click = None;
                    if let Some(on_activate) = &self.on_activate {
                        shell.publish(on_activate(row));
                        shell.request_redraw();
                        shell.capture_event();
                    }
                } else {
                    state.last_click = Some((now, row));
                    if self.on_move.is_some() {
                        state.pressed = Some((row, position.y + offset, None));
                    }
                    if let Some(on_select) = &self.on_select {
                        shell.publish(on_select(row));
                        shell.request_redraw();
                        shell.capture_event();
                    }
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) => {
                let Some(position) = cursor.position_in(body) else {
                    return;
                };
                let offset = self.clamped_offset(body);
                let Some(row) = self.row_at(offset, position) else {
                    return;
                };
                if let Some(on_right_click) = &self.on_right_click {
                    shell.publish(on_right_click(row));
                    shell.request_redraw();
                    shell.capture_event();
                }
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        let bounds = layout.bounds();
        let resizing = tree.state.downcast_ref::<State>().resizing.is_some();
        let on_grip = cursor
            .position_in(bounds)
            .and_then(|p| self.grip_at(bounds, p))
            .is_some();
        if resizing || on_grip {
            mouse::Interaction::ResizingHorizontally
        } else if cursor.is_over(self.body(bounds)) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::None
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let body = self.body(bounds);
        let offset = self.clamped_offset(body);
        let palette = self.palette;
        let metrics = self.metrics;
        let font = self.font.unwrap_or_else(|| renderer.default_font());
        let heading_font = self.heading_font.unwrap_or(font);
        let cols = self.column_layout(bounds.width);

        fill(renderer, bounds, self.background.unwrap_or(palette.bg));

        if metrics.header_height > 0.0 {
            let header_rect = Rectangle {
                x: bounds.x,
                y: bounds.y,
                width: bounds.width,
                height: metrics.header_height,
            };
            fill(renderer, header_rect, palette.surface);
            for (col, (left, width)) in self.columns.iter().zip(cols.iter()) {
                let rect = Rectangle {
                    x: bounds.x + left,
                    y: bounds.y,
                    width: *width,
                    height: metrics.header_height,
                };
                draw_text(
                    renderer,
                    &col.header,
                    rect,
                    col.align,
                    palette.muted,
                    heading_font,
                );
            }
            // A line between each two headings (only there: the rows stay
            // clean), so the columns read as columns, and their edges can
            // be found to drag.
            for (left, width) in cols.iter().take(cols.len().saturating_sub(1)) {
                fill(
                    renderer,
                    Rectangle {
                        x: (bounds.x + left + width).floor(),
                        y: bounds.y + 6.0,
                        width: 1.0,
                        height: (metrics.header_height - 12.0).max(0.0),
                    },
                    palette.hairline,
                );
            }
            hline(
                renderer,
                bounds.x,
                bounds.x + bounds.width,
                bounds.y + metrics.header_height,
                palette.hairline,
            );
        }

        let (row0, row1) = self.visible_rows(body, offset);
        // Where a dragged row would go: a line above the row it would
        // take, or below it when moving down.
        let drop_line = match tree.state.downcast_ref::<State>().pressed {
            Some((row, _, Some(to))) if row != to => {
                let edge = if to > row { to + 1 } else { to };
                Some(body.y + edge as f32 * metrics.row_height - offset)
            }
            _ => None,
        };
        renderer.with_layer(body, |renderer| {
            for row in row0..row1 {
                let y = body.y + row as f32 * metrics.row_height - offset;
                let row_rect = Rectangle {
                    x: bounds.x,
                    y,
                    width: bounds.width,
                    height: metrics.row_height,
                };
                // Every other row a shade off the background, so the eye
                // follows a row across; the selected row a deeper shade of
                // the accent, marked at its start, so it holds the focus.
                let ground = self.background.unwrap_or(palette.bg);
                if self.selected == Some(row) {
                    fill(
                        renderer,
                        row_rect,
                        crate::theme::mix(ground, palette.accent, 0.30),
                    );
                    fill(
                        renderer,
                        Rectangle {
                            width: SELECTED_MARK,
                            ..row_rect
                        },
                        palette.accent,
                    );
                } else if row % 2 == 1 {
                    fill(
                        renderer,
                        row_rect,
                        crate::theme::mix(ground, palette.ink, STRIPE),
                    );
                }
                for (col_idx, (left, width)) in cols.iter().enumerate() {
                    let text = (self.cell)(row, col_idx);
                    if text.is_empty() {
                        continue;
                    }
                    let rect = Rectangle {
                        x: bounds.x + left,
                        y,
                        width: *width,
                        height: metrics.row_height,
                    };
                    let align = self
                        .columns
                        .get(col_idx)
                        .map(|c| c.align)
                        .unwrap_or_default();
                    let color = self
                        .cell_color
                        .as_ref()
                        .and_then(|f| f(row, col_idx))
                        .unwrap_or(palette.ink);
                    draw_text(renderer, &text, rect, align, color, font);
                }
            }
            if let Some(y) = drop_line {
                fill(
                    renderer,
                    Rectangle {
                        x: bounds.x,
                        y: y - 1.0,
                        width: bounds.width,
                        height: 2.0,
                    },
                    palette.accent,
                );
            }
        });
    }
}

impl<'a, Message, Theme, Renderer> From<Table<'a, Message>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: text::Renderer<Font = Font>,
{
    fn from(table: Table<'a, Message>) -> Self {
        Element::new(table)
    }
}

/// The active palette, its `bg` (what the cells are drawn on) the fill the
/// active chrome gives to what is read: white on a retro window's gray.
fn ground() -> crate::theme::Palette {
    let p = crate::theme::tokens();
    crate::theme::Palette {
        bg: crate::theme::chrome().field(p.bg),
        ..p
    }
}

fn fill<Renderer: renderer::Renderer>(renderer: &mut Renderer, bounds: Rectangle, color: Color) {
    renderer.fill_quad(
        renderer::Quad {
            bounds,
            border: Border::default(),
            shadow: Shadow::default(),
            snap: true,
        },
        Background::Color(color),
    );
}

fn hline<Renderer: renderer::Renderer>(
    renderer: &mut Renderer,
    x0: f32,
    x1: f32,
    y: f32,
    color: Color,
) {
    fill(
        renderer,
        Rectangle {
            x: x0,
            y,
            width: (x1 - x0).max(0.0),
            height: 1.0,
        },
        color,
    );
}

/// How wide `content` is, set in the table's text.
/// How wide `content` is, on one line, at `size`.
pub(crate) fn width_at<Renderer: text::Renderer>(
    content: &str,
    font: Renderer::Font,
    size: f32,
) -> f32 {
    use iced::advanced::text::Paragraph as _;
    Renderer::Paragraph::with_text(Text {
        content,
        bounds: Size::INFINITE,
        size: Pixels(size),
        line_height: text::LineHeight::default(),
        font,
        align_x: text::Alignment::Left,
        align_y: alignment::Vertical::Center,
        shaping: text::Shaping::Advanced,
        wrapping: text::Wrapping::None,
    })
    .min_width()
}

/// `content`, or as much of it as fits in `room` followed by `…`.
fn fit<Renderer: text::Renderer>(content: &str, room: f32, font: Renderer::Font) -> String {
    fit_at::<Renderer>(content, room, font, TEXT_SIZE)
}

/// [`fit`] at any size.
pub(crate) fn fit_at<Renderer: text::Renderer>(
    content: &str,
    room: f32,
    font: Renderer::Font,
    size: f32,
) -> String {
    let width_of = |c: &str, f| width_at::<Renderer>(c, f, size);
    if width_of(content, font) <= room {
        return content.to_string();
    }
    let chars: Vec<char> = content.chars().collect();
    // The longest prefix that fits with the ellipsis: a binary search.
    let (mut lo, mut hi) = (0, chars.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let candidate: String = chars[..mid]
            .iter()
            .collect::<String>()
            .trim_end()
            .to_string()
            + "…";
        if width_of(&candidate, font) <= room {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    if lo == 0 {
        return String::new();
    }
    chars[..lo]
        .iter()
        .collect::<String>()
        .trim_end()
        .to_string()
        + "…"
}

fn draw_text<Renderer: text::Renderer>(
    renderer: &mut Renderer,
    content: &str,
    rect: Rectangle,
    align: CellAlign,
    color: Color,
    font: Renderer::Font,
) {
    // Text wider than its cell is cut short with an ellipsis, rather than
    // cut off mid-letter.
    let room = (rect.width - 2.0 * CELL_PAD).max(0.0);
    let fitted = fit::<Renderer>(content, room, font);
    let content = fitted.as_str();
    let (align_x, x) = match align {
        CellAlign::Left => (text::Alignment::Left, rect.x + CELL_PAD),
        CellAlign::Center => (text::Alignment::Center, rect.x + rect.width / 2.0),
        CellAlign::Right => (text::Alignment::Right, rect.x + rect.width - CELL_PAD),
    };
    renderer.fill_text(
        Text {
            content: content.to_string(),
            bounds: Size::new((rect.width - 2.0 * CELL_PAD).max(0.0), rect.height),
            size: Pixels(TEXT_SIZE),
            line_height: text::LineHeight::default(),
            font,
            align_x,
            align_y: alignment::Vertical::Center,
            shaping: text::Shaping::Advanced,
            wrapping: text::Wrapping::None,
        },
        Point::new(x, rect.y + rect.height / 2.0),
        color,
        rect,
    );
}

#[cfg(test)]
#[path = "table_tests.rs"]
mod tests;
