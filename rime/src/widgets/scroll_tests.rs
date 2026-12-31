use super::*;

#[cfg(feature = "testing")]
#[test]
fn the_bevel_follows_the_thumb() {
    use crate::testing::{image_of, simulator_on, Backend};
    use iced::mouse::{Event as Mouse, ScrollDelta};
    use iced::{Event, Point, Size};

    let _theme = crate::theme::BuiltinTheme::Windows95.enter();
    let look = crate::theme::WINDOWS_95.iced_theme("Windows 95");
    let tall = iced::widget::Space::new().width(100).height(400);
    let size = Size::new(100.0, 100.0);
    let content: Element<'_, ()> = scroll(tall).height(100).into();
    let mut ui = simulator_on(Backend::Software, size, content);
    // The rows where the bar's right edge is black: the thumb's shaded side.
    let edge = |ui: &mut _| {
        let image = image_of(ui, Backend::Software, &look);
        let (w, scale) = (image.width as usize, image.width as usize / 100);
        let dark = |y: &usize| image.pixels[(y * scale * w + w - 1) * 4..][..3] == [0, 0, 0];
        let rows: Vec<usize> = (0..100).filter(dark).collect();
        (rows[0], rows[rows.len() - 1])
    };
    assert_eq!(
        edge(&mut ui),
        (0, 24),
        "a quarter of it shows, from the top"
    );
    ui.point_at(Point::new(50.0, 50.0));
    let _ = ui.simulate([Event::Mouse(Mouse::WheelScrolled {
        delta: ScrollDelta::Pixels { x: 0.0, y: -200.0 },
    })]);
    assert_eq!(edge(&mut ui), (50, 74), "half way down");
}

#[cfg(feature = "testing")]
#[test]
fn a_retro_bar_is_beside_the_content() {
    use crate::testing::simulator;
    use iced::widget::{container, Id};
    let width = |theme: crate::theme::BuiltinTheme, height: f32| {
        let _theme = theme.enter();
        let content = container(iced::widget::Space::new().height(height))
            .width(Length::Fill)
            .id(Id::new("content"));
        let view: Element<'_, ()> = scroll(content).width(100).height(100).into();
        let mut ui = simulator(iced::Size::new(100.0, 100.0), view);
        ui.find(Id::new("content")).unwrap().bounds().width
    };
    use crate::theme::BuiltinTheme::{GitHubLight, WindowsXp};
    assert_eq!(width(GitHubLight, 400.0), 100.0);
    assert_eq!(width(WindowsXp, 400.0), 100.0 - BAR);
    assert_eq!(width(WindowsXp, 50.0), 100.0, "no bar where it all fits");
}
