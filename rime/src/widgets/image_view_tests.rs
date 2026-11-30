use super::*;

fn pixels() -> Vec<u8> {
    vec![255; 4 * 4 * 4]
}

/// The whole point of [`Texture`]: keeping one and reusing it keeps the
/// renderer's identity stable, so the image is uploaded once.
#[test]
fn clones_share_one_upload() {
    let px = pixels();
    let texture = Texture::new(Rgba::new(4, 4, &px).unwrap());
    assert_eq!(texture.handle.id(), texture.clone().handle.id());
}

/// The failure mode this type exists to prevent: rebuilding per redraw mints
/// a new id every time, so the renderer re-uploads and can fail to draw at
/// all. If this ever starts passing, `image_view` is safe to call with a
/// freshly built texture and this whole type can go.
#[test]
fn rebuilding_the_same_pixels_does_not_reuse_the_upload() {
    let px = pixels();
    let a = Texture::new(Rgba::new(4, 4, &px).unwrap());
    let b = Texture::new(Rgba::new(4, 4, &px).unwrap());
    assert_ne!(a.handle.id(), b.handle.id());
}

#[test]
fn reports_its_dimensions() {
    let px = pixels();
    let texture = Texture::new(Rgba::new(4, 4, &px).unwrap());
    assert_eq!((texture.width(), texture.height()), (4, 4));
}

#[test]
fn fit_keeps_the_shape_inside_the_box() {
    let max = iced::Size::new(288.0, 240.0);
    // Wide: the width binds.
    assert_eq!(fit(1200, 600, max, 8.0), iced::Size::new(288.0, 144.0));
    // Tall: the height binds.
    assert_eq!(fit(600, 1200, max, 8.0), iced::Size::new(120.0, 240.0));
    // Tiny: capped at max_scale, not stretched to the box.
    assert_eq!(fit(10, 10, max, 8.0), iced::Size::new(80.0, 80.0));
    assert_eq!(fit(0, 10, max, 8.0), iced::Size::ZERO);
}
