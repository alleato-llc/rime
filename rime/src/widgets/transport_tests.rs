use super::*;
use crate::testing::simulator;
use iced::{mouse, Event, Point};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Play,
    Back,
    Forward,
    Volume(f32),
}

fn view(volume: Option<f32>) -> Element<'static, Msg> {
    let mut controls = Controls::new(Msg::Play, Msg::Back, Msg::Forward);
    if let Some(level) = volume {
        controls = controls.volume(level, Msg::Volume);
    }
    transport(false, 0.0, Readout::new("", "0:00", "0:00"), controls)
}

#[test]
fn the_volume_control_shows_only_when_there_is_one() {
    let mut ui = simulator(Size::new(600.0, 80.0), view(None));
    assert!(ui.find(iced::widget::Id::new(VOLUME)).is_err());
    let mut ui = simulator(Size::new(600.0, 80.0), view(Some(0.5)));
    assert!(ui.find(iced::widget::Id::new(VOLUME)).is_ok());
}

#[test]
fn a_click_along_the_volume_slider_asks_for_that_level() {
    let mut ui = simulator(Size::new(600.0, 80.0), view(Some(0.5)));
    let b = ui.find(iced::widget::Id::new(VOLUME)).unwrap().bounds();
    // Near the right end of the slider (after the speaker and its gap).
    let at = Point::new(b.x + b.width - 4.0, b.y + b.height / 2.0);
    ui.point_at(at);
    let _ = ui.simulate([
        Event::Mouse(mouse::Event::CursorMoved { position: at }),
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
    ]);
    let said: Vec<Msg> = ui.into_messages().collect();
    let Some(Msg::Volume(level)) = said.first() else {
        panic!("{said:?}");
    };
    assert!(*level > 0.9, "{level}");
}
