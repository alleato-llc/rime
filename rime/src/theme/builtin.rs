//! The built-in themes as values, for an app to say which of them it offers.
//!
//! rime ships a catalog; what a person can pick is the *app's* decision. So an
//! app writes its list down, and gives that, not the catalog, to its picker:
//!
//! ```
//! use rime::theme::BuiltinTheme;
//!
//! /// The themes this app offers, the first being the default.
//! const OFFERED: &[BuiltinTheme] = &[
//!     BuiltinTheme::Dracula,
//!     BuiltinTheme::GitHubLight,
//!     BuiltinTheme::Windows95,
//! ];
//!
//! // At startup: what was saved, if it is still offered.
//! let theme = BuiltinTheme::saved("Windows 95", OFFERED);
//!
//! // At the top of `view()`: its colors and its shape, together.
//! let _theme = theme.enter();
//! ```
//!
//! and in its settings, `select(OFFERED, Some(theme), Message::Theme)`. A theme
//! added to rime later stays out of the app until the app lists it.

use std::fmt;

use super::{builtin_themes, enter, enter_chrome, Chrome, ChromeScope, Palette, Scope};

/// One of the themes rime ships. See the [module](self) docs for offering some.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuiltinTheme {
    Dracula,
    Nord,
    GruvboxDark,
    SolarizedDark,
    SolarizedLight,
    GitHubLight,
    NeonNights,
    Phosphor,
    MacOsLight,
    MacOsDark,
    Windows95,
    Windows98,
    WindowsXp,
    WindowsXpClassic,
    Windows7Classic,
    System7,
}

/// A theme in force: its palette and its chrome, until this drops.
#[must_use = "the theme is only active while the ThemeScope is held"]
pub struct ThemeScope {
    _palette: Scope,
    _chrome: ChromeScope,
}

impl BuiltinTheme {
    /// Every theme, in the order of [`builtin_themes`]: for a gallery, or an
    /// app that does mean to offer whatever rime ships.
    pub const ALL: &'static [BuiltinTheme] = &[
        BuiltinTheme::Dracula,
        BuiltinTheme::Nord,
        BuiltinTheme::GruvboxDark,
        BuiltinTheme::SolarizedDark,
        BuiltinTheme::SolarizedLight,
        BuiltinTheme::GitHubLight,
        BuiltinTheme::NeonNights,
        BuiltinTheme::Phosphor,
        BuiltinTheme::MacOsLight,
        BuiltinTheme::MacOsDark,
        BuiltinTheme::Windows95,
        BuiltinTheme::Windows98,
        BuiltinTheme::WindowsXp,
        BuiltinTheme::WindowsXpClassic,
        BuiltinTheme::Windows7Classic,
        BuiltinTheme::System7,
    ];

    /// Its row of the catalog, which lists them in the order declared here (a
    /// test holds the two together).
    fn entry(self) -> &'static (&'static str, Palette, bool) {
        &builtin_themes()[self as usize]
    }

    /// Its name, to show and to save.
    pub fn name(self) -> &'static str {
        self.entry().0
    }

    /// Its colors.
    pub fn palette(self) -> Palette {
        self.entry().1
    }

    /// Whether it is a dark theme.
    pub fn is_dark(self) -> bool {
        self.entry().2
    }

    /// Its shape: [`Chrome::SOFT`] for all but the retro themes.
    pub fn chrome(self) -> Chrome {
        Chrome::for_theme(self.name())
    }

    /// The [`iced::Theme`] for the built-in widgets, kept in step with it.
    pub fn iced_theme(self) -> iced::Theme {
        self.palette().iced_theme(self.name())
    }

    /// Put its palette and its chrome in force until the returned scope drops.
    /// Call it once at the top of `view()` and bind it.
    pub fn enter(self) -> ThemeScope {
        ThemeScope {
            _palette: enter(self.palette()),
            _chrome: enter_chrome(self.chrome()),
        }
    }

    /// The theme saved as `name`, if it is one of `offered`, else the first of
    /// those: a preference may name a theme the app has since dropped.
    ///
    /// # Panics
    ///
    /// If `offered` is empty: an app has to look like something.
    pub fn saved(name: &str, offered: &[BuiltinTheme]) -> BuiltinTheme {
        offered
            .iter()
            .copied()
            .find(|theme| theme.name() == name.trim())
            .unwrap_or_else(|| *offered.first().expect("an app offers at least one theme"))
    }
}

impl fmt::Display for BuiltinTheme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
#[path = "builtin_tests.rs"]
mod tests;
