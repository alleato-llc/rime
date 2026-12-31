//! The *shape* of the kit's controls, beside the palette's colors: how a
//! surface's edge is drawn, how round its corners are, and what a title bar is
//! painted with.
//!
//! Most themes never touch this. The default, [`Chrome::SOFT`], is the house
//! look (rounded corners, hairlines, soft shadows). The retro palettes come
//! with a chrome of their own, because Windows 95 in soft rounded boxes is only
//! a gray theme: its character is the square corners and the bevels.
//!
//! It travels like the palette and the fonts do: the host opens it at the top
//! of `view()` with [`enter_chrome`], and components read it with [`chrome`]
//! *as they are built*, never when they draw (iced may draw after the scope has
//! closed).
//!
//! ```ignore
//! let _palette = theme::enter(palette);
//! let _chrome = theme::enter_chrome(Chrome::for_theme(name));
//! ```
//!
//! A host that skips the second line gets a retro theme's colors in the house
//! shape, which is a complete and readable look too.

use std::cell::Cell;

use iced::{Border, Color, Shadow};

/// How surfaces are shaped. See the [module](self) docs.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Chrome {
    /// How the edge of a control or a panel is drawn.
    pub edges: Edges,
    /// What a title bar is painted with; `None` is the window's own
    /// background, as in the house look.
    pub title: Option<TitlePaint>,
}

/// How the edge of a surface is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Edges {
    /// The house look: rounded, hairline-bordered, softly shadowed.
    #[default]
    Soft,
    /// A crisp line in the palette's `hairline`, no shadow.
    Frame(Frame),
    /// The four-tone 3D bevel of classic Windows, square-cornered.
    Bevel(Bevel),
}

/// A line around everything: System 7's black one, or XP Luna's soft one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    /// The most a panel's corners are rounded.
    pub radius: f32,
    /// The same for what is typed into, square in XP beside its rounded groups.
    pub field_radius: f32,
    /// The same for push buttons, which System 7 rounds though its windows
    /// are square.
    pub button_radius: f32,
    /// Whether what is pressed or chosen is drawn inverted (System 7's only
    /// way to show it), rather than in a quiet fill.
    pub invert: bool,
    /// What typed-into fields are filled with.
    pub field: Color,
    /// The line around them while they are not focused.
    pub field_line: Color,
    /// The line around a push button.
    pub button_line: Color,
    /// A check mark, and a progress bar in the accent color: green in XP.
    pub mark: Color,
}

/// The tones of a bevel, from the lit edge to the dark one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bevel {
    /// The outer top-left line of something raised.
    pub highlight: Color,
    /// The line inside it.
    pub light: Color,
    /// The inner bottom-right line.
    pub shadow: Color,
    /// The outer bottom-right line.
    pub dark: Color,
    /// What push buttons are filled with.
    pub face: Color,
    /// What typed-into fields are filled with.
    pub field: Color,
}

/// What a title bar is painted with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TitlePaint {
    /// The color at the left end.
    pub from: Color,
    /// The color at the right end; the same as `from` for a flat bar.
    pub to: Color,
    /// The title's own color, and the stripes'.
    pub ink: Color,
    /// System 7's lines across the bar, broken by the title and the buttons.
    pub stripes: bool,
    /// XP's glass: colors from the top of the bar (0) to its bottom (1), at most
    /// eight, painted in place of `from` and `to`. Empty for none.
    pub glass: &'static [(f32, Color)],
    /// Where the title and the window's buttons go.
    pub layout: TitleLayout,
    /// How round the top corners of a window under this bar are. Its bottom ones
    /// are square.
    pub radius: f32,
    /// What the window's buttons are painted with; `None` is as the push buttons
    /// are.
    pub buttons: Option<TitleButtons>,
}

/// Where a title bar's title and buttons go, and what the buttons look like. Only
/// the buttons rime draws: the system's own stay where the system has them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TitleLayout {
    /// The house look, after macOS: close, minimize and zoom at the left, the title
    /// centred.
    #[default]
    Leading,
    /// Windows: the title at the left, and minimize, maximize and close at the
    /// right.
    Trailing,
    /// The classic Mac: close at the left and zoom at the right, the title centred.
    /// System 7 had no minimize; an app that has one gets it beside zoom, where
    /// Mac OS 8 put its own.
    Split,
}

/// The colors of the buttons in a title bar, where they are not the push buttons'.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TitleButtons {
    /// The fill of minimize and zoom.
    pub face: Color,
    /// The fill of close.
    pub close: Color,
    /// The glyphs, and the line around each button.
    pub ink: Color,
}

impl Chrome {
    /// The house look, and the default.
    pub const SOFT: Chrome = Chrome {
        edges: Edges::Soft,
        title: None,
    };

    /// The chrome that goes with a built-in theme, by its name in
    /// [`builtin_themes`](super::builtin_themes). [`Chrome::SOFT`] for a theme
    /// that has none of its own, and for a name it does not know, so a host can
    /// pass whatever its picker holds.
    pub fn for_theme(name: &str) -> Chrome {
        match name {
            "Windows 95" => super::palettes::WINDOWS_95_CHROME,
            "Windows 98" => super::palettes::WINDOWS_98_CHROME,
            "Windows 2000" => super::palettes::WINDOWS_2000_CHROME,
            "Windows XP" => super::palettes::WINDOWS_XP_CHROME,
            "System 7" => super::palettes::SYSTEM_7_CHROME,
            _ => Chrome::SOFT,
        }
    }

    /// Where a title bar's title and buttons go.
    pub fn title_layout(self) -> TitleLayout {
        self.title.map(|title| title.layout).unwrap_or_default()
    }

    /// Whether this is the house look.
    pub fn is_soft(self) -> bool {
        self.edges == Edges::Soft
    }

    /// The corner radius to use where the house look has `house`.
    pub fn corner(self, house: f32) -> f32 {
        match self.edges {
            Edges::Soft => house,
            Edges::Frame(frame) => house.min(frame.radius),
            Edges::Bevel(_) => 0.0,
        }
    }

    /// [`corner`](Self::corner), for a push button.
    pub fn button_corner(self, house: f32) -> f32 {
        match self.edges {
            Edges::Soft => house,
            Edges::Frame(frame) => house.min(frame.button_radius),
            Edges::Bevel(_) => 0.0,
        }
    }

    /// The radius of something the house look makes a circle or a capsule (a
    /// knob, a pill): still round wherever corners are rounded at all, square
    /// where they are not. Capping it, as [`corner`](Self::corner) does, would
    /// leave it neither.
    pub fn round(self, house: f32) -> f32 {
        if self.corner(1.0) > 0.0 {
            house
        } else {
            0.0
        }
    }

    /// The border of a surface that is also wrapped in
    /// [`edged`](crate::widgets::edged): the house one with this chrome's
    /// corners, and no line under a bevel, which `edged` draws instead.
    pub fn border(self, house: Border) -> Border {
        Border {
            radius: self.corner(house.radius.top_left).into(),
            width: match self.edges {
                Edges::Bevel(_) => 0.0,
                _ => house.width,
            },
            ..house
        }
    }

    /// [`border`](Self::border), for something typed into: `quiet` where it does
    /// not have the focus, which is when the chrome colors its line.
    pub fn field_border(self, house: Border, quiet: bool) -> Border {
        match self.edges {
            Edges::Frame(frame) => Border {
                color: if quiet { frame.field_line } else { house.color },
                radius: house.radius.top_left.min(frame.field_radius).into(),
                ..house
            },
            _ => self.border(house),
        }
    }

    /// The border of a small part that is *not* wrapped (a swatch, a tooltip):
    /// the house one with this chrome's corners, its line kept.
    pub fn outline(self, house: Border) -> Border {
        Border {
            radius: self.corner(house.radius.top_left).into(),
            ..house
        }
    }

    /// `house`, or none: nothing retro casts a soft shadow.
    pub fn shadow(self, house: Shadow) -> Shadow {
        if self.is_soft() {
            house
        } else {
            Shadow::default()
        }
    }

    /// The fill of something typed into or read from, where the house look has
    /// `house`: a sunken white well on a gray window.
    pub fn field(self, house: Color) -> Color {
        match self.edges {
            Edges::Soft => house,
            Edges::Frame(frame) => frame.field,
            Edges::Bevel(bevel) => bevel.field,
        }
    }

    /// The fill of something that stands up from the window, where the house
    /// look has `house`.
    pub fn face(self, house: Color) -> Color {
        match self.edges {
            Edges::Soft => house,
            Edges::Frame(frame) => frame.field,
            Edges::Bevel(bevel) => bevel.face,
        }
    }
}

thread_local! {
    /// The chrome in force for the current `view()` pass.
    static CHROME: Cell<Chrome> = const { Cell::new(Chrome::SOFT) };
}

/// The chrome in force for the current render pass.
pub fn chrome() -> Chrome {
    CHROME.with(|c| c.get())
}

/// An open chrome scope: while it is alive [`chrome`] returns its chrome; when
/// it drops the previous one is back.
#[must_use = "the chrome is only active while the ChromeScope is held"]
pub struct ChromeScope {
    prev: Chrome,
}

impl Drop for ChromeScope {
    fn drop(&mut self) {
        CHROME.with(|c| c.set(self.prev));
    }
}

/// Make `chrome` the active one until the returned [`ChromeScope`] drops. Call
/// it at the top of `view()`, beside the palette's [`enter`](super::enter), and
/// bind it.
pub fn enter_chrome(chrome: Chrome) -> ChromeScope {
    let prev = CHROME.with(|c| c.replace(chrome));
    ChromeScope { prev }
}

#[cfg(test)]
#[path = "chrome_tests.rs"]
mod tests;
