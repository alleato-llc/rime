//! A text editor for code: some of its text in other colours, and some of it
//! marked with a background.
//!
//! Reach for it when an app knows what parts of a text mean: keywords and
//! strings, a search's matches, the piece of a query a row came from. For
//! plain writing, iced's `text_editor` is enough, and this is that editor
//! with colours, marks and a scroll bar around it.
//!
//! The caller owns the text (iced's `Content`) and decides the colours: it
//! passes [`Ink`]s and [`Mark`]s as ranges of bytes of the text as it is
//! now, so it works them out again after an edit. Give it a monospaced
//! font: marks are placed as if bold and regular letters are as wide.
//!
//! It fills the space it is given and scrolls by itself, keeping the caret
//! in sight as it moves. Only that scroll lives in the widget tree.

use std::ops::Range;
use std::sync::Arc;

use iced::advanced::graphics::text::{cosmic_text, Editor as Shaped};
use iced::advanced::layout::{Layout, Limits, Node};
use iced::advanced::text::highlighter::{Format, PlainText};
use iced::advanced::text::{Editor as _, Highlighter, LineHeight, Wrapping};
use iced::advanced::widget::{tree, Operation, Tree};
use iced::advanced::{renderer, Clipboard, Renderer as _, Shell, Widget};
use iced::widget::text_editor::{self, Action, Binding, Content, KeyPress};
use iced::{
    mouse, Border, Color, Element, Event, Font, Length, Pixels, Rectangle, Renderer, Size, Theme,
    Vector,
};

use crate::theme::{tokens, Palette};

const PADDING: f32 = 10.0;
const LINE_HEIGHT: LineHeight = LineHeight::Relative(1.5);
/// Taller than any text; infinity is not a height the shaper can count in.
const UNBOUNDED: f32 = 1.0e6;
const SCROLLBAR: f32 = 4.0;

/// Text in a colour of its own.
#[derive(Debug, Clone, PartialEq)]
pub struct Ink {
    pub range: Range<usize>,
    pub color: Color,
    pub bold: bool,
}

/// Text with a background.
#[derive(Debug, Clone, PartialEq)]
pub struct Mark {
    pub range: Range<usize>,
    pub color: Color,
}

/// What a key press does, if anything but the usual.
type Keys<'a, M> = Box<dyn Fn(KeyPress) -> Option<Binding<M>> + 'a>;

/// An editor being built; see [`code_editor`].
pub struct CodeEditor<'a, M> {
    content: &'a Content,
    inks: Vec<Ink>,
    marks: Vec<Mark>,
    font: Font,
    size: f32,
    placeholder: &'a str,
    id: Option<iced::advanced::widget::Id>,
    on_action: Option<Box<dyn Fn(Action) -> M + 'a>>,
    key_binding: Option<Keys<'a, M>>,
}

/// An editor of `content`, which is read-only until it has an
/// [`on_action`](CodeEditor::on_action).
pub fn code_editor<'a, M: Clone + 'a>(content: &'a Content) -> CodeEditor<'a, M> {
    CodeEditor {
        content,
        inks: Vec::new(),
        marks: Vec::new(),
        font: Font::MONOSPACE,
        size: 13.0,
        placeholder: "",
        id: None,
        on_action: None,
        key_binding: None,
    }
}

impl<'a, M: Clone + 'a> CodeEditor<'a, M> {
    /// The coloured parts, in order and not overlapping.
    pub fn inks(mut self, inks: Vec<Ink>) -> Self {
        self.inks = inks;
        self
    }

    /// The marked parts. Where two overlap the later one shows.
    pub fn marks(mut self, marks: Vec<Mark>) -> Self {
        self.marks = marks;
        self
    }

    pub fn font(mut self, font: Font) -> Self {
        self.font = font;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
        self
    }

    /// To focus it by.
    pub fn id(mut self, id: impl Into<iced::advanced::widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Makes it editable. The caller performs each action on its content.
    pub fn on_action(mut self, f: impl Fn(Action) -> M + 'a) -> Self {
        self.on_action = Some(Box::new(f));
        self
    }

    /// What keys do, as for iced's `text_editor`.
    pub fn key_binding(mut self, f: impl Fn(KeyPress) -> Option<Binding<M>> + 'a) -> Self {
        self.key_binding = Some(Box::new(f));
        self
    }
}

/// A range of one line, by the line's number.
type OnLine = (usize, Range<usize>);
/// The formats of each line's parts.
type Formats = Vec<Vec<(Range<usize>, Format<Font>)>>;

/// Cuts ranges of the whole text into ranges of its lines.
fn by_line<'t>(text: &'t str, range: &Range<usize>) -> impl Iterator<Item = OnLine> + 't {
    let range = range.clone();
    let mut start = 0;
    text.split('\n')
        .enumerate()
        .filter_map(move |(number, line)| {
            let line_start = start;
            start += line.len() + 1;
            let from = range.start.max(line_start);
            let to = range.end.min(line_start + line.len());
            (from < to).then(|| (number, from - line_start..to - line_start))
        })
}

impl<'a, M: Clone + 'a> From<CodeEditor<'a, M>> for Element<'a, M> {
    fn from(editor: CodeEditor<'a, M>) -> Self {
        let palette = tokens();
        // One byte to a line's end, so that offsets are the caller's.
        let text = editor.content.text();
        let mut lines = Formats::new();
        for ink in &editor.inks {
            let font = ink.bold.then_some(Font {
                weight: iced::font::Weight::Bold,
                ..editor.font
            });
            let color = Some(ink.color);
            for (line, range) in by_line(&text, &ink.range) {
                lines.resize_with(lines.len().max(line + 1), Vec::new);
                lines[line].push((range, Format { color, font }));
            }
        }
        let marks = editor
            .marks
            .iter()
            .flat_map(|mark| by_line(&text, &mark.range).map(|on_line| (on_line, mark.color)))
            .collect();

        let mut inner = iced::widget::text_editor(editor.content)
            .font(editor.font)
            .size(editor.size)
            .line_height(LINE_HEIGHT)
            .padding(PADDING)
            .wrapping(Wrapping::WordOrGlyph)
            .placeholder(editor.placeholder)
            .style(move |_, _| text_editor::Style {
                background: Color::TRANSPARENT.into(),
                border: Border::default(),
                placeholder: palette.muted,
                value: palette.ink,
                selection: Color {
                    a: 0.3,
                    ..palette.accent
                },
            });
        if let Some(id) = editor.id {
            inner = inner.id(id);
        }
        if let Some(on_action) = editor.on_action {
            inner = inner.on_action(on_action);
        }
        if let Some(key_binding) = editor.key_binding {
            inner = inner.key_binding(key_binding);
        }
        let caret = editor.content.cursor().position;
        Element::new(Scrolled {
            inner: inner
                .highlight_with::<Painted>(Arc::new(lines), |format, _| *format)
                .into(),
            text,
            marks,
            font: editor.font,
            size: editor.size,
            caret: (caret.line, caret.column),
            palette,
        })
    }
}

/// Hands out colours that were decided beforehand.
struct Painted {
    lines: Arc<Formats>,
    current: usize,
}

impl Highlighter for Painted {
    type Settings = Arc<Formats>;
    type Highlight = Format<Font>;
    type Iterator<'a> = std::vec::IntoIter<(Range<usize>, Format<Font>)>;

    fn new(lines: &Self::Settings) -> Self {
        Self {
            lines: lines.clone(),
            current: 0,
        }
    }

    fn update(&mut self, lines: &Self::Settings) {
        *self = Self::new(lines);
    }

    fn change_line(&mut self, line: usize) {
        self.current = self.current.min(line);
    }

    fn highlight_line(&mut self, _line: &str) -> Self::Iterator<'_> {
        let line = self.lines.get(self.current).cloned().unwrap_or_default();
        self.current += 1;
        line.into_iter()
    }

    fn current_line(&self) -> usize {
        self.current
    }
}

/// iced's editor at its full height, in a window onto it that scrolls. That
/// way the place of everything is known here, which it is not when the
/// editor scrolls inside itself.
struct Scrolled<'a, M> {
    inner: Element<'a, M>,
    text: String,
    marks: Vec<(OnLine, Color)>,
    font: Font,
    size: f32,
    caret: (usize, usize),
    palette: Palette,
}

#[derive(Default)]
struct State {
    offset: f32,
    caret: (usize, usize),
    /// The text broken into the lines it is shown on, to find places in. The
    /// one iced's editor holds cannot be read from outside.
    shaped: Option<(String, Size, Shaped)>,
}

impl State {
    fn runs(&self) -> impl Iterator<Item = cosmic_text::LayoutRun<'_>> {
        self.shaped
            .iter()
            .flat_map(|(_, _, shaped)| shaped.buffer().layout_runs())
    }

    /// Where a caret's line starts and ends, down the text.
    fn caret_line(&self, (line, column): (usize, usize)) -> Option<(f32, f32)> {
        let mut found = None;
        for run in self.runs().filter(|run| run.line_i == line) {
            // The last of a wrapped line's rows that starts before it.
            let starts = run.glyphs.iter().map(|glyph| glyph.start).min();
            if found.is_none() || starts.is_some_and(|start| start <= column) {
                found = Some((run.line_top, run.line_top + run.line_height));
            }
        }
        found
    }

    /// The boxes behind a range of a line: one for each row it is on.
    fn boxes(&self, (line, range): &OnLine) -> Vec<Rectangle> {
        self.runs()
            .filter(|run| run.line_i == *line)
            .filter_map(|run| {
                let within = |glyph: &&cosmic_text::LayoutGlyph| {
                    glyph.start < range.end && glyph.end > range.start
                };
                let glyphs = run.glyphs.iter().filter(within);
                let (left, right) = glyphs.fold((f32::MAX, f32::MIN), |(left, right), glyph| {
                    (left.min(glyph.x), right.max(glyph.x + glyph.w))
                });
                (left < right).then_some(Rectangle {
                    x: left,
                    y: run.line_top + 1.0,
                    width: right - left,
                    height: run.line_height - 2.0,
                })
            })
            .collect()
    }
}

/// The furthest it can scroll.
fn furthest(layout: Layout<'_>) -> f32 {
    let text = layout.children().next().map_or(0.0, |c| c.bounds().height);
    (text - layout.bounds().height).max(0.0)
}

impl<M> Scrolled<'_, M> {
    /// The pointer as the editor inside sees it, unless it is outside the
    /// window onto it.
    fn moved(cursor: mouse::Cursor, bounds: Rectangle, offset: f32) -> mouse::Cursor {
        if cursor.is_over(bounds) {
            cursor + Vector::new(0.0, offset)
        } else {
            // A drag carries on outside, but nothing starts there.
            match cursor {
                mouse::Cursor::Available(point) => {
                    mouse::Cursor::Levitating(point + Vector::new(0.0, offset))
                }
                other => other,
            }
        }
    }
}

impl<M> Widget<M, Theme, Renderer> for Scrolled<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            caret: self.caret,
            ..State::default()
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.inner)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.inner));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &Limits) -> Node {
        let size = limits.max();
        // At least the window's height, so a press below the text is on it.
        let inside = Limits::new(size, Size::new(size.width, UNBOUNDED));
        let child = self
            .inner
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &inside);
        let height = child.size().height;

        let state = tree.state.downcast_mut::<State>();
        let room = Size::new(size.width, UNBOUNDED).expand(Size::new(-2.0 * PADDING, 0.0));
        let is_current = matches!(&state.shaped, Some((text, for_room, _))
            if *text == self.text && *for_room == room);
        if !is_current {
            let mut shaped = Shaped::with_text(&self.text);
            shaped.update(
                room,
                self.font,
                Pixels(self.size),
                LINE_HEIGHT,
                Wrapping::WordOrGlyph,
                &mut PlainText,
            );
            state.shaped = Some((self.text.clone(), room, shaped));
        }
        if state.caret != self.caret {
            state.caret = self.caret;
            if let Some((top, bottom)) = state.caret_line(self.caret) {
                let last = (bottom + 2.0 * PADDING - size.height).max(0.0);
                state.offset = state.offset.clamp(last.min(top), top.max(last));
            }
        }
        state.offset = state.offset.clamp(0.0, (height - size.height).max(0.0));
        Node::with_children(size, vec![child])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(child) = layout.children().next() {
            self.inner
                .as_widget_mut()
                .operate(&mut tree.children[0], child, renderer, operation);
        }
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
        let bounds = layout.bounds();
        let state = tree.state.downcast_mut::<State>();
        if let Event::Mouse(mouse::Event::WheelScrolled { delta }) = event {
            if cursor.is_over(bounds) {
                let by = match *delta {
                    mouse::ScrollDelta::Lines { y, .. } => y * self.size * 3.0,
                    mouse::ScrollDelta::Pixels { y, .. } => y,
                };
                let offset = (state.offset - by).clamp(0.0, furthest(layout));
                if offset != state.offset {
                    state.offset = offset;
                    shell.request_redraw();
                    shell.capture_event();
                }
            }
            return;
        }
        let Some(child) = layout.children().next() else {
            return;
        };
        self.inner.as_widget_mut().update(
            &mut tree.children[0],
            event,
            child,
            Self::moved(cursor, bounds, state.offset),
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if cursor.is_over(layout.bounds()) {
            mouse::Interaction::Text
        } else {
            mouse::Interaction::default()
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
        let bounds = layout.bounds();
        let (Some(shown), Some(child)) = (bounds.intersection(viewport), layout.children().next())
        else {
            return;
        };
        let state = tree.state.downcast_ref::<State>();
        let offset = state.offset;
        let fill = |renderer: &mut Renderer, bounds, radius: f32, color: Color| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: iced::border::rounded(radius),
                    ..renderer::Quad::default()
                },
                color,
            );
        };
        renderer.with_layer(shown, |renderer| {
            renderer.with_translation(Vector::new(0.0, -offset), |renderer| {
                let to_text = Vector::new(bounds.x + PADDING, bounds.y + PADDING);
                for (on_line, color) in &self.marks {
                    for mark in state.boxes(on_line) {
                        fill(renderer, mark + to_text, 3.0, *color);
                    }
                }
                self.inner.as_widget().draw(
                    &tree.children[0],
                    renderer,
                    theme,
                    style,
                    child,
                    Self::moved(cursor, bounds, offset),
                    &(shown + Vector::new(0.0, offset)),
                );
            });
        });
        let furthest = furthest(layout);
        if furthest > 0.0 {
            let height = (bounds.height * bounds.height / (bounds.height + furthest)).max(24.0);
            let thumb = Rectangle {
                x: bounds.x + bounds.width - SCROLLBAR - 2.0,
                y: bounds.y + (bounds.height - height) * (offset / furthest),
                width: SCROLLBAR,
                height,
            };
            renderer.with_layer(shown, |renderer| {
                fill(renderer, thumb, SCROLLBAR / 2.0, self.palette.fill(2.5));
            });
        }
    }
}

#[cfg(test)]
#[path = "code_editor_tests.rs"]
mod tests;
