//! A chart that events move: a probe on its own thread sends readings, a
//! slider sets the limit, and a button stops listening. All of it arrives in
//! [`App::update`] as messages, and the chart is only ever drawn from the
//! state they leave behind.
//!
//! The landing page prints the part between the markers, and its recording is
//! this app (`site_shots/live.rs`). The readings are made up.
//!
//! ```sh
//! cargo run -p rime-demo --example live_chart
//! ```

use std::time::Duration;

use rime::iced::futures::Stream;
use rime::iced::widget::{column, container, row, Space};
use rime::iced::{self, Center, Element, Fill, Subscription, Theme};
use rime::theme::{self, tokens};
use rime::widgets::{button, line_chart, pill, slider, stat, LineChart, Series};

/// How many readings the chart shows.
pub const WINDOW: usize = 60;
/// How often the probe takes one.
pub const EVERY: Duration = Duration::from_millis(200);

pub struct App {
    readings: Vec<f64>,
    limit: f32,
    pub paused: bool,
}

// [page:live]
#[derive(Debug, Clone)]
pub enum Message {
    Reading(f64), // from the probe
    Limit(f32),   // from the slider
    Pause,        // from the button
}

impl App {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Reading(ms) => {
                self.readings.remove(0);
                self.readings.push(ms);
            }
            Message::Limit(ms) => self.limit = ms,
            Message::Pause => self.paused = !self.paused,
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        if self.paused {
            return Subscription::none();
        }
        Subscription::run(probe)
    }

    fn chart(&self) -> Element<'_, Message> {
        let line = |points: Vec<f64>, color| Series {
            points: (0..).map(f64::from).zip(points).collect(),
            color,
        };
        let limit = vec![self.limit.into(); self.readings.len()];
        let chart = LineChart {
            title: "latency, ms".to_string(),
            series: vec![
                line(limit, tokens().danger),
                line(self.readings.clone(), tokens().accent),
            ],
            y_max: Some(100.0),
            y_max_label: None,
            hover_format: Some(|ms| format!("{ms:.0} ms")),
        };
        line_chart(chart, 300.0)
    }
}
// [/page:live]

impl Default for App {
    fn default() -> Self {
        Self {
            readings: (0..WINDOW as u32).map(reading).collect(),
            limit: 60.0,
            paused: false,
        }
    }
}

impl App {
    pub fn view(&self) -> Element<'_, Message> {
        let t = tokens();
        let limit = f64::from(self.limit);
        let over = self.readings.iter().filter(|ms| **ms > limit).count();
        let last = self.readings.last().copied().unwrap_or_default();
        let (state, color, action) = if self.paused {
            ("paused", t.warn, "Resume")
        } else {
            ("live", t.success, "Pause")
        };
        column![
            row![
                container(stat("latest", format!("{last:.0} ms"))).width(110),
                container(stat("over the limit", format!("{over} of {WINDOW}"))).width(150),
                Space::new().width(Fill),
                pill(state, color),
                button::bordered(action, Message::Pause),
            ]
            .spacing(12)
            .align_y(Center),
            self.chart(),
            slider(
                "Limit",
                0.0..=100.0,
                self.limit,
                format!("{:.0} ms", self.limit),
                Message::Limit,
            ),
        ]
        .spacing(16)
        .into()
    }
}

/// The `n`th reading: a slow swell, some noise and a spike now and then.
pub fn reading(n: u32) -> f64 {
    let x = f64::from(n);
    let swell = 30.0 + 7.0 * (x / 9.0).sin();
    let noise = f64::from(n.wrapping_mul(2_654_435_761) >> 24) / 255.0 * 9.0;
    let spike = match n % 23 {
        14 => 34.0,
        15 => 46.0,
        16 => 21.0,
        _ => 0.0,
    };
    ((swell + noise + spike) * 10.0).round() / 10.0
}

/// Readings as they are taken, until nobody listens.
fn probe() -> impl Stream<Item = Message> {
    iced::stream::channel(8, async |mut out| {
        std::thread::spawn(move || {
            for n in WINDOW as u32.. {
                std::thread::sleep(EVERY);
                let sent = out.try_send(Message::Reading(reading(n)));
                if sent.is_err_and(|e| e.is_disconnected()) {
                    break;
                }
            }
        });
    })
}

/// The view in its window, with the palette open.
fn window(app: &App) -> Element<'_, Message> {
    let _palette = theme::enter(theme::MACOS_LIGHT);
    let bg = tokens().bg;
    container(app.view())
        .padding(20)
        .width(Fill)
        .height(Fill)
        .style(move |_| container::background(bg))
        .into()
}

fn main() -> iced::Result {
    iced::application(App::default, App::update, window)
        .theme(|_: &App| -> Theme { theme::MACOS_LIGHT.surface_theme("macOS Light") })
        .subscription(App::subscription)
        .window_size((760.0, 466.0))
        .run()
}
