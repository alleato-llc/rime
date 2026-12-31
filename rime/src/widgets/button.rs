//! Rounded buttons in the house style. These are the answer to "I don't want to
//! customize each button" — the corner radius, padding, and label size live here
//! once, so a screen writes `button::primary("Run", Message::Run)` and never
//! repeats `.padding(..).style(rounded(..))`. For a button whose content isn't a
//! plain label (an icon column, a different size) reach for [`crate::theme::rounded`]
//! directly.
//!
//! # Compared to raw iced
//!
//! ```ignore
//! // raw iced — size, padding, and house style re-specified at every call
//! button(text("Run").size(13))
//!     .on_press(Message::Run)
//!     .padding([7, 16])
//!     .style(rounded(button::primary))
//!
//! // rime
//! button::primary("Run", Message::Run)
//! ```
//!
//! Generic over the message type so the set is reusable for any `M`; the press
//! message is cloned by iced on each press, hence the `Clone` bound.

use crate::typography::text;
use iced::widget::{button, container};
use iced::{Element, Length, Padding, Theme};

use super::edge::{pressed_edge, Surface};
use crate::theme::{chrome, on_fill, rounded, tokens, Chrome, Edges, Palette};

type BaseStyle = fn(&Theme, button::Status) -> button::Style;

/// A push button in the house style, or the active
/// [`Chrome`](crate::theme::Chrome)'s. It is iced's button with the edge the
/// chrome gives it, which is why it is its own type; chain
/// [`width`](Self::width), [`padding`](Self::padding) and the rest as on
/// iced's, then let it convert into an `Element`.
pub struct Button<'a, M> {
    inner: button::Button<'a, M>,
    width: Length,
    height: Length,
    padding: Padding,
    /// The edge a bevelled chrome draws; `None` for the borderless kinds.
    edge: Option<Surface>,
    enabled: bool,
}

impl<'a, M: Clone + 'a> Button<'a, M> {
    fn new(content: impl Into<Element<'a, M>>, on_press: M) -> Self {
        Self {
            inner: button::Button::new(content).on_press(on_press),
            width: Length::Shrink,
            height: Length::Shrink,
            padding: button::DEFAULT_PADDING,
            edge: None,
            enabled: true,
        }
    }

    fn edge(mut self, edge: Surface) -> Self {
        self.edge = Some(edge);
        self
    }

    /// What pressing it sends.
    pub fn on_press(self, message: M) -> Self {
        self.on_press_maybe(Some(message))
    }

    /// What pressing it sends; `None` disables it.
    pub fn on_press_maybe(mut self, message: Option<M>) -> Self {
        self.enabled = message.is_some();
        self.inner = self.inner.on_press_maybe(message);
        self
    }

    /// [`on_press`](Self::on_press), the message made when it is pressed.
    pub fn on_press_with(mut self, message: impl Fn() -> M + 'a) -> Self {
        self.enabled = true;
        self.inner = self.inner.on_press_with(message);
        self
    }

    /// Set the width.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Set the height.
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// Set the room around the label.
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Whether a label too long for the button is cut off at its edge.
    pub fn clip(mut self, clip: bool) -> Self {
        self.inner = self.inner.clip(clip);
        self
    }

    /// A style of the caller's own, in place of the kit's and of any edge the
    /// chrome would add.
    pub fn style(mut self, style: impl Fn(&Theme, button::Status) -> button::Style + 'a) -> Self {
        self.edge = None;
        self.inner = self.inner.style(style);
        self
    }
}

impl<'a, M: Clone + 'a> From<Button<'a, M>> for Element<'a, M> {
    fn from(b: Button<'a, M>) -> Self {
        let ring = match chrome().edges {
            Edges::Frame(frame) if frame.invert && b.edge == Some(Surface::Default) => Some(frame),
            _ => None,
        };
        let inner = b.inner.width(b.width).height(b.height);
        let Some(frame) = ring else {
            let inner = inner.padding(b.padding);
            return match b.edge {
                Some(edge) => pressed_edge(inner, edge, b.enabled),
                None => inner.into(),
            };
        };
        // System 7's ring around the button Enter would press. It takes its room from
        // the button's own padding, so the whole is as large as in any other theme.
        let less = |side: f32| (side - RING).max(0.0);
        let inside = |length| match length {
            Length::Fixed(length) => Length::Fixed(less(length)),
            _ => length,
        };
        let inner = inner
            .width(match b.width {
                Length::Fixed(_) => Length::Fill,
                width => width,
            })
            .height(inside(inside(b.height)))
            .padding(Padding {
                top: less(b.padding.top),
                right: less(b.padding.right),
                bottom: less(b.padding.bottom),
                left: less(b.padding.left),
            });
        container(inner)
            .padding(RING)
            .width(b.width)
            .style(move |_theme| container::Style {
                border: iced::Border {
                    color: frame.button_line,
                    width: RING - 1.0,
                    radius: (frame.button_radius + RING - 1.0).into(),
                },
                ..container::Style::default()
            })
            .into()
    }
}

/// The room System 7's ring takes on each side: three pixels, and one between it and
/// the button.
const RING: f32 = 4.0;

/// What a button is for, which a retro chrome shows by its edge or its label:
/// those systems had one color of button.
#[derive(Clone, Copy, PartialEq)]
enum Role {
    Primary,
    Neutral,
    Danger,
}

/// A push button's style in a chrome other than the house one.
fn retro(p: Palette, chrome: Chrome, role: Role, status: button::Status) -> button::Style {
    let pressed = status == button::Status::Pressed;
    let mut style = button::Style {
        background: Some(chrome.face(p.surface).into()),
        text_color: match (status, role) {
            (button::Status::Disabled, _) => p.muted,
            (_, Role::Danger) => p.danger,
            _ => p.ink,
        },
        ..button::Style::default()
    };
    if let Edges::Frame(frame) = chrome.edges {
        // System 7 has its ring instead.
        let marked = role == Role::Primary && !frame.invert;
        style.border = iced::Border {
            color: if marked { p.accent } else { frame.button_line },
            width: if marked { 2.0 } else { 1.0 },
            radius: frame.button_radius.into(),
        };
        if pressed && frame.invert {
            style.background = Some(p.ink.into());
            style.text_color = on_fill(p.ink);
        } else if pressed || (status == button::Status::Hovered && !frame.invert) {
            style.background = Some(p.fill(if pressed { 2.0 } else { 0.5 }).into());
        }
    }
    style
}

/// A labelled push button: `house`'s style, or the chrome's for its `role`.
fn push<'a, M: Clone + 'a>(
    label: &str,
    on_press: M,
    role: Role,
    house: impl Fn(&Theme, button::Status) -> button::Style + 'a,
) -> Button<'a, M> {
    let (p, chrome) = (tokens(), chrome());
    let b = Button::new(text(label.to_string()).size(13), on_press)
        .padding([7, 16])
        .style(move |theme, status| {
            if chrome.is_soft() {
                house(theme, status)
            } else {
                retro(p, chrome, role, status)
            }
        });
    b.edge(if role == Role::Primary {
        Surface::Default
    } else {
        Surface::Raised
    })
}

/// The primary call-to-action.
pub fn primary<'a, M: Clone + 'a>(label: &str, on_press: M) -> Button<'a, M> {
    push(
        label,
        on_press,
        Role::Primary,
        rounded(button::primary as BaseStyle),
    )
}

/// A neutral secondary action: a quiet gray fill with an `ink` label, drawn
/// from the palette (SwiftUI's default `.bordered` look). The fill is
/// [`Palette::fill`](crate::theme::Palette::fill), so it stays a soft step
/// from `surface` in every theme instead of the heavy mid-gray iced derives.
pub fn secondary<'a, M: Clone + 'a>(label: &str, on_press: M) -> Button<'a, M> {
    let p = tokens();
    push(label, on_press, Role::Neutral, move |_theme, status| {
        let weight = match status {
            button::Status::Hovered | button::Status::Pressed => 2.0,
            _ => 1.4,
        };
        button::Style {
            background: Some(p.fill(weight).into()),
            text_color: if matches!(status, button::Status::Disabled) {
                p.muted
            } else {
                p.ink
            },
            border: iced::Border {
                radius: 8.0.into(),
                ..iced::Border::default()
            },
            ..button::Style::default()
        }
    })
}

/// A standard action that looks like the inputs beside it: a raised fill, a
/// `hairline` border and an `ink` label (an AppKit push button). Reach for it
/// over [`secondary`] when the button sits in a form next to fields, as a
/// browse button does.
pub fn bordered<'a, M: Clone + 'a>(label: &str, on_press: M) -> Button<'a, M> {
    let p = tokens();
    push(label, on_press, Role::Neutral, move |_theme, status| {
        let pressed = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: Some(if pressed { p.fill(2.0) } else { p.raised() }.into()),
            text_color: if matches!(status, button::Status::Disabled) {
                p.muted
            } else {
                p.ink
            },
            border: iced::Border {
                color: p.hairline,
                width: 1.0,
                radius: 8.0.into(),
            },
            ..button::Style::default()
        }
    })
}

/// A destructive action (Delete, Stop).
pub fn danger<'a, M: Clone + 'a>(label: &str, on_press: M) -> Button<'a, M> {
    push(
        label,
        on_press,
        Role::Danger,
        rounded(button::danger as BaseStyle),
    )
}

/// A quiet, borderless action (Cancel, Back).
pub fn ghost<'a, M: Clone + 'a>(label: &str, on_press: M) -> Button<'a, M> {
    Button::new(text(label.to_string()).size(13), on_press)
        .padding([7, 16])
        .style(rounded(button::text))
}

/// A compact [`ghost`] — same borderless text style, tight padding. For a cluster
/// of single-glyph controls (a card's `+` / `−` / `×`) so they read as one group
/// instead of spaced-out words.
pub fn ghost_compact<'a, M: Clone + 'a>(label: &str, on_press: M) -> Button<'a, M> {
    Button::new(text(label.to_string()).size(13), on_press)
        .padding([4, 7])
        .style(rounded(button::text))
}

/// A borderless **icon button** — a single [`crate::icons`] glyph in the icon
/// font, ghost-styled (for toolbar affordances, a panel's close ×, …). The host
/// must have loaded [`crate::icons::FONT_BYTES`] at startup for the glyph to
/// resolve. Square-ish padding so it reads as an icon, not a text label.
pub fn icon<'a, M: Clone + 'a>(glyph: char, on_press: M) -> Button<'a, M> {
    Button::new(crate::icons::icon(glyph).size(16), on_press)
        .padding([6, 8])
        .style(rounded(button::text))
}
