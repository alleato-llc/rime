use super::*;

#[test]
fn the_comparison_reports_where_images_differ() {
    // 4x2 image; change the pixels at (1,0) and (3,1).
    let a = vec![0u8; 4 * 2 * 4];
    let mut b = a.clone();
    b[4] = 255;
    b[(4 + 3) * 4 + 2] = 9;
    assert_eq!(difference(&a, &a, 4), None);
    assert_eq!(difference(&a, &b, 4), Some((2, [1, 0, 3, 1])));
}

#[test]
fn a_golden_is_written_then_matched_then_a_change_is_caught() {
    let dir = std::env::temp_dir().join(format!("rime-golden-test-{}", std::process::id()));
    let golden = dir.join("g.png");
    let image = Image {
        pixels: vec![10, 20, 30, 255, 40, 50, 60, 255],
        width: 2,
        height: 1,
    };
    assert_eq!(
        check_golden(&golden, &image, false),
        Ok(()),
        "written when absent"
    );
    assert_eq!(read_png(&golden), image);
    assert_eq!(check_golden(&golden, &image, false), Ok(()));

    let mut changed = image.clone();
    changed.pixels[4] = 41;
    let err = check_golden(&golden, &changed, false).unwrap_err();
    assert!(err.starts_with("1 pixels differ"), "{err}");
    assert_eq!(read_png(&golden.with_extension("actual.png")), changed);

    assert_eq!(check_golden(&golden, &changed, true), Ok(()), "accepted");
    assert!(!golden.with_extension("actual.png").exists());
    assert_eq!(read_png(&golden), changed);
    let _ = std::fs::remove_dir_all(dir);
}

fn image(pixels: &[[u8; 4]], width: u32) -> Image {
    Image {
        pixels: pixels.concat(),
        width,
        height: pixels.len() as u32 / width,
    }
}

#[test]
fn a_tolerance_lets_small_differences_and_masked_pixels_through() {
    let base = image(&[[100, 100, 100, 255]; 8], 4);
    let mut near = base.clone();
    near.pixels[0] = 103; // (0,0) by 3
    near.pixels[4 * 5 + 1] = 160; // (1,1) by 60
    let exact = Tolerance::default();
    let (largest, past) = compare_within(&base, &near, &exact);
    assert_eq!((largest, past), (60, Some((2, [0, 0, 1, 1]))));
    let loose = Tolerance {
        channel: 4,
        ..Tolerance::default()
    };
    assert_eq!(
        compare_within(&base, &near, &loose).1,
        Some((1, [1, 1, 1, 1]))
    );
    let masked = Tolerance {
        channel: 4,
        masks: vec![[1, 1, 1, 1]],
        ..Tolerance::default()
    };
    assert_eq!(compare_within(&base, &near, &masked), (3, None));
}

#[test]
fn a_tolerant_golden_reports_what_went_past_it_and_draws_where() {
    let dir = std::env::temp_dir().join(format!("rime-tolerant-test-{}", std::process::id()));
    let golden = dir.join("t.png");
    let base = image(&[[100, 100, 100, 255]; 100], 10);
    let tolerance = Tolerance {
        channel: 8,
        pixels: 0.02,
        masks: Vec::new(),
    };
    assert_eq!(
        check_golden_within(&golden, &base, false, &tolerance),
        Ok(())
    );
    // Two pixels past the channel tolerance: within the 2% allowed.
    let mut two = base.clone();
    two.pixels[0] = 200;
    two.pixels[4 * 99] = 0;
    assert_eq!(
        check_golden_within(&golden, &two, false, &tolerance),
        Ok(())
    );
    // A third is too many.
    let mut three = two.clone();
    three.pixels[4 * 50 + 2] = 90 - 50;
    let err = check_golden_within(&golden, &three, false, &tolerance).unwrap_err();
    assert!(
        err.starts_with("3 pixels (3.000%, allowed 2.000%) differ by more than 8 (at most 100), within x 0..=9, y 0..=9"),
        "{err}"
    );
    let diff = read_png(&golden.with_extension("diff.png"));
    let at = |i: usize| diff.pixels[i * 4..i * 4 + 4].to_vec();
    assert_eq!(at(50), [255, 0, 0, 255], "a pixel past it is red");
    assert_ne!(at(1), [255, 0, 0, 255], "one within it is not");
    assert_eq!(read_png(&golden.with_extension("actual.png")), three);
    // A match clears both.
    assert_eq!(
        check_golden_within(&golden, &base, false, &tolerance),
        Ok(())
    );
    assert!(!golden.with_extension("diff.png").exists());
    let _ = std::fs::remove_dir_all(dir);
}

/// Two dropdowns in a short window: one near the top (its menu opens
/// below) and one near the bottom (its menu opens above).
struct Picks {
    top: Option<&'static str>,
    bottom: Option<&'static str>,
}

#[derive(Debug, Clone)]
enum Pick {
    Top(&'static str),
    Bottom(&'static str),
}

const OPTIONS: [&str; 3] = ["One", "Two", "Three"];

impl Harness for Picks {
    type Message = Pick;

    fn view(&self) -> Element<'_, Pick> {
        use crate::widgets::{labeled, select};
        use iced::widget::{column, Space};
        column![
            labeled("Top", select(&OPTIONS[..], self.top, Pick::Top)),
            Space::new().height(iced::Length::Fill),
            labeled("Bottom", select(&OPTIONS[..], self.bottom, Pick::Bottom)),
        ]
        .padding(10)
        .into()
    }

    fn send(&mut self, message: Pick) {
        match message {
            Pick::Top(o) => self.top = Some(o),
            Pick::Bottom(o) => self.bottom = Some(o),
        }
    }

    fn size(&self) -> Size {
        Size::new(300.0, 400.0)
    }
}

#[test]
fn a_dropdown_is_picked_from_whichever_way_its_menu_opens() {
    let mut picks = Picks {
        top: None,
        bottom: None,
    };
    picks.pick_under("Top", 2);
    assert_eq!(picks.top, Some("Three"));
    picks.pick_among_under("Top", 0, 3);
    assert_eq!(picks.top, Some("One"));
    // Low in the window, its menu opens above it.
    for (index, want) in OPTIONS.iter().enumerate() {
        picks.pick_among_under("Bottom", index, 3);
        assert_eq!(picks.bottom, Some(*want));
    }
}

#[test]
#[should_panic(expected = "opens above it")]
fn pick_under_says_when_a_menu_opens_above() {
    let mut picks = Picks {
        top: None,
        bottom: None,
    };
    picks.pick_under("Bottom", 0);
}

/// Two dropdowns in a form, each beside its label, a line between them.
struct Form {
    first: Option<&'static str>,
    second: Option<&'static str>,
}

impl Harness for Form {
    type Message = Pick;

    fn view(&self) -> Element<'_, Pick> {
        use crate::widgets::{form_group, form_row, select};
        form_group(
            None,
            vec![
                form_row(
                    "First",
                    select(&OPTIONS[..], self.first, Pick::Top).width(iced::Length::Fill),
                ),
                form_row(
                    "Second",
                    select(&OPTIONS[..], self.second, Pick::Bottom).width(iced::Length::Fill),
                ),
            ],
        )
    }

    fn send(&mut self, message: Pick) {
        match message {
            Pick::Top(o) => self.first = Some(o),
            Pick::Bottom(o) => self.second = Some(o),
        }
    }

    fn size(&self) -> Size {
        Size::new(500.0, 400.0)
    }
}

#[test]
fn a_dropdown_beside_its_label_is_picked_too() {
    let mut form = Form {
        first: None,
        second: None,
    };
    form.pick_among_under("First", 1, 3);
    assert_eq!(form.first, Some("Two"));
    form.pick_among_under("Second", 2, 3);
    assert_eq!(form.second, Some("Three"));
}

/// A disabled dropdown beside its label, greyed.
struct Disabled;

impl Harness for Disabled {
    type Message = Pick;

    fn view(&self) -> Element<'_, Pick> {
        use crate::widgets::{form_group, form_row_disabled, select};
        form_group(
            None,
            vec![form_row_disabled(
                "First",
                select(&OPTIONS[..], Some("One"), Pick::Top)
                    .disabled(true)
                    .width(iced::Length::Fill),
            )],
        )
    }

    fn send(&mut self, _: Pick) {}

    fn size(&self) -> Size {
        Size::new(500.0, 400.0)
    }
}

#[test]
#[should_panic(expected = "did nothing")]
fn a_disabled_dropdown_opens_nothing() {
    Disabled.pick_among_under("First", 1, 3);
}
