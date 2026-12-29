use super::*;
use crate::theme::{builtin_themes, WINDOWS_95_CHROME, WINDOWS_XP_CHROME};

/// The built-in themes that come with a chrome.
const RETRO: [&str; 6] = [
    "Windows 95",
    "Windows 98",
    "Windows XP",
    "Windows XP Classic",
    "Windows 7 Classic",
    "System 7",
];

#[test]
fn a_scope_restores_the_chrome_before_it() {
    assert_eq!(chrome(), Chrome::SOFT);
    {
        let _outer = enter_chrome(WINDOWS_95_CHROME);
        assert_eq!(chrome(), WINDOWS_95_CHROME);
        {
            let _inner = enter_chrome(WINDOWS_XP_CHROME);
            assert_eq!(chrome(), WINDOWS_XP_CHROME);
        }
        assert_eq!(chrome(), WINDOWS_95_CHROME);
    }
    assert_eq!(chrome(), Chrome::SOFT);
}

#[test]
fn only_the_retro_themes_have_a_chrome() {
    // Both ways: a retro theme renamed in the catalog would silently lose its
    // chrome, since an unknown name is the house look.
    for (name, _, _) in builtin_themes() {
        assert_eq!(
            Chrome::for_theme(name) != Chrome::SOFT,
            RETRO.contains(name),
            "{name}"
        );
    }
    for name in RETRO {
        assert!(builtin_themes().iter().any(|(n, _, _)| *n == name));
    }
    assert_eq!(Chrome::for_theme("nope"), Chrome::SOFT);
}

#[test]
fn soft_changes_nothing() {
    let border = Border {
        color: Color::BLACK,
        width: 1.0,
        radius: 12.0.into(),
    };
    let shadow = Shadow {
        color: Color::BLACK,
        blur_radius: 8.0,
        ..Shadow::default()
    };
    let c = Chrome::SOFT;
    assert_eq!(c.border(border), border);
    assert_eq!(c.outline(border), border);
    assert_eq!(c.shadow(shadow), shadow);
    assert_eq!(
        (c.corner(7.0), c.button_corner(7.0), c.round(9.0)),
        (7.0, 7.0, 9.0)
    );
    assert_eq!(c.field(Color::BLACK), Color::BLACK);
    assert_eq!(c.face(Color::BLACK), Color::BLACK);
}

#[test]
fn corners_follow_the_chrome() {
    let bevel = Chrome::for_theme("Windows 95");
    assert_eq!(
        (
            bevel.corner(12.0),
            bevel.button_corner(8.0),
            bevel.round(9.0)
        ),
        (0.0, 0.0, 0.0)
    );
    // Luna caps a large radius, leaves a small one, and keeps circles round.
    let luna = Chrome::for_theme("Windows XP");
    assert_eq!(
        (luna.corner(12.0), luna.corner(4.0), luna.round(9.0)),
        (8.0, 4.0, 9.0)
    );
    // System 7: square windows, rounded buttons.
    let system = Chrome::for_theme("System 7");
    assert_eq!((system.corner(12.0), system.button_corner(8.0)), (0.0, 8.0));
}
