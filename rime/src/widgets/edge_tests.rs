use super::*;
use crate::theme::WINDOWS_95_CHROME;

fn bevel() -> Bevel {
    match WINDOWS_95_CHROME.edges {
        Edges::Bevel(bevel) => bevel,
        other => panic!("Windows 95 is bevelled, not {other:?}"),
    }
}

#[test]
fn sunken_is_lit_from_the_other_side() {
    let b = bevel();
    let [Some((top, bottom)), _] = lines(b, Surface::Raised) else {
        panic!("a raised edge has an outer line");
    };
    assert_eq!((top, bottom), (b.highlight, b.dark));
    let [Some((top, bottom)), _] = lines(b, Surface::Sunken) else {
        panic!("a sunken edge has an outer line");
    };
    assert_eq!((top, bottom), (b.shadow, b.highlight));
}

#[test]
fn the_house_look_is_not_wrapped() {
    // The wrapper would add a node to every control's tree and layout.
    let tag = |element: &Element<'_, ()>| element.as_widget().tag();
    let bare = || container(iced::widget::Space::new());
    let plain = tag(&bare().into());
    assert_eq!(tag(&edged(bare(), Surface::Raised)), plain);

    let _chrome = crate::theme::enter_chrome(WINDOWS_95_CHROME);
    assert_ne!(tag(&edged(bare(), Surface::Raised)), plain);
}

#[cfg(feature = "testing")]
#[test]
fn a_button_sinks_while_it_is_pressed() {
    use crate::testing::{image_of, simulator_on, Backend};
    use iced::Point;

    let theme = crate::theme::WINDOWS_95.iced_theme("Windows 95");
    let _theme = crate::theme::BuiltinTheme::Windows95.enter();
    let button = crate::widgets::button::secondary("Go", ());
    let mut ui = simulator_on(Backend::Software, Size::new(80.0, 40.0), button);
    // Its top-left pixel is the edge's outer line: lit when it stands up.
    let corner = |ui: &mut _| image_of(ui, Backend::Software, &theme).pixels[..3].to_vec();
    let (up, down) = (vec![0xff; 3], vec![0x80; 3]);

    assert_eq!(corner(&mut ui), up);
    ui.point_at(Point::new(10.0, 10.0));
    let _ = ui.simulate([Event::Mouse(mouse::Event::ButtonPressed(
        mouse::Button::Left,
    ))]);
    assert_eq!(corner(&mut ui), down);
    // Dragged off, it would not fire, and it says so by standing up again.
    ui.point_at(Point::new(79.0, 39.0));
    assert_eq!(corner(&mut ui), up);
    ui.point_at(Point::new(10.0, 10.0));
    let _ = ui.simulate([Event::Mouse(mouse::Event::ButtonReleased(
        mouse::Button::Left,
    ))]);
    assert_eq!(corner(&mut ui), up);
    assert_eq!(ui.into_messages().count(), 1);
}
