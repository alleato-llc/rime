use super::*;

#[test]
fn scope_nests_and_restores() {
    // Outside any scope the default (GITHUB) is active.
    assert_eq!(tokens().bg, GITHUB.bg);
    scope(DRACULA, || {
        assert_eq!(tokens().bg, DRACULA.bg);
        // A nested scope overrides, then restores its parent on drop.
        scope(GITHUB, || assert_eq!(tokens().bg, GITHUB.bg));
        assert_eq!(tokens().bg, DRACULA.bg);
    });
    assert_eq!(tokens().bg, GITHUB.bg);
}

#[test]
fn theme_choice_toggles() {
    assert_eq!(ThemeChoice::Dark.toggled(), ThemeChoice::Light);
    assert_eq!(ThemeChoice::Light.toggled(), ThemeChoice::Dark);
    assert_eq!(ThemeChoice::default(), ThemeChoice::Dark);
}

#[test]
fn color_round_trips_through_hex() {
    // color_hex ∘ parse_color is the identity on well-formed hex (both quantize
    // to u8, so no precision drift). Opaque and alpha forms both survive.
    for hex in ["#000000", "#ffffff", "#3b4252", "#ff8800", "#12345678"] {
        let c = parse_color(hex).expect("valid hex parses");
        assert_eq!(color_hex(c), hex, "{hex} should round-trip");
    }

    // Uppercase input parses; the emitted form is canonical lowercase, opaque
    // colors drop the alpha byte.
    assert_eq!(color_hex(parse_color("#ABCDEF").unwrap()), "#abcdef");
    assert_eq!(color_hex(parse_color("#11223344").unwrap()), "#11223344");

    // Malformed input is rejected, not guessed.
    for bad in ["abcdef", "#fff", "#gggggg", "#12345", "", "#"] {
        assert!(parse_color(bad).is_none(), "{bad:?} should not parse");
    }
}

#[test]
fn palette_tokens_read_and_write_by_key() {
    // The nine advertised keys, no duplicates.
    assert_eq!(PALETTE_KEYS.len(), 9);
    let unique: std::collections::HashSet<_> = PALETTE_KEYS.iter().collect();
    assert_eq!(unique.len(), 9, "palette keys must be unique");

    // Every key resolves on a real palette; an unknown one is None.
    for &key in PALETTE_KEYS {
        assert!(DRACULA.color(key).is_some(), "{key} should resolve");
    }
    assert!(DRACULA.color("nope").is_none());

    // set(key, c) then color(key) is the value written; an unknown key is a
    // silent no-op, not a panic or a stray write.
    let mut p = DRACULA;
    let marker = parse_color("#abcdef").unwrap();
    for &key in PALETTE_KEYS {
        p.set(key, marker);
        assert_eq!(
            p.color(key),
            Some(marker),
            "{key} should read back what was set"
        );
    }
    let before = p;
    p.set("nope", Color::BLACK);
    assert_eq!(
        p.color("bg"),
        before.color("bg"),
        "unknown key must not write"
    );
}

#[test]
fn builtin_catalog_is_well_formed() {
    let themes = builtin_themes();
    assert!(!themes.is_empty());

    // Names are non-empty and unique — a theme picker keys off them.
    let names: std::collections::HashSet<_> = themes.iter().map(|(n, _, _)| *n).collect();
    assert_eq!(
        names.len(),
        themes.len(),
        "builtin theme names must be unique"
    );
    assert!(themes.iter().all(|(n, _, _)| !n.is_empty()));

    // Every catalog palette resolves all nine tokens.
    for (name, palette, _) in themes {
        for &key in PALETTE_KEYS {
            assert!(palette.color(key).is_some(), "{name} is missing {key}");
        }
    }

    // The bool flags dark vs light; the catalog ships both kinds.
    assert!(
        themes.iter().any(|(_, _, dark)| *dark),
        "expected a dark theme"
    );
    assert!(
        themes.iter().any(|(_, _, dark)| !*dark),
        "expected a light theme"
    );
}

#[test]
fn persistence_round_trips_and_defaults_to_dark() {
    let dir = std::env::temp_dir().join("rime-theme-test");
    let path = dir.join("choice");
    let _ = std::fs::remove_file(&path);

    // Missing file → Dark.
    assert_eq!(load(&path), ThemeChoice::Dark);

    save(&path, ThemeChoice::Light);
    assert_eq!(load(&path), ThemeChoice::Light);
    save(&path, ThemeChoice::Dark);
    assert_eq!(load(&path), ThemeChoice::Dark);

    let _ = std::fs::remove_file(&path);
}

#[test]
fn on_fill_puts_white_on_deep_fills_and_dark_on_bright_ones() {
    let white = Color::WHITE;
    // System blue and a strong red take white, as native buttons do, even
    // though black has the higher raw contrast on that blue.
    assert_eq!(on_fill(MACOS_LIGHT.accent), white);
    assert_eq!(on_fill(MACOS_DARK.accent), white);
    assert_eq!(on_fill(MACOS_DARK.danger), white);
    assert_eq!(on_fill(GITHUB.accent), white);
    assert_eq!(on_fill(Color::BLACK), white);
    // Bright and pastel fills take dark text.
    assert_ne!(on_fill(MACOS_DARK.success), white);
    assert_ne!(on_fill(DRACULA.accent), white);
    assert_ne!(on_fill(Color::WHITE), white);
}

#[test]
fn light_status_colors_are_readable_as_text() {
    // rime draws these tokens as text on `surface`; hold them to 4.5:1.
    let lum = |c: Color| {
        let f = |v: f32| {
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
    };
    let contrast = |a: Color, b: Color| {
        let (hi, lo) = if lum(a) > lum(b) {
            (lum(a), lum(b))
        } else {
            (lum(b), lum(a))
        };
        (hi + 0.05) / (lo + 0.05)
    };
    for (theme, p) in [
        ("macOS Light", MACOS_LIGHT),
        ("Windows 95", WINDOWS_95),
        ("Windows 98", WINDOWS_98),
        ("Windows 2000", WINDOWS_2000),
        ("Windows XP", WINDOWS_XP),
        ("System 7", SYSTEM_7),
    ] {
        for (name, color) in [
            ("success", p.success),
            ("warn", p.warn),
            ("danger", p.danger),
            ("muted", p.muted),
        ] {
            let ratio = contrast(color, p.surface);
            assert!(ratio >= 4.5, "{theme}: {name} is {ratio:.2}:1 on surface");
        }
    }
    // And a title on the bar it is written on: on all of it if it is centred. One at
    // the left is on the bar's first color; Windows 2000's fades out under it.
    for theme in BuiltinTheme::ALL {
        if let Some(title) = theme.chrome().title {
            let mut under: Vec<Color> = title.glass.iter().map(|stop| stop.1).collect();
            // The thin highlight along the top of the glass is above the text.
            under.retain(|color| *color != title.glass[0].1);
            under.push(title.from);
            if title.layout != TitleLayout::Trailing {
                under.push(title.to);
            }
            for color in under {
                let ratio = contrast(title.ink, color);
                assert!(ratio >= 3.0, "{theme}: the title is {ratio:.2}:1");
            }
        }
    }
}

#[test]
fn surface_theme_fields_take_surface_and_hairline() {
    let p = MACOS_LIGHT;
    let theme = p.surface_theme("macOS Light");
    let extended = theme.extended_palette();
    assert_eq!(extended.background.base.color, p.surface);
    assert_eq!(extended.background.weak.color, p.surface);
    assert_eq!(extended.background.strong.color, p.hairline);
    assert_eq!(extended.primary.base.text, Color::WHITE);
    // The plain theme is untouched by all of this.
    assert_eq!(
        p.iced_theme("x").extended_palette().background.base.color,
        p.bg
    );
}

/// `top` laid over the opaque `under`.
fn over(top: Color, under: Color) -> Color {
    let blend = |a: f32, b: f32| a * top.a + b * (1.0 - top.a);
    Color::from_rgb(
        blend(top.r, under.r),
        blend(top.g, under.g),
        blend(top.b, under.b),
    )
}

#[test]
fn the_tinted_dark_material_stays_darker_than_its_panes_by_default() {
    // The dark material over a light desktop, as a real window showed it.
    let material = Color::from_rgb8(0x4d, 0x4d, 0x4d);
    let p = MACOS_DARK;
    let tinted = over(p.window_tint(p.translucency(None)), material);
    let luma = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
    assert!(luma(tinted) <= luma(p.surface), "{tinted:?}");
}

#[test]
fn translucency_is_chosen_or_the_palettes_own() {
    assert_eq!(MACOS_DARK.translucency(None), 0.28);
    assert_eq!(MACOS_LIGHT.translucency(None), 0.6);
    assert_eq!(MACOS_DARK.translucency(Some(45)), 0.45);
    assert_eq!(MACOS_DARK.translucency(Some(250)), 1.0);
}

#[test]
fn none_is_solid_and_the_tints_keep_their_colour() {
    for p in [MACOS_LIGHT, MACOS_DARK] {
        assert_eq!(p.window_tint(0.0), p.bg);
        assert_eq!(p.translucent_surface(0.0), p.surface);
        assert_eq!(p.window_tint(1.0).a, 0.0);
        for (tint, of) in [
            (p.window_tint(0.5), p.bg),
            (p.translucent_surface(0.5), p.surface),
        ] {
            assert!(tint.a > 0.0 && tint.a < 1.0);
            assert_eq!((tint.r, tint.g, tint.b), (of.r, of.g, of.b));
        }
    }
}
