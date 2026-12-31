use super::*;
use crate::theme::BuiltinTheme;

const THEMES: [BuiltinTheme; 4] = [
    BuiltinTheme::GitHubLight,
    BuiltinTheme::Windows95,
    BuiltinTheme::WindowsXp,
    BuiltinTheme::System7,
];

#[cfg(feature = "testing")]
#[test]
fn the_label_is_part_of_it() {
    for theme in THEMES {
        let _theme = theme.enter();
        for label in ["Replace", "Follow"] {
            let boxes = iced::widget::column![
                checkbox("Replace", false, "Replace"),
                crate::widgets::toggle("Follow", true, "Follow"),
            ];
            let mut ui = crate::testing::simulator(iced::Size::new(300.0, 100.0), boxes);
            ui.click(label).unwrap();
            assert_eq!(ui.into_messages().collect::<Vec<_>>(), [label], "{theme}");
        }
    }
}

#[cfg(feature = "testing")]
#[test]
fn checked_and_not_can_be_told_apart() {
    use crate::testing::render;
    for theme in THEMES {
        let _theme = theme.enter();
        let look = theme.iced_theme();
        let draw = |on| render(checkbox("", on, ()), &look, iced::Size::new(40.0, 20.0)).pixels;
        assert_ne!(draw(true), draw(false), "{theme}");
    }
}
