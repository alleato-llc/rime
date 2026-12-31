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

#[test]
fn an_icon_at_the_end_sits_at_the_far_right() {
    use crate::testing::render;
    let handle = iced::widget::image::Handle::from_rgba(1, 1, vec![200, 30, 30, 255]);
    let bar: Element<'static, Msg> = title_bar("Player")
        .on_close(Msg::Close)
        .icon(handle)
        .icon_place(IconPlace::End)
        .into();
    let size = Size::new(600.0, HEIGHT + 1.0);
    let image = render(bar, &iced::Theme::Light, size);
    // The icon's red, found only in the bar's last stretch.
    let w = image.width as usize;
    let red_at: Vec<usize> = (0..w)
        .filter(|&x| {
            let i = ((HEIGHT as usize / 2) * w + x) * 4;
            let px = &image.pixels[i..i + 3];
            px[0] > 150 && px[1] < 80 && px[2] < 80
        })
        .collect();
    assert!(!red_at.is_empty(), "the icon is drawn");
    assert!(red_at.iter().all(|&x| x > w * 9 / 10), "{red_at:?} of {w}");
}

#[test]
fn with_the_system_buttons_none_are_drawn_and_their_room_is_kept() {
    let bar: Element<'static, Msg> = title_bar("Player")
        .on_drag(Msg::Drag)
        .on_close(Msg::Close)
        .on_minimize(Msg::Minimize)
        .on_zoom(Msg::Zoom)
        .system_buttons(true)
        .into();
    let mut ui = simulator(Size::new(600.0, HEIGHT + 1.0), bar);
    for id in [CLOSE, MINIMIZE, ZOOM] {
        assert!(ui.find(iced::widget::Id::new(id)).is_err(), "{id} drawn");
    }
    let drag = ui.find(iced::widget::Id::new(DRAG)).unwrap().bounds();
    assert_eq!(drag.x, SYSTEM_BUTTONS);
    assert_eq!(drag.height, SYSTEM_HEIGHT);
}

/// Where each button and the title are, from the left, in `theme`.
fn places(theme: crate::theme::BuiltinTheme) -> [f32; 4] {
    let _theme = theme.enter();
    let mut ui = simulator(Size::new(600.0, HEIGHT + 1.0), bar());
    let [close, minimize, zoom] =
        [CLOSE, MINIMIZE, ZOOM].map(|id| ui.find(iced::widget::Id::new(id)).unwrap().bounds().x);
    [close, minimize, zoom, ui.find("Player").unwrap().bounds().x]
}

#[test]
fn a_retro_theme_puts_the_buttons_where_its_system_did() {
    use crate::theme::BuiltinTheme;
    // The house look, after macOS.
    let [close, minimize, zoom, title] = places(BuiltinTheme::GitHubLight);
    assert!(close < minimize && minimize < zoom && zoom < title);
    for windows in [BuiltinTheme::Windows95, BuiltinTheme::WindowsXp] {
        let [close, minimize, zoom, title] = places(windows);
        assert!(title < 20.0, "{windows}: the title is at {title}");
        assert!(500.0 < minimize && minimize < zoom && zoom < close);
    }
    let [close, minimize, zoom, title] = places(BuiltinTheme::System7);
    assert!(close < 20.0 && 200.0 < title && title < 300.0);
    assert!(500.0 < minimize && minimize < zoom);
}

#[test]
fn every_button_still_works_in_a_retro_theme() {
    for theme in [
        crate::theme::BuiltinTheme::Windows98,
        crate::theme::BuiltinTheme::WindowsXp,
        crate::theme::BuiltinTheme::System7,
    ] {
        let _theme = theme.enter();
        assert_eq!(press(CLOSE, 1), [Msg::Close]);
        assert_eq!(press(MINIMIZE, 1), [Msg::Minimize]);
        assert_eq!(press(ZOOM, 1), [Msg::Zoom]);
        assert_eq!(press(DRAG, 1), [Msg::Drag]);
    }
}

#[test]
fn the_systems_own_buttons_keep_their_room_in_a_retro_theme() {
    let _theme = crate::theme::BuiltinTheme::Windows95.enter();
    let bar: Element<'static, Msg> = title_bar("Player")
        .on_drag(Msg::Drag)
        .system_buttons(true)
        .into();
    let mut ui = simulator(Size::new(600.0, HEIGHT + 1.0), bar);
    let title = ui.find("Player").unwrap().bounds().x;
    assert!((SYSTEM_BUTTONS..SYSTEM_BUTTONS + 20.0).contains(&title));
}
