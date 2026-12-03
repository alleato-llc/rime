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

#[test]
fn a_plain_label_is_in_the_body_font_and_a_heading_in_the_heading_font() {
    use crate::testing::render;
    use crate::typography::{enter, Fonts};
    use iced::{Font, Size, Theme};
    let draw = |fonts: Fonts, plain: bool| {
        let _scope = enter(fonts);
        let d = disclosure("Kind of Blue", false, Msg::Toggle, text(""));
        let d = if plain { d.plain() } else { d };
        let view: Element<'_, Msg> = d.into();
        render(view, &Theme::Light, Size::new(240.0, 40.0)).pixels
    };
    let mono = Font::MONOSPACE;
    let headed = Fonts {
        body: None,
        heading: Some(mono),
    };
    let body_only = Fonts::default();
    assert_ne!(
        draw(headed, false),
        draw(body_only, false),
        "a heading uses the heading font"
    );
    assert_eq!(
        draw(headed, true),
        draw(body_only, true),
        "a plain label does not"
    );
}
