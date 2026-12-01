//! A right-click context menu: a free-positioned popup of action `Item`s over a
//! full-window backdrop. Stateless — the host owns *whether* a menu is open, *where*
//! (a `Point`), and on *what*; it passes the items and gets `on_dismiss` when the
//! backdrop is clicked or the menu should close.
//!
//! Shares the [`Item`](crate::widgets::Menu) vocabulary and panel look with
//! [`menu_bar`](crate::widgets::menu_bar) — a context menu is the same dropdown,
//! anchored to a cursor instead of a bar. That includes **submenus**: an
//! `Item::submenu` row opens a flyout to its right when the host marks it
//! `expanded` (via the row's `on_hover`), exactly as in the menu bar.

use iced::widget::{column, mouse_area, opaque, row, stack, Space};
use iced::{Element, Length, Point, Size};

use super::menu::{panel_size, render_panel, submenu_flyout, Item, PANEL_W};

/// Overlay a context menu of `items` at `at` (window coordinates) over `base`. A
/// click on the surrounding backdrop emits `on_dismiss`. Selecting an item emits
/// that item's own message; the host clears its open state in response.
///
/// A submenu row (`Item::submenu`) flies out to the right when the host has
/// marked it `expanded`. `at` should already be clamped by the host to keep the
/// panel on-screen; a flyout extends a further [`PANEL_W`] to the right, so leave
/// room for it (the component can't see the viewport size at build time).
pub fn context_menu<'a, M: Clone + 'a>(
    base: impl Into<Element<'a, M>>,
    items: &[Item<M>],
    at: Point,
    on_dismiss: M,
) -> Element<'a, M> {
    let x = at.x.max(0.0);
    let y = at.y.max(0.0);

    // The panel, pushed to (x, y) with leading spacers.
    let anchored = column![
        Space::new().height(Length::Fixed(y)),
        row![Space::new().width(Length::Fixed(x)), render_panel(items)],
    ];

    let mut layers = stack![
        base.into(),
        // Transparent full-window backdrop: an outside click dismisses.
        opaque(
            mouse_area(Space::new().width(Length::Fill).height(Length::Fill)).on_press(on_dismiss)
        ),
        // The panel sits above the backdrop so its buttons stay clickable.
        anchored,
    ];

    // An expanded submenu flies out to the right of the panel, beside its row.
    if let Some((flyout, offset)) = submenu_flyout(items) {
        layers = layers.push(column![
            Space::new().height(Length::Fixed(y + offset)),
            row![Space::new().width(Length::Fixed(x + PANEL_W)), flyout],
        ]);
    }

    layers.into()
}

/// Like [`context_menu`], kept inside a `window` of that size: a menu that
/// would run past the bottom opens upward from `at`, and one past the right
/// edge, leftward. What a host that knows its window's size should use.
pub fn context_menu_in<'a, M: Clone + 'a>(
    base: impl Into<Element<'a, M>>,
    items: &[Item<M>],
    at: Point,
    window: Size,
    on_dismiss: M,
) -> Element<'a, M> {
    context_menu(
        base,
        items,
        place(at, panel_size(items), window),
        on_dismiss,
    )
}

/// Where a panel of `size` opened at `at` goes to stay in `window`: up from
/// `at` when it would run past the bottom, left when past the right edge,
/// never past the top or left.
fn place(at: Point, size: Size, window: Size) -> Point {
    let x = if at.x + size.width > window.width {
        (at.x - size.width).max(0.0)
    } else {
        at.x
    };
    let y = if at.y + size.height > window.height {
        (at.y - size.height).max(0.0)
    } else {
        at.y
    };
    Point::new(x, y)
}

#[cfg(test)]
#[path = "context_menu_tests.rs"]
mod tests;
