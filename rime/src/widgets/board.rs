//! A board: children placed on a grid of rows and columns, each row and
//! column a share of the space, each child in a cell or spanning several.
//! With [`Board::editing`] on, the children are frozen and the board is
//! rearranged instead: a child drags to another cell, any of its edges or
//! corners drags to cover more or fewer cells, the lines between rows and
//! columns drag to share the space differently (where they run between
//! children, not through one), and a right-click asks for a menu.
//!
//! A row can be flat ([`Board::flat_rows`]: no gap between its cells) and
//! can share out its columns on its own ([`Board::row_columns`]): the same
//! number of columns, at its own widths, its lines dragging only its own.
//! A child spanning several rows takes the board's columns.
//!
//! Reach for it for a layout the person arranges: a dashboard, a
//! player's panes. **State stays with the caller**: the board reports
//! each [`Edit`] through [`Board::on_edit`] and draws what it is given; it
//! is the host that decides whether a move is allowed (what happens when
//! two children would overlap, which may be removed) and passes the new
//! arrangement back.

use iced::advanced::layout::{Layout, Limits, Node};
use iced::advanced::renderer::Renderer as _;
use iced::advanced::widget::{tree, Operation, Tree};
use iced::advanced::{overlay, renderer, Clipboard, Shell, Widget};
use iced::{
    mouse, Background, Border, Color, Element, Event, Length, Point, Rectangle, Shadow, Size,
    Vector,
};

use crate::theme::tokens;

/// The space between cells, in logical pixels, unless [`Board::gap`] says.
pub const GAP: f32 = 6.0;
/// How far from a line between rows or columns a press drags it.
pub const LINE_GRIP: f32 = 5.0;
/// The side of the handles at a child's corners, while editing.
pub const HANDLE: f32 = 10.0;
/// How far in from a child's edge a press drags that edge.
pub const EDGE: f32 = 8.0;
/// The least share a drag leaves a row or column; the host may keep more.
const LEAST: f32 = 0.05;

/// Where a child is: its top-left cell, and how many rows and columns it
/// spans.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    pub row: usize,
    pub col: usize,
    pub rows: usize,
    pub cols: usize,
}

/// What the person did while editing.
#[derive(Debug, Clone, PartialEq)]
pub enum Edit {
    /// A child, by its place in the children, was dropped on a cell.
    Move {
        child: usize,
        row: usize,
        col: usize,
    },
    /// A child's edge or corner was dragged: the cells asked for.
    Place {
        child: usize,
        row: usize,
        col: usize,
        rows: usize,
        cols: usize,
    },
    /// A line between rows was dragged: the rows' shares asked for.
    Rows(Vec<f32>),
    /// A line between columns was dragged in `row` (which shares the
    /// board's columns): the columns' shares asked for. Which rows follow
    /// is the host's to say.
    Columns { row: usize, shares: Vec<f32> },
    /// A line between columns was dragged in a row with its own: that
    /// row's shares asked for.
    RowColumns { row: usize, shares: Vec<f32> },
    /// A right-click on a cell, and the child covering it, if any.
    Menu {
        child: Option<usize>,
        row: usize,
        col: usize,
    },
}

/// What a press started, while editing.
#[derive(Debug, Clone)]
enum Drag {
    /// The line after row or column `index`; `rows` says which, `at` the
    /// row it was taken in, and `row` the row whose own columns it divides,
    /// if it is one of those; `gap` is the space between the tracks it
    /// divides.
    Line {
        rows: bool,
        index: usize,
        at: usize,
        row: Option<usize>,
        gap: f32,
        from: f32,
        shares: Vec<f32>,
    },
    Move {
        child: usize,
        over: Option<(usize, usize)>,
    },
    /// A child's edges being dragged, and the placement last asked for.
    Resize {
        child: usize,
        edges: Edges,
        asked: Placement,
    },
}

/// Which of a child's edges a press took.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Edges {
    top: bool,
    bottom: bool,
    left: bool,
    right: bool,
}

impl Edges {
    fn interaction(self) -> mouse::Interaction {
        match (self.top || self.bottom, self.left || self.right) {
            (true, true) if self.top == self.left => mouse::Interaction::ResizingDiagonallyDown,
            (true, true) => mouse::Interaction::ResizingDiagonallyUp,
            (true, false) => mouse::Interaction::ResizingVertically,
            _ => mouse::Interaction::ResizingHorizontally,
        }
    }
}

#[derive(Default)]
struct State {
    drag: Option<Drag>,
    /// Where the pointer last moved, relative to the board: what a release
    /// is taken at.
    last: Option<Point>,
    /// Whether Control is held: a click with it is macOS's right-click.
    control: bool,
}

type EditFn<'a, M> = Box<dyn Fn(Edit) -> M + 'a>;

/// The board. Build it with [`board`].
pub struct Board<'a, M> {
    rows: Vec<f32>,
    cols: Vec<f32>,
    placements: Vec<Placement>,
    children: Vec<Element<'a, M>>,
    editing: bool,
    on_edit: Option<EditFn<'a, M>>,
    palette: crate::theme::Palette,
    /// The corners of what editing draws over the children.
    corner: f32,
    gap: f32,
    /// Per row: whether it is flat.
    flat: Vec<bool>,
    /// Per row: its own columns' shares, if it has them.
    own: Vec<Option<Vec<f32>>>,
}

/// A board of `rows` and `cols` (each a share of the space; they are
/// scaled to add up to 1) holding `children`, each at its placement.
pub fn board<'a, M: 'a>(
    rows: Vec<f32>,
    cols: Vec<f32>,
    children: impl IntoIterator<Item = (Placement, Element<'a, M>)>,
) -> Board<'a, M> {
    let (placements, children) = children.into_iter().unzip();
    Board {
        rows,
        cols,
        placements,
        children,
        editing: false,
        on_edit: None,
        palette: tokens(),
        corner: crate::theme::chrome().corner(4.0),
        gap: GAP,
        flat: Vec::new(),
        own: Vec::new(),
    }
}

impl<'a, M> Board<'a, M> {
    /// Freeze the children and let the board be rearranged.
    pub fn editing(mut self, editing: bool) -> Self {
        self.editing = editing;
        self
    }

    /// The space between cells, in logical pixels ([`GAP`] unless said).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    /// Which rows are flat: no gap between their cells, so their children
    /// meet. One for each row (missing ones are not).
    pub fn flat_rows(mut self, flat: Vec<bool>) -> Self {
        self.flat = flat;
        self
    }

    /// Each row's own columns' shares, or `None` for the board's. One for
    /// each row (missing ones take the board's).
    pub fn row_columns(mut self, own: Vec<Option<Vec<f32>>>) -> Self {
        self.own = own;
        self
    }

    /// What to say for each [`Edit`].
    pub fn on_edit(mut self, f: impl Fn(Edit) -> M + 'a) -> Self {
        self.on_edit = Some(Box::new(f));
        self
    }
}

/// A row's or column's start and length.
type Track = (f32, f32);

/// Each track's (start, length) along `length`, with `gap` between.
fn tracks(shares: &[f32], length: f32, gap: f32) -> Vec<(f32, f32)> {
    let n = shares.len().max(1);
    let usable = (length - gap * (n - 1) as f32).max(0.0);
    let total: f32 = shares.iter().map(|s| s.max(0.0)).sum();
    let mut at = 0.0;
    shares
        .iter()
        .map(|s| {
            let size = if total > 0.0 {
                s.max(0.0) / total * usable
            } else {
                usable / n as f32
            };
            let track = (at, size);
            at += size + gap;
            track
        })
        .collect()
}

/// The track `at` (along the axis, from its start) is in, or the nearest.
fn track_at(tracks: &[(f32, f32)], at: f32, gap: f32) -> usize {
    tracks
        .iter()
        .position(|(start, size)| at < start + size + gap / 2.0)
        .unwrap_or(tracks.len().saturating_sub(1))
}

/// Where `placement` is on a board of `rows` and `cols` shares, `gap`
/// apart, that is `size`, relative to its top-left corner: what a host's
/// tests aim at.
pub fn area(rows: &[f32], cols: &[f32], gap: f32, size: Size, placement: Placement) -> Rectangle {
    area_styled(rows, cols, gap, &[], &[], size, placement)
}

/// [`area`] on a board with flat rows and rows with their own columns, as
/// [`Board::flat_rows`] and [`Board::row_columns`] take them.
pub fn area_styled(
    rows: &[f32],
    cols: &[f32],
    gap: f32,
    flat: &[bool],
    own: &[Option<Vec<f32>>],
    size: Size,
    placement: Placement,
) -> Rectangle {
    let b = Board::<()> {
        rows: rows.to_vec(),
        cols: cols.to_vec(),
        placements: Vec::new(),
        children: Vec::new(),
        editing: false,
        on_edit: None,
        palette: crate::theme::DRACULA,
        corner: 4.0,
        gap,
        flat: flat.to_vec(),
        own: own.to_vec(),
    };
    b.rect(Rectangle::new(Point::ORIGIN, size), &placement)
}

impl<M> Board<'_, M> {
    fn grid(&self, bounds: Rectangle) -> (Vec<Track>, Vec<Track>) {
        (
            tracks(&self.rows, bounds.height, self.gap),
            tracks(&self.cols, bounds.width, self.gap),
        )
    }

    fn is_flat(&self, row: usize) -> bool {
        self.flat.get(row).copied().unwrap_or(false)
    }

    /// Row `row`'s own columns' shares, if it has them.
    fn own_columns(&self, row: usize) -> Option<&Vec<f32>> {
        self.own.get(row).and_then(Option::as_ref)
    }

    /// The gap between the columns in row `row`.
    fn gap_in(&self, row: usize) -> f32 {
        if self.is_flat(row) {
            0.0
        } else {
            self.gap
        }
    }

    /// The columns as row `row` has them: its own shares or the board's,
    /// with its gap.
    fn cols_in(&self, bounds: Rectangle, row: usize) -> Vec<Track> {
        let shares = self.own_columns(row).unwrap_or(&self.cols);
        tracks(shares, bounds.width, self.gap_in(row))
    }

    /// A placement's rectangle, relative to the board. One row tall, it
    /// takes that row's columns; taller, the board's.
    fn rect(&self, bounds: Rectangle, p: &Placement) -> Rectangle {
        let (rows, board_cols) = self.grid(bounds);
        let cols = if p.rows == 1 {
            self.cols_in(bounds, p.row)
        } else {
            board_cols
        };
        let span = |t: &[(f32, f32)], from: usize, n: usize| {
            let first = t.get(from).copied().unwrap_or_default();
            let last = t
                .get((from + n.max(1) - 1).min(t.len().saturating_sub(1)))
                .copied()
                .unwrap_or(first);
            (first.0, (last.0 + last.1 - first.0).max(0.0))
        };
        let (y, height) = span(&rows, p.row, p.rows);
        let (x, width) = span(&cols, p.col, p.cols);
        Rectangle {
            x,
            y,
            width,
            height,
        }
    }

    fn cell_at(&self, bounds: Rectangle, at: Point) -> (usize, usize) {
        let (rows, _) = self.grid(bounds);
        let row = track_at(&rows, at.y, self.gap);
        let col = track_at(&self.cols_in(bounds, row), at.x, self.gap_in(row));
        (row, col)
    }

    fn child_at(&self, bounds: Rectangle, at: Point) -> Option<usize> {
        self.placements
            .iter()
            .position(|p| self.rect(bounds, p).contains(at))
    }

    /// The line under `at`: between rows or not, after which track, and the
    /// row whose own columns it divides, if so. A line between rows, or
    /// between columns in a row with a gap, only where it runs between
    /// children (inside one, a press is the child's); in a flat row, where
    /// children meet, at the edge between them.
    fn line_at(&self, bounds: Rectangle, at: Point) -> Option<(bool, usize, Option<usize>)> {
        let (rows, _) = self.grid(bounds);
        let row = track_at(&rows, at.y, self.gap);
        let flat = self.is_flat(row);
        if !flat && self.child_at(bounds, at).is_some() {
            return None;
        }
        let near = |t: &[(f32, f32)], v: f32, gap: f32| {
            t.iter()
                .take(t.len().saturating_sub(1))
                .position(|(start, size)| (v - (start + size + gap / 2.0)).abs() <= LINE_GRIP)
        };
        let between_rows = (!flat || self.child_at(bounds, at).is_none())
            .then(|| near(&rows, at.y, self.gap))
            .flatten();
        between_rows.map(|i| (true, i, None)).or_else(|| {
            let cols = self.cols_in(bounds, row);
            near(&cols, at.x, self.gap_in(row))
                .map(|i| (false, i, self.own_columns(row).map(|_| row)))
        })
    }

    /// The child whose edge or corner is under `at`, and which edges.
    fn edge_at(&self, bounds: Rectangle, at: Point) -> Option<(usize, Edges)> {
        let child = self.child_at(bounds, at)?;
        let r = self.rect(bounds, &self.placements[child]);
        // A small child keeps a middle to drag it by.
        let reach = EDGE.min(r.width / 4.0).min(r.height / 4.0);
        let edges = Edges {
            top: at.y - r.y <= reach,
            bottom: r.y + r.height - at.y <= reach,
            left: at.x - r.x <= reach,
            right: r.x + r.width - at.x <= reach,
        };
        (edges != Edges::default()).then_some((child, edges))
    }

    /// The placement `p` takes when its `edges` are dragged to the cell
    /// `(row, col)`: each dragged edge goes to that cell's side, never past
    /// the opposite edge.
    fn resized(p: Placement, edges: Edges, row: usize, col: usize) -> Placement {
        let (mut top, mut bottom) = (p.row, p.row + p.rows);
        let (mut left, mut right) = (p.col, p.col + p.cols);
        if edges.top {
            top = row.min(bottom - 1);
        }
        if edges.bottom {
            bottom = (row + 1).max(top + 1);
        }
        if edges.left {
            left = col.min(right - 1);
        }
        if edges.right {
            right = (col + 1).max(left + 1);
        }
        Placement {
            row: top,
            col: left,
            rows: bottom - top,
            cols: right - left,
        }
    }
}

type Theme = iced::Theme;
type Renderer = iced::Renderer;

impl<M> Widget<M, Theme, Renderer> for Board<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &Limits) -> Node {
        let size = limits.resolve(Length::Fill, Length::Fill, Size::ZERO);
        let bounds = Rectangle::new(Point::ORIGIN, size);
        let rects: Vec<Rectangle> = self
            .placements
            .iter()
            .map(|p| self.rect(bounds, p))
            .collect();
        let nodes = self
            .children
            .iter_mut()
            .zip(&mut tree.children)
            .zip(rects)
            .map(|((child, tree), r)| {
                let limits = Limits::new(Size::ZERO, r.size())
                    .width(r.width)
                    .height(r.height);
                child
                    .as_widget_mut()
                    .layout(tree, renderer, &limits)
                    .move_to(Point::new(r.x, r.y))
            })
            .collect();
        Node::with_children(size, nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            self.children
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
                .for_each(|((child, state), layout)| {
                    child
                        .as_widget_mut()
                        .operate(state, layout, renderer, operation);
                });
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        // Control is followed always, so a click with it is a menu the
        // moment editing starts.
        if let Event::Keyboard(iced::keyboard::Event::ModifiersChanged(modifiers)) = event {
            tree.state.downcast_mut::<State>().control = modifiers.control();
        }
        if !self.editing {
            tree.state.downcast_mut::<State>().drag = None;
            for ((child, tree), layout) in self
                .children
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
            {
                child.as_widget_mut().update(
                    tree, event, layout, cursor, renderer, clipboard, shell, viewport,
                );
            }
            return;
        }
        let bounds = layout.bounds();
        let local = Rectangle::new(Point::ORIGIN, bounds.size());
        let state = tree.state.downcast_mut::<State>();
        let Some(on_edit) = &self.on_edit else {
            return;
        };
        let at = cursor.position_in(bounds);
        // Control-click is macOS's right-click: a menu, not a drag.
        let menu_click = match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) => true,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => state.control,
            _ => false,
        };
        if menu_click {
            if let Some(at) = at {
                let (row, col) = self.cell_at(local, at);
                let child = self.child_at(local, at);
                shell.publish(on_edit(Edit::Menu { child, row, col }));
                shell.capture_event();
            }
            return;
        }
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let Some(at) = at else {
                    return;
                };
                state.drag = if let Some((rows, index, row)) = self.line_at(local, at) {
                    let (shares, gap) = match (rows, row) {
                        (true, _) => (self.rows.clone(), self.gap),
                        (false, Some(r)) => (
                            self.own_columns(r).cloned().unwrap_or_default(),
                            self.gap_in(r),
                        ),
                        (false, None) => {
                            let r = self.cell_at(local, at).0;
                            (self.cols.clone(), self.gap_in(r))
                        }
                    };
                    Some(Drag::Line {
                        rows,
                        index,
                        at: self.cell_at(local, at).0,
                        row,
                        gap,
                        from: if rows { at.y } else { at.x },
                        shares,
                    })
                } else if let Some((child, edges)) = self.edge_at(local, at) {
                    Some(Drag::Resize {
                        child,
                        edges,
                        asked: self.placements[child],
                    })
                } else {
                    self.child_at(local, at)
                        .map(|child| Drag::Move { child, over: None })
                };
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                // The event's own position: a drag goes on past the board.
                let at = Point::new(position.x - bounds.x, position.y - bounds.y);
                state.last = Some(at);
                match &mut state.drag {
                    Some(Drag::Line {
                        rows,
                        index,
                        at: taken_in,
                        row,
                        gap,
                        from,
                        shares,
                    }) => {
                        let (length, along) = if *rows {
                            (local.height, at.y)
                        } else {
                            (local.width, at.x)
                        };
                        let n = shares.len();
                        let usable = (length - *gap * (n - 1) as f32).max(1.0);
                        let total: f32 = shares.iter().sum::<f32>().max(f32::EPSILON);
                        let mut new: Vec<f32> = shares.iter().map(|s| s / total).collect();
                        let pair = new[*index] + new[*index + 1];
                        let moved = (along - *from) / usable;
                        let first = (new[*index] + moved).clamp(LEAST, pair - LEAST);
                        new[*index] = first;
                        new[*index + 1] = pair - first;
                        shell.publish(on_edit(match (*rows, *row) {
                            (true, _) => Edit::Rows(new),
                            (false, Some(row)) => Edit::RowColumns { row, shares: new },
                            (false, None) => Edit::Columns {
                                row: *taken_in,
                                shares: new,
                            },
                        }));
                        shell.capture_event();
                    }
                    Some(Drag::Move { over, .. }) => {
                        *over = Some(self.cell_at(local, at));
                        shell.request_redraw();
                    }
                    Some(Drag::Resize {
                        child,
                        edges,
                        asked,
                    }) => {
                        let (row, col) = self.cell_at(local, at);
                        let want = Self::resized(self.placements[*child], *edges, row, col);
                        if want != *asked {
                            *asked = want;
                            shell.publish(on_edit(Edit::Place {
                                child: *child,
                                row: want.row,
                                col: want.col,
                                rows: want.rows,
                                cols: want.cols,
                            }));
                        }
                        shell.capture_event();
                    }
                    None => {}
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if let Some(Drag::Move { child, .. }) = state.drag.take() {
                    if let Some(at) = state.last.filter(|p| local.contains(*p)).or(at) {
                        let (row, col) = self.cell_at(local, at);
                        let p = self.placements[child];
                        let inside = (p.row..p.row + p.rows).contains(&row)
                            && (p.col..p.col + p.cols).contains(&col);
                        if !inside {
                            shell.publish(on_edit(Edit::Move { child, row, col }));
                        }
                    }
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
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        if !self.editing {
            return self
                .children
                .iter()
                .zip(&tree.children)
                .zip(layout.children())
                .map(|((child, tree), layout)| {
                    child
                        .as_widget()
                        .mouse_interaction(tree, layout, cursor, viewport, renderer)
                })
                .max()
                .unwrap_or_default();
        }
        let bounds = layout.bounds();
        let local = Rectangle::new(Point::ORIGIN, bounds.size());
        match &tree.state.downcast_ref::<State>().drag {
            Some(Drag::Move { .. }) => return mouse::Interaction::Grabbing,
            Some(Drag::Resize { edges, .. }) => return edges.interaction(),
            Some(Drag::Line { rows: true, .. }) => return mouse::Interaction::ResizingVertically,
            Some(Drag::Line { rows: false, .. }) => {
                return mouse::Interaction::ResizingHorizontally
            }
            None => {}
        }
        let Some(at) = cursor.position_in(bounds) else {
            return mouse::Interaction::None;
        };
        if let Some((rows, _, _)) = self.line_at(local, at) {
            if rows {
                mouse::Interaction::ResizingVertically
            } else {
                mouse::Interaction::ResizingHorizontally
            }
        } else if let Some((_, edges)) = self.edge_at(local, at) {
            edges.interaction()
        } else if self.child_at(local, at).is_some() {
            mouse::Interaction::Grab
        } else {
            mouse::Interaction::None
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        for ((child, tree), layout) in self
            .children
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
        {
            child
                .as_widget()
                .draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
        if !self.editing {
            return;
        }
        let bounds = layout.bounds();
        let local = Rectangle::new(Point::ORIGIN, bounds.size());
        let p = self.palette;
        let shift = |r: Rectangle| Rectangle {
            x: r.x + bounds.x,
            y: r.y + bounds.y,
            ..r
        };
        let drag = tree.state.downcast_ref::<State>().drag.clone();
        renderer.with_layer(bounds, |renderer| {
            let (rows, cols) = self.grid(local);
            let covered = |r: usize, c: usize| {
                self.placements.iter().any(|p| {
                    (p.row..p.row + p.rows).contains(&r) && (p.col..p.col + p.cols).contains(&c)
                })
            };
            for (r, _) in rows.iter().enumerate() {
                for (c, _) in cols.iter().enumerate() {
                    if covered(r, c) {
                        continue;
                    }
                    let cell = shift(self.rect(
                        local,
                        &Placement {
                            row: r,
                            col: c,
                            rows: 1,
                            cols: 1,
                        },
                    ));
                    // Outlined, faintly lit and marked with a plus, so an
                    // empty cell reads as a place to put something.
                    let lit = Color {
                        a: 0.05,
                        ..p.accent
                    };
                    quad(renderer, self.corner, cell, lit, p.muted, 1.0);
                    let arm = (cell.width.min(cell.height) / 4.0).clamp(4.0, 12.0);
                    let centre = cell.center();
                    for (w, h) in [(arm * 2.0, 2.0), (2.0, arm * 2.0)] {
                        let bar = Rectangle {
                            x: centre.x - w / 2.0,
                            y: centre.y - h / 2.0,
                            width: w,
                            height: h,
                        };
                        quad(renderer, self.corner, bar, p.muted, Color::TRANSPARENT, 0.0);
                    }
                }
            }
            // Each child: tinted, outlined, with its corner handles.
            let tint = Color {
                a: 0.10,
                ..p.accent
            };
            for placement in &self.placements {
                let r = shift(self.rect(local, placement));
                quad(renderer, self.corner, r, tint, p.accent, 2.0);
                // A handle at each corner: every edge and corner drags.
                for (x, y) in [
                    (r.x, r.y),
                    (r.x + r.width - HANDLE, r.y),
                    (r.x, r.y + r.height - HANDLE),
                    (r.x + r.width - HANDLE, r.y + r.height - HANDLE),
                ] {
                    let handle = Rectangle {
                        x,
                        y,
                        width: HANDLE,
                        height: HANDLE,
                    };
                    quad(
                        renderer,
                        self.corner,
                        handle,
                        p.accent,
                        Color::TRANSPARENT,
                        0.0,
                    );
                }
            }
            // Where a child being moved would go.
            if let Some(Drag::Move {
                over: Some((row, col)),
                ..
            }) = drag
            {
                let cell = shift(self.rect(
                    local,
                    &Placement {
                        row,
                        col,
                        rows: 1,
                        cols: 1,
                    },
                ));
                quad(
                    renderer,
                    self.corner,
                    cell,
                    Color {
                        a: 0.30,
                        ..p.accent
                    },
                    p.accent,
                    2.0,
                );
            }
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        overlay::from_children(
            &mut self.children,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

fn quad(
    renderer: &mut Renderer,
    corner: f32,
    bounds: Rectangle,
    fill: Color,
    border: Color,
    width: f32,
) {
    renderer.fill_quad(
        renderer::Quad {
            bounds,
            border: Border {
                color: border,
                width,
                radius: corner.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        },
        Background::Color(fill),
    );
}

impl<'a, M: 'a> From<Board<'a, M>> for Element<'a, M> {
    fn from(board: Board<'a, M>) -> Self {
        Element::new(board)
    }
}

#[cfg(test)]
#[path = "board_tests.rs"]
mod tests;
