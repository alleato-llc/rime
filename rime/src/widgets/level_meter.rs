//! Level meters: how loud each channel is now, as horizontal bars with a
//! mark at the peak, coloured through a [`Gradient`] along their length.
//!
//! Reach for it for a signal's level per channel: audio meters, a mixer's
//! strips. The widget knows nothing about decibels: a [`Level`] is 0.0 to
//! 1.0 of the bar, and the caller maps its own scale (a dB range, say) to
//! that. Labels and readouts are the caller's too, beside it.
//!
//! Drawn on a `canvas`, which iced's software renderer does not paint
//! faithfully: test it on the GPU (`rime::testing::render_on(Backend::Gpu,
//! ...)`).

use iced::mouse;
use iced::widget::canvas::{self, Frame, Geometry, Path};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};

use crate::theme::tokens;
use crate::widgets::spectrogram::Gradient;

/// The space between two channels' bars, in logical pixels.
pub const SPACING: f32 = 6.0;
/// The peak mark's width, in logical pixels.
pub const PEAK_WIDTH: f32 = 2.0;
/// How many steps the bar's colour takes along its length.
const STEPS: usize = 48;

/// One channel's level: how much of the bar is filled, and where its peak
/// is, each from 0.0 to 1.0.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Level {
    pub level: f32,
    pub peak: f32,
}

struct Meters {
    levels: Vec<Level>,
    /// The bar's colour at each step along it.
    colors: Vec<Color>,
    track: Color,
}

impl<M> canvas::Program<M> for Meters {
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
        let n = self.levels.len();
        if n == 0 {
            return vec![frame.into_geometry()];
        }
        let w = bounds.width;
        let height = ((bounds.height - SPACING * (n - 1) as f32) / n as f32).max(1.0);
        let step = w / STEPS as f32;
        for (c, level) in self.levels.iter().enumerate() {
            let top = c as f32 * (height + SPACING);
            frame.fill(
                &Path::rectangle(Point::new(0.0, top), Size::new(w, height)),
                self.track,
            );
            let filled = level.level * w;
            for (s, color) in self.colors.iter().enumerate() {
                let x = s as f32 * step;
                if x >= filled {
                    break;
                }
                let width = step.min(filled - x);
                frame.fill(
                    &Path::rectangle(Point::new(x, top), Size::new(width, height)),
                    *color,
                );
            }
            if level.peak > 0.0 {
                let x = (level.peak * w - PEAK_WIDTH).max(0.0);
                let at = ((level.peak * (STEPS - 1) as f32).round() as usize).min(STEPS - 1);
                frame.fill(
                    &Path::rectangle(Point::new(x, top), Size::new(PEAK_WIDTH, height)),
                    self.colors[at],
                );
            }
        }
        vec![frame.into_geometry()]
    }
}

/// A meter per channel, stacked, each filled to its [`Level::level`] and
/// marked at its [`Level::peak`] (both clamped to `0..=1`). Along the bar
/// the colour runs through `gradient`; the unfilled track is the palette's
/// faint fill.
pub fn level_meters<'a, M: 'a>(levels: &[Level], gradient: &Gradient) -> Element<'a, M> {
    let clamp = |v: f32| if v.is_nan() { 0.0 } else { v.clamp(0.0, 1.0) };
    let levels = levels
        .iter()
        .map(|l| Level {
            level: clamp(l.level),
            peak: clamp(l.peak),
        })
        .collect();
    let colors = (0..STEPS)
        .map(|s| {
            let [r, g, b] = gradient.color((s as f32 + 0.5) / STEPS as f32);
            Color::from_rgb8(r, g, b)
        })
        .collect();
    let track = tokens().fill(1.0);
    iced::widget::canvas(Meters {
        levels,
        colors,
        track,
    })
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
