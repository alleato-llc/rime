//! The graph and the code editor as the GPU draws them. Skips without one.

#![cfg(feature = "testing")]

use iced::widget::text_editor::{Action, Content};
use iced::widget::{column, container};
use iced::{Color, Element, Length, Point, Rectangle, Size};
use rime::testing::{check_golden_within, gpu_available, render_on, Backend, Tolerance};
use rime::theme::{enter, tokens, MACOS_LIGHT};
use rime::widgets::code_editor::{Ink, Mark};
use rime::widgets::graph::{Card, Edge, View};
use rime::widgets::{code_editor, graph};

const RED: Color = Color::from_rgb(0.8, 0.1, 0.1);
const BLUE: Color = Color::from_rgb(0.1, 0.4, 0.8);

fn card(id: usize, x: f32, y: f32, title: &str) -> Card {
    Card {
        id,
        bounds: Rectangle::new(Point::new(x, y), Size::new(200.0, 90.0)),
        title: title.into(),
        subtitle: "a name that is a good deal too long to fit on it".into(),
        readouts: vec![("41 s".into(), RED), ("1.2M".into(), BLUE)],
        badge: None,
        tint: BLUE,
        outline: None,
        level: 0.4,
        faded: false,
    }
}

fn edge(x: f32, dashed: bool) -> Edge {
    Edge {
        from: Point::new(x, 170.0),
        to: Point::new(220.0, 110.0),
        width: if dashed { 1.5 } else { 6.0 },
        color: BLUE,
        dashed,
        label: Some("706k".into()),
        faded: dashed,
    }
}

#[test]
fn they_match_their_golden_within_a_gpus_tolerance() {
    if !gpu_available() {
        eprintln!("skipping: no GPU adapter");
        return;
    }
    let _palette = enter(MACOS_LIGHT);
    let diagram = |view| {
        let mut cards = vec![
            card(0, 120.0, 20.0, "Selected"),
            card(1, 10.0, 170.0, "Outlined, with a badge"),
            card(2, 230.0, 170.0, "Faded"),
        ];
        cards[1].outline = Some(RED);
        cards[1].badge = Some(("23x".into(), RED));
        cards[1].tint = RED;
        cards[2].faded = true;
        let edges = vec![edge(110.0, false), edge(330.0, true)];
        graph(cards, edges, Size::new(440.0, 280.0))
            .selected(Some(0))
            .view(view)
            .on_view(|_| Action::SelectAll)
    };
    let content = Content::with_text("select a_long_column_name\nfrom orders o -- all");
    let editor = code_editor(&content)
        .inks(vec![
            Ink {
                range: 0..6,
                color: BLUE,
                bold: true,
            },
            Ink {
                range: 26..30,
                color: BLUE,
                bold: true,
            },
        ])
        .marks(vec![Mark {
            range: 7..37,
            color: Color { a: 0.25, ..BLUE },
        }])
        .on_action(|action| action);
    let bg = tokens().bg;
    let close = View::At {
        zoom: 1.6,
        center: Point::new(110.0, 190.0),
    };
    let view: Element<'_, Action> = container(
        column![
            container(diagram(View::Fit)).height(290),
            container(diagram(close)).height(150),
            container(editor).height(60),
        ]
        .spacing(10),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(move |_| container::background(bg))
    .into();
    let theme = tokens().surface_theme("macOS Light");
    let image = render_on(Backend::Gpu, view, &theme, Size::new(460.0, 520.0));
    let golden = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/graph.png");
    let tolerance = Tolerance {
        channel: 3,
        pixels: 0.002,
        masks: Vec::new(),
    };
    let update = std::env::var_os("RIME_UPDATE_GOLDENS").is_some();
    if let Err(e) = check_golden_within(&golden, &image, update, &tolerance) {
        panic!("{e}");
    }
}
