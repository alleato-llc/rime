//! Chrome for a torn-off / secondary window: a slim title strip sized to the tab
//! bar, and a full [`window_shell`] that stacks that strip over a body and a
//! [`status_bar`](crate::widgets::status_bar) footer. Reach for these when a window
//! other than the main one needs to feel like the same app — a detached editor or
//! terminal tab, a popped-out panel — so the header lines up with the main window's
//! tab strip and the footer matches every other status bar.

use crate::typography::heading;
use iced::widget::{column, container, themer, Row, Space};
use iced::{Element, Length};

use super::edge::{title_patch, titled};
use crate::theme::{chrome, on_fill, tokens, Palette, TitlePaint};
use crate::widgets::{status_bar, TAB_BAR_HEIGHT};

/// A surface band at [`TAB_BAR_HEIGHT`]: an inked `label` on the left, then the
/// `controls` (e.g. `button::ghost(…)`) pushed to the right edge. The fixed height
/// makes it line up with the main window's tab strip.
pub fn title_strip<'a, M: 'a>(label: &str, controls: Vec<Element<'a, M>>) -> Element<'a, M> {
    /// The room at either end of the band.
    const INSET: f32 = 12.0;
    let p = tokens();
    let paint = chrome().title;
    let mut bar = Row::new()
        .align_y(iced::Alignment::Center)
        .push(title_patch(
            heading(label.to_string())
                .size(13)
                .color(paint.map_or(p.ink, |title| title.ink)),
            paint,
            8.0,
        ))
        .push(Space::new().width(Length::Fill));
    for c in controls {
        bar = bar.push(match paint {
            Some(title) => title_patch(on_title(c, title, p), paint, 0.0),
            None => c,
        });
    }
    let bar = container(bar)
        .width(Length::Fill)
        .height(Length::Fixed(TAB_BAR_HEIGHT))
        .padding([0.0, INSET]);
    match paint {
        // The stripes start and end with what is on them.
        Some(title) => titled(bar, title, 0.0, INSET),
        None => bar.style(move |_| container::background(p.surface)).into(),
    }
}

/// A control as it should look on a painted title: a borderless button takes its
/// label's color from the iced theme, which is made for the window's gray.
fn on_title<'a, M: 'a>(control: Element<'a, M>, title: TitlePaint, p: Palette) -> Element<'a, M> {
    // Controls are at the right, where Windows 2000's bar has faded to a pale blue that
    // its white title could not be read on.
    let faded = title.glass.is_empty()
        && title.from != title.to
        && on_fill(title.to) != on_fill(title.from);
    let (under, ink) = if faded {
        (title.to, on_fill(title.to))
    } else {
        (title.from, title.ink)
    };
    let on_bar = Palette {
        ink,
        bg: under,
        surface: under,
        ..p
    };
    themer(Some(on_bar.iced_theme("title")), control).into()
}

/// A whole torn-off-window frame: a [`title_strip`] header (`title` + `controls`), a
/// `body` that fills the middle, and a [`status_bar`](crate::widgets::status_bar)
/// footer showing `status_left` / `status_right`, all on the window background. One
/// call renders the chrome of a detached / secondary window so every app's torn-off
/// windows match each other and the main window.
pub fn window_shell<'a, M: 'a>(
    title: &str,
    controls: Vec<Element<'a, M>>,
    body: impl Into<Element<'a, M>>,
    status_left: &str,
    status_right: &str,
) -> Element<'a, M> {
    let p = tokens();
    container(column![
        title_strip(title, controls),
        container(body.into())
            .width(Length::Fill)
            .height(Length::Fill),
        status_bar(status_left, status_right),
    ])
    .width(Length::Fill)
    .height(Length::Fill)
    .style(move |_| container::background(p.bg))
    .into()
}
