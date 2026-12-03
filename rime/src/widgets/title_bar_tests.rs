use super::*;
use crate::testing::simulator;
use iced::{Event, Size};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Drag,
    Close,
    Minimize,
    Zoom,
}

fn bar() -> Element<'static, Msg> {
    title_bar("Player")
        .on_drag(Msg::Drag)
        .on_close(Msg::Close)
        .on_minimize(Msg::Minimize)
        .on_zoom(Msg::Zoom)
        .into()
}

/// What pressing (and releasing) at the middle of `id` sends, `clicks`
/// times in a row.
fn press(id: &'static str, clicks: usize) -> Vec<Msg> {
    let mut ui = simulator(Size::new(600.0, HEIGHT + 1.0), bar());
    let b = ui.find(iced::widget::Id::new(id)).unwrap().bounds();
    let at = b.center();
    ui.point_at(at);
    let mut events = vec![Event::Mouse(mouse::Event::CursorMoved { position: at })];
    for _ in 0..clicks {
        events.push(Event::Mouse(mouse::Event::ButtonPressed(
            mouse::Button::Left,
        )));
        events.push(Event::Mouse(mouse::Event::ButtonReleased(
            mouse::Button::Left,
        )));
    }
    let _ = ui.simulate(events);
    ui.into_messages().collect()
}

#[test]
fn each_button_asks_for_its_own_action() {
    assert_eq!(press(CLOSE, 1), [Msg::Close]);
    assert_eq!(press(MINIMIZE, 1), [Msg::Minimize]);
    assert_eq!(press(ZOOM, 1), [Msg::Zoom]);
}

#[test]
fn the_bar_drags_the_window_and_a_double_click_zooms_it() {
    assert_eq!(press(DRAG, 1), [Msg::Drag]);
    let twice = press(DRAG, 2);
    assert!(twice.contains(&Msg::Zoom), "{twice:?}");
}

#[test]
fn a_button_with_nothing_to_send_is_left_out() {
    let only_close: Element<'static, Msg> = title_bar("Player").on_close(Msg::Close).into();
    let mut ui = simulator(Size::new(600.0, HEIGHT + 1.0), only_close);
    assert!(ui.find(iced::widget::Id::new(CLOSE)).is_ok());
    assert!(ui.find(iced::widget::Id::new(MINIMIZE)).is_err());
    assert!(ui.find(iced::widget::Id::new(ZOOM)).is_err());
    assert!(ui.find("Player").is_ok());
}

#[test]
fn an_icon_sits_before_the_title() {
    use crate::testing::render;
    let handle = iced::widget::image::Handle::from_rgba(1, 1, vec![200, 30, 30, 255]);
    let plain: Element<'static, Msg> = title_bar("Player").into();
    let with_icon: Element<'static, Msg> = title_bar("Player").icon(handle).into();
    let size = Size::new(600.0, HEIGHT + 1.0);
    let a = render(plain, &iced::Theme::Light, size);
    let b = render(with_icon, &iced::Theme::Light, size);
    assert_ne!(a.pixels, b.pixels, "the icon is drawn");
}
