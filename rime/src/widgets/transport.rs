//! Playback controls: play/pause, stepping, a seek bar, and a time readout.
//!
//! Reach for it whenever something plays over time — an animation, an audio
//! clip, a recorded session, a simulation. It is the "where am I, and make it
//! go" control.
//!
//! Stateless like the rest of the kit: it renders the position it is handed and
//! reports intent. Whether "playing" means a timer, a thread, or a subscription
//! is the caller's business, and so is what a step or a seek does.

use crate::typography::text;
use iced::mouse;
use iced::widget::canvas::{self, Frame, Geometry, Path};
use iced::widget::{
    button as iced_button, canvas as canvas_widget, column, container, row, slider, Space,
};
use iced::{Alignment, Border, Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};

use super::edge::{control_border, pressed_edge, Surface};
use crate::theme::{chrome, tokens};

const READOUT_SIZE: f32 = 11.0;
const SEEK_HEIGHT: f32 = 4.0;
/// The play/pause button's diameter, in logical pixels.
pub const PLAY_SIZE: f32 = 40.0;
/// The step buttons' diameter.
pub const STEP_SIZE: f32 = 32.0;

/// The ids of the round buttons, for tests (and assistive tools) to find
/// them by, since they show glyphs, not words. One transport to a window.
pub const PLAY_PAUSE: &str = "rime-transport-play-pause";
pub const STEP_BACK: &str = "rime-transport-step-back";
pub const STEP_FORWARD: &str = "rime-transport-step-forward";

/// The volume control's id.
pub const VOLUME: &str = "rime-transport-volume";
/// The volume slider's width, and its speaker's side.
const VOLUME_WIDTH: f32 = 96.0;
const VOLUME_ICON: f32 = 16.0;

/// What a round transport button shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Glyph {
    Play,
    Pause,
    Back,
    Forward,
    /// A speaker, for the volume.
    Speaker,
}

/// A glyph drawn as shapes, so it is sharp at any size and needs no font.
struct Drawn {
    glyph: Glyph,
    color: Color,
}

impl<M> canvas::Program<M> for Drawn {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let s = bounds.width.min(bounds.height);
        let (w, h) = (bounds.width, bounds.height);
        let triangle = |x0: f32, x1: f32, top: f32, bottom: f32, right: bool| {
            Path::new(|b| {
                if right {
                    b.move_to(Point::new(x0, top));
                    b.line_to(Point::new(x1, (top + bottom) / 2.0));
                    b.line_to(Point::new(x0, bottom));
                } else {
                    b.move_to(Point::new(x1, top));
                    b.line_to(Point::new(x0, (top + bottom) / 2.0));
                    b.line_to(Point::new(x1, bottom));
                }
                b.close();
            })
        };
        let bar = |x: f32, y: f32, width: f32, height: f32| {
            Path::rounded_rectangle(
                Point::new(x, y),
                Size::new(width, height),
                (width / 3.0).into(),
            )
        };
        let (top, bottom) = (h / 2.0 - s * 0.32, h / 2.0 + s * 0.32);
        match self.glyph {
            // Optically centred: a triangle's weight sits left of its box.
            Glyph::Play => frame.fill(
                &triangle(w / 2.0 - s * 0.24, w / 2.0 + s * 0.34, top, bottom, true),
                self.color,
            ),
            Glyph::Pause => {
                let (bw, gap) = (s * 0.2, s * 0.14);
                frame.fill(
                    &bar(w / 2.0 - gap / 2.0 - bw, top, bw, bottom - top),
                    self.color,
                );
                frame.fill(&bar(w / 2.0 + gap / 2.0, top, bw, bottom - top), self.color);
            }
            Glyph::Speaker => {
                // A box and its cone, then two arcs of sound.
                let (t, b) = (h / 2.0 - s * 0.32, h / 2.0 + s * 0.32);
                let body = Path::new(|p| {
                    p.move_to(Point::new(w / 2.0 - s * 0.42, h / 2.0 - s * 0.14));
                    p.line_to(Point::new(w / 2.0 - s * 0.24, h / 2.0 - s * 0.14));
                    p.line_to(Point::new(w / 2.0 - s * 0.02, t));
                    p.line_to(Point::new(w / 2.0 - s * 0.02, b));
                    p.line_to(Point::new(w / 2.0 - s * 0.24, h / 2.0 + s * 0.14));
                    p.line_to(Point::new(w / 2.0 - s * 0.42, h / 2.0 + s * 0.14));
                    p.close();
                });
                frame.fill(&body, self.color);
                for r in [s * 0.18, s * 0.34] {
                    let arc = Path::new(|p| {
                        p.arc(canvas::path::Arc {
                            center: Point::new(w / 2.0, h / 2.0),
                            radius: r,
                            start_angle: iced::Radians(-0.9),
                            end_angle: iced::Radians(0.9),
                        });
                    });
                    frame.stroke(
                        &arc,
                        canvas::Stroke::default()
                            .with_color(self.color)
                            .with_width((s * 0.08).max(1.0)),
                    );
                }
            }
            Glyph::Back | Glyph::Forward => {
                let right = self.glyph == Glyph::Forward;
                let (t, b) = (h / 2.0 - s * 0.26, h / 2.0 + s * 0.26);
                let bw = s * 0.12;
                let (bar_x, x0, x1) = if right {
                    (w / 2.0 + s * 0.2, w / 2.0 - s * 0.28, w / 2.0 + s * 0.2)
                } else {
                    (
                        w / 2.0 - s * 0.2 - bw,
                        w / 2.0 - s * 0.2,
                        w / 2.0 + s * 0.28,
                    )
                };
                frame.fill(&triangle(x0, x1, t, b, right), self.color);
                frame.fill(&bar(bar_x, t, bw, b - t), self.color);
            }
        }
        vec![frame.into_geometry()]
    }
}

/// A round button of `size` showing `glyph`: filled with the accent when
/// `primary`, else the palette's quiet fill.
fn round<'a, M: Clone + 'a>(
    id: &'static str,
    glyph: Glyph,
    size: f32,
    primary: bool,
    on_press: M,
) -> Element<'a, M> {
    let (p, c) = (tokens(), chrome());
    // Under a bevel every button is the same gray, the main one ringed.
    let bevelled = matches!(c.edges, crate::theme::Edges::Bevel(_));
    let ink = if primary && !bevelled {
        crate::theme::on_fill(p.accent)
    } else {
        p.ink
    };
    let icon = canvas_widget(Drawn { glyph, color: ink })
        .width(Length::Fixed(size * 0.5))
        .height(Length::Fixed(size * 0.5));
    let button = iced_button(container(icon).center(Length::Fill))
        .on_press(on_press)
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .padding(0)
        .style(move |_theme, status| {
            let hovered = matches!(
                status,
                iced_button::Status::Hovered | iced_button::Status::Pressed
            );
            let background = match (primary, hovered) {
                _ if bevelled => c.face(p.surface),
                (true, false) => p.accent,
                (true, true) => crate::theme::mix(p.accent, p.ink, 0.15),
                (false, false) => p.fill(1.4),
                (false, true) => p.fill(2.0),
            };
            iced_button::Style {
                background: Some(background.into()),
                text_color: ink,
                border: Border {
                    radius: c.round(size / 2.0).into(),
                    ..control_border(c, p, 0.0)
                },
                ..iced_button::Style::default()
            }
        });
    let edge = if primary {
        Surface::Default
    } else {
        Surface::Raised
    };
    let button = pressed_edge(button, edge, true);
    container(button).id(iced::widget::Id::new(id)).into()
}

/// The time details shown beside the controls.
///
/// Pre-formatted strings rather than numbers: only the caller knows whether a
/// position is a frame index, a timecode, or a byte offset, and inventing a
/// format here would be wrong for most of them.
#[derive(Debug, Clone, Copy, Default)]
pub struct Readout<'a> {
    /// Where you are, e.g. `"3 / 12"`.
    pub position: &'a str,
    /// Time into the timeline, e.g. `"160 ms"`.
    pub elapsed: &'a str,
    /// Total length, e.g. `"480 ms"`.
    pub total: &'a str,
    /// An optional rate or extra detail, e.g. `"~12.5 fps"`.
    pub detail: Option<&'a str>,
}

impl<'a> Readout<'a> {
    pub fn new(position: &'a str, elapsed: &'a str, total: &'a str) -> Self {
        Self {
            position,
            elapsed,
            total,
            detail: None,
        }
    }

    pub fn detail(mut self, detail: &'a str) -> Self {
        self.detail = Some(detail);
        self
    }
}

/// What a level control says when moved.
pub type OnLevel<M> = Box<dyn Fn(f32) -> M>;

/// What the transport can ask for.
pub struct Controls<M> {
    pub play_pause: M,
    pub step_back: M,
    pub step_forward: M,
    /// Called with a position in `0.0..=1.0`. `None` disables the seek bar,
    /// which is right when the timeline has nothing to seek through.
    pub seek: Option<Box<dyn Fn(f32) -> M>>,
    /// A volume, `0.0..=1.0`, and what to say when it is moved. `None`
    /// shows no volume control (there is none to set).
    pub volume: Option<(f32, OnLevel<M>)>,
}

impl<M> Controls<M> {
    pub fn new(play_pause: M, step_back: M, step_forward: M) -> Self {
        Self {
            play_pause,
            step_back,
            step_forward,
            seek: None,
            volume: None,
        }
    }

    /// Show a volume control at `level` (`0.0..=1.0`), saying `on_change`
    /// with the level asked for.
    pub fn volume(mut self, level: f32, on_change: impl Fn(f32) -> M + 'static) -> Self {
        self.volume = Some((level, Box::new(on_change)));
        self
    }

    pub fn seekable(mut self, seek: impl Fn(f32) -> M + 'static) -> Self {
        self.seek = Some(Box::new(seek));
        self
    }
}

/// The control bar on its own.
///
/// # Compared to raw iced
///
/// ```ignore
/// // raw iced: three styled buttons, a slider with its own style closure and a
/// // step small enough not to snap, and a row of monospaced readouts you align
/// // by hand.
///
/// // rime
/// transport(playing, progress, readout, controls)
/// ```
pub fn transport<'a, M: Clone + 'a>(
    playing: bool,
    progress: f32,
    readout: Readout<'a>,
    controls: Controls<M>,
) -> Element<'a, M> {
    let p = tokens();
    let Controls {
        play_pause,
        step_back,
        step_forward,
        seek,
        volume,
    } = controls;
    let buttons = buttons(playing, play_pause, step_back, step_forward);
    let seek = seek_line(progress, seek);
    let volume = volume.map(|(level, on_change)| volume_line(level, on_change));

    let mut details = row![
        text(readout.position.to_string())
            .size(READOUT_SIZE)
            .color(p.ink),
        text(format!("{} / {}", readout.elapsed, readout.total))
            .size(READOUT_SIZE)
            .color(p.muted),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    if let Some(detail) = readout.detail {
        details = details.push(text(detail.to_string()).size(READOUT_SIZE).color(p.muted));
    }

    let mut bar = row![buttons, seek].spacing(12).align_y(Alignment::Center);
    if let Some(volume) = volume {
        bar = bar.push(volume);
    }
    column![bar, details].spacing(6).into()
}

/// The round buttons alone: back, play or pause (showing the *action*: a
/// paused player offers play), forward. For a layout that places the
/// transport's parts apart; [`transport`] is all of them together.
pub fn buttons<'a, M: Clone + 'a>(
    playing: bool,
    play_pause: M,
    step_back: M,
    step_forward: M,
) -> Element<'a, M> {
    row![
        round(STEP_BACK, Glyph::Back, STEP_SIZE, false, step_back),
        round(
            PLAY_PAUSE,
            if playing { Glyph::Pause } else { Glyph::Play },
            PLAY_SIZE,
            true,
            play_pause
        ),
        round(STEP_FORWARD, Glyph::Forward, STEP_SIZE, false, step_forward),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

/// The seek bar alone, between the time gone and the whole length: a slider
/// when `on_seek` is given, a still line otherwise.
pub fn seek_bar<'a, M: Clone + 'a>(
    progress: f32,
    elapsed: &str,
    total: &str,
    on_seek: Option<impl Fn(f32) -> M + 'static>,
) -> Element<'a, M> {
    let p = tokens();
    let time = |t: &str| text(t.to_string()).size(READOUT_SIZE).color(p.muted);
    let on_seek = on_seek.map(|f| Box::new(f) as OnLevel<M>);
    row![time(elapsed), seek_line(progress, on_seek), time(total)]
        .spacing(10)
        .align_y(Alignment::Center)
        .into()
}

/// The volume alone: a speaker and a short slider.
pub fn volume_control<'a, M: Clone + 'a>(
    level: f32,
    on_change: impl Fn(f32) -> M + 'static,
) -> Element<'a, M> {
    volume_line(level, Box::new(on_change))
}

/// How tall a slider here is. In the house look, as tall as its line, which its round
/// knob stands out of; a retro thumb is as tall as its slider.
fn slider_height() -> f32 {
    if chrome().is_soft() {
        SEEK_HEIGHT
    } else {
        16.0
    }
}

fn volume_line<'a, M: Clone + 'a>(level: f32, on_change: OnLevel<M>) -> Element<'a, M> {
    let p = tokens();
    let speaker = canvas_widget(Drawn {
        glyph: Glyph::Speaker,
        color: p.muted,
    })
    .width(Length::Fixed(VOLUME_ICON))
    .height(Length::Fixed(VOLUME_ICON));
    container(
        row![
            speaker,
            super::slider::dressed(
                slider(0.0..=1.0, level.clamp(0.0, 1.0), on_change)
                    .step(0.01_f32)
                    .height(slider_height())
                    .width(Length::Fixed(VOLUME_WIDTH)),
                level,
            ),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .id(iced::widget::Id::new(VOLUME))
    .into()
}

/// The bar itself: a slider, or a still line when it cannot seek.
fn seek_line<'a, M: Clone + 'a>(progress: f32, on_seek: Option<OnLevel<M>>) -> Element<'a, M> {
    let (p, c) = (tokens(), chrome());
    match on_seek {
        Some(on_seek) => super::slider::dressed(
            slider(0.0..=1.0, progress.clamp(0.0, 1.0), on_seek)
                // iced's slider steps by 1.0 by default, which over a 0..=1 range
                // would snap to just the endpoints.
                .step(0.001_f32)
                .height(slider_height()),
            progress,
        ),
        None => container(Space::new().height(SEEK_HEIGHT))
            .width(Length::Fill)
            .style(move |_theme| container::Style {
                background: Some(p.hairline.into()),
                border: Border {
                    radius: c.round(SEEK_HEIGHT / 2.0).into(),
                    ..Border::default()
                },
                ..container::Style::default()
            })
            .into(),
    }
}

/// `content` above a transport bar — the whole player.
///
/// The content slot is deliberately open: an image, a canvas, a waveform, or a
/// terminal recording all work, because the kit has no opinion about what is
/// being played.
pub fn player<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    playing: bool,
    progress: f32,
    readout: Readout<'a>,
    controls: Controls<M>,
) -> Element<'a, M> {
    let (p, c) = (tokens(), chrome());
    column![
        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_theme| container::Style {
                border: c.outline(Border {
                    color: p.hairline,
                    width: 1.0,
                    radius: 8.0.into(),
                }),
                ..container::Style::default()
            }),
        transport(playing, progress, readout, controls),
    ]
    .spacing(8)
    .into()
}

#[cfg(test)]
#[path = "transport_tests.rs"]
mod tests;
