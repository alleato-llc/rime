//! The fonts the kit draws text in: a body font, and a heading font for
//! titles (a section's, a dialog's, a table's column headings, a
//! disclosure's heading, a title bar's), so a screen can have two faces
//! and the depth that gives.
//!
//! Like the palette ([`crate::theme::enter`]), the fonts travel on a
//! channel the host opens once at the top of `view()` with [`enter`], and
//! every component reads them as it is built. So a font chosen in a
//! settings screen shows on the next frame: iced fixes its own default
//! font when its renderer is made and never changes it, but text that
//! names a font is drawn in that one.
//!
//! With nothing entered (or a font left `None`), text names no font and is
//! drawn in iced's default, as if this module were not there. A heading
//! font left `None` is the body font.
//!
//! [`text`] and [`heading`] are the kit's way to make text; a host that
//! wants its own text to follow the fonts uses them in place of
//! `iced::widget::text`. A component that draws text itself (not through a
//! `Text`) takes [`fonts`] when it is built, never when it draws: iced may
//! draw after the channel has closed.

use std::cell::Cell;

use iced::widget::text::{IntoFragment, Shaping};
use iced::widget::Text;
use iced::Font;

/// The two fonts: `None` is iced's default font (for the heading, the
/// body font).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Fonts {
    pub body: Option<Font>,
    pub heading: Option<Font>,
}

impl Fonts {
    /// The body font, or `default` (the renderer's) when there is none.
    pub fn body_or(&self, default: Font) -> Font {
        self.body.unwrap_or(default)
    }

    /// The heading font: its own, else the body's.
    pub fn heading(&self) -> Option<Font> {
        self.heading.or(self.body)
    }
}

thread_local! {
    /// The fonts in force for the current `view()` pass.
    static FONTS: Cell<Fonts> = const {
        Cell::new(Fonts {
            body: None,
            heading: None,
        })
    };
}

/// The fonts in force for the current render pass.
pub fn fonts() -> Fonts {
    FONTS.with(|f| f.get())
}

/// An open font scope: while it is alive [`fonts`] returns its fonts; when
/// it drops the previous ones are back.
#[must_use = "the fonts are only active while the Scope is held"]
pub struct Scope {
    prev: Fonts,
}

impl Drop for Scope {
    fn drop(&mut self) {
        FONTS.with(|f| f.set(self.prev));
    }
}

/// Make `fonts` the active ones until the returned [`Scope`] drops. Call
/// it once at the top of `view()`, beside the palette's, and bind it.
pub fn enter(fonts: Fonts) -> Scope {
    let prev = FONTS.with(|f| f.replace(fonts));
    Scope { prev }
}

/// Text in the body font.
pub fn text<'a>(content: impl IntoFragment<'a>) -> Text<'a> {
    with(iced::widget::text(content), fonts().body)
}

/// Text in the heading font: a title, a column's heading.
pub fn heading<'a>(content: impl IntoFragment<'a>) -> Text<'a> {
    with(iced::widget::text(content), fonts().heading())
}

fn with(text: Text<'_>, font: Option<Font>) -> Text<'_> {
    match font {
        Some(font) => text.font(font).shaping(shaping(font)),
        None => text,
    }
}

/// How text in `font` is shaped. iced looks for a missing character in other fonts only
/// in text that is not all ASCII, taking any font to have that much; the embedded retro
/// ones do not (Sysfont has no `%`).
pub(crate) fn shaping(font: Font) -> Shaping {
    #[cfg(feature = "retro-fonts")]
    if [retro::W95FA, retro::SYSFONT].contains(&font) {
        return Shaping::Advanced;
    }
    let _ = font;
    Shaping::default()
}

#[cfg(feature = "retro-fonts")]
#[path = "retro_fonts.rs"]
pub mod retro;

#[cfg(test)]
#[path = "typography_tests.rs"]
mod tests;
