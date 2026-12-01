use super::*;

const WINDOW: Size = Size::new(400.0, 300.0);
const PANEL: Size = Size::new(200.0, 120.0);

#[test]
fn a_menu_with_room_opens_where_it_was_asked() {
    assert_eq!(
        place(Point::new(20.0, 30.0), PANEL, WINDOW),
        Point::new(20.0, 30.0)
    );
}

#[test]
fn a_menu_near_the_corner_opens_up_and_left() {
    assert_eq!(
        place(Point::new(390.0, 290.0), PANEL, WINDOW),
        Point::new(190.0, 170.0)
    );
}

#[test]
fn a_menu_taller_than_the_window_starts_at_the_top() {
    let tall = Size::new(200.0, 500.0);
    assert_eq!(place(Point::new(10.0, 200.0), tall, WINDOW).y, 0.0);
}

#[test]
fn a_panel_is_sized_by_its_items() {
    let items: Vec<Item<()>> = vec![
        Item::action("A", ()),
        Item::separator(),
        Item::action("B", ()),
    ];
    let size = panel_size(&items);
    assert!(size.height > 50.0 && size.height < 70.0, "{size:?}");
}
