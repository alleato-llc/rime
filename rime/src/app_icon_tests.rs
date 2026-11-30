use super::*;

const SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><rect x="0" y="0" width="5" height="10" fill="#ff0000"/></svg>"##;

#[test]
fn an_svg_draws_to_straight_rgba_at_any_size() {
    let pixels = rgba(SVG, 20).expect("draws");
    assert_eq!(pixels.len(), 20 * 20 * 4);
    // Left half red and opaque, right half clear.
    assert_eq!(&pixels[..4], &[255, 0, 0, 255]);
    assert_eq!(pixels[(19 * 4) + 3], 0);
    assert!(window_icon(SVG).is_some());
    assert!(handle(SVG, 24.0).is_some());
    let file = png(SVG, 16).expect("encodes");
    assert_eq!(&file[1..4], b"PNG");
}

#[test]
fn what_is_not_an_svg_draws_nothing() {
    assert_eq!(rgba(b"not svg", 16), None);
    assert!(window_icon(b"").is_none());
    assert_eq!(rgba(SVG, 0), None);
}
