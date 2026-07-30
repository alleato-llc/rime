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
