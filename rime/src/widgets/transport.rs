//! Playback controls: play/pause, stepping, a seek bar, and a time readout.
//!
//! Reach for it whenever something plays over time — an animation, an audio
//! clip, a recorded session, a simulation. It is the "where am I, and make it
//! go" control.
//!
//! Stateless like the rest of the kit: it renders the position it is handed and
//! reports intent. Whether "playing" means a timer, a thread, or a subscription
//! is the caller's business, and so is what a step or a seek does.

use iced::widget::{column, container, row, slider, text, Space};
use iced::{Alignment, Border, Element, Length};

use crate::theme::tokens;
use crate::widgets::button;

const READOUT_SIZE: f32 = 11.0;
const SEEK_HEIGHT: f32 = 4.0;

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

/// What the transport can ask for.
pub struct Controls<M> {
    pub play_pause: M,
    pub step_back: M,
    pub step_forward: M,
    /// Called with a position in `0.0..=1.0`. `None` disables the seek bar,
    /// which is right when the timeline has nothing to seek through.
    pub seek: Option<Box<dyn Fn(f32) -> M>>,
}

impl<M> Controls<M> {
    pub fn new(play_pause: M, step_back: M, step_forward: M) -> Self {
        Self {
            play_pause,
            step_back,
            step_forward,
            seek: None,
        }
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

    let buttons = row![
        button::secondary("|<", controls.step_back),
        // The label is the *action*, not the state: a paused player offers Play.
        button::primary(if playing { "Pause" } else { "Play" }, controls.play_pause),
        button::secondary(">|", controls.step_forward),
    ]
    .spacing(4)
    .align_y(Alignment::Center);

    let seek: Element<'a, M> = match controls.seek {
        Some(on_seek) => slider(0.0..=1.0, progress.clamp(0.0, 1.0), on_seek)
            // iced's slider steps by 1.0 by default, which over a 0..=1 range
            // would snap to just the endpoints.
            .step(0.001_f32)
            .height(SEEK_HEIGHT)
            .into(),
        None => container(Space::new().height(SEEK_HEIGHT))
            .width(Length::Fill)
            .style(move |_theme| container::Style {
                background: Some(p.hairline.into()),
                border: Border {
                    radius: (SEEK_HEIGHT / 2.0).into(),
                    ..Border::default()
                },
                ..container::Style::default()
            })
            .into(),
    };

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

    column![
        row![buttons, seek].spacing(12).align_y(Alignment::Center),
        details,
    ]
    .spacing(6)
    .into()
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
    let p = tokens();
    column![
        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_theme| container::Style {
                border: Border {
                    color: p.hairline,
                    width: 1.0,
                    radius: 8.0.into(),
                },
                ..container::Style::default()
            }),
        transport(playing, progress, readout, controls),
    ]
    .spacing(8)
    .into()
}
