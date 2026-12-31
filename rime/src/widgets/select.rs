//! A dropdown (single-select) in the house style: a rounded, padded pick list
//! whose right edge carries an accent cap with up/down chevrons, the shape of
//! a native popup button. Screens write
//! `select(options, selected, Message::Pick)` instead of restyling a pick list.
//!
//! The chevrons come from [`crate::icons`], so the host must have loaded
//! [`crate::icons::FONT_BYTES`].

use std::borrow::Borrow;

use iced::widget::{container, opaque, pick_list, stack, PickList, Space};
use iced::{Alignment, Border, Element, Length, Padding, Pixels, Theme};

use super::edge::{down_arrow, edged, Surface};
use crate::theme::{chrome, dropdown_style, on_fill, tokens, Edges};

/// Side of the square cap, in logical pixels.
const CAP: f32 = 18.0;
/// Gap between the cap and the field's right edge.
const CAP_INSET: f32 = 6.0;

/// A [`select`] under construction. It is a pick list plus the cap drawn over
/// its right edge, which is why it is its own type rather than a bare
/// `PickList`: chain [`width`](Self::width) /
/// [`placeholder`](Self::placeholder) / [`text_size`](Self::text_size), then
/// let it convert into an `Element`.
pub struct Select<'a, T, L, V, M>
where
    T: ToString + PartialEq + Clone,
    L: Borrow<[T]> + 'a,
    V: Borrow<T> + 'a,
    M: Clone,
{
    list: PickList<'a, T, L, V, M, Theme>,
    width: Length,
    disabled: bool,
}

/// A styled dropdown over `options`, showing `selected`, emitting
/// `on_select(choice)` when the selection changes.
///
/// # Compared to raw iced
///
/// ```ignore
/// // raw iced — a pick list has one glyph for a handle, so a capped popup
/// // button is a stack you assemble (and keep click-through) yourself
/// stack![
///     pick_list(options, selected, Message::Pick).handle(Handle::None).padding(..).style(..),
///     container(/* accent square + chevrons */).align_right(Length::Fill).center_y(Length::Fill),
/// ]
///
/// // rime
/// select(options, selected, Message::Pick)
/// ```
pub fn select<'a, T, L, V, M>(
    options: L,
    selected: Option<V>,
    on_select: impl Fn(T) -> M + 'a,
) -> Select<'a, T, L, V, M>
where
    T: ToString + PartialEq + Clone + 'a,
    L: Borrow<[T]> + 'a,
    V: Borrow<T> + 'a,
    M: Clone,
{
    let list = pick_list(options, selected, on_select)
        // The cap replaces the built-in handle; the right padding keeps
        // the label clear of it.
        .handle(pick_list::Handle::None)
        .padding(Padding {
            top: 6.0,
            bottom: 6.0,
            left: 10.0,
            right: CAP + CAP_INSET * 2.0,
        })
        .style(dropdown_style(chrome()));
    let list = match crate::typography::fonts().body {
        Some(font) => list
            .font(font)
            .text_shaping(crate::typography::shaping(font)),
        None => list,
    };
    Select {
        list,
        width: Length::Shrink,
        disabled: false,
    }
}

impl<'a, T, L, V, M> Select<'a, T, L, V, M>
where
    T: ToString + PartialEq + Clone + 'a,
    L: Borrow<[T]> + 'a,
    V: Borrow<T> + 'a,
    M: Clone,
{
    /// Set the width. Defaults to `Length::Shrink` (as wide as its label).
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Text shown while nothing is selected.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.list = self.list.placeholder(placeholder);
        self
    }

    /// Shown but not chosen from: its text and cap greyed, and a click
    /// opens nothing. For a setting that does not apply just now.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Set the label text size.
    pub fn text_size(mut self, size: impl Into<Pixels>) -> Self {
        self.list = self.list.text_size(size);
        self
    }
}

impl<'a, T, L, V, M> From<Select<'a, T, L, V, M>> for Element<'a, M>
where
    T: ToString + PartialEq + Clone + 'a,
    L: Borrow<[T]> + 'a,
    V: Borrow<T> + 'a,
    M: Clone + 'a,
{
    fn from(select: Select<'a, T, L, V, M>) -> Self {
        let (p, c) = (tokens(), chrome());
        let disabled = select.disabled;
        let (cap_fill, chevrons) = if disabled {
            (p.fill(2.6), p.muted)
        } else {
            (p.accent, on_fill(p.accent))
        };
        // Under a bevel the cap is a small push button, gray like the others.
        let (cap_fill, chevrons) = match c.edges {
            Edges::Bevel(bevel) => (bevel.face, if disabled { p.muted } else { p.ink }),
            _ => (cap_fill, chevrons),
        };
        // The glyph's text box is the cap's own width with the glyph centred
        // in it, so the chevrons stay centred whatever size they are drawn at.
        let glyph: Element<'a, M> = if c.is_soft() {
            crate::icons::icon(crate::icons::glyph::CHEVRONS_UP_DOWN)
                .size(13)
                .width(Length::Fixed(CAP))
                .align_x(iced::alignment::Horizontal::Center)
                .align_y(iced::alignment::Vertical::Center)
                .color(chevrons)
                .into()
        } else {
            down_arrow(chevrons)
        };
        let cap = container(glyph)
            .center(Length::Fixed(CAP))
            .style(move |_theme| container::Style {
                background: Some(cap_fill.into()),
                border: Border {
                    radius: c.corner(5.0).into(),
                    ..Border::default()
                },
                ..container::Style::default()
            });
        // The cap layer only draws: it has no mouse interaction of its own,
        // so the stack hands every press through to the pick list beneath,
        // including presses on the cap.
        // The list fills the stack when a width was asked for; left at Shrink
        // it sizes to its label and the stack follows it.
        let list_width = match select.width {
            Length::Shrink => Length::Shrink,
            _ => Length::Fill,
        };
        let mut list = select.list.width(list_width);
        if disabled {
            list = list.style(move |theme, _status| pick_list::Style {
                text_color: p.muted,
                ..dropdown_style(c)(theme, pick_list::Status::Active)
            });
        }
        let mut layers = stack![
            list,
            container(edged(cap, Surface::Raised))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Alignment::End)
                .align_y(Alignment::Center)
                .padding(Padding::default().right(CAP_INSET)),
        ];
        if disabled {
            // A layer over it all that takes every press, so the list
            // beneath never opens.
            layers = layers.push(opaque(
                Space::new().width(Length::Fill).height(Length::Fill),
            ));
        }
        edged(layers.width(select.width), Surface::Sunken)
    }
}
