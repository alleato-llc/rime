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
