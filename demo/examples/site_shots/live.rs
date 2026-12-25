//! The recording of `../live_chart.rs`: readings coming in, the pointer over
//! the chart, the limit dragged, and the readings paused.
//!
//! As in `sheet.rs`, the slider, the button and the chart get real pointer
//! events, and what they emit goes through the app's own `update`. The probe's
//! readings are the one thing sent from here, on the recording's clock rather
//! than a thread's: the same readings, at the same pace, and none while the
//! app is paused.
//!
//! Every message is written down with its time, for the page to show beside
//! the picture.

use std::path::Path;

use iced::mouse::{Button, Event as Mouse};
use iced::{Element, Event, Point, Size};
use rime::testing::iced_test::Simulator;
use rime::testing::{click_at, simulator_on, Backend};
use rime::theme;

use crate::live_chart::{reading, App, Message, EVERY, WINDOW};
use crate::recording::{self, ease, Chapters, Pointer, Reel, FPS};
use crate::{window, Mode, PADDING};

const SIZE: Size = Size::new(760.0, 500.0);

/// What happened by one tick of the clock.
struct Tick {
    at: Point,
    messages: Vec<Message>,
}

/// Works the app, a tick at a time.
struct Script {
    app: App,
    at: Point,
    ticks: Vec<Tick>,
    /// Ticks since the app began listening to the probe.
    listening: u32,
    chapters: Chapters,
}

impl Script {
    /// One tick: `messages`, and a reading when one is due.
    fn tick(&mut self, mut messages: Vec<Message>) {
        if self.app.paused {
            // Listening again starts the probe again.
            self.listening = 0;
        } else {
            self.listening += 1;
            let every = (EVERY.as_secs_f64() * FPS).round() as u32;
            let (taken, rest) = (self.listening / every, self.listening % every);
            if rest == 0 {
                let n = WINDOW as u32 + taken - 1;
                messages.push(Message::Reading(reading(n)));
            }
        }
        for message in &messages {
            self.app.update(message.clone());
        }
        self.ticks.push(Tick {
            at: self.at,
            messages,
        });
    }

    fn chapter(&mut self, name: &'static str) {
        self.chapters.push((name, self.ticks.len() as f64 / FPS));
    }

    fn hold(&mut self, ticks: u32) {
        for _ in 0..ticks {
            self.tick(Vec::new());
        }
    }

    fn emitted(&self, act: impl FnOnce(&mut Simulator<'_, Message>)) -> Vec<Message> {
        let mut ui = simulator_on(Backend::Software, SIZE, framed(&self.app));
        act(&mut ui);
        ui.into_messages().collect()
    }

    /// Move to `to`, with the button down if `dragging`.
    fn glide(&mut self, to: Point, ticks: u32, dragging: bool) {
        let from = self.at;
        for i in 1..=ticks {
            let next = from + (to - from) * ease(i as f32 / ticks as f32);
            let messages = if dragging {
                self.emitted(|ui| {
                    ui.point_at(self.at);
                    let _ = ui.simulate([Event::Mouse(Mouse::ButtonPressed(Button::Left))]);
                    ui.point_at(next);
                    let moved = Mouse::CursorMoved { position: next };
                    let _ = ui.simulate([Event::Mouse(moved)]);
                })
            } else {
                Vec::new()
            };
            self.at = next;
            self.tick(messages);
        }
    }

    /// The middle of the text `label`.
    fn find(&self, label: &str) -> Point {
        let mut ui = simulator_on(Backend::Software, SIZE, framed(&self.app));
        ui.find(label).expect("it is on screen").bounds().center()
    }

    fn click(&mut self) {
        let messages = self.emitted(|ui| click_at(ui, self.at));
        assert!(!messages.is_empty(), "nothing was clicked");
        self.tick(messages);
    }
}

/// Where the slider's handle is, at `ms`.
fn handle(y: f32, ms: f32) -> Point {
    let (left, right) = (PADDING + 180.0, SIZE.width - PADDING - 58.0);
    Point::new(left + 9.0 + (right - left - 18.0) * ms / 100.0, y)
}

fn script() -> Script {
    let mut s = Script {
        app: App::default(),
        at: Point::new(640.0, 482.0),
        ticks: Vec::new(),
        listening: 0,
        chapters: Vec::new(),
    };
    let slider = s.find("Limit").y;

    s.chapter("Readings");
    s.hold(120);

    s.chapter("Limit");
    s.glide(handle(slider, 60.0), 20, false);
    s.hold(6);
    s.glide(handle(slider, 36.0), 40, true);
    s.hold(16);
    s.glide(handle(slider, 48.0), 26, true);
    s.hold(24);

    s.chapter("Pause button");
    s.glide(s.find("Pause"), 26, false);
    s.hold(6);
    s.click();
    s.hold(45);

    s.chapter("Hover");
    s.glide(Point::new(220.0, 230.0), 24, false);
    s.glide(Point::new(620.0, 210.0), 75, false);
    s.glide(Point::new(430.0, 220.0), 40, false);
    s.hold(30);

    s.chapter("Resume");
    s.glide(s.find("Resume"), 24, false);
    s.hold(6);
    s.click();
    s.hold(80);
    s
}

fn framed(app: &App) -> Element<'_, Message> {
    window("Latency", PADDING, Message::Pause, app.view())
}

/// Draw the session in each mode under `frames`, and write its parts and its
/// messages to `data`.
pub fn record(modes: &[Mode], frames: &Path, data: &Path) {
    let script = script();
    let messages: Vec<String> = script
        .ticks
        .iter()
        .enumerate()
        .flat_map(|(i, tick)| tick.messages.iter().map(move |m| (i, m)))
        .map(|(i, message)| format!("    [{:.3}, \"{message:?}\"]", i as f64 / FPS))
        .collect();
    let json = format!(
        "{{\n  \"parts\": {},\n  \"messages\": [\n{}\n  ]\n}}\n",
        recording::chapters(&script.chapters),
        messages.join(",\n")
    );
    std::fs::write(data, json).expect("the recording's data");

    std::thread::scope(|threads| {
        for mode in modes {
            let (script, folder) = (&script, frames.join(mode.stem));
            threads.spawn(move || {
                let _scope = theme::enter(mode.palette);
                let mut reel = Reel::new(&folder, *mode);
                // The same app again, taking the same messages.
                let mut app = App::default();
                let mut ticks = script.ticks.iter().peekable();
                while let Some(tick) = ticks.next() {
                    for message in &tick.messages {
                        app.update(message.clone());
                    }
                    let mut lasts = 1;
                    while ticks
                        .next_if(|next| next.messages.is_empty() && next.at == tick.at)
                        .is_some()
                    {
                        lasts += 1;
                    }
                    let view = recording::with_pointer(framed(&app), tick.at, Pointer::Arrow);
                    let mut ui = simulator_on(Backend::Gpu, SIZE, view);
                    // The app's own pointer too: buttons light up under it,
                    // and the chart reads out what it is over.
                    ui.point_at(tick.at);
                    let moved = Mouse::CursorMoved { position: tick.at };
                    let _ = ui.simulate([Event::Mouse(moved)]);
                    reel.add(&mut ui, lasts);
                }
                reel.finish();
            });
        }
    });
}
