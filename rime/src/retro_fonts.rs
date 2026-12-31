//! The typefaces that go with the retro themes, behind the `retro-fonts` feature.
//!
//! Two are embedded, both by Alina Sava under the SIL Open Font License (its text is
//! `src/assets/retro/OFL.txt`, which a host that ships them has to pass on): W95FA,
//! after Windows' MS Sans Serif, and Sysfont, in the spirit of the Mac's Chicago.
//! Windows 2000 and XP used Tahoma, and XP Trebuchet for its titles. Those are not free
//! to embed, but Windows and macOS have them; elsewhere the text falls back to
//! another sans-serif.
//!
//! Load the embedded ones once, and enter a theme's beside its colors:
//!
//! ```ignore
//! let mut app = iced::application(..);
//! for font in typography::retro::FONT_BYTES {
//!     app = app.font(*font);
//! }
//!
//! // in view()
//! let _theme = theme.enter();
//! let _fonts = typography::enter(typography::retro::fonts_for(theme));
//! ```
//!
//! They have far fewer characters than a modern font. What one lacks is drawn in
//! another, so an app in many languages may do better with its usual fonts.

use iced::font::Weight;
use iced::Font;

use super::Fonts;
use crate::theme::BuiltinTheme;

/// The embedded fonts' files, for `.font(..)` on the iced application builder.
pub const FONT_BYTES: &[&[u8]] = &[
    include_bytes!("assets/retro/W95FA.otf"),
    include_bytes!("assets/retro/Sysfont.ttf"),
];

/// Windows 95's and 98's.
pub const W95FA: Font = Font::with_name("W95FA");
/// System 7's.
pub const SYSFONT: Font = Font::with_name("Sysfont");
/// Windows 2000's and XP's, where the system has it.
pub const TAHOMA: Font = Font::with_name("Tahoma");
/// XP's titles', where the system has it.
pub const TREBUCHET: Font = Font {
    weight: Weight::Bold,
    ..Font::with_name("Trebuchet MS")
};

/// The fonts of a retro `theme`; none of its own for any other.
pub fn fonts_for(theme: BuiltinTheme) -> Fonts {
    let (body, heading) = match theme {
        BuiltinTheme::Windows95 | BuiltinTheme::Windows98 => (W95FA, None),
        BuiltinTheme::Windows2000 => (TAHOMA, None),
        BuiltinTheme::WindowsXp => (TAHOMA, Some(TREBUCHET)),
        BuiltinTheme::System7 => (SYSFONT, None),
        _ => return Fonts::default(),
    };
    Fonts {
        body: Some(body),
        heading,
    }
}
