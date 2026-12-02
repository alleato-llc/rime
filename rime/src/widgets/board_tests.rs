use super::*;
use crate::testing::simulator;
use iced::widget::{button, text};
use iced::{Event, Size};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Edit(Edit),
    Pressed,
}

const SIZE: Size = Size::new(406.0, 306.0);

/// Two rows (100 + 6 + 200 tall... shares 1:2), two columns (200 each):
/// a button top-left, text spanning the right column.
fn view(editing: bool) -> Element<'static, Msg> {
    board(
        vec![1.0, 2.0],
        vec![1.0, 1.0],
        [
            (
                Placement {
                    row: 0,
                    col: 0,
                    rows: 1,
                    cols: 1,
                },
                button(text("Press")).on_press(Msg::Pressed).into(),
            ),
            (
                Placement {
                    row: 0,
                    col: 1,
                    rows: 2,
                    cols: 1,
                },
                text("Right").into(),
            ),
        ],
    )
    .editing(editing)
    .on_edit(Msg::Edit)
    .into()
}

fn said(editing: bool, events: Vec<Event>, at: Point) -> Vec<Msg> {
    let mut ui = simulator(SIZE, view(editing));
    ui.point_at(at);
    let _ = ui.simulate(events);
    ui.into_messages().collect()
}

fn press(at: Point) -> Vec<Event> {
    vec![
        Event::Mouse(mouse::Event::CursorMoved { position: at }),
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
    ]
}

fn drag(from: Point, to: Point) -> Vec<Event> {
    vec![
        Event::Mouse(mouse::Event::CursorMoved { position: from }),
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        Event::Mouse(mouse::Event::CursorMoved { position: to }),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
    ]
}

#[test]
fn tracks_share_the_length_with_a_gap_between() {
    assert_eq!(
        tracks(&[1.0, 1.0], 406.0, GAP),
        [(0.0, 200.0), (206.0, 200.0)]
    );
    assert_eq!(
        tracks(&[1.0, 2.0], 306.0, GAP),
        [(0.0, 100.0), (106.0, 200.0)]
    );
    assert_eq!(
        tracks(&[1.0, 1.0], 420.0, 20.0),
        [(0.0, 200.0), (220.0, 200.0)]
    );
}

#[test]
fn children_work_as_ever_until_editing() {
    let at = Point::new(20.0, 10.0);
    assert_eq!(said(false, press(at), at), [Msg::Pressed]);
    // Editing, the button is frozen.
    assert!(said(true, press(at), at).is_empty());
}

#[test]
fn a_child_dropped_on_another_cell_says_so() {
    let from = Point::new(50.0, 50.0);
    let to = Point::new(50.0, 200.0);
    assert_eq!(
        said(true, drag(from, to), from),
        [Msg::Edit(Edit::Move {
            child: 0,
            row: 1,
            col: 0
        })]
    );
    // Dropped on itself: nothing.
    assert!(said(true, drag(from, Point::new(60.0, 60.0)), from).is_empty());
}

#[test]
fn a_corner_drag_asks_for_a_placement() {
    // The first child's bottom-right corner is at (200, 100).
    let from = Point::new(195.0, 95.0);
    let to = Point::new(150.0, 250.0);
    assert_eq!(
        said(true, drag(from, to), from),
        [Msg::Edit(Edit::Place {
            child: 0,
            row: 0,
            col: 0,
            rows: 2,
            cols: 1
        })]
    );
}

#[test]
fn any_edge_drags() {
    // The right child's left edge (x 206), dragged into the first column.
    let from = Point::new(209.0, 200.0);
    let to = Point::new(50.0, 200.0);
    assert_eq!(
        said(true, drag(from, to), from),
        [Msg::Edit(Edit::Place {
            child: 1,
            row: 0,
            col: 0,
            rows: 2,
            cols: 2
        })]
    );
    // Its top edge, down a row: it keeps at least one.
    let from = Point::new(300.0, 3.0);
    let to = Point::new(300.0, 280.0);
    assert_eq!(
        said(true, drag(from, to), from),
        [Msg::Edit(Edit::Place {
            child: 1,
            row: 1,
            col: 1,
            rows: 1,
            cols: 1
        })]
    );
}

#[test]
fn a_line_inside_a_child_is_the_child_s() {
    // The line between the rows runs through the right child at y 103: a
    // press there moves the child, not the line.
    let from = Point::new(300.0, 103.0);
    let to = Point::new(50.0, 200.0);
    assert_eq!(
        said(true, drag(from, to), from),
        [Msg::Edit(Edit::Move {
            child: 1,
            row: 1,
            col: 0
        })]
    );
}

#[test]
fn a_line_drag_shares_the_space_again() {
    // The line between the columns is at 203.
    let from = Point::new(203.0, 250.0);
    let to = Point::new(103.0, 250.0);
    let got = said(true, drag(from, to), from);
    let [Msg::Edit(Edit::Columns { row: 1, shares })] = got.as_slice() else {
        panic!("{got:?}");
    };
    assert!((shares[0] - 0.25).abs() < 0.01, "{shares:?}");
    assert!((shares[0] + shares[1] - 1.0).abs() < 1e-5);
}

#[test]
fn a_right_click_asks_for_a_menu_saying_what_is_there() {
    let at = Point::new(50.0, 200.0);
    let events = vec![
        Event::Mouse(mouse::Event::CursorMoved { position: at }),
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)),
    ];
    assert_eq!(
        said(true, events.clone(), at),
        [Msg::Edit(Edit::Menu {
            child: None,
            row: 1,
            col: 0
        })]
    );
    let at = Point::new(300.0, 200.0);
    let events = vec![
        Event::Mouse(mouse::Event::CursorMoved { position: at }),
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)),
    ];
    assert_eq!(
        said(true, events, at),
        [Msg::Edit(Edit::Menu {
            child: Some(1),
            row: 1,
            col: 1
        })]
    );
}

#[test]
fn a_control_click_is_a_right_click() {
    use iced::keyboard::{Event as Key, Modifiers};
    let at = Point::new(300.0, 200.0);
    let events = vec![
        Event::Keyboard(Key::ModifiersChanged(Modifiers::CTRL)),
        Event::Mouse(mouse::Event::CursorMoved { position: at }),
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
    ];
    assert_eq!(
        said(true, events, at),
        [Msg::Edit(Edit::Menu {
            child: Some(1),
            row: 1,
            col: 1
        })]
    );
}

/// Two rows (1:2) of two columns: the second row flat, with its own
/// columns (1:3); a child in each of its cells.
fn styled() -> Element<'static, Msg> {
    let cell = |row, col| Placement {
        row,
        col,
        rows: 1,
        cols: 1,
    };
    board(
        vec![1.0, 2.0],
        vec![1.0, 1.0],
        [
            (cell(0, 0), text("A").into()),
            (cell(0, 1), text("B").into()),
            (cell(1, 0), text("C").into()),
            (cell(1, 1), text("D").into()),
        ],
    )
    .flat_rows(vec![false, true])
    .row_columns(vec![None, Some(vec![1.0, 3.0])])
    .editing(true)
    .on_edit(Msg::Edit)
    .into()
}

#[test]
fn a_flat_row_s_children_meet_at_its_own_columns() {
    let area = |p| {
        area_styled(
            &[1.0, 2.0],
            &[1.0, 1.0],
            GAP,
            &[false, true],
            &[None, Some(vec![1.0, 3.0])],
            SIZE,
            p,
        )
    };
    let c = area(Placement {
        row: 1,
        col: 0,
        rows: 1,
        cols: 1,
    });
    let d = area(Placement {
        row: 1,
        col: 1,
        rows: 1,
        cols: 1,
    });
    assert_eq!(c.x + c.width, d.x, "no gap between them");
    assert!((c.width - SIZE.width / 4.0).abs() < 0.5, "a quarter: {c:?}");
    // The row above keeps the board's halves.
    let a = area(Placement {
        row: 0,
        col: 0,
        rows: 1,
        cols: 1,
    });
    assert_eq!(a.width, 200.0);
}

#[test]
fn a_row_s_own_line_drags_only_its_columns() {
    // The line in the flat row is where C meets D: x 101.5.
    let from = Point::new(101.5, 200.0);
    let to = Point::new(203.0, 200.0);
    let mut ui = simulator(SIZE, styled());
    ui.point_at(from);
    let _ = ui.simulate(drag(from, to));
    let said: Vec<Msg> = ui.into_messages().collect();
    let [Msg::Edit(Edit::RowColumns { row: 1, shares })] = said.as_slice() else {
        panic!("{said:?}");
    };
    assert!((shares[0] - 0.5).abs() < 0.01, "{shares:?}");
}
