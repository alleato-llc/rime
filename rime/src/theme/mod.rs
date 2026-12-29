//! The visual language: the semantic [`Palette`], the active-palette channel the
//! widgets read, theme persistence, and the small style functions that shape every
//! built-in iced widget consistently.
//!
//! Styling here is data returned by functions, not objects: a "style" is an
//! `fn(&Theme, Status) -> SomeStyle`. The flagship is [`rounded`], which wraps a
//! built-in button style so every button shares one corner radius from one place.
//!
//! rime owns the theming *system* and ships defaults ([`DRACULA`], [`GITHUB`]); a
//! host app overrides the *content* — it can construct its own [`Palette`], choose
//! which one is active, and decide where the choice persists ([`load`]/[`save`]).
//! The token *vocabulary* (the nine [`Palette`] fields) is fixed: that is exactly
//! what lets a component render correctly under any palette.
//!
//! Beside the colors there is the [`Chrome`], the *shape* of the controls: the
//! house look unless a host opens another, as the retro themes ask for.

use std::cell::Cell;
use std::path::Path;

use iced::{Color, Theme};

mod appearance;
mod builtin;
mod chrome;
mod palettes;
mod registry;
mod style;

pub use appearance::{Accent, Appearance};
pub use builtin::{BuiltinTheme, ThemeScope};
pub use chrome::{chrome, enter_chrome, Bevel, Chrome, ChromeScope, Edges, Frame, TitlePaint};
pub use palettes::{
    builtin_themes, DRACULA, GITHUB, GRUVBOX_DARK, MACOS_DARK, MACOS_LIGHT, NEON_NIGHTS, NORD,
    PHOSPHOR, SOLARIZED_DARK, SOLARIZED_LIGHT, SYSTEM_7, SYSTEM_7_CHROME, WINDOWS_7_CLASSIC,
    WINDOWS_7_CLASSIC_CHROME, WINDOWS_95, WINDOWS_95_CHROME, WINDOWS_98, WINDOWS_98_CHROME,
    WINDOWS_XP, WINDOWS_XP_CHROME, WINDOWS_XP_CLASSIC, WINDOWS_XP_CLASSIC_CHROME,
};
pub use registry::{NamedTheme, ThemeRegistry};
pub(crate) use style::menu_row;
pub use style::{
    dropdown_style, editor_style, field_style, input_style, mix, on_fill, pick_style, rounded,
};

/// The nine semantic colors every component draws with — one coherent set per
/// theme. The built-in iced widgets (buttons, inputs, scrollbars) follow the
/// matching [`iced::Theme`] instead (see [`Palette::iced_theme`]), so the whole
/// app stays in step.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    /// The window background.
    pub bg: Color,
    /// Raised surfaces — cards, panels.
    pub surface: Color,
    /// Primary text.
    pub ink: Color,
    /// Secondary / caption text.
    pub muted: Color,
    /// Hairline borders and dividers.
    pub hairline: Color,
    /// The brand / call-to-action color.
    pub accent: Color,
    /// Success / healthy state.
    pub success: Color,
    /// Warning / caution state.
    pub warn: Color,
    /// Error / destructive state.
    pub danger: Color,
}

impl Palette {
    /// Derive an [`iced::Theme`] for the built-in widgets from this palette, so a
    /// custom palette and the built-in widgets stay coherent from one source. iced
    /// carries five slots; the surface tokens (`surface`/`muted`/`hairline`) have
    /// no iced equivalent and are used only by rime's own components.
    pub fn iced_theme(&self, name: impl Into<String>) -> Theme {
        Theme::custom(
            name.into(),
            iced::theme::Palette {
                background: self.bg,
                text: self.ink,
                primary: self.accent,
                success: self.success,
                warning: self.warn,
                danger: self.danger,
            },
        )
    }

    /// Whether this is a dark palette (its `surface` is darker than mid-gray).
    pub fn is_dark(&self) -> bool {
        0.2126 * self.surface.r + 0.7152 * self.surface.g + 0.0722 * self.surface.b < 0.5
    }

    /// The fill of a control that sits *on* `surface` and should read as
    /// raised from it: a bordered button, an input, the lit segment of a
    /// segmented control.
    ///
    /// On a light palette that is `surface` itself; a border and a shadow
    /// carry the elevation. A dark palette has no visible shadow, so native
    /// dark interfaces show elevation by *lightening*: here `surface` with a
    /// little `ink` mixed in.
    pub fn raised(&self) -> Color {
        if self.is_dark() {
            mix(self.surface, self.ink, 0.09)
        } else {
            self.surface
        }
    }

    /// A quiet neutral fill on `surface`, for things that are present but not
    /// raised: the track of a segmented control or a switch, a secondary
    /// button. `surface` tinted toward `ink`; pass a larger `weight` (try
    /// `2.0`) for a stronger step, such as a hover state.
    pub fn fill(&self, weight: f32) -> Color {
        let base = if self.is_dark() { 0.12 } else { 0.07 };
        mix(self.surface, self.ink, base * weight)
    }

    /// How see-through the window is over its material
    /// ([`native::apply_material`](crate::native)), 0 (solid) to 1, when
    /// the user has not chosen: 28% dark, 60% light. A dark material over a
    /// light desktop comes out lighter than the panes on it past about 30%,
    /// which reads backwards, so dark starts below that.
    pub fn default_translucency(&self) -> f32 {
        if self.is_dark() {
            0.28
        } else {
            0.6
        }
    }

    /// The translucency to use: `chosen`, a percentage a settings screen
    /// saved, or [`default_translucency`](Self::default_translucency) when
    /// there is none. 0 to 1.
    pub fn translucency(&self, chosen: Option<u8>) -> f32 {
        chosen.map_or(self.default_translucency(), |percent| {
            f32::from(percent.min(100)) / 100.0
        })
    }

    /// What a host paints over the window's material in place of `bg`:
    /// `bg`, as see-through as `translucency` (0 to 1) says. At 0 it is
    /// `bg`, a solid window; the material alone takes its tone from what
    /// lies behind the window, and the tint keeps it in the palette's.
    pub fn window_tint(&self, translucency: f32) -> Color {
        Color {
            a: 1.0 - translucency.clamp(0.0, 1.0),
            ..self.bg
        }
    }

    /// A pane that lets the material show through, as macOS's sidebars do:
    /// `surface`, less see-through than the window at the same
    /// `translucency`, so a pane still reads as one. For the panes beside
    /// the content, not the content itself (a list read at length stays on
    /// `surface`).
    pub fn translucent_surface(&self, translucency: f32) -> Color {
        Color {
            a: 1.0 - 0.67 * translucency.clamp(0.0, 1.0),
            ..self.surface
        }
    }

    /// Like [`iced_theme`](Self::iced_theme), but for a host whose built-in
    /// inputs sit on `surface` (inside a [`card`](crate::widgets::card)) rather
    /// than on the window background.
    ///
    /// iced derives every built-in widget's shades from its five-slot palette:
    /// a text input is filled with the *background* color and outlined with a
    /// shade it computes. Under `iced_theme` that makes a field inside a card
    /// a `bg`-colored inset with a border rime never chose, which on a light
    /// palette reads as a gray well. Here the fields and dropdowns take the
    /// `surface` fill and a `hairline` border instead, the bordered-field look
    /// of native macOS (AppKit / SwiftUI) forms.
    ///
    /// The cost: iced's own window background becomes `surface` too, so the
    /// host must paint its window with the `bg` token itself (a root
    /// `container` styled with `tokens().bg`).
    pub fn surface_theme(&self, name: impl Into<String>) -> Theme {
        // Inputs and dropdowns are raised controls (lighter than the card on
        // a dark palette, the card's own white on a light one).
        let (surface, ink, hairline) = (self.raised(), self.ink, self.hairline);
        Theme::custom_with_fn(
            name.into(),
            iced::theme::Palette {
                background: surface,
                text: ink,
                primary: self.accent,
                success: self.success,
                warning: self.warn,
                danger: self.danger,
            },
            move |palette| {
                let mut extended = iced::theme::palette::Extended::generate(palette);
                // Dropdown fill, and the outline of inputs and dropdowns.
                extended.background.weak.color = surface;
                extended.background.weak.text = ink;
                extended.background.strong.color = hairline;
                // Labels on filled buttons: white on a deep fill, as native
                // buttons are, where iced's own rule picks black for blue.
                for pair in [
                    &mut extended.primary.base,
                    &mut extended.primary.weak,
                    &mut extended.primary.strong,
                    &mut extended.danger.base,
                    &mut extended.danger.weak,
                    &mut extended.danger.strong,
                    &mut extended.success.base,
                    &mut extended.success.weak,
                    &mut extended.success.strong,
                ] {
                    pair.text = on_fill(pair.color);
                }
                extended
            },
        )
    }

    /// Read a token by its [`PALETTE_KEYS`] name (for a theme editor / serializer);
    /// `None` for an unknown key.
    pub fn color(&self, key: &str) -> Option<Color> {
        Some(match key {
            "bg" => self.bg,
            "surface" => self.surface,
            "ink" => self.ink,
            "muted" => self.muted,
            "hairline" => self.hairline,
            "accent" => self.accent,
            "success" => self.success,
            "warn" => self.warn,
            "danger" => self.danger,
            _ => return None,
        })
    }

    /// Set a token by its [`PALETTE_KEYS`] name; unknown keys are ignored.
    pub fn set(&mut self, key: &str, c: Color) {
        match key {
            "bg" => self.bg = c,
            "surface" => self.surface = c,
            "ink" => self.ink = c,
            "muted" => self.muted = c,
            "hairline" => self.hairline = c,
            "accent" => self.accent = c,
            "success" => self.success = c,
            "warn" => self.warn = c,
            "danger" => self.danger = c,
            _ => {}
        }
    }
}

/// The nine palette token names, in display order — for a theme editor's UI rows
/// and for serializing the `[ui]` table.
pub const PALETTE_KEYS: &[&str] = &[
    "bg", "surface", "ink", "muted", "hairline", "accent", "success", "warn", "danger",
];

/// Parse `#rrggbb` or `#rrggbbaa` into a [`Color`]. The inverse of [`color_hex`].
pub fn parse_color(s: &str) -> Option<Color> {
    let s = s.strip_prefix('#')?;
    let byte = |i: usize| u8::from_str_radix(s.get(i..i + 2)?, 16).ok();
    match s.len() {
        6 => Some(Color::from_rgb8(byte(0)?, byte(2)?, byte(4)?)),
        8 => Some(Color::from_rgba8(
            byte(0)?,
            byte(2)?,
            byte(4)?,
            byte(6)? as f32 / 255.0,
        )),
        _ => None,
    }
}

/// Format a [`Color`] as `#rrggbb` (opaque) or `#rrggbbaa` (with alpha). The
/// inverse of [`parse_color`].
pub fn color_hex(c: Color) -> String {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    let (r, g, b, a) = (q(c.r), q(c.g), q(c.b), q(c.a));
    if a == 255 {
        format!("#{r:02x}{g:02x}{b:02x}")
    } else {
        format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
    }
}

/// The built-in dark/light choice. A convenience for apps that just want the two
/// shipped palettes; apps wanting a bespoke look construct their own [`Palette`]
/// and pass it straight to [`enter`]/[`scope`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeChoice {
    /// Dracula (dark) — the default.
    #[default]
    Dark,
    /// GitHub (light).
    Light,
}

impl ThemeChoice {
    /// The rime [`Palette`] for this choice.
    pub fn palette(self) -> Palette {
        match self {
            ThemeChoice::Dark => DRACULA,
            ThemeChoice::Light => GITHUB,
        }
    }

    /// The [`iced::Theme`] the built-in widgets follow — the rich built-in Dracula
    /// for dark, a GitHub-flavoured custom palette for light — kept in step with
    /// [`palette`](Self::palette).
    pub fn theme(self) -> Theme {
        match self {
            ThemeChoice::Dark => Theme::Dracula,
            ThemeChoice::Light => GITHUB.iced_theme("GitHub"),
        }
    }

    /// The other choice — handy for a toggle.
    pub fn toggled(self) -> Self {
        match self {
            ThemeChoice::Dark => ThemeChoice::Light,
            ThemeChoice::Light => ThemeChoice::Dark,
        }
    }
}

thread_local! {
    /// The palette in force for the current `view()` pass. Opened once at the top
    /// of `view()` via [`enter`]/[`scope`] and read by the (parameterless) widget
    /// helpers; `view()` is synchronous and single-threaded, so this is safe and
    /// keeps the helper signatures clean.
    static PALETTE: Cell<Palette> = const { Cell::new(GITHUB) };
}

/// The palette in force for the current render pass. Components call this; the
/// host sets it with [`enter`]/[`scope`].
pub fn tokens() -> Palette {
    PALETTE.with(|p| p.get())
}

/// An open palette scope. While it is alive [`tokens`] returns its palette; when
/// it drops the previous palette is restored (so nested scopes compose, and an
/// unwind can't leak a palette).
#[must_use = "the palette is only active while the Scope is held"]
pub struct Scope {
    prev: Palette,
}

impl Drop for Scope {
    fn drop(&mut self) {
        PALETTE.with(|p| p.set(self.prev));
    }
}

/// Make `palette` the active one until the returned [`Scope`] drops. Call this
/// once at the top of your `view()` and bind it (`let _scope = …`).
pub fn enter(palette: Palette) -> Scope {
    let prev = PALETTE.with(|p| p.replace(palette));
    Scope { prev }
}

/// Run `f` with `palette` active, restoring the previous one afterwards. The
/// closure form of [`enter`].
pub fn scope<T>(palette: Palette, f: impl FnOnce() -> T) -> T {
    let _scope = enter(palette);
    f()
}

/// Read a persisted [`ThemeChoice`] from `path` (the host owns the path).
/// Anything other than `light` — including a missing file — reads as [`Dark`].
///
/// [`Dark`]: ThemeChoice::Dark
pub fn load(path: &Path) -> ThemeChoice {
    match std::fs::read_to_string(path) {
        Ok(s) if s.trim() == "light" => ThemeChoice::Light,
        _ => ThemeChoice::Dark,
    }
}

/// Persist `choice` to `path`, creating the parent directory if needed. Errors are
/// swallowed — a theme preference is not worth failing a render over.
pub fn save(path: &Path, choice: ThemeChoice) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(
        path,
        match choice {
            ThemeChoice::Dark => "dark",
            ThemeChoice::Light => "light",
        },
    );
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
