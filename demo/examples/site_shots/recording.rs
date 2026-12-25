//! What the recordings share: the pointer drawn on top, and the reel of frames
//! that `scripts/site-shots.sh` has ffmpeg join.

use std::path::{Path, PathBuf};

use iced::widget::{canvas, stack};
use iced::{mouse, Color, Element, Length, Point, Rectangle, Theme, Vector};
use rime::testing::iced_test::Simulator;

use crate::{save, Mode};

pub const FPS: f64 = 30.0;

/// Where each part starts, in seconds, for the page's chapter buttons.
pub type Chapters = Vec<(&'static str, f64)>;

/// The chapters as JSON.
pub fn chapters(chapters: &Chapters) -> String {
    let parts: Vec<String> = chapters
        .iter()
        .map(|(name, at)| format!("  {{ \"name\": \"{name}\", \"at\": {at:.3} }}"))
        .collect();
    format!("[\n{}\n]", parts.join(",\n"))
}

pub fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// What the pointer looks like.
#[derive(Clone, Copy, PartialEq)]
pub enum Pointer {
    Arrow,
    Resize,
}

/// The pointer, drawn over everything: a headless render has none.
struct Cursor(Point, Pointer);

impl<M> canvas::Program<M> for Cursor {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let outline: &[(f32, f32)] = match self.1 {
            Pointer::Arrow => &[
                (0.0, 0.0),
                (0.0, 16.0),
                (3.8, 12.6),
                (6.4, 18.4),
                (9.0, 17.2),
                (6.5, 11.6),
                (11.4, 11.4),
            ],
            Pointer::Resize => &[
                (-10.0, 0.0),
                (-5.0, -5.0),
                (-5.0, -1.5),
                (5.0, -1.5),
                (5.0, -5.0),
                (10.0, 0.0),
                (5.0, 5.0),
                (5.0, 1.5),
                (-5.0, 1.5),
                (-5.0, 5.0),
            ],
        };
        let shape = canvas::Path::new(|path| {
            for (i, (x, y)) in outline.iter().enumerate() {
                let point = self.0 + Vector::new(*x, *y);
                if i == 0 {
                    path.move_to(point);
                } else {
                    path.line_to(point);
                }
            }
            path.close();
        });
        frame.stroke(
            &shape,
            canvas::Stroke::default()
                .with_color(Color::WHITE)
                .with_width(2.5),
        );
        frame.fill(&shape, Color::BLACK);
        vec![frame.into_geometry()]
    }
}

/// `view` with the pointer drawn over it.
pub fn with_pointer<'a, M: 'a>(
    view: Element<'a, M>,
    at: Point,
    pointer: Pointer,
) -> Element<'a, M> {
    let pointer = canvas(Cursor(at, pointer))
        .width(Length::Fill)
        .height(Length::Fill);
    stack![view, pointer].into()
}

/// Frames in a folder, and the list of how long each lasts.
pub struct Reel {
    folder: PathBuf,
    theme: Theme,
    list: String,
    last: String,
    count: usize,
}

impl Reel {
    /// An empty one; what was in `folder` goes.
    pub fn new(folder: &Path, mode: Mode) -> Self {
        let _ = std::fs::remove_dir_all(folder);
        std::fs::create_dir_all(folder).expect("the frames' folder");
        Self {
            folder: folder.to_path_buf(),
            theme: mode.palette.surface_theme(mode.name),
            list: String::new(),
            last: String::new(),
            count: 0,
        }
    }

    /// What `ui` shows, for `ticks` of the clock.
    pub fn add<M>(&mut self, ui: &mut Simulator<'_, M>, ticks: u32) {
        let name = format!("{:04}.png", self.count);
        save(ui, &self.folder.join(&name), &self.theme);
        let seconds = f64::from(ticks) / FPS;
        self.list += &format!("file '{name}'\nduration {seconds:.4}\n");
        self.last = name;
        self.count += 1;
    }

    /// Write the list.
    pub fn finish(mut self) {
        // ffmpeg drops the last duration unless the file is named again.
        self.list += &format!("file '{}'\n", self.last);
        std::fs::write(self.folder.join("frames.txt"), self.list).expect("the list of frames");
        println!("{}: {} frames", self.folder.display(), self.count);
    }
}
