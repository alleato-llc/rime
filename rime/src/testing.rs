//! Testing a rime GUI without a window: rendering it headless, comparing the
//! render with golden images, and driving it the way a person does. Behind
//! the `testing` feature; a host turns it on in its `[dev-dependencies]`.
//!
//! Everything here renders through `iced_test`'s simulator, with no window:
//! nothing needs a display or a screen-recording permission. By default on
//! iced's software renderer (tiny-skia), whose pixels do not depend on a
//! graphics driver; the cost is that `canvas` content is not painted
//! faithfully, and a custom `shader` not at all. [`render_on`] with
//! [`Backend::Gpu`] renders on the GPU instead (still headless), for those:
//! its pixels can differ slightly by driver, so compare them with
//! [`check_golden_within`] and a [`Tolerance`].
//!
//! - [`render`] draws a view to an [`Image`]; [`write_png`] saves it, which is
//!   all a review capture needs.
//! - [`check_golden`] compares an image with a committed PNG and, on a
//!   mismatch, writes `<name>.actual.png` beside it and says where it differs.
//!   [`check_golden_within`] does the same within a [`Tolerance`], and also
//!   writes `<name>.diff.png` showing which pixels went past it.
//! - [`Harness`] is implemented by a test's session (the app plus whatever runs
//!   its effects) and gives it [`click`](Harness::click),
//!   [`type_in`](Harness::type_in), [`type_under`](Harness::type_under),
//!   [`pick_under`](Harness::pick_under) and the rest, each acting on a freshly
//!   built view and feeding what it emits back through [`Harness::send`].

use std::path::Path;

/// `iced_test` itself, for selectors the helpers here do not cover
/// (`iced_test::selector::Candidate`), without a second dependency on it.
pub use iced_test;

use iced::{Element, Point, Rectangle, Size, Theme};
use iced_test::selector::Candidate;
use iced_test::Simulator;

/// The settings every simulator here uses: iced's defaults plus rime's icon
/// font (and the retro ones, with their feature), without which every icon is a missing-glyph box.
pub fn settings() -> iced::Settings {
    iced::Settings {
        fonts: fonts(),
        ..iced::Settings::default()
    }
}

fn fonts() -> Vec<std::borrow::Cow<'static, [u8]>> {
    let mut fonts = vec![crate::icons::FONT_BYTES.into()];
    #[cfg(feature = "retro-fonts")]
    fonts.extend(
        crate::typography::retro::FONT_BYTES
            .iter()
            .map(|f| (*f).into()),
    );
    fonts
}

/// Which renderer draws a headless view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Backend {
    /// iced's software renderer (tiny-skia): the same pixels everywhere.
    #[default]
    Software,
    /// iced's wgpu renderer, offscreen: what draws `shader` widgets.
    Gpu,
}

impl Backend {
    /// The name iced_test knows it by, which is also the suffix of the
    /// snapshot files it writes.
    fn name(self) -> &'static str {
        match self {
            Backend::Software => "tiny-skia",
            Backend::Gpu => "wgpu",
        }
    }
}

/// Whether this machine has a GPU the [`Backend::Gpu`] renderer can use. A
/// test that needs one skips without it (saying so), rather than fail on a
/// machine without a graphics adapter.
pub fn gpu_available() -> bool {
    use iced::wgpu;
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::from_env().unwrap_or(wgpu::Backends::PRIMARY),
        ..wgpu::InstanceDescriptor::default()
    });
    iced_test::futures::futures::executor::block_on(
        instance.request_adapter(&wgpu::RequestAdapterOptions::default()),
    )
    .is_ok()
}

/// A simulator of `view` at `size`, on the software renderer.
pub fn simulator<'a, M>(size: Size, view: impl Into<Element<'a, M>>) -> Simulator<'a, M> {
    simulator_on(Backend::Software, size, view)
}

/// A simulator of `view` at `size`, on `backend`.
pub fn simulator_on<'a, M>(
    backend: Backend,
    size: Size,
    view: impl Into<Element<'a, M>>,
) -> Simulator<'a, M> {
    // Chosen through the environment by iced_test, and read when a simulator
    // is made: set it every time, so no test depends on another having run.
    std::env::set_var("ICED_TEST_BACKEND", backend.name());
    Simulator::with_size(settings(), size, view)
}

/// Straight RGBA pixels and their size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub pixels: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

/// `view` drawn at `size` logical pixels in `theme`, in software.
pub fn render<'a, M>(view: impl Into<Element<'a, M>>, theme: &Theme, size: Size) -> Image {
    render_on(Backend::Software, view, theme, size)
}

/// `view` drawn at `size` logical pixels in `theme`, on `backend`. The image
/// is at the display scale iced_test renders at (two device pixels to a
/// logical one), so its size is a multiple of `size`.
pub fn render_on<'a, M>(
    backend: Backend,
    view: impl Into<Element<'a, M>>,
    theme: &Theme,
    size: Size,
) -> Image {
    let mut ui = simulator_on(backend, size, view);
    image_of(&mut ui, backend, theme)
}

/// What `ui`, made for `backend`, looks like now, after whatever it was sent.
pub(crate) fn image_of<M>(ui: &mut Simulator<'_, M>, backend: Backend, theme: &Theme) -> Image {
    let snapshot = ui.snapshot(theme).expect("the view renders");
    // A snapshot only offers "compare with a file, writing it if absent":
    // have it write a scratch PNG and read the pixels back from that.
    static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let scratch = std::env::temp_dir().join(format!(
        "rime-render-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let written = scratch.with_file_name(format!(
        "{}-{}.png",
        scratch.file_name().expect("a file name").to_string_lossy(),
        backend.name()
    ));
    let _ = std::fs::remove_file(&written);
    snapshot
        .matches_image(&scratch)
        .expect("the snapshot is written");
    assert!(
        written.exists(),
        "expected the {} renderer to have written {}",
        backend.name(),
        written.display()
    );
    let image = read_png(&written);
    let _ = std::fs::remove_file(&written);
    image
}

/// An 8-bit RGBA PNG's pixels. Panics on anything else: in a test, a golden
/// that is not one is the failure.
pub fn read_png(path: &Path) -> Image {
    let file = std::fs::File::open(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut reader = png::Decoder::new(std::io::BufReader::new(file))
        .read_info()
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut pixels = vec![0; reader.output_buffer_size()];
    let info = reader
        .next_frame(&mut pixels)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    assert_eq!(
        (info.color_type, info.bit_depth),
        (png::ColorType::Rgba, png::BitDepth::Eight),
        "{} is not 8-bit RGBA",
        path.display()
    );
    pixels.truncate(info.buffer_size());
    Image {
        pixels,
        width: info.width,
        height: info.height,
    }
}

/// Write `image` as a PNG, making its directory if needed. Compressed hard:
/// goldens are committed.
pub fn write_png(path: &Path, image: &Image) {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).unwrap_or_else(|e| panic!("{}: {e}", parent.display()));
    }
    let file = std::fs::File::create(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), image.width, image.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Best);
    encoder
        .write_header()
        .expect("PNG header")
        .write_image_data(&image.pixels)
        .expect("PNG pixels");
}

/// How two same-sized images differ: the number of differing pixels and the
/// box `[left, top, right, bottom]` holding them all, or `None` if identical.
pub fn difference(a: &[u8], b: &[u8], width: u32) -> Option<(usize, [u32; 4])> {
    let mut count = 0;
    let (mut left, mut top, mut right, mut bottom) = (u32::MAX, u32::MAX, 0, 0);
    for (i, (p, q)) in a.chunks_exact(4).zip(b.chunks_exact(4)).enumerate() {
        if p != q {
            count += 1;
            let (x, y) = (i as u32 % width, i as u32 / width);
            left = left.min(x);
            top = top.min(y);
            right = right.max(x);
            bottom = bottom.max(y);
        }
    }
    (count > 0).then_some((count, [left, top, right, bottom]))
}

/// Compare `actual` with the golden PNG at `golden`.
///
/// With `update` (the host reads it from its own environment variable, such
/// as `MYAPP_UPDATE_GOLDENS`), or when the golden does not exist yet, the
/// golden is written and the check passes: look at it before committing it.
/// Otherwise a mismatch writes `<golden>.actual.png` beside it (ignore
/// `*.actual.png` in git) and returns what differs; a match removes any stale
/// `.actual.png`.
pub fn check_golden(golden: &Path, actual: &Image, update: bool) -> Result<(), String> {
    let mismatch = golden.with_extension("actual.png");
    let _ = std::fs::remove_file(&mismatch);
    if update || !golden.exists() {
        write_png(golden, actual);
        return Ok(());
    }
    let expected = read_png(golden);
    let problem = if (expected.width, expected.height) != (actual.width, actual.height) {
        Some(format!(
            "is {}x{}, the golden is {}x{}",
            actual.width, actual.height, expected.width, expected.height
        ))
    } else {
        difference(&actual.pixels, &expected.pixels, actual.width).map(
            |(count, [left, top, right, bottom])| {
                let share =
                    count as f64 * 100.0 / f64::from(actual.width) / f64::from(actual.height);
                format!(
                    "{count} pixels differ ({share:.3}%), within x {left}..={right}, y {top}..={bottom}"
                )
            },
        )
    };
    match problem {
        None => Ok(()),
        Some(problem) => {
            write_png(&mismatch, actual);
            Err(format!(
                "{problem}\n    golden: {}\n    actual: {}",
                golden.display(),
                mismatch.display()
            ))
        }
    }
}

/// How far a render may stray from its golden and still match: for GPU
/// renders, whose pixels can differ slightly between drivers (rounding,
/// antialiasing, dithering). A real regression (a wrong colour, a missing
/// part, a shifted edge) moves far more than a tolerance should allow.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tolerance {
    /// The largest difference in any one channel (of 255) that still counts
    /// as the same pixel.
    pub channel: u8,
    /// The share of pixels (0.0 to 1.0) allowed past `channel`: stray
    /// pixels along an edge.
    pub pixels: f64,
    /// Rectangles left out, `[left, top, right, bottom]` inclusive, in the
    /// image's pixels: a clock, a live readout.
    pub masks: Vec<[u32; 4]>,
}

/// How `actual` compares with `expected` under `tolerance`: the largest
/// channel difference anywhere outside the masks, and the pixels past the
/// tolerance (their count and the box holding them). Same-sized images.
pub fn compare_within(
    expected: &Image,
    actual: &Image,
    tolerance: &Tolerance,
) -> (u8, Option<(usize, [u32; 4])>) {
    let width = actual.width;
    let masked = |x: u32, y: u32| {
        tolerance
            .masks
            .iter()
            .any(|[l, t, r, b]| (*l..=*r).contains(&x) && (*t..=*b).contains(&y))
    };
    let mut largest = 0u8;
    let mut count = 0;
    let (mut left, mut top, mut right, mut bottom) = (u32::MAX, u32::MAX, 0, 0);
    for (i, (p, q)) in actual
        .pixels
        .chunks_exact(4)
        .zip(expected.pixels.chunks_exact(4))
        .enumerate()
    {
        let (x, y) = (i as u32 % width, i as u32 / width);
        if masked(x, y) {
            continue;
        }
        let worst = p
            .iter()
            .zip(q)
            .map(|(a, b)| a.abs_diff(*b))
            .max()
            .unwrap_or(0);
        largest = largest.max(worst);
        if worst > tolerance.channel {
            count += 1;
            left = left.min(x);
            top = top.min(y);
            right = right.max(x);
            bottom = bottom.max(y);
        }
    }
    (
        largest,
        (count > 0).then_some((count, [left, top, right, bottom])),
    )
}

/// [`check_golden`] within a [`Tolerance`]. A mismatch writes
/// `<golden>.actual.png` and `<golden>.diff.png` (the golden faded to grey,
/// with every pixel past the tolerance in red and the masks in blue) beside
/// the golden, and says the largest difference, how many pixels went past
/// it, and where.
pub fn check_golden_within(
    golden: &Path,
    actual: &Image,
    update: bool,
    tolerance: &Tolerance,
) -> Result<(), String> {
    let mismatch = golden.with_extension("actual.png");
    let diff = golden.with_extension("diff.png");
    let _ = std::fs::remove_file(&mismatch);
    let _ = std::fs::remove_file(&diff);
    if update || !golden.exists() {
        write_png(golden, actual);
        return Ok(());
    }
    let expected = read_png(golden);
    if (expected.width, expected.height) != (actual.width, actual.height) {
        write_png(&mismatch, actual);
        return Err(format!(
            "is {}x{}, the golden is {}x{}\n    golden: {}\n    actual: {}",
            actual.width,
            actual.height,
            expected.width,
            expected.height,
            golden.display(),
            mismatch.display()
        ));
    }
    let (largest, past) = compare_within(&expected, actual, tolerance);
    let total = f64::from(actual.width) * f64::from(actual.height);
    let Some((count, [left, top, right, bottom])) = past else {
        return Ok(());
    };
    if count as f64 <= tolerance.pixels * total {
        return Ok(());
    }
    write_png(&mismatch, actual);
    write_png(&diff, &diff_image(&expected, actual, tolerance));
    Err(format!(
        "{count} pixels ({:.3}%, allowed {:.3}%) differ by more than {} (at most {largest}), within x {left}..={right}, y {top}..={bottom}\n    golden: {}\n    actual: {}\n    diff:   {}",
        count as f64 * 100.0 / total,
        tolerance.pixels * 100.0,
        tolerance.channel,
        golden.display(),
        mismatch.display(),
        diff.display()
    ))
}

/// The golden faded to grey, with pixels past the tolerance in red and the
/// masks tinted blue.
fn diff_image(expected: &Image, actual: &Image, tolerance: &Tolerance) -> Image {
    let width = actual.width;
    let mut pixels = Vec::with_capacity(actual.pixels.len());
    for (i, (p, q)) in actual
        .pixels
        .chunks_exact(4)
        .zip(expected.pixels.chunks_exact(4))
        .enumerate()
    {
        let (x, y) = (i as u32 % width, i as u32 / width);
        let masked = tolerance
            .masks
            .iter()
            .any(|[l, t, r, b]| (*l..=*r).contains(&x) && (*t..=*b).contains(&y));
        let worst = p
            .iter()
            .zip(q)
            .map(|(a, b)| a.abs_diff(*b))
            .max()
            .unwrap_or(0);
        let grey = ((u32::from(q[0]) + u32::from(q[1]) + u32::from(q[2])) / 3 / 3 + 170) as u8;
        pixels.extend_from_slice(&if masked {
            [grey / 2, grey / 2, 255, 255]
        } else if worst > tolerance.channel {
            [255, 0, 0, 255]
        } else {
            [grey, grey, grey, 255]
        });
    }
    Image {
        pixels,
        width,
        height: actual.height,
    }
}

/// The kinds of control a label can sit above, for the `_under` helpers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    /// A single-line text input.
    TextInput,
    /// A widget that keeps focus and its own state: a text editor, a
    /// [`secure_input`](crate::widgets::secure_input).
    Focusable,
    /// A dropdown ([`select`](crate::widgets::select) or iced's pick list):
    /// found as its cap's container, one row high (a container thinner
    /// than text, such as a form's dividing line, is not one).
    Select,
}

/// The bounds of the `control` under the text `label`: same left edge,
/// starting underneath it within a row's height. "Underneath" matters: the
/// column holding a label and its control starts *at* the label. A control
/// beside the label, on its right and centred on its line, as a
/// [`form_row`](crate::widgets::form_row) lays them out, is looked for
/// first: in a form, the next row's parts start under the label and are no
/// label's control. Panics if there is neither.
pub fn control_under<M>(ui: &mut Simulator<'_, M>, label: &str, control: Control) -> Rectangle {
    let label_bounds = ui
        .find(label)
        .unwrap_or_else(|e| panic!("no label {label:?}: {e:?}"))
        .bounds();
    let below = move |bounds: Rectangle| {
        (bounds.x - label_bounds.x).abs() < 2.0
            && bounds.y >= label_bounds.y + label_bounds.height
            && bounds.y <= label_bounds.y + label_bounds.height + 48.0
    };
    let middle = label_bounds.center_y();
    // Beside: on its right, centred on the label's line, as a form row
    // centres them; a control of another column is not.
    let beside = move |bounds: Rectangle| {
        bounds.x >= label_bounds.x + label_bounds.width && (bounds.center_y() - middle).abs() < 2.0
    };
    let find = |ui: &mut Simulator<'_, M>, side: bool| {
        let near = move |b: Rectangle| if side { beside(b) } else { below(b) };
        ui.find(
            move |candidate: Candidate<'_>| match (control, &candidate) {
                (Control::TextInput, Candidate::TextInput { bounds, .. }) if near(*bounds) => {
                    Some(*bounds)
                }
                (Control::Focusable, Candidate::Focusable { bounds, .. }) if near(*bounds) => {
                    Some(*bounds)
                }
                (Control::Select, Candidate::Container { bounds, .. })
                    if near(*bounds) && (12.0..60.0).contains(&bounds.height) =>
                {
                    Some(*bounds)
                }
                _ => None,
            },
        )
        .ok()
    };
    find(ui, true)
        .or_else(|| find(ui, false))
        .unwrap_or_else(|| panic!("no control under or beside {label:?}"))
}

/// Move the pointer to `point`, then click, as a real pointer does. A
/// dropdown's menu selects the option the pointer last moved over, so a bare
/// click there would pick nothing.
pub fn click_at<M>(ui: &mut Simulator<'_, M>, point: Point) {
    ui.point_at(point);
    let moved = iced::Event::Mouse(iced::mouse::Event::CursorMoved { position: point });
    let _ = ui.simulate(std::iter::once(moved).chain(iced_test::simulator::click()));
}

/// A test session: the app, and what applies a message to it (and runs the
/// effects that follows, as the host would). Implement the two required
/// methods; the rest drive the real widget tree.
///
/// Every helper builds a fresh view, acts on it once, and sends what it
/// emitted. That is the real event loop's rhythm, and it matters for text
/// inputs: an input reports each edit as the whole new value, computed from
/// the value it was built with, so typing a word into one stale view would
/// report only its last letter. The typing helpers therefore go one key per
/// rebuilt view.
pub trait Harness {
    /// The app's message.
    type Message;

    /// The app's view, as it stands.
    fn view(&self) -> Element<'_, Self::Message>;

    /// Apply one message, and everything it leads to.
    fn send(&mut self, message: Self::Message);

    /// The window size the helpers simulate: large enough that every control
    /// a test reaches is on screen (anything off it cannot be clicked).
    fn size(&self) -> Size {
        Size::new(1280.0, 1024.0)
    }

    /// A simulator of the current view.
    fn simulate(&self) -> Simulator<'_, Self::Message> {
        simulator(self.size(), self.view())
    }

    /// Whether the view shows `label` (a text, exactly).
    fn shows(&self, label: &str) -> bool {
        self.simulate().find(label).is_ok()
    }

    /// Run `act` on a fresh view and send what it emitted; returns how many
    /// messages that was.
    fn act(&mut self, act: impl FnOnce(&mut Simulator<'_, Self::Message>)) -> usize {
        let messages: Vec<Self::Message> = {
            let mut ui = self.simulate();
            act(&mut ui);
            ui.into_messages().collect()
        };
        let count = messages.len();
        for message in messages {
            self.send(message);
        }
        count
    }

    /// Click the widget showing `label` (or with that id). Panics if it is
    /// not there or emits nothing.
    fn click(&mut self, target: impl Into<Target>) {
        let target = target.into();
        let sent = self.act(|ui| target.click(ui));
        assert!(sent > 0, "{target:?} emitted nothing");
    }

    /// Click `label`, expecting nothing to happen: a disabled control.
    fn click_does_nothing(&mut self, target: impl Into<Target>) {
        let target = target.into();
        let sent = self.act(|ui| target.click(ui));
        assert_eq!(sent, 0, "{target:?} emitted {sent} messages");
    }

    /// Type `text` at the end of the text input with id `id`, one key per
    /// rebuilt view.
    fn type_in(&mut self, id: &'static str, text: &str) {
        for c in text.chars() {
            let sent = self.act(|ui| {
                ui.click(iced::advanced::widget::Id::new(id))
                    .unwrap_or_else(|e| panic!("no field {id:?}: {e:?}"));
                // A click lands the caret wherever it falls; End puts it after
                // what is already there.
                ui.tap_key(iced::keyboard::key::Named::End);
                ui.typewrite(&c.to_string());
            });
            assert!(sent > 0, "typing {c:?} into {id:?} did nothing");
        }
    }

    /// Type `text` at the end of the text input under the text `label`, one
    /// key per rebuilt view.
    fn type_under(&mut self, label: &str, text: &str) {
        for c in text.chars() {
            let sent = self.act(|ui| {
                let field = control_under(ui, label, Control::TextInput);
                click_at(ui, field.center());
                ui.tap_key(iced::keyboard::key::Named::End);
                ui.typewrite(&c.to_string());
            });
            assert!(sent > 0, "typing {c:?} into {label:?} did nothing");
        }
    }

    /// Type `text` into the editor or secure input under `label`. These keep
    /// their own state between keys, so one view takes it all.
    fn type_focusable_under(&mut self, label: &str, text: &str) {
        let sent = self.act(|ui| {
            let field = control_under(ui, label, Control::Focusable);
            click_at(ui, field.center());
            ui.typewrite(text);
        });
        assert!(sent > 0, "typing into {label:?} did nothing");
    }

    /// Open the dropdown under `label` and click its `index`-th option. The
    /// menu opens under the field, each option one field-height tall.
    fn pick_under(&mut self, label: &str, index: usize) {
        let height = self.size().height;
        let sent = self.act(|ui| {
            let field = control_under(ui, label, Control::Select);
            assert!(
                opens_below(field, height),
                "the dropdown under {label:?} opens above it (more room there): use pick_among_under, which knows how many options it has"
            );
            click_at(ui, field.center());
            let option = Point::new(
                field.x + 30.0,
                field.y + field.height * (index as f32 + 1.5),
            );
            click_at(ui, option);
        });
        assert!(sent > 0, "picking option {index} of {label:?} did nothing");
    }

    /// [`pick_under`](Harness::pick_under) for a dropdown of `count`
    /// options, wherever it opens: iced opens a menu below its field or,
    /// when there is more room above (a field low in the window), above
    /// it.
    fn pick_among_under(&mut self, label: &str, index: usize, count: usize) {
        assert!(index < count, "option {index} of {count}");
        let height = self.size().height;
        let sent = self.act(|ui| {
            let field = control_under(ui, label, Control::Select);
            click_at(ui, field.center());
            let y = if opens_below(field, height) {
                field.y + field.height * (index as f32 + 1.5)
            } else {
                // The menu ends at the field's top.
                field.y - field.height * ((count - index) as f32 - 0.5)
            };
            click_at(ui, Point::new(field.x + 30.0, y));
        });
        assert!(sent > 0, "picking option {index} of {label:?} did nothing");
    }
}

/// Whether iced opens a dropdown's menu below `field` in a window
/// `height` tall: when there is more room below than above.
fn opens_below(field: Rectangle, height: f32) -> bool {
    height - (field.y + field.height) > field.y
}

/// What [`Harness::click`] clicks: a text, or a widget id.
#[derive(Debug, Clone)]
pub enum Target {
    /// The widget showing this text, exactly.
    Text(String),
    /// The widget with this id.
    Id(iced::advanced::widget::Id),
}

impl Target {
    fn click<M>(&self, ui: &mut Simulator<'_, M>) {
        match self {
            Target::Text(label) => {
                ui.click(label.as_str())
                    .unwrap_or_else(|e| panic!("could not click {label:?}: {e:?}"));
            }
            Target::Id(id) => {
                ui.click(id.clone())
                    .unwrap_or_else(|e| panic!("could not click {id:?}: {e:?}"));
            }
        }
    }
}

impl From<&str> for Target {
    fn from(label: &str) -> Self {
        Target::Text(label.to_string())
    }
}

impl From<String> for Target {
    fn from(label: String) -> Self {
        Target::Text(label)
    }
}

impl From<iced::advanced::widget::Id> for Target {
    fn from(id: iced::advanced::widget::Id) -> Self {
        Target::Id(id)
    }
}

#[cfg(test)]
#[path = "testing_tests.rs"]
mod tests;
