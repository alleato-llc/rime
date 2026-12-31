//! The retro themes' title bars and windows as the GPU draws them, which is the only
//! way to see the glyphs on their buttons. Skips without one.

#![cfg(feature = "testing")]

use iced::widget::{column, container, row};
use iced::{Element, Length, Size};
use rime::testing::{check_golden_within, gpu_available, render_on, Backend, Tolerance};
use rime::theme::{tokens, BuiltinTheme};
use rime::typography::text;
use rime::widgets::{button, child_window, labeled, text_field, title_bar, title_strip};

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

#[test]
fn they_match_their_goldens_within_a_gpus_tolerance() {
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
    let failures: Vec<String> = THEMES
        .into_iter()
        .filter_map(|theme| {
            let _theme = theme.enter();
            let look = theme.palette().surface_theme(theme.name());
            let image = render_on(Backend::Gpu, parts(), &look, Size::new(400.0, 330.0));
            let stem = theme.name().to_lowercase().replace(' ', "-");
            let golden = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("tests/golden/window-{stem}.png"));
            check_golden_within(&golden, &image, update, &tolerance)
                .err()
                .map(|problem| format!("{theme}: {problem}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
