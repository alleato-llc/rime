use super::*;

fn sample(rows: usize, cols: usize) -> Grid<'static, ()> {
    grid(rows, cols, |_, _| GridCell::default())
}

fn body(width: f32, height: f32) -> Rectangle {
    // A body viewport at the origin; the header offsets don't affect the
    // viewport-relative math the tests exercise.
    Rectangle {
        x: 0.0,
        y: 0.0,
        width,
        height,
    }
}

#[test]
fn column_names_are_bijective_base_26() {
    assert_eq!(column_name(0), "A");
    assert_eq!(column_name(25), "Z");
    assert_eq!(column_name(26), "AA");
    assert_eq!(column_name(27), "AB");
    assert_eq!(column_name(51), "AZ");
    assert_eq!(column_name(701), "ZZ");
    assert_eq!(column_name(702), "AAA");
}

#[test]
fn selection_bounds_normalize_any_corner_order() {
    // extent above-left of anchor still yields min/max in order.
    let selection = Selection {
        anchor: (5, 7),
        extent: (2, 3),
    };
    assert_eq!(selection.bounds(), (2, 5, 3, 7));

    let single = Selection::cell(4, 9);
    assert_eq!(single.bounds(), (4, 4, 9, 9));
}

#[test]
fn max_offset_is_zero_when_content_fits() {
    let g = sample(3, 3); // 3*22 = 66 tall, 3*90 = 270 wide
    let max = g.max_offset(body(1000.0, 1000.0));
    assert_eq!(max.x, 0.0);
    assert_eq!(max.y, 0.0);
}

#[test]
fn max_offset_is_content_minus_viewport() {
    let g = sample(100, 100); // 100*22 = 2200 tall, 100*90 = 9000 wide
    let max = g.max_offset(body(300.0, 200.0));
    assert_eq!(max.x, 9000.0 - 300.0);
    assert_eq!(max.y, 2200.0 - 200.0);
}

#[test]
fn offset_clamps_into_the_legal_range() {
    let g = sample(100, 100).offset(Vector::new(-50.0, 999_999.0));
    let clamped = g.clamped_offset(body(300.0, 200.0));
    assert_eq!(clamped.x, 0.0); // negative clamps up
    assert_eq!(clamped.y, 2200.0 - 200.0); // overshoot clamps down
}

#[test]
fn visible_window_tracks_the_offset() {
    // 22px rows: an offset of 44 skips the first two rows; a 220px tall body
    // shows ~10 rows, plus the 2-cell overscan.
    let g = sample(1000, 1000).offset(Vector::new(0.0, 44.0));
    let (row0, row1) = g.visible_rows(body(300.0, 220.0), Vector::new(0.0, 44.0));
    assert_eq!(row0, 2);
    assert_eq!(row1, 2 + 10 + 2);

    // 90px columns: an offset of 180 skips the first two columns.
    let (col0, col1) = g.visible_cols(body(300.0, 220.0), Vector::new(180.0, 0.0));
    assert_eq!(col0, 2);
    // ceil(300/90) = 4 visible + 2 overscan = 6, from column 2.
    assert_eq!(col1, 2 + 4 + 2);
}

#[test]
fn visible_window_never_exceeds_the_logical_size() {
    let g = sample(5, 5);
    let (row0, row1) = g.visible_rows(body(10_000.0, 10_000.0), Vector::ZERO);
    let (col0, col1) = g.visible_cols(body(10_000.0, 10_000.0), Vector::ZERO);
    assert_eq!((row0, row1), (0, 5));
    assert_eq!((col0, col1), (0, 5));
}

#[test]
fn per_column_widths_place_columns_by_prefix_sum() {
    // Widths 50, 100, 30, then default (90) for the rest.
    let g = sample(10, 10).column_widths(vec![50.0, 100.0, 30.0]);
    assert_eq!(g.col_width(0), 50.0);
    assert_eq!(g.col_width(1), 100.0);
    assert_eq!(g.col_width(2), 30.0);
    assert_eq!(g.col_width(3), 90.0); // falls back to the uniform default

    // Left edges are the running sum of prior widths.
    assert_eq!(g.col_left(0), 0.0);
    assert_eq!(g.col_left(1), 50.0);
    assert_eq!(g.col_left(2), 150.0);
    assert_eq!(g.col_left(3), 180.0);
    assert_eq!(g.col_left(4), 270.0);

    // col_at maps content-x back to the containing column.
    assert_eq!(g.col_at(0.0), 0);
    assert_eq!(g.col_at(49.0), 0);
    assert_eq!(g.col_at(50.0), 1);
    assert_eq!(g.col_at(149.0), 1);
    assert_eq!(g.col_at(150.0), 2);
    assert_eq!(g.col_at(181.0), 3);
}

#[test]
fn content_width_sums_overridden_and_default_columns() {
    // Two overridden columns (50 + 100) + three defaults (90 each) = 420.
    let g = sample(5, 5).column_widths(vec![50.0, 100.0]);
    assert_eq!(g.content_width(), 50.0 + 100.0 + 90.0 * 3.0);
}

#[test]
fn a_zero_or_missing_override_falls_back_to_the_default_width() {
    // A 0.0 entry (unset by the host) reads as the default, not a 0-wide column.
    let g = sample(5, 5).column_widths(vec![0.0, 120.0]);
    assert_eq!(g.col_width(0), 90.0);
    assert_eq!(g.col_width(1), 120.0);
    assert_eq!(g.col_left(2), 90.0 + 120.0);
}

fn sized(rows: usize, cols: usize) -> Grid<'static, ()> {
    // Default metrics: rows 22 tall, columns 90 wide, headers 22 tall and 48
    // wide, so the first body cell starts at (48, 22).
    sample(rows, cols)
}

fn bounds() -> Rectangle {
    Rectangle {
        x: 0.0,
        y: 0.0,
        width: 600.0,
        height: 400.0,
    }
}

#[test]
fn a_press_lands_on_a_cell_a_header_or_the_corner() {
    let g = sized(10, 5);
    assert_eq!(g.hit(bounds(), Point::new(10.0, 10.0)), Some(Hit::Corner));
    assert_eq!(
        g.hit(bounds(), Point::new(48.0 + 95.0, 10.0)),
        Some(Hit::Column(1))
    );
    assert_eq!(
        g.hit(bounds(), Point::new(10.0, 22.0 + 50.0)),
        Some(Hit::Row(2))
    );
    assert_eq!(
        g.hit(bounds(), Point::new(48.0 + 185.0, 22.0 + 23.0)),
        Some(Hit::Cell(1, 2))
    );
    // Past the last column or row is nothing.
    assert_eq!(g.hit(bounds(), Point::new(48.0 + 460.0, 30.0)), None);
    assert_eq!(g.hit(bounds(), Point::new(60.0, 22.0 + 230.0)), None);
}

#[test]
fn a_header_selects_its_whole_column_or_row_and_the_corner_everything() {
    let g = sized(10, 5);
    assert_eq!(
        g.selects_for(Hit::Column(3), false),
        vec![(0, 3, false), (9, 3, true)]
    );
    assert_eq!(g.selects_for(Hit::Column(1), true), vec![(9, 1, true)]);
    assert_eq!(
        g.selects_for(Hit::Row(4), false),
        vec![(4, 0, false), (4, 4, true)]
    );
    assert_eq!(
        g.selects_for(Hit::Corner, false),
        vec![(0, 0, false), (9, 4, true)]
    );
    assert_eq!(g.selects_for(Hit::Cell(2, 2), true), vec![(2, 2, true)]);
}

#[test]
fn a_drag_reaches_the_cell_under_the_pointer_or_the_nearest_edge() {
    let g = sized(10, 5);
    assert_eq!(
        g.drag_cell(bounds(), Point::new(48.0 + 185.0, 22.0 + 50.0)),
        (2, 2)
    );
    // Above and left of the body: the first row and column.
    assert_eq!(g.drag_cell(bounds(), Point::new(-40.0, -40.0)), (0, 0));
    // Beyond the last row and column: the last ones.
    assert_eq!(g.drag_cell(bounds(), Point::new(2000.0, 2000.0)), (9, 4));
    // A drag from a header keeps whole columns or rows.
    assert_eq!(g.drag_select(Drag::Columns, (3, 2)), (9, 2));
    assert_eq!(g.drag_select(Drag::Rows, (3, 2)), (3, 4));
    assert_eq!(g.drag_select(Drag::Cells, (3, 2)), (3, 2));
}
