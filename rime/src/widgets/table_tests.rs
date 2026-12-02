use super::*;

fn sample(rows: usize, columns: Vec<TableColumn>) -> Table<'static, ()> {
    table(rows, columns, |_, _| String::new())
}

fn body(width: f32, height: f32) -> Rectangle {
    Rectangle {
        x: 0.0,
        y: 0.0,
        width,
        height,
    }
}

#[test]
fn column_layout_keeps_fixed_widths_and_splits_fill_evenly() {
    let t = sample(
        1,
        vec![
            TableColumn::fixed("A", 40.0),
            TableColumn::fill("B"),
            TableColumn::fill("C"),
        ],
    );
    let cols = t.column_layout(240.0);
    assert_eq!(cols, vec![(0.0, 40.0), (40.0, 100.0), (140.0, 100.0)]);
}

#[test]
fn column_layout_with_no_fill_column_leaves_the_remainder_unclaimed() {
    let t = sample(1, vec![TableColumn::fixed("A", 40.0)]);
    let cols = t.column_layout(240.0);
    assert_eq!(cols, vec![(0.0, 40.0)]);
}

#[test]
fn max_offset_is_zero_when_content_fits() {
    let t = sample(5, vec![TableColumn::fill("A")]).metrics(TableMetrics {
        row_height: 20.0,
        header_height: 0.0,
    });
    assert_eq!(t.max_offset(body(200.0, 200.0)), 0.0);
}

#[test]
fn max_offset_is_content_minus_viewport() {
    let t = sample(50, vec![TableColumn::fill("A")]).metrics(TableMetrics {
        row_height: 20.0,
        header_height: 0.0,
    });
    // 50 rows * 20px = 1000px content, 200px viewport.
    assert_eq!(t.max_offset(body(200.0, 200.0)), 800.0);
}

#[test]
fn visible_rows_never_exceeds_the_logical_size() {
    let t = sample(3, vec![TableColumn::fill("A")]).metrics(TableMetrics {
        row_height: 20.0,
        header_height: 0.0,
    });
    let (first, last) = t.visible_rows(body(200.0, 200.0), 0.0);
    assert_eq!(first, 0);
    assert_eq!(last, 3);
}

#[test]
fn visible_rows_tracks_the_offset() {
    let t = sample(1000, vec![TableColumn::fill("A")]).metrics(TableMetrics {
        row_height: 20.0,
        header_height: 0.0,
    });
    let (first, last) = t.visible_rows(body(200.0, 100.0), 200.0);
    // offset 200 / row_height 20 = row 10; body fits 5 rows + 2 overscan.
    assert_eq!(first, 10);
    assert_eq!(last, 17);
}

#[test]
fn row_at_maps_a_position_to_the_underlying_row() {
    let t = sample(10, vec![TableColumn::fill("A")]).metrics(TableMetrics {
        row_height: 20.0,
        header_height: 0.0,
    });
    assert_eq!(t.row_at(0.0, Point::new(5.0, 25.0)), Some(1));
    assert_eq!(
        t.row_at(40.0, Point::new(5.0, 5.0)),
        Some(2),
        "offset shifts rows into view"
    );
}

#[test]
fn row_at_is_none_past_the_last_row_or_above_the_body() {
    let t = sample(2, vec![TableColumn::fill("A")]).metrics(TableMetrics {
        row_height: 20.0,
        header_height: 0.0,
    });
    assert_eq!(t.row_at(0.0, Point::new(5.0, -1.0)), None);
    assert_eq!(t.row_at(0.0, Point::new(5.0, 100.0)), None);
}

mod resizing {
    use super::*;
    use crate::testing::simulator;
    use iced::{Event, Size};

    #[derive(Debug, Clone, PartialEq)]
    enum Msg {
        Resize(usize, f32),
        Done,
        Select(usize),
    }

    fn view() -> Element<'static, Msg> {
        table(
            3,
            vec![
                TableColumn::fixed("#", 40.0),
                TableColumn::fill("Title"),
                TableColumn::fixed("Time", 60.0),
            ],
            |_, _| "x".into(),
        )
        .on_select(Msg::Select)
        .on_resize(Msg::Resize)
        .on_resize_end(|| Msg::Done)
        .into()
    }

    /// Press at `from`, move to each of `to`, release; what the table said.
    fn drag(from: Point, to: &[Point]) -> Vec<Msg> {
        let mut ui = simulator(Size::new(400.0, 200.0), view());
        let mut events = vec![
            Event::Mouse(mouse::Event::CursorMoved { position: from }),
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        ];
        events.extend(
            to.iter()
                .map(|&position| Event::Mouse(mouse::Event::CursorMoved { position })),
        );
        events.push(Event::Mouse(mouse::Event::ButtonReleased(
            mouse::Button::Left,
        )));
        ui.point_at(from);
        let _ = ui.simulate(events);
        ui.into_messages().collect()
    }

    #[test]
    fn a_fixed_columns_edge_drags_to_a_width_never_under_the_least() {
        // "#" ends at 40, in the header (26 tall).
        let said = drag(
            Point::new(41.0, 10.0),
            &[Point::new(71.0, 10.0), Point::new(-100.0, 10.0)],
        );
        assert_eq!(
            said,
            [
                Msg::Resize(0, 70.0),
                Msg::Resize(0, MIN_COLUMN_WIDTH),
                Msg::Done
            ]
        );
    }

    #[test]
    fn the_fill_columns_edge_resizes_the_column_after_it() {
        // Title fills 40..340; its edge dragged left 40 gives "Time" 40
        // more, so the edge follows the pointer.
        let said = drag(Point::new(340.0, 10.0), &[Point::new(300.0, 10.0)]);
        assert_eq!(said, [Msg::Resize(2, 100.0), Msg::Done]);
    }

    #[test]
    fn the_last_edge_of_a_fill_column_and_the_body_do_not_resize() {
        // In the body a press selects, as ever.
        let said = drag(Point::new(41.0, 40.0), &[Point::new(80.0, 40.0)]);
        assert_eq!(said, [Msg::Select(0)]);
    }
}

mod reordering {
    use super::*;
    use crate::testing::simulator;
    use iced::{Event, Size};

    #[derive(Debug, Clone, PartialEq)]
    enum Msg {
        Select(usize),
        Move(usize, usize),
    }

    fn view() -> Element<'static, Msg> {
        // Header 26 tall, rows 22: row r spans 26 + 22r to 26 + 22(r + 1).
        table(5, vec![TableColumn::fill("Title")], |r, _| {
            format!("row {r}")
        })
        .on_select(Msg::Select)
        .on_move(Msg::Move)
        .into()
    }

    fn drag(from: Point, to: Point) -> Vec<Msg> {
        let mut ui = simulator(Size::new(300.0, 200.0), view());
        ui.point_at(from);
        let _ = ui.simulate([
            Event::Mouse(mouse::Event::CursorMoved { position: from }),
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Event::Mouse(mouse::Event::CursorMoved { position: to }),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        ]);
        ui.into_messages().collect()
    }

    #[test]
    fn a_row_dragged_and_dropped_asks_to_move() {
        // Row 0 (y 37) to row 3 (y 103).
        let said = drag(Point::new(50.0, 37.0), Point::new(50.0, 103.0));
        assert_eq!(said, [Msg::Select(0), Msg::Move(0, 3)]);
        // Row 4 up to row 1, and past the last row: the last place.
        let said = drag(Point::new(50.0, 125.0), Point::new(50.0, 59.0));
        assert_eq!(said, [Msg::Select(4), Msg::Move(4, 1)]);
        let said = drag(Point::new(50.0, 37.0), Point::new(50.0, 190.0));
        assert_eq!(said, [Msg::Select(0), Msg::Move(0, 4)]);
    }

    #[test]
    fn a_small_wobble_is_a_click_and_a_drop_in_place_says_nothing() {
        let said = drag(Point::new(50.0, 37.0), Point::new(50.0, 39.0));
        assert_eq!(said, [Msg::Select(0)]);
        let said = drag(Point::new(50.0, 37.0), Point::new(50.0, 46.0));
        assert_eq!(said, [Msg::Select(0)]);
    }
}

mod header {
    use super::*;
    use crate::testing::simulator;
    use iced::{Event, Size};

    #[derive(Debug, Clone, PartialEq)]
    enum Msg {
        Header(usize),
        Select(usize),
        Resize(usize, f32),
        Done,
    }

    fn clicks(at: Point, times: usize) -> Vec<Msg> {
        let view: Element<'static, Msg> = table(
            3,
            vec![
                TableColumn::fixed("#", 40.0),
                TableColumn::fill("Title"),
                TableColumn::fixed("Time", 60.0),
            ],
            |_, _| "x".into(),
        )
        .on_select(Msg::Select)
        .on_resize(Msg::Resize)
        .on_resize_end(|| Msg::Done)
        .on_header_activate(Msg::Header)
        .into();
        let mut ui = simulator(Size::new(400.0, 200.0), view);
        ui.point_at(at);
        let mut events = vec![Event::Mouse(mouse::Event::CursorMoved { position: at })];
        for _ in 0..times {
            events.push(Event::Mouse(mouse::Event::ButtonPressed(
                mouse::Button::Left,
            )));
            events.push(Event::Mouse(mouse::Event::ButtonReleased(
                mouse::Button::Left,
            )));
        }
        let _ = ui.simulate(events);
        ui.into_messages().collect()
    }

    #[test]
    fn a_double_click_on_a_header_names_its_column() {
        // The header is 26 tall; "Title" runs 40..340, "Time" 340..400.
        assert_eq!(clicks(Point::new(200.0, 10.0), 2), [Msg::Header(1)]);
        assert_eq!(clicks(Point::new(370.0, 10.0), 2), [Msg::Header(2)]);
        // One click says nothing, and selects no row.
        assert_eq!(clicks(Point::new(200.0, 10.0), 1), []);
    }

    #[test]
    fn the_resize_edge_and_the_body_are_not_the_header() {
        // On "#"'s edge: a resize, however often pressed.
        let said = clicks(Point::new(41.0, 10.0), 2);
        assert!(
            !said.iter().any(|m| matches!(m, Msg::Header(_))),
            "{said:?}"
        );
        // In the body: the row's own double-click, not the header's.
        let said = clicks(Point::new(200.0, 37.0), 2);
        assert!(
            !said.iter().any(|m| matches!(m, Msg::Header(_))),
            "{said:?}"
        );
    }
}

mod fitting {
    use super::super::{fit, width_at, TEXT_SIZE};
    use iced::Font;

    type R = iced::Renderer;

    #[test]
    fn text_that_fits_is_left_alone_and_the_rest_ends_in_an_ellipsis() {
        let font = Font::default();
        assert_eq!(fit::<R>("So What", 200.0, font), "So What");
        let cut = fit::<R>("Goldberg Variations: Aria", 80.0, font);
        assert!(cut.ends_with('…'), "{cut:?}");
        assert!(cut.starts_with("Gold"), "{cut:?}");
        assert!(width_at::<R>(&cut, font, TEXT_SIZE) <= 80.0, "{cut:?}");
        // No room even for one letter and the ellipsis: nothing.
        assert_eq!(fit::<R>("So What", 2.0, font), "");
    }
}

#[test]
fn crowded_fixed_columns_give_way_so_the_fill_column_keeps_its_least() {
    let t = sample(
        1,
        vec![
            TableColumn::fixed("A", 200.0),
            TableColumn::fill("B"),
            TableColumn::fixed("C", 200.0),
        ],
    );
    // 280 wide: 80 for B, the fixed two share 200 in proportion.
    let cols = t.column_layout(280.0);
    assert_eq!(cols, vec![(0.0, 100.0), (100.0, 80.0), (180.0, 100.0)]);
    let (last_left, last_width) = cols[2];
    assert!(
        last_left + last_width <= 280.0,
        "nothing runs past the edge"
    );
}
