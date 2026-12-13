//! The one look rime's macOS apps share: macOS's light and dark palettes,
//! chosen by an [`Appearance`] (light, dark, or as the system is), with an
//! [`Accent`] colour. An app offers these two settings rather than a
//! catalog of themes, so every app looks like the others and like the
//! system. The catalog ([`builtin_themes`](super::builtin_themes)) is for
//! the products that want named themes.

use iced::Color;

use super::{Palette, MACOS_DARK, MACOS_LIGHT};

/// Light, dark, or as the system is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Appearance {
    /// Follow the system's light or dark appearance.
    #[default]
    System,
    /// Always light.
    Light,
    /// Always dark.
    Dark,
}

impl Appearance {
    /// Every appearance, in the order a settings screen offers them.
    pub const ALL: [Appearance; 3] = [Appearance::System, Appearance::Light, Appearance::Dark];

    /// What a settings screen calls it.
    pub fn name(self) -> &'static str {
        match self {
            Appearance::System => "System",
            Appearance::Light => "Light",
            Appearance::Dark => "Dark",
        }
    }

    /// Whether it is dark, `system_dark` being whether the system is.
    pub fn is_dark(self, system_dark: bool) -> bool {
        match self {
            Appearance::System => system_dark,
            Appearance::Light => false,
            Appearance::Dark => true,
        }
    }

    /// Whether it sets light or dark itself (`Some(dark)`), or leaves it to
    /// the system (`None`): what the window's material is told
    /// ([`native::set_material_appearance`](crate::native)).
    pub fn forced(self) -> Option<bool> {
        match self {
            Appearance::System => None,
            Appearance::Light => Some(false),
            Appearance::Dark => Some(true),
        }
    }

    /// The palette: macOS's light or dark, with `accent`.
    pub fn palette(self, system_dark: bool, accent: Accent) -> Palette {
        let mut palette = if self.is_dark(system_dark) {
            MACOS_DARK
        } else {
            MACOS_LIGHT
        };
        palette.accent = accent.color();
        palette
    }
}

/// The accent colour: what is chosen, focused and filled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Accent {
    /// macOS's own blue, the system's default accent.
    #[default]
    Blue,
    RoyalPurple,
    Teal,
    Green,
    Orange,
    Red,
    Pink,
    Graphite,
}

impl Accent {
    /// Every accent, in the order a settings screen offers them.
    pub const ALL: [Accent; 8] = [
        Accent::Blue,
        Accent::RoyalPurple,
        Accent::Teal,
        Accent::Green,
        Accent::Orange,
        Accent::Red,
        Accent::Pink,
        Accent::Graphite,
    ];

    /// What a settings screen calls it.
    pub fn name(self) -> &'static str {
        match self {
            Accent::Blue => "Blue",
            Accent::RoyalPurple => "Royal purple",
            Accent::Teal => "Teal",
            Accent::Green => "Green",
            Accent::Orange => "Orange",
            Accent::Red => "Red",
            Accent::Pink => "Pink",
            Accent::Graphite => "Graphite",
        }
    }

    /// Its colour, as red, green and blue: macOS's system colours, and a
    /// royal purple of rime's own.
    pub fn rgb(self) -> [u8; 3] {
        match self {
            Accent::Blue => [0x0a, 0x84, 0xff],
            Accent::RoyalPurple => [0x78, 0x51, 0xa9],
            Accent::Teal => [0x30, 0xb0, 0xc7],
            Accent::Green => [0x34, 0xc7, 0x59],
            Accent::Orange => [0xff, 0x95, 0x00],
            Accent::Red => [0xff, 0x3b, 0x30],
            Accent::Pink => [0xff, 0x2d, 0x55],
            Accent::Graphite => [0x8e, 0x8e, 0x93],
        }
    }

    /// Its colour.
    pub fn color(self) -> Color {
        let [r, g, b] = self.rgb();
        Color::from_rgb8(r, g, b)
    }
}

#[cfg(test)]
#[path = "appearance_tests.rs"]
mod tests;
