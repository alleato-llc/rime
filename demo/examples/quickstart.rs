//! The smallest app on rime: what the landing page and a new host start from.
//! The page prints the part between the markers, so what it shows compiles.
//!
//! ```sh
//! cargo run -p rime-demo --example quickstart
//! ```

// [page]
use rime::iced::{self, widget::column, Element, Theme};
use rime::theme::{self, ThemeChoice};
use rime::widgets::{button, card, header_row, stat};

#[derive(Default)]
struct App {
    theme: ThemeChoice,
    runs: u32,
}

#[derive(Debug, Clone)]
enum Message {
    Run,
    ToggleTheme,
}

impl App {
    fn update(&mut self, message: Message) {
        match message {
            Message::Run => self.runs += 1,
            Message::ToggleTheme => self.theme = self.theme.toggled(),
        }
    }

    fn view(&self) -> Element<'_, Message> {
        // Open the palette once; every component below reads it.
        let _palette = theme::enter(self.theme.palette());

        card(
            column![
                header_row("Dashboard", ""),
                stat("runs", self.runs.to_string()),
                button::primary("Run", Message::Run),
                button::secondary("Toggle theme", Message::ToggleTheme),
            ]
            .spacing(12),
        )
    }

    fn theme(&self) -> Theme {
        self.theme.theme()
    }
}

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .theme(App::theme)
        .font(rime::icons::FONT_BYTES)
        .run()
}
// [/page]
