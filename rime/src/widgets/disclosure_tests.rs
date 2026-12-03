use super::*;
use crate::testing::simulator;
use crate::typography::text;
use iced::Size;

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Toggle,
}

fn view(open: bool) -> Element<'static, Msg> {
    disclosure("Jazz", open, Msg::Toggle, text("So What"))
        .trailing(text("2"))
        .into()
}

#[test]
fn open_it_shows_its_content_and_closed_it_does_not() {
    let mut ui = simulator(Size::new(300.0, 200.0), view(true));
    assert!(ui.find("Jazz").is_ok());
    assert!(ui.find("2").is_ok(), "the trailing count");
    assert!(ui.find("So What").is_ok());
    let mut ui = simulator(Size::new(300.0, 200.0), view(false));
    assert!(ui.find("Jazz").is_ok());
    assert!(ui.find("So What").is_err());
}

#[test]
fn clicking_the_heading_toggles_it() {
    let mut ui = simulator(Size::new(300.0, 200.0), view(false));
    let _ = ui.click("Jazz");
    assert_eq!(ui.into_messages().collect::<Vec<_>>(), [Msg::Toggle]);
}
