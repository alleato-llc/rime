//! The same components in plain iced, as an app without the kit would write
//! them: no more than it takes to draw the same thing. `c` holds the app's own
//! colors. The functions' names are only for the test; the page shows what is
//! between the markers.

// Kept to a width the page can show, as `kit.rs` is.
#![cfg_attr(rustfmt, rustfmt_skip)]

use iced::widget::{
    button, center, checkbox, column, container, image, mouse_area, opaque, pick_list, row, slider as rail,
    stack, text, text_input, tooltip as tip, Space,
};
use iced::{border, Center, Color, ContentFit, Element, Fill, Font, Padding, Shadow, Vector};
use rime::theme::{on_fill, tokens};

use crate::{App, Message, Mode};

/// The shades the kit works out from its nine colors, picked by hand.
struct Colors {
    ink: Color,
    muted: Color,
    surface: Color,
    hairline: Color,
    accent: Color,
    success: Color,
    warn: Color,
    /// A control's fill: at rest, under the pointer, and a recessed track.
    fill: Color,
    hover: Color,
    track: Color,
    raised: Color,
    /// A segment and a stepper half under the pointer, and other shades of
    /// the same grey.
    segment_hover: Color,
    half_hover: Color,
    divider: Color,
    off: Color,
    label: Color,
}

fn colors() -> Colors {
    let t = tokens();
    Colors {
        ink: t.ink,
        muted: t.muted,
        surface: t.surface,
        hairline: t.hairline,
        accent: t.accent,
        success: t.success,
        warn: t.warn,
        fill: t.fill(1.4),
        hover: t.fill(2.0),
        track: t.fill(1.0),
        raised: t.raised(),
        segment_hover: t.fill(1.8),
        half_hover: t.fill(2.2),
        divider: t.fill(3.0),
        off: t.fill(2.6),
        label: on_fill(t.accent),
    }
}

/// An icon font the app bundles.
const ICONS: Font = Font::with_name("Rime Icons");

/// Whatever goes inside or behind.
fn content(app: &App) -> Element<'_, Message> {
    text(app.name.as_str()).size(13).color(tokens().ink).into()
}

pub fn show_primary(_app: &App) -> Element<'_, Message> {
    // [page:button::primary]
    button(text("Save").size(13))
        .on_press(Message::Save)
        .padding([7, 16])
        .style(|theme, status| {
            let mut style = button::primary(theme, status);
            style.border.radius = 8.0.into();
            style
        })
    // [/page:button::primary]
    .into()
}

pub fn show_secondary(_app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:button::secondary]
    button(text("Preview").size(13))
        .on_press(Message::Export)
        .padding([7, 16])
        .style(move |_, status| {
            let over = matches!(
                status,
                button::Status::Hovered | button::Status::Pressed
            );
            button::Style {
                background: Some(if over { c.hover } else { c.fill }.into()),
                text_color: c.ink,
                border: border::rounded(8),
                ..button::Style::default()
            }
        })
    // [/page:button::secondary]
    .into()
}

pub fn show_bordered(_app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:button::bordered]
    button(text("Export").size(13))
        .on_press(Message::Export)
        .padding([7, 16])
        .style(move |_, status| {
            let over = matches!(
                status,
                button::Status::Hovered | button::Status::Pressed
            );
            button::Style {
                background: Some(if over { c.hover } else { c.raised }.into()),
                text_color: c.ink,
                border: border::rounded(8).color(c.hairline).width(1),
                ..button::Style::default()
            }
        })
    // [/page:button::bordered]
    .into()
}

pub fn show_danger(_app: &App) -> Element<'_, Message> {
    // [page:button::danger]
    button(text("Delete").size(13))
        .on_press(Message::Delete)
        .padding([7, 16])
        .style(|theme, status| {
            let mut style = button::danger(theme, status);
            style.border.radius = 8.0.into();
            style
        })
    // [/page:button::danger]
    .into()
}

pub fn show_ghost(_app: &App) -> Element<'_, Message> {
    // [page:button::ghost]
    button(text("Cancel").size(13))
        .on_press(Message::Close)
        .padding([7, 16])
        .style(|theme, status| {
            let mut style = button::text(theme, status);
            style.border.radius = 8.0.into();
            style
        })
    // [/page:button::ghost]
    .into()
}

pub fn show_ghost_compact(_app: &App) -> Element<'_, Message> {
    // [page:button::ghost_compact]
    button(text("Dismiss").size(13))
        .on_press(Message::Close)
        .padding([4, 7])
        .style(|theme, status| {
            let mut style = button::text(theme, status);
            style.border.radius = 8.0.into();
            style
        })
    // [/page:button::ghost_compact]
    .into()
}

pub fn show_icon(_app: &App) -> Element<'_, Message> {
    // [page:button::icon]
    // ICONS is an icon font your app has loaded.
    button(text('\u{e19b}').font(ICONS).size(16))
        .on_press(Message::Undo)
        .padding([6, 8])
        .style(|theme, status| {
            let mut style = button::text(theme, status);
            style.border.radius = 8.0.into();
            style
        })
    // [/page:button::icon]
    .into()
}

pub fn show_tooltip(_app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:tooltip]
    let export = button(text("Export").size(13))
        .on_press(Message::Export)
        .padding([7, 16])
        .style(move |_, status| {
            let over = matches!(
                status,
                button::Status::Hovered | button::Status::Pressed
            );
            button::Style {
                background: Some(if over { c.hover } else { c.raised }.into()),
                text_color: c.ink,
                border: border::rounded(8).color(c.hairline).width(1),
                ..button::Style::default()
            }
        });
    let bubble = container(
        text("Writes a CSV beside the original").size(12).color(c.ink),
    )
    .padding([7, 11])
    .max_width(320)
    .style(move |_| container::Style {
        background: Some(c.surface.into()),
        border: border::rounded(8).color(c.hairline).width(1),
        ..container::Style::default()
    });
    tip(export, bubble, tip::Position::Right).gap(6)
    // [/page:tooltip]
    .into()
}

pub fn show_labeled(app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:labeled]
    column![
        text("Title").size(12).color(c.muted),
        text_input("untitled", &app.name)
            .on_input(Message::Name)
            .padding([8, 10])
            .style(|theme, status| {
                let mut style = text_input::default(theme, status);
                style.border.radius = 8.0.into();
                style
            }),
    ]
    .spacing(3)
    .width(Fill)
    // [/page:labeled]
    .into()
}

pub fn show_text_field(app: &App) -> Element<'_, Message> {
    // [page:text_field]
    text_input("untitled", &app.name)
        .on_input(Message::Name)
        .padding([8, 10])
        .style(|theme, status| {
            let mut style = text_input::default(theme, status);
            style.border.radius = 8.0.into();
            style
        })
    // [/page:text_field]
    .into()
}

pub fn show_path_field(app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:path_field]
    let path = text_input("photo.png", &app.path)
        .on_input(Message::Path)
        .padding([8, 10])
        .style(|theme, status| {
            let mut style = text_input::default(theme, status);
            style.border.radius = 8.0.into();
            style
        })
        .width(Fill);
    let browse = button(text("Browse").size(13))
        .on_press(Message::Browse)
        .padding([7, 16])
        .style(move |_, status| {
            let over = matches!(
                status,
                button::Status::Hovered | button::Status::Pressed
            );
            button::Style {
                background: Some(if over { c.hover } else { c.raised }.into()),
                text_color: c.ink,
                border: border::rounded(8).color(c.hairline).width(1),
                ..button::Style::default()
            }
        });
    row![path, browse].spacing(8).align_y(Center)
    // [/page:path_field]
    .into()
}

pub fn show_select(app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:select]
    let list = pick_list(
        &["PNG", "WebP", "AVIF"][..],
        app.format,
        Message::Format,
    )
    .handle(pick_list::Handle::None)
    .padding(Padding::from([6, 10]).right(30))
    .style(|theme, status| {
        let mut style = pick_list::default(theme, status);
        style.border.radius = 8.0.into();
        style
    });
    // ICONS is an icon font your app has loaded.
    let arrows = text('\u{e211}').font(ICONS).size(13).color(c.label);
    let cap = container(arrows.width(18).center()).center(18).style(move |_| {
        container::Style {
            background: Some(c.accent.into()),
            border: border::rounded(5),
            ..container::Style::default()
        }
    });
    let cap = container(cap)
        .align_right(Fill)
        .center_y(Fill)
        .padding(Padding::ZERO.right(6));
    stack![list, cap]
    // [/page:select]
    .into()
}

pub fn show_segmented(app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:segmented]
    let segment = |label, mode| {
        let chosen = app.mode == mode;
        button(text(label).size(13))
            .on_press(Message::Mode(mode))
            .padding([4, 14])
            .style(move |_, status| {
                let over = matches!(
                    status,
                    button::Status::Hovered | button::Status::Pressed
                );
                button::Style {
                    background: match (chosen, over) {
                        (true, _) => Some(c.surface.into()),
                        (_, true) => Some(c.segment_hover.into()),
                        _ => None,
                    },
                    text_color: if chosen || over { c.ink } else { c.muted },
                    border: border::rounded(6),
                    shadow: if chosen {
                        Shadow {
                            color: Color::from_rgba(0.0, 0.0, 0.0, 0.18),
                            offset: Vector::new(0.0, 1.0),
                            blur_radius: 2.5,
                        }
                    } else {
                        Shadow::default()
                    },
                    ..button::Style::default()
                }
            })
    };
    container(
        row![
            segment("Lossless", Mode::Lossless),
            segment("Lossy", Mode::Lossy),
        ]
        .spacing(2),
    )
    .padding(2)
    .style(move |_| container::Style {
        background: Some(c.track.into()),
        border: border::rounded(8),
        ..container::Style::default()
    })
    // [/page:segmented]
    .into()
}

pub fn show_slider(app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:slider]
    let bar = rail(0.0..=1.0, app.quality, Message::Quality)
        .step(0.01_f32)
        .style(move |_, _| rail::Style {
            rail: rail::Rail {
                backgrounds: (c.accent.into(), c.half_hover.into()),
                width: 4.0,
                border: border::rounded(2),
            },
            handle: rail::Handle {
                shape: rail::HandleShape::Circle { radius: 9.0 },
                background: Color::WHITE.into(),
                border_width: 1.0,
                border_color: c.hairline,
            },
        });
    row![
        text("Quality").size(13).color(c.ink).width(170),
        bar,
        text(format!("{:.0}%", app.quality * 100.0))
            .size(12)
            .color(c.muted)
            .width(48),
    ]
    .spacing(10)
    .align_y(Center)
    // [/page:slider]
    .into()
}

pub fn show_stepper(app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:stepper]
    let half = |sign, step, corners| {
        button(text(sign).size(15).color(c.ink))
            .on_press(Message::Strength(app.strength + step))
            .padding([0, 11])
            .style(move |_, status| {
                let over = matches!(
                    status,
                    button::Status::Hovered | button::Status::Pressed
                );
                button::Style {
                    background: over.then(|| c.half_hover.into()),
                    text_color: c.ink,
                    border: border::rounded(corners),
                    ..button::Style::default()
                }
            })
    };
    let divider = container(Space::new().width(1).height(14))
        .style(move |_| container::background(c.divider));
    let control = container(
        row![
            half("−", -1, border::left(7)),
            divider,
            half("+", 1, border::right(7)),
        ]
        .align_y(Center),
    )
    .style(move |_| container::Style {
        background: Some(c.fill.into()),
        border: border::rounded(7),
        ..container::Style::default()
    });
    row![
        text("Strength").size(13).color(c.ink),
        Space::new().width(Fill),
        text(app.strength).size(13).color(c.ink),
        control,
    ]
    .spacing(10)
    .align_y(Center)
    // [/page:stepper]
    .into()
}

pub fn show_checkbox(app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:checkbox]
    checkbox(app.replace)
        .label("Replace existing file")
        .on_toggle(|_| Message::Replace)
        .size(16)
        .spacing(8)
        .text_size(13)
        .style(move |_, status| {
            let hovered = matches!(status, checkbox::Status::Hovered { .. });
            let (fill, line) = if app.replace {
                (c.accent, c.accent)
            } else if hovered {
                (c.track, c.hairline)
            } else {
                (c.raised, c.hairline)
            };
            checkbox::Style {
                background: fill.into(),
                icon_color: c.label,
                border: border::rounded(4).color(line).width(1),
                text_color: Some(c.ink),
            }
        })
    // [/page:checkbox]
    .into()
}

pub fn show_toggle(app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:toggle]
    let knob = container(Space::new().width(18).height(18)).style(|_| {
        container::Style {
            background: Some(Color::WHITE.into()),
            border: border::rounded(9),
            shadow: Shadow {
                color: Color::from_rgba(0.0, 0.0, 0.0, 0.25),
                offset: Vector::new(0.0, 1.0),
                blur_radius: 2.0,
            },
            ..container::Style::default()
        }
    });
    let gap = Space::new().width(Fill);
    let on = app.replace;
    let track = container(if on { row![gap, knob] } else { row![knob, gap] })
        .width(42)
        .height(22)
        .padding(2)
        .style(move |_| container::Style {
            background: Some(if on { c.accent } else { c.off }.into()),
            border: border::rounded(11),
            ..container::Style::default()
        });
    button(
        row![
            text("Replace existing file").size(13).color(c.ink),
            Space::new().width(Fill),
            track,
        ]
        .align_y(Center),
    )
    .on_press(Message::Replace)
    .style(button::text)
    .padding([6, 4])
    .width(Fill)
    // [/page:toggle]
    .into()
}

pub fn show_form_row(app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:form_row]
    let field = text_input("untitled", &app.name)
        .on_input(Message::Name)
        .padding([8, 10])
        .style(|theme, status| {
            let mut style = text_input::default(theme, status);
            style.border.radius = 8.0.into();
            style
        });
    container(
        row![
            container(text("Name").size(13).color(c.ink))
                .padding(Padding::ZERO.left(12))
                .width(Fill),
            container(field).width(220),
        ]
        .spacing(12)
        .align_y(Center),
    )
    .padding(Padding::from([6, 0]).right(12))
    .width(Fill)
    // [/page:form_row]
    .into()
}

pub fn show_form_switch(app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:form_switch]
    let knob = container(Space::new().width(18).height(18)).style(|_| {
        container::Style {
            background: Some(Color::WHITE.into()),
            border: border::rounded(9),
            shadow: Shadow {
                color: Color::from_rgba(0.0, 0.0, 0.0, 0.25),
                offset: Vector::new(0.0, 1.0),
                blur_radius: 2.0,
            },
            ..container::Style::default()
        }
    });
    let gap = Space::new().width(Fill);
    let on = app.replace;
    let track = container(if on { row![gap, knob] } else { row![knob, gap] })
        .width(42)
        .height(22)
        .padding(2)
        .style(move |_| container::Style {
            background: Some(if on { c.accent } else { c.off }.into()),
            border: border::rounded(11),
            ..container::Style::default()
        });
    let switch = button(
        row![
            text("Replace existing file").size(13).color(c.ink),
            Space::new().width(Fill),
            track,
        ]
        .align_y(Center),
    )
    .on_press(Message::Replace)
    .style(button::text)
    .padding([6, 4])
    .width(Fill);
    container(switch).padding([4, 8]).width(Fill)
    // [/page:form_switch]
    .into()
}

pub fn show_form_group(app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:form_group]
    // Used once for each row.
    let switch = |label, on: bool, message| {
        let knob = container(Space::new().width(18).height(18)).style(|_| {
            container::Style {
                background: Some(Color::WHITE.into()),
                border: border::rounded(9),
                shadow: Shadow {
                    color: Color::from_rgba(0.0, 0.0, 0.0, 0.25),
                    offset: Vector::new(0.0, 1.0),
                    blur_radius: 2.0,
                },
                ..container::Style::default()
            }
        });
        let gap = Space::new().width(Fill);
        let track = container(if on { row![gap, knob] } else { row![knob, gap] })
            .width(42)
            .height(22)
            .padding(2)
            .style(move |_| container::Style {
                background: Some(if on { c.accent } else { c.off }.into()),
                border: border::rounded(11),
                ..container::Style::default()
            });
        let line = row![
            text(label).size(13).color(c.ink),
            Space::new().width(Fill),
            track,
        ]
        .align_y(Center);
        container(
            button(line)
                .on_press(message)
                .style(button::text)
                .padding([6, 4])
                .width(Fill),
        )
        .padding([4, 8])
        .width(Fill)
    };
    let line = container(
        container(Space::new().width(Fill).height(1))
            .style(move |_| container::background(c.hairline)),
    )
    .padding(Padding::ZERO.left(12));
    let rows = column![
        switch("Replace existing file", app.replace, Message::Replace),
        line,
        switch("Open when done", app.open, Message::Toggle),
    ];
    column![
        container(text("Output").size(12).color(c.muted))
            .padding(Padding::ZERO.left(12)),
        container(rows).width(Fill).style(move |_| container::Style {
            background: Some(c.surface.into()),
            border: border::rounded(8).color(c.hairline).width(1),
            ..container::Style::default()
        }),
    ]
    .spacing(6)
    .width(Fill)
    // [/page:form_group]
    .into()
}

pub fn show_section(_app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:section]
    text("Recent files").size(15).color(c.ink)
    // [/page:section]
    .into()
}

pub fn show_caption(_app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:caption]
    text("SYNC").size(11).color(c.muted)
    // [/page:caption]
    .into()
}

pub fn show_header_row(_app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:header_row]
    row![
        text("Field notes").size(22).color(c.ink),
        Space::new().width(Fill),
        text("3 entries").size(13).color(c.warn),
    ]
    .align_y(Center)
    // [/page:header_row]
    .into()
}

pub fn show_stat(_app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:stat]
    column![
        text("12 ms").size(22).color(c.ink),
        text("p50").size(12).color(c.muted),
    ]
    .spacing(2)
    // [/page:stat]
    .into()
}

pub fn show_meter(_app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:meter]
    let part = |share, color: Option<Color>| {
        container(Space::new().height(6))
            .width(iced::FillPortion(share))
            .style(move |_| container::Style {
                background: color.map(Into::into),
                border: border::rounded(3),
                ..container::Style::default()
            })
    };
    let track = container(row![part(824, Some(c.warn)), part(176, None)])
        .width(Fill)
        .style(move |_| container::Style {
            background: Some(c.hairline.into()),
            border: border::rounded(3),
            ..container::Style::default()
        });
    column![
        row![
            text("Disk").size(12).color(c.muted),
            Space::new().width(Fill),
            text("412 of 500 GB").size(12).color(c.ink),
        ],
        track,
    ]
    .spacing(5)
    .width(Fill)
    // [/page:meter]
    .into()
}

pub fn show_pill(_app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:pill]
    container(text("running").size(12).color(c.label))
        .padding([3, 10])
        .style(move |_| container::Style {
            background: Some(c.accent.into()),
            border: border::rounded(999),
            ..container::Style::default()
        })
    // [/page:pill]
    .into()
}

pub fn show_card(app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:card]
    container(content(app))
        .padding(16)
        .width(Fill)
        .style(move |_| container::Style {
            background: Some(c.surface.into()),
            border: border::rounded(12).color(c.hairline).width(1),
            shadow: Shadow {
                color: Color::from_rgba(0.0, 0.0, 0.0, 0.06),
                offset: Vector::new(0.0, 1.0),
                blur_radius: 8.0,
            },
            ..container::Style::default()
        })
    // [/page:card]
    .into()
}

pub fn show_shortcut_row(_app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:shortcut_row]
    row![
        container(
            text("Ctrl S").size(12).font(Font::MONOSPACE).color(c.ink),
        )
        .width(160),
        text("Save").size(12).color(c.muted),
    ]
    .spacing(12)
    .align_y(Center)
    // [/page:shortcut_row]
    .into()
}

pub fn show_status_bar(_app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:status_bar]
    container(
        row![
            text("2 drafts").size(13).color(c.muted),
            Space::new().width(Fill),
            text("Ln 3, Col 18").size(13).color(c.muted),
        ]
        .align_y(Center),
    )
    .padding([7, 14])
    .width(Fill)
    .style(move |_| container::Style {
        background: Some(c.surface.into()),
        border: border::color(c.hairline).width(1),
        ..container::Style::default()
    })
    // [/page:status_bar]
    .into()
}

pub fn show_banner(_app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:banner]
    let close = button(
        text("✕").font(Font::MONOSPACE).size(12).color(c.muted),
    )
    .on_press(Message::Close)
    .style(button::text);
    container(
        row![
            text("Settings saved.").size(13).color(c.ink),
            Space::new().width(Fill),
            close,
        ]
        .spacing(8)
        .padding([4, 8]),
    )
    .width(Fill)
    .style(move |_| container::background(c.surface))
    // [/page:banner]
    .into()
}

pub fn show_notice(_app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:notice]
    let dismiss = button(text("Dismiss").size(13))
        .on_press(Message::Close)
        .padding([4, 7])
        .style(|theme, status| {
            let mut style = button::text(theme, status);
            style.border.radius = 8.0.into();
            style
        });
    container(
        row![
            text("Exported 12 images.").size(13).color(c.success).width(Fill),
            dismiss,
        ]
        .spacing(8)
        .align_y(Center),
    )
    .padding([8, 12])
    .width(Fill)
    .style(move |_| container::background(c.surface))
    // [/page:notice]
    .into()
}

pub fn show_empty_state(_app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:empty_state]
    let open = button(text("Open").size(13))
        .on_press(Message::Browse)
        .padding([7, 16])
        .style(|theme, status| {
            let mut style = button::primary(theme, status);
            style.border.radius = 8.0.into();
            style
        });
    center(
        column![
            text("No photos yet").size(28).color(c.ink),
            text("Open a folder to see what is in it.")
                .size(14)
                .color(c.muted),
            open,
            text("Or drop files on the window.").size(11).color(c.muted),
        ]
        .spacing(14)
        .align_x(Center),
    )
    // [/page:empty_state]
    .into()
}

pub fn show_dialog(app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:dialog]
    let cancel = button(text("Cancel").size(13))
        .on_press(Message::Close)
        .padding([7, 16])
        .style(|theme, status| {
            let mut style = button::text(theme, status);
            style.border.radius = 8.0.into();
            style
        });
    let delete = button(text("Delete").size(13))
        .on_press(Message::Delete)
        .padding([7, 16])
        .style(|theme, status| {
            let mut style = button::danger(theme, status);
            style.border.radius = 8.0.into();
            style
        });
    let panel = container(
        column![
            text("Delete lake.webp?").size(15).color(c.ink),
            text("It is removed from the disk.").size(13).color(c.ink),
            row![Space::new().width(Fill), cancel, delete].spacing(8),
        ]
        .spacing(16),
    )
        .padding(20)
        .max_width(420)
        .style(move |_| container::Style {
            background: Some(c.surface.into()),
            border: border::rounded(12).color(c.hairline).width(1),
            ..container::Style::default()
        });
    let backdrop = center(opaque(panel)).style(|_| {
        container::background(Color::from_rgba(0.0, 0.0, 0.0, 0.45))
    });
    stack![
        content(app),
        opaque(mouse_area(backdrop).on_press(Message::Close)),
    ]
    // [/page:dialog]
    .into()
}

pub fn show_modal(app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:modal]
    let panel = container(text("Anything you like").size(15).color(c.ink))
        .padding(20)
        .max_width(420)
        .style(move |_| container::Style {
            background: Some(c.surface.into()),
            border: border::rounded(12).color(c.hairline).width(1),
            ..container::Style::default()
        });
    let backdrop = center(opaque(panel)).style(|_| {
        container::background(Color::from_rgba(0.0, 0.0, 0.0, 0.45))
    });
    stack![
        content(app),
        opaque(mouse_area(backdrop).on_press(Message::Close)),
    ]
    // [/page:modal]
    .into()
}

pub fn show_rename_bar(app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:rename_bar]
    let name = text_input("name", &app.name)
        .on_input(Message::Name)
        .padding([8, 10])
        .style(|theme, status| {
            let mut style = text_input::default(theme, status);
            style.border.radius = 8.0.into();
            style
        })
        .on_submit(Message::Submit)
        .size(13);
    container(
        row![text("Rename tab").size(12).color(c.muted), name]
            .spacing(8)
            .align_y(Center),
    )
    .padding([4, 6])
    .width(Fill)
    .style(move |_| container::background(c.surface))
    // [/page:rename_bar]
    .into()
}

pub fn show_disclosure(app: &App) -> Element<'_, Message> {
    let c = colors();
    // [page:disclosure]
    // ICONS is an icon font your app has loaded.
    let chevron = if app.open { '\u{e06d}' } else { '\u{e06f}' };
    let heading = button(
        row![
            text(chevron).font(ICONS).size(12).color(c.muted),
            text("Drafts").size(13).color(c.ink),
            Space::new().width(Fill),
        ]
        .spacing(6)
        .align_y(Center),
    )
    .on_press(Message::Toggle)
    .padding([4, 6])
    .width(Fill)
    .style(|theme, status| {
        let mut style = button::text(theme, status);
        style.border.radius = 8.0.into();
        style
    });
    let inside = app.open.then(|| {
        container(content(app)).padding(Padding::ZERO.left(18))
    });
    column![heading, inside]
    // [/page:disclosure]
    .into()
}

pub fn show_image_view(_app: &App) -> Element<'_, Message> {
    let handle = image::Handle::from_rgba(2, 1, vec![200, 80, 40, 255, 40, 80, 200, 255]);
    // [page:image_view]
    // The handle is made once and kept, or each frame uploads it again.
    image(handle)
        .filter_method(image::FilterMethod::Nearest)
        .content_fit(ContentFit::Contain)
        .width(Fill)
        .height(Fill)
    // [/page:image_view]
    .into()
}
