use super::*;

#[test]
fn a_range_is_cut_at_each_line() {
    let text = "one\n\ntwo\nthree";
    let cut = |range| by_line(text, &range).collect::<Vec<_>>();
    assert_eq!(cut(0..3), [(0, 0..3)]);
    assert_eq!(cut(1..10), [(0, 1..3), (2, 0..3), (3, 0..1)]);
    // Only a line's end, and past the text.
    assert_eq!(cut(3..4), []);
    assert_eq!(cut(12..99), [(3, 3..5)]);
}

/// A state with `text` broken to `width`.
fn state(text: &str, width: f32) -> State {
    let mut shaped = Shaped::with_text(text);
    let room = Size::new(width, UNBOUNDED);
    shaped.update(
        room,
        Font::MONOSPACE,
        Pixels(13.0),
        LINE_HEIGHT,
        Wrapping::WordOrGlyph,
        &mut PlainText,
    );
    State {
        shaped: Some((text.into(), room, shaped)),
        ..State::default()
    }
}

#[test]
fn a_mark_that_wraps_has_a_box_on_each_row() {
    let wide = state("select a_column", 1000.0);
    let whole = wide.boxes(&(0, 0..15));
    assert_eq!(whole.len(), 1);
    assert_eq!(whole[0].x, 0.0);
    let word = wide.boxes(&(0, 7..15));
    assert!(word[0].x > 0.0 && word[0].width < whole[0].width);

    let narrow = state("select a_column", whole[0].width * 0.7);
    let rows = narrow.boxes(&(0, 0..15));
    assert_eq!(rows.len(), 2);
    assert!(rows[1].y > rows[0].y);
    assert!(narrow.boxes(&(1, 0..3)).is_empty());
}

#[test]
fn the_caret_is_found_on_the_row_it_is_on() {
    let text = "select a_column\n\nfrom t";
    let state = state(text, 90.0);
    let top = |caret| state.caret_line(caret).unwrap().0;
    assert_eq!(top((0, 0)), 0.0);
    assert!(top((0, 9)) > 0.0, "on the wrapped row");
    assert!(top((1, 0)) > top((0, 9)), "an empty line has a place too");
    assert!(top((2, 6)) > top((1, 0)));
    assert_eq!(state.caret_line((9, 0)), None);
}

#[cfg(feature = "testing")]
mod shown {
    use super::*;
    use crate::testing::{render, simulator};
    use iced::Point;

    const SIZE: Size = Size::new(300.0, 100.0);
    const RED: Color = Color::from_rgb(1.0, 0.0, 0.0);

    fn long() -> Content {
        let lines: Vec<String> = (0..60).map(|n| format!("line {n}")).collect();
        Content::with_text(&lines.join("\n"))
    }

    fn actions(content: &Content, events: impl IntoIterator<Item = Event>) -> Vec<Action> {
        let mut ui = simulator(SIZE, code_editor(content).on_action(|action| action));
        ui.point_at(Point::new(30.0, 20.0));
        ui.simulate(events);
        ui.into_messages().collect()
    }

    fn wheel(y: f32) -> Event {
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels { x: 0.0, y },
        })
    }

    #[test]
    fn a_press_lands_on_the_line_scrolled_under_it() {
        let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        let mut content = long();
        for action in actions(&content, [wheel(-195.0), press]) {
            content.perform(action);
        }
        // Ten lines of 19.5 further down than the first.
        assert_eq!(content.cursor().position.line, 10);
    }

    #[test]
    fn scrolling_stops_at_the_end_and_is_not_an_action() {
        let content = long();
        assert!(actions(&content, [wheel(50.0), wheel(-1.0e5), wheel(-10.0)]).is_empty());
    }

    /// How many pixels are mostly red.
    fn red(content: &Content, marks: Vec<Mark>) -> usize {
        let editor: Element<'_, Action> = code_editor(content).marks(marks).into();
        let image = render(editor, &Theme::Light, SIZE);
        let is_red = |pixel: &&[u8]| pixel[0] > 200 && pixel[1] < 60 && pixel[2] < 60;
        image.pixels.chunks(4).filter(is_red).count()
    }

    #[test]
    fn marks_are_drawn_where_they_are_in_sight() {
        let content = long();
        let mark = |range| vec![Mark { range, color: RED }];
        assert_eq!(red(&content, Vec::new()), 0);
        assert!(red(&content, mark(0..6)) > 100);
        let far = content.text().find("line 50").unwrap();
        assert_eq!(red(&content, mark(far..far + 6)), 0);
    }

    #[test]
    fn it_scrolls_to_the_caret_when_that_moves() {
        let mut content = long();
        // As a host does it: the same tree, a new view.
        let mut tree = Tree::new(Element::<Action>::from(code_editor(&content)));
        content.perform(Action::Move(text_editor::Motion::DocumentEnd));
        let mut view: Element<'_, Action> = code_editor(&content).into();
        tree.diff(&view);
        let renderer = <Renderer as iced::advanced::renderer::Headless>::new(
            Font::DEFAULT,
            Pixels(16.0),
            Some("tiny-skia"),
        );
        let renderer = iced::futures::executor::block_on(renderer).unwrap();
        let limits = Limits::new(Size::ZERO, SIZE);
        view.as_widget_mut().layout(&mut tree, &renderer, &limits);
        let offset = tree.state.downcast_ref::<State>().offset;
        assert!(
            (offset - (60.0 * 19.5 + 20.0 - 100.0)).abs() < 1.0,
            "{offset}"
        );
    }
}
