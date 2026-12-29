use super::*;
use crate::theme::{chrome, tokens, GITHUB, SYSTEM_7, WINDOWS_95, WINDOWS_95_CHROME};

#[test]
fn the_values_are_the_catalog() {
    assert_eq!(BuiltinTheme::ALL.len(), builtin_themes().len());
    for (i, theme) in BuiltinTheme::ALL.iter().enumerate() {
        assert_eq!(*theme as usize, i, "{theme:?} is out of order");
        // The variant is its name without the spaces, whatever the case.
        let plain = theme.name().replace(' ', "").to_lowercase();
        assert_eq!(format!("{theme:?}").to_lowercase(), plain);
    }
}

#[test]
fn a_saved_theme_must_still_be_offered() {
    let offered = [BuiltinTheme::Nord, BuiltinTheme::Windows95];
    let saved = |name| BuiltinTheme::saved(name, &offered);
    assert_eq!(saved("Windows 95\n"), BuiltinTheme::Windows95);
    assert_eq!(saved("Dracula"), BuiltinTheme::Nord);
    assert_eq!(saved(""), BuiltinTheme::Nord);
}

#[test]
fn entering_brings_the_colors_and_the_shape() {
    {
        let _theme = BuiltinTheme::Windows95.enter();
        assert_eq!(tokens().bg, WINDOWS_95.bg);
        assert_eq!(chrome(), WINDOWS_95_CHROME);
        {
            let _inner = BuiltinTheme::System7.enter();
            assert_eq!(tokens().bg, SYSTEM_7.bg);
        }
        assert_eq!(chrome(), WINDOWS_95_CHROME);
    }
    assert_eq!(tokens().bg, GITHUB.bg);
    assert_eq!(chrome(), Chrome::SOFT);
}
