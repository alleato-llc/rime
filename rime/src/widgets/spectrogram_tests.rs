use super::*;

#[test]
fn the_history_keeps_the_newest_columns() {
    let mut h = History::new(2, 3);
    assert!(h.is_empty());
    for i in 0..5 {
        h.push(&[i as f32 / 10.0, 1.0]);
    }
    assert_eq!(h.len(), 3, "the oldest two are gone");
    let back = |b| h.level(b, 0).map(|l| (l * 10.0).round() as i32);
    assert_eq!(
        [back(0), back(1), back(2), back(3)],
        [Some(4), Some(3), Some(2), None]
    );
    assert_eq!(h.level(0, 1), Some(1.0));
    assert_eq!(h.level(0, 2), None, "no third row");
    h.clear();
    assert!(h.is_empty());
}

#[test]
fn a_column_of_another_height_is_fitted_and_levels_are_clamped() {
    let mut h = History::new(4, 2);
    h.push(&[0.0, 2.0]);
    let col: Vec<f32> = (0..4).map(|r| h.level(0, r).unwrap()).collect();
    assert_eq!(col, [0.0, 0.0, 1.0, 1.0]);
    h.push(&[f32::NAN, -1.0, 0.5, 1.0]);
    assert_eq!(h.level(0, 0), Some(0.0));
    assert_eq!(h.level(0, 1), Some(0.0));
    assert_eq!(h.level(0, 3), Some(1.0));
}

#[test]
fn a_gradient_runs_through_its_stops() {
    let g = Gradient::new(vec![[0, 0, 0], [200, 100, 0], [255, 255, 255]]);
    assert_eq!(g.color(0.0), [0, 0, 0]);
    assert_eq!(g.color(1.0), [255, 255, 255]);
    // The middle stop is at level 127.5 of 255: the nearest entries are a
    // step either side of it.
    let mid = g.color(127.0 / 255.0);
    assert!(
        mid[0].abs_diff(200) <= 1 && mid[1].abs_diff(100) <= 1,
        "{mid:?}"
    );
    assert_eq!(Gradient::magma().color(0.0), [0, 0, 4]);
    assert_eq!(Gradient::viridis().color(1.0), [0xfd, 0xe7, 0x25]);
    assert_eq!(Gradient::new(vec![]).color(0.7), [0, 0, 0]);
}
