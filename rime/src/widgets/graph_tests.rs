use super::*;

const CONTENT: Size = Size::new(400.0, 400.0);

#[test]
fn fitting_shows_all_of_it_and_never_larger_than_life() {
    let middle = Point::new(200.0, 200.0);
    let fit = |width, height| View::Fit.resolve(CONTENT, Size::new(width, height));
    assert_eq!(fit(200.0, 1000.0), (0.5, middle));
    assert_eq!(fit(4000.0, 4000.0), (1.0, middle));
    assert_eq!(fit(1.0, 1.0), (*ZOOM.start(), middle));
    // Nothing to show, and nowhere to show it.
    assert_eq!(View::Fit.resolve(Size::ZERO, Size::ZERO).0, *ZOOM.start());
}

#[cfg(feature = "testing")]
mod pressed {
    use super::*;
    use crate::testing::{settings, simulator};
    use iced::mouse::{Button, ScrollDelta};
    use iced_test::Simulator;

    #[derive(Debug, Clone, PartialEq)]
    enum Msg {
        View(View),
        Select(Option<usize>),
        Hover(Option<usize>),
    }

    fn card(id: usize, x: f32, y: f32) -> Card {
        Card {
            id,
            bounds: Rectangle::new(Point::new(x, y), Size::new(200.0, 90.0)),
            title: format!("Card {id}"),
            subtitle: String::new(),
            readouts: Vec::new(),
            badge: None,
            tint: Color::BLACK,
            outline: None,
            level: 0.5,
            faded: false,
        }
    }

    /// Life size, so that the graph's coordinates are the pane's.
    fn ui() -> Simulator<'static, Msg> {
        let _ = settings();
        let cards = vec![card(7, 0.0, 0.0), card(8, 0.0, 200.0)];
        let graph = graph(cards, Vec::new(), CONTENT)
            .on_view(Msg::View)
            .on_select(Msg::Select)
            .on_hover(Msg::Hover);
        simulator(CONTENT, graph)
    }

    fn moved_to(ui: &mut Simulator<'_, Msg>, x: f32, y: f32) {
        let position = Point::new(x, y);
        ui.point_at(position);
        ui.simulate([Event::Mouse(mouse::Event::CursorMoved { position })]);
    }

    fn button(ui: &mut Simulator<'_, Msg>, event: fn(Button) -> mouse::Event) {
        ui.simulate([Event::Mouse(event(Button::Left))]);
    }

    fn at(zoom: f32, x: f32, y: f32) -> Msg {
        let center = Point::new(x, y);
        Msg::View(View::At { zoom, center })
    }

    #[test]
    fn a_press_selects_a_card_or_nothing() {
        for (point, expected) in [((50.0, 230.0), Some(8)), ((300.0, 150.0), None)] {
            let mut ui = ui();
            ui.point_at(Point::new(point.0, point.1));
            button(&mut ui, mouse::Event::ButtonPressed);
            button(&mut ui, mouse::Event::ButtonReleased);
            let messages: Vec<Msg> = ui.into_messages().collect();
            assert_eq!(messages, [Msg::Select(expected)]);
        }
    }

    #[test]
    fn a_drag_pans_and_selects_nothing() {
        let mut ui = ui();
        ui.point_at(Point::new(50.0, 50.0));
        button(&mut ui, mouse::Event::ButtonPressed);
        // A hand that shakes is not a drag.
        moved_to(&mut ui, 52.0, 51.0);
        moved_to(&mut ui, 80.0, 40.0);
        button(&mut ui, mouse::Event::ButtonReleased);
        let messages: Vec<Msg> = ui.into_messages().collect();
        assert_eq!(messages, [at(1.0, 170.0, 210.0)]);
    }

    #[test]
    fn the_pointer_is_reported_when_it_comes_onto_a_card() {
        let mut ui = ui();
        moved_to(&mut ui, 300.0, 150.0);
        moved_to(&mut ui, 50.0, 50.0);
        assert_eq!(
            ui.into_messages().collect::<Vec<_>>(),
            [Msg::Hover(Some(7))]
        );
    }

    #[test]
    fn scrolling_pans_and_with_the_command_key_zooms_about_the_pointer() {
        let wheel = |y| {
            Event::Mouse(mouse::Event::WheelScrolled {
                delta: ScrollDelta::Pixels { x: 0.0, y },
            })
        };
        let mut panned = ui();
        panned.point_at(Point::new(0.0, 0.0));
        panned.simulate([wheel(-30.0)]);
        assert_eq!(
            panned.into_messages().collect::<Vec<_>>(),
            [at(1.0, 200.0, 230.0)]
        );

        let mut zoomed = ui();
        zoomed.point_at(Point::new(0.0, 0.0));
        let command = keyboard::Modifiers::COMMAND;
        zoomed.simulate([
            Event::Keyboard(keyboard::Event::ModifiersChanged(command)),
            wheel(60.0),
        ]);
        let Some(Msg::View(View::At { zoom, center })) = zoomed.into_messages().next() else {
            panic!("no zoom");
        };
        assert!(zoom > 1.0);
        // The corner under the pointer has not moved.
        let corner = center.x - 200.0 / zoom;
        assert!(corner.abs() < 0.01, "{corner}");
    }

    #[test]
    fn the_buttons_zoom_about_the_middle() {
        for (label, expected) in [
            ("+", at(ZOOM_STEP, 200.0, 200.0)),
            ("100%", at(1.0, 200.0, 200.0)),
            ("Fit", Msg::View(View::Fit)),
        ] {
            let mut ui = ui();
            ui.click(label).unwrap();
            let messages: Vec<Msg> = ui.into_messages().collect();
            assert!(messages.contains(&expected), "{label}: {messages:?}");
            assert!(
                !messages.iter().any(|m| matches!(m, Msg::Select(_))),
                "{label}"
            );
        }
    }

    /// A card is on top of the region that it is in.
    #[test]
    fn regions_are_pressed_where_no_card_is() {
        let _ = settings();
        let region = Region {
            id: 9,
            bounds: Rectangle::new(Point::new(0.0, 100.0), Size::new(300.0, 250.0)),
            title: "Region".into(),
            subtitle: String::new(),
            color: Color::BLACK,
            dashed: true,
        };
        let cards = vec![card(7, 0.0, 0.0), card(8, 0.0, 200.0)];
        let graph = graph(cards, Vec::new(), CONTENT)
            .regions(vec![region])
            .without_levels()
            .on_select(Msg::Select);
        let mut ui = simulator(CONTENT, graph);
        for (x, y) in [(50.0, 120.0), (50.0, 220.0), (350.0, 220.0)] {
            moved_to(&mut ui, x, y);
            button(&mut ui, mouse::Event::ButtonPressed);
            button(&mut ui, mouse::Event::ButtonReleased);
        }
        let pressed = [Some(9), Some(8), None].map(Msg::Select);
        assert!(ui.into_messages().eq(pressed));
    }
}
