//! A waveform: a signal's lowest and highest value in each slice of time,
//! drawn as a band about a centre line, oldest at the left.
//!
//! Reach for it to show the shape of a signal: an oscilloscope of audio,
//! a sensor's trace. The caller reduces its samples to slices (one per
//! pixel or so) of `(low, high)`, each from -1.0 to 1.0; the widget scales
//! them to its height.
//!
//! Drawn on a `canvas`, which iced's software renderer does not paint
//! faithfully: test it on the GPU (`rime::testing::render_on(Backend::Gpu,
//! ...)`).

use iced::mouse;
use iced::widget::canvas::{self, Frame, Geometry, Path};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};

struct Waveform {
    slices: Vec<(f32, f32)>,
    color: Color,
    centre: Color,
}

impl<M> canvas::Program<M> for Waveform {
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
        let (w, h) = (bounds.width, bounds.height);
        let middle = h / 2.0;
        frame.fill(
            &Path::rectangle(Point::new(0.0, middle - 0.5), Size::new(w, 1.0)),
            self.centre,
        );
        let n = self.slices.len();
        if n == 0 {
            return vec![frame.into_geometry()];
        }
        let step = w / n as f32;
        let y = |v: f32| middle - v * middle;
        for (i, &(low, high)) in self.slices.iter().enumerate() {
            let (top, bottom) = (y(high), y(low));
            // At least a pixel, so silence still draws its line.
            let height = (bottom - top).max(1.0);
            let slice = Path::rectangle(
                Point::new(i as f32 * step, top.min(middle - 0.5)),
                Size::new(step.max(1.0), height),
            );
            frame.fill(&slice, self.color);
        }
        vec![frame.into_geometry()]
    }
}

/// `slices` of `(low, high)` (each clamped to `-1..=1`; a swapped pair is
/// put right) across the space given, in `color`, over a faint centre
/// line of the same colour.
pub fn waveform<'a, M: 'a>(slices: &[(f32, f32)], color: Color) -> Element<'a, M> {
    let clamp = |v: f32| if v.is_nan() { 0.0 } else { v.clamp(-1.0, 1.0) };
    let slices = slices
        .iter()
        .map(|&(a, b)| {
            let (a, b) = (clamp(a), clamp(b));
            (a.min(b), a.max(b))
        })
        .collect();
    let centre = Color { a: 0.35, ..color };
    iced::widget::canvas(Waveform {
        slices,
        color,
        centre,
    })
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
