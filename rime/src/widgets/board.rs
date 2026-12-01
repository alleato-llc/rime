//! A board: children placed on a grid of rows and columns, each row and
//! column a share of the space, each child in a cell or spanning several.
//! With [`Board::editing`] on, the children are frozen and the board is
//! rearranged instead: a child drags to another cell, its corner handle
//! drags to span more or fewer cells, the lines between rows and columns
//! drag to share the space differently, and a right-click asks for a menu.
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

/// The space between cells, in logical pixels.
pub const GAP: f32 = 6.0;
/// How far from a line between rows or columns a press drags it.
pub const LINE_GRIP: f32 = 5.0;
/// The side of a child's corner handle, while editing.
pub const HANDLE: f32 = 14.0;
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
    /// A child's corner was dragged: the span asked for.
    Span {
        child: usize,
        rows: usize,
        cols: usize,
    },
    /// A line between rows was dragged: the rows' shares asked for.
    Rows(Vec<f32>),
    /// A line between columns was dragged: the columns' shares asked for.
    Columns(Vec<f32>),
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
    /// The line after row or column `index`; `rows` says which.
    Line {
        rows: bool,
        index: usize,
        from: f32,
        shares: Vec<f32>,
    },
    Move {
        child: usize,
        over: Option<(usize, usize)>,
    },
    Span {
        child: usize,
        asked: (usize, usize),
    },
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
    }
}

impl<'a, M> Board<'a, M> {
    /// Freeze the children and let the board be rearranged.
    pub fn editing(mut self, editing: bool) -> Self {
        self.editing = editing;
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

/// Each track's (start, length) along `length`, with [`GAP`] between.
fn tracks(shares: &[f32], length: f32) -> Vec<(f32, f32)> {
    let n = shares.len().max(1);
    let usable = (length - GAP * (n - 1) as f32).max(0.0);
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
            at += size + GAP;
            track
        })
        .collect()
}

/// The track `at` (along the axis, from its start) is in, or the nearest.
fn track_at(tracks: &[(f32, f32)], at: f32) -> usize {
    tracks
        .iter()
        .position(|(start, size)| at < start + size + GAP / 2.0)
        .unwrap_or(tracks.len().saturating_sub(1))
}

/// Where `placement` is on a board of `rows` and `cols` shares that is
/// `size`, relative to its top-left corner: what a host's tests aim at.
pub fn area(rows: &[f32], cols: &[f32], size: Size, placement: Placement) -> Rectangle {
    let b = Board::<()> {
        rows: rows.to_vec(),
        cols: cols.to_vec(),
        placements: Vec::new(),
        children: Vec::new(),
        editing: false,
        on_edit: None,
        palette: crate::theme::DRACULA,
    };
    b.rect(Rectangle::new(Point::ORIGIN, size), &placement)
}

impl<M> Board<'_, M> {
    fn grid(&self, bounds: Rectangle) -> (Vec<Track>, Vec<Track>) {
        (
            tracks(&self.rows, bounds.height),
            tracks(&self.cols, bounds.width),
        )
    }

    /// A placement's rectangle, relative to the board.
    fn rect(&self, bounds: Rectangle, p: &Placement) -> Rectangle {
        let (rows, cols) = self.grid(bounds);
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
        let (rows, cols) = self.grid(bounds);
        (track_at(&rows, at.y), track_at(&cols, at.x))
    }

    fn child_at(&self, bounds: Rectangle, at: Point) -> Option<usize> {
        self.placements
            .iter()
            .position(|p| self.rect(bounds, p).contains(at))
    }

    /// The line under `at`: (between rows, after which track).
    fn line_at(&self, bounds: Rectangle, at: Point) -> Option<(bool, usize)> {
        let (rows, cols) = self.grid(bounds);
        let near = |t: &[(f32, f32)], v: f32| {
            t.iter()
                .take(t.len().saturating_sub(1))
                .position(|(start, size)| (v - (start + size + GAP / 2.0)).abs() <= LINE_GRIP)
        };
        near(&rows, at.y)
            .map(|i| (true, i))
            .or_else(|| near(&cols, at.x).map(|i| (false, i)))
    }

    fn handle_at(&self, bounds: Rectangle, at: Point) -> Option<usize> {
        self.placements.iter().position(|p| {
            let r = self.rect(bounds, p);
            at.x >= r.x + r.width - HANDLE
                && at.x <= r.x + r.width
                && at.y >= r.y + r.height - HANDLE
                && at.y <= r.y + r.height
        })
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
                state.drag = if let Some(child) = self.handle_at(local, at) {
                    let p = self.placements[child];
                    Some(Drag::Span {
                        child,
                        asked: (p.rows, p.cols),
                    })
                } else if let Some((rows, index)) = self.line_at(local, at) {
                    Some(Drag::Line {
                        rows,
                        index,
                        from: if rows { at.y } else { at.x },
                        shares: if rows {
                            self.rows.clone()
                        } else {
                            self.cols.clone()
                        },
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
                        from,
                        shares,
                    }) => {
                        let (length, along) = if *rows {
                            (local.height, at.y)
                        } else {
                            (local.width, at.x)
                        };
                        let n = shares.len();
                        let usable = (length - GAP * (n - 1) as f32).max(1.0);
                        let total: f32 = shares.iter().sum::<f32>().max(f32::EPSILON);
                        let mut new: Vec<f32> = shares.iter().map(|s| s / total).collect();
                        let pair = new[*index] + new[*index + 1];
                        let moved = (along - *from) / usable;
                        let first = (new[*index] + moved).clamp(LEAST, pair - LEAST);
                        new[*index] = first;
                        new[*index + 1] = pair - first;
                        shell.publish(on_edit(if *rows {
                            Edit::Rows(new)
                        } else {
                            Edit::Columns(new)
                        }));
                        shell.capture_event();
                    }
                    Some(Drag::Move { over, .. }) => {
                        *over = Some(self.cell_at(local, at));
                        shell.request_redraw();
                    }
                    Some(Drag::Span { child, asked }) => {
                        let p = self.placements[*child];
                        let (row, col) = self.cell_at(local, at);
                        let want = (
                            (row + 1).saturating_sub(p.row).max(1),
                            (col + 1).saturating_sub(p.col).max(1),
                        );
                        if want != *asked {
                            *asked = want;
                            shell.publish(on_edit(Edit::Span {
                                child: *child,
                                rows: want.0,
                                cols: want.1,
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
            Some(Drag::Span { .. }) => return mouse::Interaction::ResizingDiagonallyDown,
            Some(Drag::Line { rows: true, .. }) => return mouse::Interaction::ResizingVertically,
            Some(Drag::Line { rows: false, .. }) => {
                return mouse::Interaction::ResizingHorizontally
            }
            None => {}
        }
        let Some(at) = cursor.position_in(bounds) else {
            return mouse::Interaction::None;
        };
        if self.handle_at(local, at).is_some() {
            mouse::Interaction::ResizingDiagonallyDown
        } else if let Some((rows, _)) = self.line_at(local, at) {
            if rows {
                mouse::Interaction::ResizingVertically
            } else {
                mouse::Interaction::ResizingHorizontally
            }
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
                    quad(renderer, cell, lit, p.muted, 1.0);
                    let arm = (cell.width.min(cell.height) / 4.0).clamp(4.0, 12.0);
                    let centre = cell.center();
                    for (w, h) in [(arm * 2.0, 2.0), (2.0, arm * 2.0)] {
                        let bar = Rectangle {
                            x: centre.x - w / 2.0,
                            y: centre.y - h / 2.0,
                            width: w,
                            height: h,
                        };
                        quad(renderer, bar, p.muted, Color::TRANSPARENT, 0.0);
                    }
                }
            }
            // Each child: tinted, outlined, with its corner handle.
            let tint = Color {
                a: 0.10,
                ..p.accent
            };
            for placement in &self.placements {
                let r = shift(self.rect(local, placement));
                quad(renderer, r, tint, p.accent, 2.0);
                let handle = Rectangle {
                    x: r.x + r.width - HANDLE,
                    y: r.y + r.height - HANDLE,
                    width: HANDLE,
                    height: HANDLE,
                };
                quad(renderer, handle, p.accent, Color::TRANSPARENT, 0.0);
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

fn quad(renderer: &mut Renderer, bounds: Rectangle, fill: Color, border: Color, width: f32) {
    renderer.fill_quad(
        renderer::Quad {
            bounds,
            border: Border {
                color: border,
                width,
                radius: 4.0.into(),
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
