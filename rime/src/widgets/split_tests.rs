use super::*;
use crate::testing::simulator;
use iced::widget::text;
use iced::{mouse, Event, Point, Size};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Drag(f32),
    Done,
}

fn view(fixed: Fixed, size: f32, axis: Axis) -> Element<'static, Msg> {
    split(text("one"), text("two"), axis)
        .size(fixed, size)
        .range(100.0, 300.0)
        .on_drag(Msg::Drag)
        .on_release(Msg::Done)
        .into()
}

/// Press at `from`, move to each of `to`, release; what the split said.
fn drag(view: Element<'static, Msg>, from: Point, to: &[Point]) -> Vec<Msg> {
    let mut ui = simulator(Size::new(600.0, 400.0), view);
    let mut events = vec![
        Event::Mouse(mouse::Event::CursorMoved { position: from }),
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
    ];
    events.extend(
        to.iter()
            .map(|&position| Event::Mouse(mouse::Event::CursorMoved { position })),
    );
    events.push(Event::Mouse(mouse::Event::ButtonReleased(
        mouse::Button::Left,
    )));
    ui.point_at(from);
    let _ = ui.simulate(events);
    ui.into_messages().collect()
}

#[test]
fn dragging_the_divider_asks_for_a_size_within_the_range() {
    // The first pane is 200 wide; the grip is right after it.
    let grip = Point::new(200.0 + GRIP / 2.0, 100.0);
    let said = drag(
        view(Fixed::First, 200.0, Axis::Horizontal),
        grip,
        &[Point::new(250.0, 100.0), Point::new(900.0, 100.0)],
    );
    // The size follows the pointer from where it was pressed.
    assert_eq!(
        said,
        [
            Msg::Drag(200.0 + 250.0 - grip.x),
            Msg::Drag(300.0),
            Msg::Done
        ]
    );
}

#[test]
fn a_second_pane_grows_as_the_divider_moves_toward_the_first() {
    // The second pane is 200 tall at the bottom of 400: the grip is above it.
    let grip = Point::new(300.0, 400.0 - 200.0 - GRIP / 2.0);
    let said = drag(
        view(Fixed::Second, 200.0, Axis::Vertical),
        grip,
        &[Point::new(300.0, grip.y - 40.0)],
    );
    assert_eq!(said, [Msg::Drag(240.0), Msg::Done]);
}

#[test]
fn a_press_elsewhere_drags_nothing() {
    let said = drag(
        view(Fixed::First, 200.0, Axis::Horizontal),
        Point::new(50.0, 100.0),
        &[Point::new(250.0, 100.0)],
    );
    assert!(said.is_empty(), "{said:?}");
}
