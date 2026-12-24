//! The sections that hold state do what they say: driven through the real
//! widgets, as a person would.

use iced::{mouse, Element, Size};
use rime::testing::Harness;

use super::*;

impl Harness for Windowing {
    type Message = Msg;

    fn view(&self) -> Element<'_, Msg> {
        Windowing::view(self)
    }

    fn send(&mut self, message: Msg) {
        self.update(message);
    }

    fn size(&self) -> Size {
        Size::new(680.0, 3200.0)
    }
}

#[test]
fn a_dialog_closes_and_opens_again() {
    let mut w = Windowing::default();
    assert!(w.shows("Delete file-003?"));
    w.click("Cancel");
    assert!(!w.shows("Delete file-003?"));
    w.click("Ask again");
    assert!(w.shows("Delete file-003?"));
}

#[test]
fn picking_a_day_writes_the_date() {
    let mut w = Windowing::default();
    w.click("25");
    assert_eq!(w.date, "2026-03-25");
}

#[test]
fn settings_change_section() {
    let mut w = Windowing::default();
    assert!(!w.shows("Follow the system"));
    w.click("Appearance");
    assert!(w.shows("Follow the system"));
}

#[test]
fn a_dragged_tab_takes_the_place_of_the_one_it_is_over() {
    let mut w = Windowing::default();
    // Pressed and held: a whole click would let go of it. Not `main.rs`,
    // whose label carries the unsaved mark.
    w.act(|ui| {
        let tab = ui.find("theme.rs").expect("the tab is there").bounds();
        ui.point_at(tab.center());
        let press = mouse::Event::ButtonPressed(mouse::Button::Left);
        let _ = ui.simulate([iced::Event::Mouse(press)]);
    });
    w.update(Msg::HoverTab(Some(2)));
    w.update(Msg::DropTab);
    let names: Vec<&str> = w.tabs.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["main.rs", "grid.rs", "theme.rs"]);
    assert_eq!(w.tab, 2, "the dragged tab is still the open one");
}

#[test]
fn closing_tabs_leaves_one_open() {
    let mut w = Windowing::default();
    for _ in 0..5 {
        w.update(Msg::CloseTab(0));
    }
    assert_eq!(w.tabs.len(), 1);
    assert_eq!(w.tab, 0);
}
