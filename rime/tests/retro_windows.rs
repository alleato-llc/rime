//! The retro themes' windows and controls as the GPU draws them, which is the only way
//! to see the glyphs on the windows' buttons. Skips without one.

#![cfg(feature = "testing")]

use iced::widget::{column, container, row};
use iced::{Element, Length, Size};
use rime::testing::{check_golden_within, gpu_available, render_on, Backend, Tolerance};
use rime::theme::{tokens, BuiltinTheme};
use rime::typography::text;
use rime::widgets::{
    button, checkbox, child_window, form_group, form_switch, labeled, meter, scroll, select,
    slider, tabs, text_field, title_bar, title_strip, toggle, Tab, TabBarStyle,
};

const THEMES: [BuiltinTheme; 5] = [
    BuiltinTheme::Windows95,
    BuiltinTheme::Windows98,
    BuiltinTheme::Windows2000,
    BuiltinTheme::WindowsXp,
    BuiltinTheme::System7,
];

/// A title bar, a title strip with a control, and a window over them.
fn parts() -> Element<'static, ()> {
    let p = tokens();
    let window = child_window(
        container(text("Behind"))
            .padding(8)
            .width(Length::Fill)
            .height(Length::Fill),
        "Settings",
        column![
            labeled("Name", text_field("type here", "Player", |_| ())),
            row![button::primary("OK", ()), button::secondary("Cancel", ())].spacing(8),
        ]
        .spacing(12),
        (),
    )
    .width(280.0);
    container(
        column![
            title_bar("Player")
                .on_drag(())
                .on_close(())
                .on_minimize(())
                .on_zoom(()),
            title_strip("notes.txt", vec![button::ghost("Reattach", ()).into()]),
            container(window).height(Length::Fixed(230.0)),
        ]
        .spacing(10),
    )
    .padding(10)
    .width(Length::Fill)
    .height(Length::Fill)
    .style(move |_| container::background(p.bg))
    .into()
}

/// The controls a retro theme draws its own way.
fn controls() -> Element<'static, ()> {
    let p = tokens();
    let lines = (1..=12).map(|n| text(format!("Line {n}")).size(13).into());
    let tab = |label: &str| Tab::new(label);
    container(
        column![
            tabs(
                vec![tab("General"), tab("Output"), tab("About")],
                1,
                None,
                |_| (),
                |_| (),
                |_| (),
                |_| (),
                (),
                TabBarStyle::default(),
            ),
            row![
                checkbox("Checked", true, ()),
                checkbox("Not checked", false, ()),
            ]
            .spacing(16),
            toggle("A switch, in other themes", true, ()),
            slider("Quality", 0.0..=1.0, 0.6, "60%", |_| ()),
            meter("Copying", "62%", 0.62, p.accent),
            select(&["Large", "Small"][..], Some("Large"), |_| ()).width(160),
            form_group(Some("Group"), vec![form_switch("In a group", false, ())]),
            row![
                scroll(column(lines).width(Length::Fill))
                    .height(110)
                    .width(150),
                scroll(container(text("A line too long to be shown whole in the room")).padding(6))
                    .horizontal()
                    .width(190),
            ]
            .spacing(16),
        ]
        .spacing(12),
    )
    .padding(10)
    .width(Length::Fill)
    .height(Length::Fill)
    .style(move |_| container::background(p.bg))
    .into()
}

/// Draws `view` in each theme and compares it with `tests/golden/<name>-<theme>.png`.
fn check(name: &str, size: Size, themes: &[BuiltinTheme], view: fn() -> Element<'static, ()>) {
    if !gpu_available() {
        eprintln!("skipping: no GPU adapter");
        return;
    }
    let update = std::env::var_os("RIME_UPDATE_GOLDENS").is_some();
    let tolerance = Tolerance {
        channel: 3,
        pixels: 0.002,
        masks: Vec::new(),
    };
    let failures: Vec<String> = themes
        .iter()
        .filter_map(|theme| {
            let _theme = theme.enter();
            let look = theme.palette().surface_theme(theme.name());
            let image = render_on(Backend::Gpu, view(), &look, size);
            let stem = theme.name().to_lowercase().replace(' ', "-");
            let golden = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("tests/golden/{name}-{stem}.png"));
            check_golden_within(&golden, &image, update, &tolerance)
                .err()
                .map(|problem| format!("{theme}: {problem}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn windows_match_their_goldens() {
    check("window", Size::new(400.0, 330.0), &THEMES, parts);
}

#[test]
fn controls_match_their_goldens() {
    check("controls", Size::new(400.0, 500.0), &THEMES, controls);
}

/// Only the themes whose fonts are embedded: the others' are the system's.
#[cfg(feature = "retro-fonts")]
#[test]
fn the_embedded_fonts_match_their_goldens() {
    use rime::typography::{enter, retro::fonts_for};
    let windows = || {
        let _fonts = enter(fonts_for(BuiltinTheme::Windows95));
        controls()
    };
    let mac = || {
        let _fonts = enter(fonts_for(BuiltinTheme::System7));
        controls()
    };
    let size = Size::new(400.0, 500.0);
    check("fonts", size, &[BuiltinTheme::Windows95], windows);
    check("fonts", size, &[BuiltinTheme::System7], mac);
}
