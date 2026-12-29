//! A **date field** and the **month calendar** it opens: type a date, or
//! pick one. Stateless, like every rime control: the host owns the text,
//! whether the calendar is open, and which month it shows, and gets
//! messages for typing, opening, stepping a month and picking a day.
//!
//! Days are a small [`Ymd`] (year, month, day) with the calendar arithmetic
//! it needs, so rime takes no date library; a host with one converts at
//! the edge. Weeks start on Sunday. The calendar opens in the flow, below
//! its field, so it is never clipped by a window or sheet.

use super::edge::{control_border, edged, pressed_edge, Surface};
use crate::icons::glyph;
use crate::theme::{chrome, tokens};
use crate::typography::text;
use iced::widget::{button, column, container, row, Space};
use iced::{alignment, Border, Color, Element, Length};

/// A day on the calendar: year, month (1 to 12) and day of the month.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ymd {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl Ymd {
    /// The day, if it is one (`2026, 2, 30` is not).
    pub fn new(year: i32, month: u32, day: u32) -> Option<Ymd> {
        ((1..=12).contains(&month) && (1..=days_in_month(year, month)).contains(&day))
            .then_some(Ymd { year, month, day })
    }

    /// `2026-03-05`.
    pub fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    /// What [`Ymd::iso`] writes, and nothing else.
    pub fn parse_iso(text: &str) -> Option<Ymd> {
        let mut parts = text.trim().splitn(3, '-');
        let year = parts.next()?.parse().ok()?;
        let month = parts.next()?.parse().ok()?;
        let day = parts.next()?.parse().ok()?;
        Ymd::new(year, month, day)
    }

    /// Its weekday, 0 for Sunday to 6 for Saturday.
    pub fn weekday(self) -> u32 {
        weekday(self.year, self.month, self.day)
    }
}

/// Whether `year` has a February 29.
pub fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// How many days `month` of `year` has.
pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        2 => 28,
        _ => 0,
    }
}

/// The weekday of a date, 0 for Sunday (Sakamoto's method, for the
/// Gregorian calendar).
pub fn weekday(year: i32, month: u32, day: u32) -> u32 {
    const OFFSETS: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if month < 3 { year - 1 } else { year };
    let m = month.clamp(1, 12) as usize - 1;
    (y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + OFFSETS[m] + day as i32)
        .rem_euclid(7) as u32
}

/// The month before and after `(year, month)`.
pub fn previous_month((year, month): (i32, u32)) -> (i32, u32) {
    if month <= 1 {
        (year - 1, 12)
    } else {
        (year, month - 1)
    }
}

pub fn next_month((year, month): (i32, u32)) -> (i32, u32) {
    if month >= 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    }
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// `March 2026`.
pub fn month_title((year, month): (i32, u32)) -> String {
    let name = MONTHS.get(month as usize - 1).copied().unwrap_or("");
    format!("{name} {year}")
}

const CELL: f32 = 32.0;

/// The days of `shown` month as a grid of whole weeks, Sunday first: each
/// cell a day of the month, or `None` before the first and after the last.
pub fn weeks((year, month): (i32, u32)) -> Vec<[Option<u32>; 7]> {
    let first = weekday(year, month, 1) as usize;
    let days = days_in_month(year, month) as usize;
    let mut cells: Vec<Option<u32>> = vec![None; first];
    cells.extend((1..=days as u32).map(Some));
    while cells.len() % 7 != 0 {
        cells.push(None);
    }
    cells
        .chunks(7)
        .map(|w| [w[0], w[1], w[2], w[3], w[4], w[5], w[6]])
        .collect()
}

/// A month calendar showing `shown`, `selected` filled with the accent and
/// `today` in it. The arrows emit `on_month` with the month before or after;
/// a day emits `on_pick`.
pub fn calendar<'a, M: Clone + 'a>(
    shown: (i32, u32),
    selected: Option<Ymd>,
    today: Option<Ymd>,
    on_month: impl Fn(i32, u32) -> M + 'a,
    on_pick: impl Fn(Ymd) -> M + 'a,
) -> Element<'a, M> {
    let (p, c) = (tokens(), chrome());
    let (prev, next) = (previous_month(shown), next_month(shown));
    let arrow = |glyph: char, to: (i32, u32)| {
        button(
            crate::icons::icon(glyph)
                .size(14)
                .align_x(alignment::Horizontal::Center),
        )
        .width(CELL)
        .padding([6, 0])
        .on_press(on_month(to.0, to.1))
        .style(move |_, status| button::Style {
            background: matches!(status, button::Status::Hovered).then(|| p.fill(1.0).into()),
            text_color: p.ink,
            border: Border {
                radius: c.corner(6.0).into(),
                ..Border::default()
            },
            ..button::Style::default()
        })
    };
    let header = row![
        arrow(glyph::CHEVRON_LEFT, prev),
        container(text(month_title(shown)).size(13).color(p.ink))
            .width(Length::Fill)
            .align_x(alignment::Horizontal::Center),
        arrow(glyph::CHEVRON_RIGHT, next),
    ]
    .align_y(alignment::Vertical::Center);
    let names = row(["S", "M", "T", "W", "T", "F", "S"].map(|d| {
        container(text(d).size(11).color(p.muted))
            .width(CELL)
            .align_x(alignment::Horizontal::Center)
            .into()
    }));
    let mut grid = column![header, names].spacing(4);
    for week in weeks(shown) {
        grid = grid.push(row(week.map(|day| {
            let Some(day) = day else {
                return Space::new().width(CELL).height(CELL).into();
            };
            let ymd = Ymd {
                year: shown.0,
                month: shown.1,
                day,
            };
            let chosen = selected == Some(ymd);
            let is_today = today == Some(ymd);
            let ink = if chosen {
                Color::WHITE
            } else if is_today {
                p.accent
            } else {
                p.ink
            };
            button(
                text(day.to_string())
                    .size(12)
                    .color(ink)
                    .align_x(alignment::Horizontal::Center),
            )
            .width(CELL)
            .height(CELL)
            .padding([8, 0])
            .on_press(on_pick(ymd))
            .style(move |_, status| button::Style {
                background: if chosen {
                    Some(p.accent.into())
                } else if matches!(status, button::Status::Hovered) {
                    Some(p.fill(1.0).into())
                } else {
                    None
                },
                text_color: ink,
                border: Border {
                    radius: c.round(CELL / 2.0).into(),
                    color: if is_today && !chosen {
                        p.accent
                    } else {
                        Color::TRANSPARENT
                    },
                    width: 1.0,
                },
                ..button::Style::default()
            })
            .into()
        })));
    }
    let panel = container(grid).padding(8).style(move |_| container::Style {
        background: Some(p.surface.into()),
        border: c.border(Border {
            radius: 10.0.into(),
            color: p.hairline,
            width: 1.0,
        }),
        ..container::Style::default()
    });
    edged(panel, Surface::Raised)
}

/// A date field: typed into, or (with the button beside it) opened to a
/// `calendar` the host builds and passes while it is open.
pub fn date_field<'a, M: Clone + 'a>(
    placeholder: &'a str,
    value: &'a str,
    on_input: impl Fn(String) -> M + 'a,
    on_toggle: M,
    calendar: Option<Element<'a, M>>,
) -> Element<'a, M> {
    let (p, c) = (tokens(), chrome());
    let open = calendar.is_some();
    let toggle = button(
        crate::icons::icon(if open {
            glyph::CHEVRON_UP
        } else {
            glyph::CHEVRON_DOWN
        })
        .size(14),
    )
    .padding([9, 10])
    .on_press(on_toggle)
    .style(move |_, status| button::Style {
        background: Some(
            p.fill(if matches!(status, button::Status::Hovered) {
                2.0
            } else {
                1.0
            })
            .into(),
        ),
        text_color: p.ink,
        border: Border {
            radius: c.corner(6.0).into(),
            ..control_border(c, p, 0.0)
        },
        ..button::Style::default()
    });
    let toggle = pressed_edge(toggle, Surface::Raised, true);
    let line = row![
        super::text_field(placeholder, value, on_input).width(Length::Fill),
        toggle
    ]
    .spacing(6)
    .align_y(alignment::Vertical::Center);
    match calendar {
        Some(calendar) => column![line, calendar].spacing(6).into(),
        None => line.into(),
    }
}

#[cfg(test)]
#[path = "date_picker_tests.rs"]
mod tests;
