use super::*;
use crate::testing::simulator;
use iced::{mouse, Event, Point, Size};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Close,
}

/// What a click at `at` sends, in a 600x400 parent with a child window
/// over it.
fn click(at: Option<Point>) -> Vec<Msg> {
    let window: Element<'static, Msg> = child_window(
        Space::new().width(Length::Fill).height(Length::Fill),
        "Settings",
        Space::new().height(Length::Fixed(80.0)),
        Msg::Close,
    )
    .width(300.0)
    .into();
    let mut ui = simulator(Size::new(600.0, 400.0), window);
    let at = at.unwrap_or_else(|| {
        ui.find(iced::widget::Id::new(CLOSE))
            .unwrap()
            .bounds()
            .center()
    });
    ui.point_at(at);
    let _ = ui.simulate([
        Event::Mouse(mouse::Event::CursorMoved { position: at }),
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
    ]);
    ui.into_messages().collect()
}

#[test]
fn the_close_button_closes_it() {
    assert_eq!(click(None), [Msg::Close]);
}

#[test]
fn a_click_beside_it_does_nothing() {
    assert!(click(Some(Point::new(10.0, 10.0))).is_empty());
}
