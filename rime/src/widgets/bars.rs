//! Bars: one value per band, as it is now, each bar coloured by its own
//! height through a [`Gradient`].
//!
//! Reach for it for a snapshot across bands: an audio spectrum analyser, a
//! histogram that updates live, per-core load right now. For the same
//! values over time, use a [`spectrogram`](crate::widgets::spectrogram).
//! The widget knows nothing about what the bands are: a level is 0.0 to
//! 1.0, the first band at the left.
//!
//! Drawn on a `canvas`, which iced's software renderer does not paint
//! faithfully: test it on the GPU (`rime::testing::render_on(Backend::Gpu,
//! ...)`).

use iced::mouse;
use iced::widget::canvas::{self, Frame, Geometry, Path};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};

use crate::widgets::spectrogram::Gradient;

/// The gap between bars, in logical pixels, when they are wide enough to
/// keep one.
pub const GAP: f32 = 1.0;

struct Bars {
    /// Each bar's level and colour.
    bars: Vec<(f32, Color)>,
}

impl<M> canvas::Program<M> for Bars {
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
        let n = self.bars.len();
        if n == 0 {
            return vec![frame.into_geometry()];
        }
        let step = bounds.width / n as f32;
        // A gap only where it leaves a bar at least twice as wide.
        let gap = if step >= 3.0 * GAP { GAP } else { 0.0 };
        for (i, (level, color)) in self.bars.iter().enumerate() {
            let height = level * bounds.height;
            if height <= 0.0 {
                continue;
            }
            let x = i as f32 * step;
            let bar = Path::rectangle(
                Point::new(x, bounds.height - height),
                Size::new(step - gap, height),
            );
            frame.fill(&bar, *color);
        }
        vec![frame.into_geometry()]
    }
}

/// `levels` (each clamped to `0..=1`, NaN as 0) as bars side by side,
/// filling the space they are given, each coloured by `gradient` at its
/// level.
pub fn bars<'a, M: 'a>(levels: &[f32], gradient: &Gradient) -> Element<'a, M> {
    let bars = levels
        .iter()
        .map(|&l| {
            let level = if l.is_nan() { 0.0 } else { l.clamp(0.0, 1.0) };
            let [r, g, b] = gradient.color(level);
            (level, Color::from_rgb8(r, g, b))
        })
        .collect();
    iced::widget::canvas(Bars { bars })
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
