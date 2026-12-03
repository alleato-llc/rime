//! Raw bytes on screen as a hex dump: offsets, hex and ASCII, in a monospace
//! font so the columns line up.
//!
//! Reach for it when a detail pane shows what a value is stored as: a tag's
//! bytes, a packet, a header. It is selectable text, not a grid; for editing
//! bits use [`bit_grid`](crate::widgets::bit_grid). The text comes from
//! [`format::hex_dump`](crate::format::hex_dump), so a host's tests can check
//! it without rendering.

use crate::typography::text;
use iced::{Element, Font};

use crate::format::hex_dump;
use crate::theme::tokens;

/// Size of the dump's text.
const SIZE: f32 = 11.0;

/// `bytes` as a hex dump in muted monospace, at most `max` bytes of it (see
/// [`hex_dump`]).
pub fn hex_view<'a, M: 'a>(bytes: &[u8], max: usize) -> Element<'a, M> {
    let p = tokens();
    text(hex_dump(bytes, max))
        .font(Font::MONOSPACE)
        .size(SIZE)
        .color(p.muted)
        .into()
}
