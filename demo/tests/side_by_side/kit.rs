//! Each component as an app writes it with the kit. The functions' names are
//! only for the test; the page shows what is between the markers.

// The page prints these as they stand, so they are kept to a width it can
// show, which is narrower than rustfmt's.
#![cfg_attr(rustfmt, rustfmt_skip)]
// Some components are elements already and some are builders; each function
// ends the same way so what is between the markers stays bare.
#![allow(clippy::useless_conversion)]

use iced::widget::column;
use iced::{Element, Point, Rectangle, Size};
use rime::icons::{self, glyph};
use rime::theme::{
    self, input_style, mix, on_fill, pick_style, rounded, tokens, Accent, Appearance,
};
use rime::typography;
use rime::widgets::code_editor::{Ink, Mark};
use rime::widgets::graph::{Card, Edge};
use rime::widgets::spectrogram::{spectrogram, Gradient};
use rime::widgets::*;

use crate::{App, Message, Mode};

/// Whatever goes inside or behind.
fn content(app: &App) -> Element<'_, Message> {
    typography::text(app.name.as_str()).size(13).color(tokens().ink).into()
}

pub fn show_primary(_app: &App) -> Element<'_, Message> {
    // [page:button::primary]
    button::primary("Save", Message::Save)
    // [/page:button::primary]
    .into()
}

pub fn show_secondary(_app: &App) -> Element<'_, Message> {
    // [page:button::secondary]
    button::secondary("Preview", Message::Export)
    // [/page:button::secondary]
    .into()
}

pub fn show_bordered(_app: &App) -> Element<'_, Message> {
    // [page:button::bordered]
    button::bordered("Export", Message::Export)
    // [/page:button::bordered]
    .into()
}

pub fn show_danger(_app: &App) -> Element<'_, Message> {
    // [page:button::danger]
    button::danger("Delete", Message::Delete)
    // [/page:button::danger]
    .into()
}

pub fn show_ghost(_app: &App) -> Element<'_, Message> {
    // [page:button::ghost]
    button::ghost("Cancel", Message::Close)
    // [/page:button::ghost]
    .into()
}

pub fn show_ghost_compact(_app: &App) -> Element<'_, Message> {
    // [page:button::ghost_compact]
    button::ghost_compact("Dismiss", Message::Close)
    // [/page:button::ghost_compact]
    .into()
}

pub fn show_icon(_app: &App) -> Element<'_, Message> {
    // [page:button::icon]
    button::icon(glyph::UNDO, Message::Undo)
    // [/page:button::icon]
    .into()
}

pub fn show_tooltip(_app: &App) -> Element<'_, Message> {
    // [page:tooltip]
    tooltip(
        button::bordered("Export", Message::Export),
        "Writes a CSV beside the original",
        TooltipPosition::Right,
    )
    // [/page:tooltip]
    .into()
}

pub fn show_labeled(app: &App) -> Element<'_, Message> {
    // [page:labeled]
    labeled("Title", text_field("untitled", &app.name, Message::Name))
    // [/page:labeled]
    .into()
}

pub fn show_text_field(app: &App) -> Element<'_, Message> {
    // [page:text_field]
    text_field("untitled", &app.name, Message::Name)
    // [/page:text_field]
    .into()
}

pub fn show_path_field(app: &App) -> Element<'_, Message> {
    // [page:path_field]
    path_field(
        "photo.png",
        &app.path,
        Message::Path,
        "Browse",
        Message::Browse,
    )
    // [/page:path_field]
    .into()
}

pub fn show_select(app: &App) -> Element<'_, Message> {
    // [page:select]
    select(&["PNG", "WebP", "AVIF"][..], app.format, Message::Format)
    // [/page:select]
    .into()
}

pub fn show_segmented(app: &App) -> Element<'_, Message> {
    // [page:segmented]
    segmented(
        &[("Lossless", Mode::Lossless), ("Lossy", Mode::Lossy)],
        app.mode,
        Message::Mode,
    )
    // [/page:segmented]
    .into()
}

pub fn show_slider(app: &App) -> Element<'_, Message> {
    // [page:slider]
    slider(
        "Quality",
        0.0..=1.0,
        app.quality,
        format!("{:.0}%", app.quality * 100.0),
        Message::Quality,
    )
    // [/page:slider]
    .into()
}

pub fn show_stepper(app: &App) -> Element<'_, Message> {
    // [page:stepper]
    stepper(
        "Strength",
        app.strength.to_string(),
        Message::Strength(app.strength - 1),
        Message::Strength(app.strength + 1),
    )
    // [/page:stepper]
    .into()
}

pub fn show_checkbox(app: &App) -> Element<'_, Message> {
    // [page:checkbox]
    checkbox("Replace existing file", app.replace, Message::Replace)
    // [/page:checkbox]
    .into()
}

pub fn show_scroll(app: &App) -> Element<'_, Message> {
    // [page:scroll]
    scroll(content(app)).height(200)
    // [/page:scroll]
    .into()
}

pub fn show_toggle(app: &App) -> Element<'_, Message> {
    // [page:toggle]
    toggle("Replace existing file", app.replace, Message::Replace)
    // [/page:toggle]
    .into()
}

pub fn show_form_row(app: &App) -> Element<'_, Message> {
    // [page:form_row]
    form_row("Name", text_field("untitled", &app.name, Message::Name))
    // [/page:form_row]
    .into()
}

pub fn show_form_switch(app: &App) -> Element<'_, Message> {
    // [page:form_switch]
    form_switch("Replace existing file", app.replace, Message::Replace)
    // [/page:form_switch]
    .into()
}

pub fn show_form_group(app: &App) -> Element<'_, Message> {
    // [page:form_group]
    form_group(
        Some("Output"),
        vec![
            form_switch("Replace existing file", app.replace, Message::Replace),
            form_switch("Open when done", app.open, Message::Toggle),
        ],
    )
    // [/page:form_group]
    .into()
}

pub fn show_section(_app: &App) -> Element<'_, Message> {
    // [page:section]
    section("Recent files")
    // [/page:section]
    .into()
}

pub fn show_caption(_app: &App) -> Element<'_, Message> {
    // [page:caption]
    caption("SYNC")
    // [/page:caption]
    .into()
}

pub fn show_header_row(_app: &App) -> Element<'_, Message> {
    // [page:header_row]
    header_row("Field notes", "3 entries")
    // [/page:header_row]
    .into()
}

pub fn show_stat(_app: &App) -> Element<'_, Message> {
    // [page:stat]
    stat("p50", "12 ms".to_string())
    // [/page:stat]
    .into()
}

pub fn show_meter(_app: &App) -> Element<'_, Message> {
    // [page:meter]
    meter("Disk", "412 of 500 GB", 0.824, tokens().warn)
    // [/page:meter]
    .into()
}

pub fn show_pill(_app: &App) -> Element<'_, Message> {
    // [page:pill]
    pill("running", tokens().accent)
    // [/page:pill]
    .into()
}

pub fn show_card(app: &App) -> Element<'_, Message> {
    // [page:card]
    card(content(app))
    // [/page:card]
    .into()
}

pub fn show_shortcut_row(_app: &App) -> Element<'_, Message> {
    // [page:shortcut_row]
    shortcut_row("Ctrl S", "Save")
    // [/page:shortcut_row]
    .into()
}

pub fn show_status_bar(_app: &App) -> Element<'_, Message> {
    // [page:status_bar]
    status_bar("2 drafts", "Ln 3, Col 18")
    // [/page:status_bar]
    .into()
}

pub fn show_banner(_app: &App) -> Element<'_, Message> {
    // [page:banner]
    banner("Settings saved.", Message::Close)
    // [/page:banner]
    .into()
}

pub fn show_notice(_app: &App) -> Element<'_, Message> {
    // [page:notice]
    notice(Tone::Success, &["Exported 12 images."], Message::Close)
    // [/page:notice]
    .into()
}

pub fn show_empty_state(_app: &App) -> Element<'_, Message> {
    // [page:empty_state]
    empty_state("No photos yet")
        .blurb("Open a folder to see what is in it.")
        .action(button::primary("Open", Message::Browse))
        .hint("Or drop files on the window.")
    // [/page:empty_state]
    .into()
}

pub fn show_dialog(app: &App) -> Element<'_, Message> {
    // [page:dialog]
    dialog(
        content(app),
        "Delete lake.webp?",
        "It is removed from the disk.",
        vec![
            button::ghost("Cancel", Message::Close).into(),
            button::danger("Delete", Message::Delete).into(),
        ],
        Message::Close,
    )
    // [/page:dialog]
    .into()
}

pub fn show_modal(app: &App) -> Element<'_, Message> {
    // [page:modal]
    modal(content(app), section("Anything you like"), Message::Close)
    // [/page:modal]
    .into()
}

pub fn show_rename_bar(app: &App) -> Element<'_, Message> {
    // [page:rename_bar]
    rename_bar(
        "Rename tab",
        "name",
        &app.name,
        Message::Name,
        Message::Submit,
    )
    // [/page:rename_bar]
    .into()
}

pub fn show_disclosure(app: &App) -> Element<'_, Message> {
    // [page:disclosure]
    disclosure("Drafts", app.open, Message::Toggle, content(app))
    // [/page:disclosure]
    .into()
}

pub fn show_image_view(app: &App) -> Element<'_, Message> {
    // [page:image_view]
    image_view(&app.photo, Scaling::Pixelated)
    // [/page:image_view]
    .into()
}

pub fn show_secure_input(app: &App) -> Element<'_, Message> {
    // [page:secure_input]
    secure_input(
        "password",
        &app.secret,
        Message::SecretEdited,
        Message::Submit,
    )
    // [/page:secure_input]
    .into()
}

pub fn show_autocomplete_field(app: &App) -> Element<'_, Message> {
    // [page:autocomplete_field]
    autocomplete_field(
        "formula",
        &app.query,
        vec![
            Suggestion::with_hint("sum", "sum(range)"),
            Suggestion::with_hint("sqrt", "sqrt(x)"),
        ],
        Some(0),
        Message::Query,
        Message::Accept,
    )
    // [/page:autocomplete_field]
    .into()
}

pub fn show_suggestion_list(_app: &App) -> Element<'_, Message> {
    // [page:suggestion_list]
    suggestion_list(
        vec![Suggestion::new("sum"), Suggestion::new("sqrt")],
        Some(0),
        Message::Accept,
    )
    .unwrap_or_else(|| column![].into())
    // [/page:suggestion_list]
    .into()
}

pub fn show_date_field(app: &App) -> Element<'_, Message> {
    // [page:date_field]
    date_field(
        "YYYY-MM-DD",
        &app.due,
        Message::Due,
        Message::Calendar,
        None, // or Some(calendar(..)) while it is open
    )
    // [/page:date_field]
    .into()
}

pub fn show_calendar(app: &App) -> Element<'_, Message> {
    // [page:calendar]
    calendar(
        app.month,
        Ymd::parse_iso(&app.due),
        app.today,
        Message::Month,
        Message::Pick,
    )
    // [/page:calendar]
    .into()
}

pub fn show_color_field(app: &App) -> Element<'_, Message> {
    // [page:color_field]
    color_field("Highlight", app.highlight, Message::Highlight)
    // [/page:color_field]
    .into()
}

pub fn show_table(app: &App) -> Element<'_, Message> {
    // [page:table]
    table(
        app.files.len(),
        vec![
            TableColumn::fill("Name"),
            TableColumn::fixed("Kind", 110.0),
            TableColumn::fixed("Size", 80.0),
        ],
        |row, col| app.files[row][col].clone(),
    )
    .selected(app.selected)
    .on_select(Message::Select)
    // [/page:table]
    .into()
}

pub fn show_line_chart(app: &App) -> Element<'_, Message> {
    // [page:line_chart]
    line_chart(
        LineChart {
            title: "latency, ms".to_string(),
            series: vec![Series {
                points: (0..).map(f64::from).zip(app.latency.clone()).collect(),
                color: tokens().accent,
            }],
            y_max: None,
            y_max_label: None,
            hover_format: None,
        },
        150.0,
    )
    // [/page:line_chart]
    .into()
}

pub fn show_sparkline(app: &App) -> Element<'_, Message> {
    // [page:sparkline]
    sparkline(
        Sparkline::single(app.latency.clone(), 50.0, tokens().accent),
        220.0,
        32.0,
    )
    // [/page:sparkline]
    .into()
}

pub fn show_hex_view(app: &App) -> Element<'_, Message> {
    // [page:hex_view]
    hex_view(&app.bytes, 256)
    // [/page:hex_view]
    .into()
}

pub fn show_bit_grid(app: &App) -> Element<'_, Message> {
    // [page:bit_grid]
    bit_grid(
        (0..8).map(|i| (app.bits >> i) & 1 == 1).collect(),
        vec![BitBand::new("high", 4, 4), BitBand::new("low", 0, 4)],
        Message::Flip,
    )
    // [/page:bit_grid]
    .into()
}

pub fn show_spectrogram(app: &App) -> Element<'_, Message> {
    // [page:spectrogram]
    spectrogram(&app.history, &Gradient::magma())
    // [/page:spectrogram]
    .into()
}

pub fn show_graph(app: &App) -> Element<'_, Message> {
    // [page:graph]
    let step = |id, title: &str, y| Card {
        id,
        bounds: Rectangle::new(Point::new(20.0, y), Size::new(200.0, 90.0)),
        title: title.into(),
        subtitle: "src/**".into(),
        readouts: vec![("41 s".into(), tokens().warn)],
        badge: None,
        tint: tokens().warn,
        outline: None,
        level: 0.7,
        faded: false,
    };
    let flow = Edge {
        from: Point::new(120.0, 150.0),
        to: Point::new(120.0, 110.0),
        width: 3.0,
        color: tokens().muted,
        dashed: false,
        label: Some("38 MB".into()),
        faded: false,
    };
    graph(
        vec![step(0, "Package", 20.0), step(1, "Compile", 150.0)],
        vec![flow],
        Size::new(240.0, 260.0),
    )
    .view(app.look)
    .on_view(Message::Look)
    .selected(app.selected)
    .on_select(Message::Step)
    // [/page:graph]
    .into()
}

pub fn show_code_editor(app: &App) -> Element<'_, Message> {
    // [page:code_editor]
    code_editor(&app.script)
        .inks(vec![Ink { range: 0..4, color: tokens().accent, bold: true }])
        .marks(vec![Mark { range: 5..12, color: tokens().fill(2.0) }])
        .on_action(Message::Write)
    // [/page:code_editor]
    .into()
}

pub fn show_waveform(app: &App) -> Element<'_, Message> {
    // [page:waveform]
    waveform(&app.wave, tokens().accent)
    // [/page:waveform]
    .into()
}

pub fn show_bars(app: &App) -> Element<'_, Message> {
    // [page:bars]
    bars(&app.spectrum, &Gradient::viridis())
    // [/page:bars]
    .into()
}

pub fn show_level_meters(_app: &App) -> Element<'_, Message> {
    // [page:level_meters]
    level_meters(
        &[
            Level { level: 0.62, peak: 0.8 },
            Level { level: 0.55, peak: 0.71 },
        ],
        &Gradient::viridis(),
    )
    // [/page:level_meters]
    .into()
}

pub fn show_player(app: &App) -> Element<'_, Message> {
    // [page:player]
    player(
        image_view(&app.photo, Scaling::Smooth),
        app.playing,
        app.progress,
        Readout::new("18 / 43", "0:42", "1:40"),
        TransportControls::new(Message::Play, Message::Back, Message::Forward)
            .seekable(Message::Seek)
            .volume(app.volume, Message::Volume),
    )
    // [/page:player]
    .into()
}

pub fn show_transport(app: &App) -> Element<'_, Message> {
    // [page:transport]
    transport(
        app.playing,
        app.progress,
        Readout::new("18 / 43", "0:42", "1:40"),
        TransportControls::new(Message::Play, Message::Back, Message::Forward),
    )
    // [/page:transport]
    .into()
}

pub fn show_transport_buttons(app: &App) -> Element<'_, Message> {
    // [page:transport_buttons]
    transport_buttons(
        app.playing,
        Message::Play,
        Message::Back,
        Message::Forward,
    )
    // [/page:transport_buttons]
    .into()
}

pub fn show_seek_bar(app: &App) -> Element<'_, Message> {
    // [page:seek_bar]
    seek_bar(app.progress, "0:42", "1:40", Some(Message::Seek))
    // [/page:seek_bar]
    .into()
}

pub fn show_volume_control(app: &App) -> Element<'_, Message> {
    // [page:volume_control]
    volume_control(app.volume, Message::Volume)
    // [/page:volume_control]
    .into()
}

pub fn show_image_view_fitted(app: &App) -> Element<'_, Message> {
    // [page:image_view_fitted]
    // At most 200 by 80, and never past four times its pixels.
    image_view_fitted(
        &app.photo,
        Scaling::Smooth,
        Size::new(200.0, 80.0),
        4.0,
    )
    // [/page:image_view_fitted]
    .into()
}

pub fn show_checkerboard(app: &App) -> Element<'_, Message> {
    // [page:checkerboard]
    checkerboard::behind(image_view(&app.photo, Scaling::Smooth))
    // [/page:checkerboard]
    .into()
}

pub fn show_filmstrip(app: &App) -> Element<'_, Message> {
    // [page:filmstrip]
    let items: Vec<_> = app
        .frames
        .iter()
        .map(|frame| FilmstripItem::new(frame, "frame"))
        .collect();
    filmstrip(
        &items,
        |i| FilmstripState {
            selected: app.selected == Some(i),
            current: i == 0,
        },
        Message::Select,
    )
    // [/page:filmstrip]
    .into()
}

pub fn show_title_bar(_app: &App) -> Element<'_, Message> {
    // [page:title_bar]
    title_bar("Notes")
        .on_drag(Message::Drag)
        .on_close(Message::Close)
        .on_minimize(Message::Minimize)
        .on_zoom(Message::Zoom)
    // [/page:title_bar]
    .into()
}

pub fn show_menu_bar(app: &App) -> Element<'_, Message> {
    // [page:menu_bar]
    menu_bar(
        vec![
            Menu::new(
                "File",
                vec![
                    MenuItem::shortcut("Save", "Ctrl S", Message::Save),
                    MenuItem::separator(),
                    MenuItem::action("Close", Message::Close),
                ],
            ),
            Menu::new("Edit", vec![MenuItem::action("Undo", Message::Undo)]),
        ],
        app.menu,
        Message::Menu,
    )
    // [/page:menu_bar]
    .into()
}

pub fn show_tabs(app: &App) -> Element<'_, Message> {
    // [page:tabs]
    tabs(
        vec![
        Tab::new("harbor.md").dirty(true),
        Tab::new("winter.md"),
    ],
        app.tab,
        None,
        Message::Tab,
        Message::CloseTab,
        Message::HoverTab,
        Message::TabMenu,
        Message::Noop,
        TabBarStyle::default(),
    )
    // [/page:tabs]
    .into()
}

pub fn show_split(app: &App) -> Element<'_, Message> {
    // [page:split]
    split(content(app), content(app), Axis::Horizontal)
        .size(Fixed::First, app.sidebar)
        .range(80.0, 400.0)
        .on_drag(Message::Sidebar)
    // [/page:split]
    .into()
}

pub fn show_trimmed(_app: &App) -> Element<'_, Message> {
    // [page:trimmed]
    trimmed("A title too long for a narrow pane", 13.0, tokens().ink)
    // [/page:trimmed]
    .into()
}

pub fn show_window_shell(app: &App) -> Element<'_, Message> {
    // [page:window_shell]
    window_shell(
        "notes.md",
        vec![button::ghost("Reattach", Message::Close).into()],
        content(app),
        "2 drafts",
        "Ln 3, Col 18",
    )
    // [/page:window_shell]
    .into()
}

pub fn show_board(app: &App) -> Element<'_, Message> {
    // [page:board]
    let at = |row, col, rows, cols| Placement {
        row,
        col,
        rows,
        cols,
    };
    board(
        vec![1.0, 1.0], // the rows' shares of the height
        vec![1.0, 2.0], // the columns' shares of the width
        [
            (at(0, 0, 2, 1), content(app)),
            (at(0, 1, 1, 1), content(app)),
            (at(1, 1, 1, 1), content(app)),
        ],
    )
    .editing(app.open)
    .on_edit(Message::Edit)
    // [/page:board]
    .into()
}

pub fn show_settings(app: &App) -> Element<'_, Message> {
    // [page:settings]
    settings(
        content(app),
        &["General", "Shortcuts"],
        0,
        Message::Section,
        shortcut_row("Ctrl S", "Save"),
        None,
        Message::Close,
    )
    // [/page:settings]
    .into()
}

pub fn show_child_window(app: &App) -> Element<'_, Message> {
    // [page:child_window]
    child_window(content(app), "Export", content(app), Message::Close)
        .width(360.0)
    // [/page:child_window]
    .into()
}

pub fn show_context_menu(app: &App) -> Element<'_, Message> {
    // [page:context_menu]
    context_menu(
        content(app),
        &[
            MenuItem::shortcut("Copy", "Ctrl C", Message::Save),
            MenuItem::disabled("Paste"),
            MenuItem::separator(),
            MenuItem::action("Delete", Message::Delete),
        ],
        Point::new(40.0, 40.0),
        Message::Close,
    )
    // [/page:context_menu]
    .into()
}

pub fn show_popover(app: &App) -> Element<'_, Message> {
    // [page:popover]
    popover(card(content(app)), Message::Drag, Message::Resize)
    // [/page:popover]
    .into()
}

pub fn show_icons(_app: &App) -> Element<'_, Message> {
    // [page:icons::icon]
    icons::icon(glyph::SETTINGS).size(24).color(tokens().ink)
    // [/page:icons::icon]
    .into()
}

pub fn show_tokens(app: &App) -> Element<'_, Message> {
    // [page:tokens]
    let t = tokens();
    let hint = t.muted;
    let raised = t.raised();
    let track = t.fill(1.0);
    let tint = mix(t.accent, t.bg, 0.6);
    let label = on_fill(tint);
    // [/page:tokens]
    let _ = (hint, raised, track);
    typography::text(app.name.as_str()).color(label).into()
}

pub fn show_accent(app: &App) -> Element<'_, Message> {
    let system_is_dark = false;
    // [page:Appearance]
    // Once, at the top of view().
    let palette = Appearance::System.palette(system_is_dark, Accent::Teal);
    let _scope = theme::enter(palette);
    // [/page:Appearance]
    content(app)
}

pub fn show_rounded(_app: &App) -> Element<'_, Message> {
    // [page:rounded]
    iced::widget::button("Apply")
        .on_press(Message::Save)
        .style(rounded(iced::widget::button::primary))
    // [/page:rounded]
    .into()
}

pub fn show_input_style(app: &App) -> Element<'_, Message> {
    // [page:input_style]
    iced::widget::text_input("search", &app.query)
        .on_input(Message::Query)
        .style(input_style)
    // [/page:input_style]
    .into()
}

pub fn show_pick_style(app: &App) -> Element<'_, Message> {
    // [page:pick_style]
    iced::widget::pick_list(&["PNG", "WebP"][..], app.format, Message::Format)
        .style(pick_style)
    // [/page:pick_style]
    .into()
}

pub fn show_heading(_app: &App) -> Element<'_, Message> {
    // [page:typography::heading]
    column![
        typography::heading("Harbor").size(20),
        typography::text("The boats come in with the light behind them.").size(14),
    ]
    // [/page:typography::heading]
    .into()
}
