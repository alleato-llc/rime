//! The built-in palettes rime ships so a new GUI looks good for free. An app that
//! wants a bespoke look constructs its own [`Palette`](super::Palette) instead.

use iced::Color;

use super::chrome::{Bevel, Chrome, Edges, Frame, TitlePaint};
use super::Palette;

/// Dracula (dark) — rime's default.
pub const DRACULA: Palette = Palette {
    bg: Color::from_rgb(0.157, 0.165, 0.212),     // #282a36
    surface: Color::from_rgb(0.227, 0.235, 0.31), // #3a3c4e
    ink: Color::from_rgb(0.973, 0.973, 0.949),    // #f8f8f2
    muted: Color::from_rgb(0.541, 0.6, 0.769),    // #8a99c4
    hairline: Color::from_rgb(0.30, 0.31, 0.40),
    accent: Color::from_rgb(0.741, 0.576, 0.976), // #bd93f9
    success: Color::from_rgb(0.314, 0.98, 0.482), // #50fa7b
    warn: Color::from_rgb(1.0, 0.722, 0.424),     // #ffb86c
    danger: Color::from_rgb(1.0, 0.333, 0.333),   // #ff5555
};

/// GitHub (light).
pub const GITHUB: Palette = Palette {
    bg: Color::from_rgb(0.965, 0.973, 0.98),        // #f6f8fa
    surface: Color::from_rgb(1.0, 1.0, 1.0),        // #ffffff
    ink: Color::from_rgb(0.122, 0.137, 0.157),      // #1f2328
    muted: Color::from_rgb(0.396, 0.427, 0.463),    // #656d76
    hairline: Color::from_rgb(0.816, 0.843, 0.871), // #d0d7de
    accent: Color::from_rgb(0.035, 0.412, 0.855),   // #0969da
    success: Color::from_rgb(0.102, 0.498, 0.216),  // #1a7f37
    warn: Color::from_rgb(0.604, 0.404, 0.0),       // #9a6700
    danger: Color::from_rgb(0.812, 0.133, 0.18),    // #cf222e
};

/// macOS Light — Apple's system colors in the light appearance, for an app
/// that should sit beside native (AppKit / SwiftUI) windows without standing
/// out. Window gray behind white content, system blue as the accent.
///
/// The three status colors are deliberately *not* the vivid system ones.
/// rime uses `success` / `warn` / `danger` for text as well as fills, and
/// vivid systemGreen, systemOrange and systemRed fall between 2:1 and 3.5:1
/// on white. These start from the darker variants Apple substitutes under
/// Increase Contrast, with green and orange darkened a little further, so all
/// three reach 4.5:1 on the white surface (a test holds them to it).
pub const MACOS_LIGHT: Palette = Palette {
    bg: Color::from_rgb8(0xec, 0xec, 0xec), // windowBackgroundColor
    surface: Color::from_rgb8(0xff, 0xff, 0xff), // controlBackgroundColor
    ink: Color::from_rgb8(0x1d, 0x1d, 0x1f), // labelColor
    muted: Color::from_rgb8(0x6e, 0x6e, 0x73), // secondaryLabelColor
    hairline: Color::from_rgb8(0xd1, 0xd1, 0xd6), // separatorColor
    accent: Color::from_rgb8(0x00, 0x7a, 0xff), // systemBlue
    success: Color::from_rgb8(0x1e, 0x7f, 0x36), // systemGreen, darkened
    warn: Color::from_rgb8(0xb2, 0x5f, 0x00), // systemOrange, darkened
    danger: Color::from_rgb8(0xd7, 0x00, 0x15), // systemRed, accessible
};

/// macOS Dark — the same system colors in the dark appearance.
pub const MACOS_DARK: Palette = Palette {
    bg: Color::from_rgb8(0x1e, 0x1e, 0x1e), // windowBackgroundColor
    surface: Color::from_rgb8(0x2c, 0x2c, 0x2e), // controlBackgroundColor
    ink: Color::from_rgb8(0xf5, 0xf5, 0xf7), // labelColor
    muted: Color::from_rgb8(0x98, 0x98, 0x9d), // secondaryLabelColor
    hairline: Color::from_rgb8(0x48, 0x48, 0x4a), // separatorColor
    accent: Color::from_rgb8(0x0a, 0x84, 0xff), // systemBlue
    success: Color::from_rgb8(0x30, 0xd1, 0x58), // systemGreen
    warn: Color::from_rgb8(0xff, 0x9f, 0x0a), // systemOrange
    danger: Color::from_rgb8(0xff, 0x45, 0x3a), // systemRed
};

/// Nord (dark).
pub const NORD: Palette = Palette {
    bg: Color::from_rgb8(0x2e, 0x34, 0x40),
    surface: Color::from_rgb8(0x3b, 0x42, 0x52),
    ink: Color::from_rgb8(0xd8, 0xde, 0xe9),
    muted: Color::from_rgb8(0x4c, 0x56, 0x6a),
    hairline: Color::from_rgb8(0x43, 0x4c, 0x5e),
    accent: Color::from_rgb8(0x88, 0xc0, 0xd0),
    success: Color::from_rgb8(0xa3, 0xbe, 0x8c),
    warn: Color::from_rgb8(0xeb, 0xcb, 0x8b),
    danger: Color::from_rgb8(0xbf, 0x61, 0x6a),
};

/// Solarized (dark).
pub const SOLARIZED_DARK: Palette = Palette {
    bg: Color::from_rgb8(0x00, 0x2b, 0x36),
    surface: Color::from_rgb8(0x07, 0x36, 0x42),
    ink: Color::from_rgb8(0x83, 0x94, 0x96),
    muted: Color::from_rgb8(0x58, 0x6e, 0x75),
    hairline: Color::from_rgb8(0x07, 0x36, 0x42),
    accent: Color::from_rgb8(0x26, 0x8b, 0xd2),
    success: Color::from_rgb8(0x85, 0x99, 0x00),
    warn: Color::from_rgb8(0xb5, 0x89, 0x00),
    danger: Color::from_rgb8(0xdc, 0x32, 0x2f),
};

/// Solarized (light).
pub const SOLARIZED_LIGHT: Palette = Palette {
    bg: Color::from_rgb8(0xfd, 0xf6, 0xe3),
    surface: Color::from_rgb8(0xee, 0xe8, 0xd5),
    ink: Color::from_rgb8(0x65, 0x7b, 0x83),
    muted: Color::from_rgb8(0x93, 0xa1, 0xa1),
    hairline: Color::from_rgb8(0xee, 0xe8, 0xd5),
    accent: Color::from_rgb8(0x26, 0x8b, 0xd2),
    success: Color::from_rgb8(0x85, 0x99, 0x00),
    warn: Color::from_rgb8(0xb5, 0x89, 0x00),
    danger: Color::from_rgb8(0xdc, 0x32, 0x2f),
};

/// Gruvbox (dark, medium contrast).
pub const GRUVBOX_DARK: Palette = Palette {
    bg: Color::from_rgb8(0x28, 0x28, 0x28),
    surface: Color::from_rgb8(0x3c, 0x38, 0x36),
    ink: Color::from_rgb8(0xeb, 0xdb, 0xb2),
    muted: Color::from_rgb8(0xa8, 0x99, 0x84),
    hairline: Color::from_rgb8(0x50, 0x49, 0x45),
    accent: Color::from_rgb8(0xfa, 0xbd, 0x2f),
    success: Color::from_rgb8(0xb8, 0xbb, 0x26),
    warn: Color::from_rgb8(0xfe, 0x80, 0x19),
    danger: Color::from_rgb8(0xfb, 0x49, 0x34),
};

/// Neon Nights — an 80s synthwave theme (deep violet night, hot-pink/cyan accents).
pub const NEON_NIGHTS: Palette = Palette {
    bg: Color::from_rgb8(0x26, 0x23, 0x35),
    surface: Color::from_rgb8(0x2a, 0x21, 0x39),
    ink: Color::from_rgb8(0xf9, 0xf2, 0xff),
    muted: Color::from_rgb8(0x84, 0x8b, 0xbd),
    hairline: Color::from_rgb8(0x39, 0x2c, 0x55),
    accent: Color::from_rgb8(0xff, 0x7e, 0xdb),
    success: Color::from_rgb8(0x72, 0xf1, 0xb8),
    warn: Color::from_rgb8(0xfe, 0xde, 0x5d),
    danger: Color::from_rgb8(0xfe, 0x44, 0x50),
};

/// Phosphor — a green-phosphor CRT base on near-black, lit by amber/cyan accents.
pub const PHOSPHOR: Palette = Palette {
    bg: Color::from_rgb8(0x04, 0x08, 0x05),
    surface: Color::from_rgb8(0x0a, 0x14, 0x0b),
    ink: Color::from_rgb8(0x3d, 0xf0, 0x6a),
    muted: Color::from_rgb8(0x1f, 0x8a, 0x3a),
    hairline: Color::from_rgb8(0x12, 0x3a, 0x1e),
    accent: Color::from_rgb8(0x5d, 0xff, 0x8a),
    success: Color::from_rgb8(0x5d, 0xff, 0x8a),
    warn: Color::from_rgb8(0xd6, 0xc3, 0x4a),
    danger: Color::from_rgb8(0xff, 0x5c, 0x5c),
};

// The retro themes, after RetroUIKit's (`WinTheme` and `MacTheme` in its
// theme packs): its window background, highlight and shadow become `bg` and
// `surface`, `accent` and `hairline`, and the rest of its look is the `Chrome`
// beside each palette.
//
// `bg` and `surface` are one color on purpose. Those systems had one gray, and
// told a panel from its window by the edge. RetroUIKit names no caption or
// status colors, so those are rime's, dark enough to reach 4.5:1 as text on the
// gray (a test holds them to it); the systems' own mid-gray captions do not.

/// Windows 95: gray, navy and teal-era bevels. Pairs with
/// [`WINDOWS_95_CHROME`].
pub const WINDOWS_95: Palette = Palette {
    bg: Color::from_rgb8(0xbf, 0xbf, 0xbf),
    surface: Color::from_rgb8(0xbf, 0xbf, 0xbf),
    ink: Color::BLACK,
    muted: Color::from_rgb8(0x4a, 0x4a, 0x4a),
    hairline: Color::from_rgb8(0x80, 0x80, 0x80),
    accent: Color::from_rgb8(0x00, 0x00, 0x80),
    success: Color::from_rgb8(0x00, 0x5a, 0x00),
    warn: Color::from_rgb8(0x7a, 0x3c, 0x00),
    danger: Color::from_rgb8(0xa0, 0x00, 0x00),
};

/// Windows 98: a warmer gray, and a title bar that fades to blue. Pairs with
/// [`WINDOWS_98_CHROME`].
pub const WINDOWS_98: Palette = Palette {
    bg: Color::from_rgb8(0xd4, 0xd0, 0xc8),
    surface: Color::from_rgb8(0xd4, 0xd0, 0xc8),
    ink: Color::BLACK,
    muted: Color::from_rgb8(0x55, 0x55, 0x55),
    hairline: Color::from_rgb8(0x80, 0x80, 0x80),
    accent: Color::from_rgb8(0x0a, 0x00, 0x85),
    success: Color::from_rgb8(0x00, 0x64, 0x00),
    warn: Color::from_rgb8(0x8a, 0x46, 0x00),
    danger: Color::from_rgb8(0xb0, 0x00, 0x00),
};

/// Windows XP (Luna Blue): cream, blue, and rounded. Pairs with
/// [`WINDOWS_XP_CHROME`].
pub const WINDOWS_XP: Palette = Palette {
    bg: Color::from_rgb8(0xed, 0xe8, 0xd6),
    surface: Color::from_rgb8(0xed, 0xe8, 0xd6),
    ink: Color::BLACK,
    muted: Color::from_rgb8(0x60, 0x5d, 0x52),
    hairline: Color::from_rgb8(0xab, 0xa6, 0x99),
    accent: Color::from_rgb8(0x30, 0x6b, 0xc4),
    success: Color::from_rgb8(0x00, 0x64, 0x00),
    warn: Color::from_rgb8(0x8a, 0x46, 0x00),
    danger: Color::from_rgb8(0xb0, 0x00, 0x00),
};

/// Windows XP with the classic look switched on: Luna's colors, 98's bevels.
/// The palette is [`WINDOWS_XP`]'s; [`WINDOWS_XP_CLASSIC_CHROME`] is the
/// difference.
pub const WINDOWS_XP_CLASSIC: Palette = WINDOWS_XP;

/// Windows 7 with the classic look: near-white gray and a softer bevel. Pairs
/// with [`WINDOWS_7_CLASSIC_CHROME`].
pub const WINDOWS_7_CLASSIC: Palette = Palette {
    bg: Color::from_rgb8(0xf0, 0xf0, 0xf0),
    surface: Color::from_rgb8(0xf0, 0xf0, 0xf0),
    ink: Color::BLACK,
    muted: Color::from_rgb8(0x5f, 0x5f, 0x5f),
    hairline: Color::from_rgb8(0xa1, 0xa1, 0xa1),
    accent: Color::from_rgb8(0x33, 0x78, 0xc7),
    success: Color::from_rgb8(0x00, 0x64, 0x00),
    warn: Color::from_rgb8(0x8a, 0x46, 0x00),
    danger: Color::from_rgb8(0xb0, 0x00, 0x00),
};

/// Mac System 7: black on white, 1-bit but for the captions and the three
/// status colors. Pairs with [`SYSTEM_7_CHROME`].
pub const SYSTEM_7: Palette = Palette {
    bg: Color::WHITE,
    surface: Color::WHITE,
    ink: Color::BLACK,
    muted: Color::from_rgb8(0x5a, 0x5a, 0x5a),
    hairline: Color::BLACK,
    accent: Color::BLACK,
    success: Color::from_rgb8(0x00, 0x64, 0x00),
    warn: Color::from_rgb8(0x8a, 0x46, 0x00),
    danger: Color::from_rgb8(0xb0, 0x00, 0x00),
};

/// A bevel's title bar, fading from one blue to another.
const fn caption(from: Color, to: Color) -> Option<TitlePaint> {
    Some(TitlePaint {
        from,
        to,
        ink: Color::WHITE,
        stripes: false,
    })
}

/// The bevels of [`WINDOWS_95`].
pub const WINDOWS_95_CHROME: Chrome = Chrome {
    edges: Edges::Bevel(Bevel {
        highlight: Color::WHITE,
        light: Color::from_rgb8(0xde, 0xde, 0xde),
        shadow: Color::from_rgb8(0x80, 0x80, 0x80),
        dark: Color::BLACK,
        face: Color::from_rgb8(0xbf, 0xbf, 0xbf),
        field: Color::WHITE,
    }),
    title: caption(
        Color::from_rgb8(0x00, 0x00, 0x80),
        Color::from_rgb8(0x0f, 0x0f, 0xa1),
    ),
};

/// The bevels of [`WINDOWS_98`].
pub const WINDOWS_98_CHROME: Chrome = Chrome {
    edges: Edges::Bevel(Bevel {
        highlight: Color::WHITE,
        light: Color::from_rgb8(0xe8, 0xe6, 0xe0),
        shadow: Color::from_rgb8(0x80, 0x80, 0x80),
        dark: Color::from_rgb8(0x40, 0x40, 0x40),
        face: Color::from_rgb8(0xd4, 0xd0, 0xc8),
        field: Color::WHITE,
    }),
    title: caption(
        Color::from_rgb8(0x0a, 0x00, 0x85),
        Color::from_rgb8(0x0f, 0x52, 0xa1),
    ),
};

/// The soft frames of [`WINDOWS_XP`].
pub const WINDOWS_XP_CHROME: Chrome = Chrome {
    edges: Edges::Frame(Frame {
        radius: 8.0,
        button_radius: 8.0,
        invert: false,
        field: Color::WHITE,
    }),
    title: caption(
        Color::from_rgb8(0x00, 0x33, 0xd9),
        Color::from_rgb8(0x38, 0x7a, 0xeb),
    ),
};

/// The bevels of [`WINDOWS_XP_CLASSIC`].
pub const WINDOWS_XP_CLASSIC_CHROME: Chrome = Chrome {
    edges: Edges::Bevel(Bevel {
        highlight: Color::WHITE,
        light: Color::from_rgb8(0xf5, 0xf2, 0xe8),
        shadow: Color::from_rgb8(0xab, 0xa6, 0x99),
        dark: Color::from_rgb8(0x70, 0x6e, 0x66),
        face: Color::from_rgb8(0xed, 0xe8, 0xd6),
        field: Color::WHITE,
    }),
    title: caption(
        Color::from_rgb8(0x00, 0x54, 0xc7),
        Color::from_rgb8(0x59, 0x94, 0xe0),
    ),
};

/// The bevels of [`WINDOWS_7_CLASSIC`]. RetroUIKit writes this title in black;
/// here it is white, which reads better on the blue (6:1 against 3:1).
pub const WINDOWS_7_CLASSIC_CHROME: Chrome = Chrome {
    edges: Edges::Bevel(Bevel {
        highlight: Color::WHITE,
        light: Color::from_rgb8(0xf7, 0xf7, 0xf7),
        shadow: Color::from_rgb8(0xa1, 0xa1, 0xa1),
        dark: Color::from_rgb8(0x69, 0x69, 0x69),
        face: Color::from_rgb8(0xf0, 0xf0, 0xf0),
        field: Color::WHITE,
    }),
    title: caption(
        Color::from_rgb8(0x29, 0x61, 0xad),
        Color::from_rgb8(0x4d, 0x85, 0xcc),
    ),
};

/// The black frames, rounded buttons and striped title bar of [`SYSTEM_7`].
pub const SYSTEM_7_CHROME: Chrome = Chrome {
    edges: Edges::Frame(Frame {
        radius: 0.0,
        button_radius: 8.0,
        invert: true,
        field: Color::WHITE,
    }),
    title: Some(TitlePaint {
        from: Color::WHITE,
        to: Color::WHITE,
        ink: Color::BLACK,
        stripes: true,
    }),
};

/// The built-in named palettes rime ships, in display order: `(name, palette,
/// is_dark)`. The single source of truth for the app theme *catalog* — both `tty`
/// (its theme picker) and fed's `patina` (which adds editor + syntax on top) offer
/// exactly this set, so the sibling products show the same menu.
///
/// The retro ones at the end look their part only with their
/// [`Chrome`](super::Chrome), which a host opens beside the palette:
/// `theme::enter_chrome(Chrome::for_theme(name))`.
pub fn builtin_themes() -> &'static [(&'static str, Palette, bool)] {
    &[
        ("Dracula", DRACULA, true),
        ("Nord", NORD, true),
        ("Gruvbox Dark", GRUVBOX_DARK, true),
        ("Solarized Dark", SOLARIZED_DARK, true),
        ("Solarized Light", SOLARIZED_LIGHT, false),
        ("GitHub Light", GITHUB, false),
        ("Neon Nights", NEON_NIGHTS, true),
        ("Phosphor", PHOSPHOR, true),
        ("macOS Light", MACOS_LIGHT, false),
        ("macOS Dark", MACOS_DARK, true),
        ("Windows 95", WINDOWS_95, false),
        ("Windows 98", WINDOWS_98, false),
        ("Windows XP", WINDOWS_XP, false),
        ("Windows XP Classic", WINDOWS_XP_CLASSIC, false),
        ("Windows 7 Classic", WINDOWS_7_CLASSIC, false),
        ("System 7", SYSTEM_7, false),
    ]
}
