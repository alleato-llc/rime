use super::*;

#[test]
fn system_follows_the_system_and_the_others_do_not() {
    assert!(Appearance::System.is_dark(true));
    assert!(!Appearance::System.is_dark(false));
    assert!(Appearance::Dark.is_dark(false));
    assert!(!Appearance::Light.is_dark(true));
    assert_eq!(Appearance::System.forced(), None);
    assert_eq!(Appearance::Light.forced(), Some(false));
    assert_eq!(Appearance::Dark.forced(), Some(true));
}

#[test]
fn the_palette_is_macos_with_the_accent() {
    let light = Appearance::Light.palette(true, Accent::Green);
    assert_eq!(light.bg, MACOS_LIGHT.bg);
    assert_eq!(light.accent, Accent::Green.color());
    let dark = Appearance::System.palette(true, Accent::Blue);
    assert_eq!(dark.bg, MACOS_DARK.bg);
    assert_eq!(dark.accent, Accent::Blue.color());
}

#[test]
fn every_choice_has_its_own_name() {
    let names: std::collections::HashSet<_> = Accent::ALL.iter().map(|a| a.name()).collect();
    assert_eq!(names.len(), Accent::ALL.len());
    assert_eq!(
        Appearance::ALL.map(Appearance::name),
        ["System", "Light", "Dark"]
    );
}
