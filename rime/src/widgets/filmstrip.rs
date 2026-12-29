//! A horizontal strip of selectable thumbnails, each with a caption and a badge.
//!
//! Reach for it for any ordered sequence the user picks from and reorders:
//! animation frames, pages, takes, steps in a recording. It is the "which one,
//! and in what order" control.
//!
//! Selection, ordering, and the current item all live with the caller — the kit
//! stays stateless. A strip renders what it is handed and reports clicks.

use crate::typography::text;
use iced::widget::{column, container, mouse_area, row, scrollable, Space};
use iced::{Border, Element, Length, Padding};

use crate::theme::{chrome, tokens};
use crate::widgets::checkerboard;
use crate::widgets::image_view::{self, Scaling, Texture};

/// Height of the image area. The width follows from each item's aspect ratio.
pub const DEFAULT_THUMBNAIL_HEIGHT: f32 = 72.0;
/// Bounds on the derived width, so an extreme aspect ratio cannot produce a
/// sliver or blow out the strip.
pub const MIN_THUMBNAIL_WIDTH: f32 = 40.0;
pub const MAX_THUMBNAIL_WIDTH: f32 = 140.0;

const CORNER: f32 = 5.0;
const CAPTION_SIZE: f32 = 10.0;
const BADGE_SIZE: f32 = 10.0;

/// One entry in the strip.
///
/// A borrowed texture plus two short strings: deliberately the kit's own shape,
/// not the caller's domain type.
///
/// The texture is borrowed rather than built here because a strip rebuilds on
/// every redraw, and uploading every thumbnail each time is what makes them
/// flicker or vanish. See [`Texture`].
pub struct Item<'a> {
    pub image: &'a Texture,
    /// Shown at the lower left — usually an index.
    pub caption: &'a str,
    /// Shown at the lower right, tinted. Usually a duration or a size.
    pub badge: Option<&'a str>,
    /// Draws the badge in the warning colour: something about this item needs
    /// attention without being an error.
    pub badge_warns: bool,
}

impl<'a> Item<'a> {
    pub fn new(image: &'a Texture, caption: &'a str) -> Self {
        Self {
            image,
            caption,
            badge: None,
            badge_warns: false,
        }
    }

    pub fn badge(mut self, badge: &'a str) -> Self {
        self.badge = Some(badge);
        self
    }

    pub fn warn(mut self, warns: bool) -> Self {
        self.badge_warns = warns;
        self
    }
}

/// How each item is drawn relative to the others.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct State {
    /// Part of the multi-selection: tinted fill.
    pub selected: bool,
    /// The single item being previewed: accent outline. Independent of
    /// `selected`, because "what I am looking at" and "what I am acting on" are
    /// different questions.
    pub current: bool,
}

/// A scrollable strip of thumbnails.
///
/// `on_select` is called with the index of a clicked item. The caller decides
/// what a click means — replace the selection, extend it, toggle it — because
/// that depends on modifier keys the kit does not see.
///
/// # Compared to raw iced
///
/// ```ignore
/// // raw iced: a scrollable, a row, and per item a mouse_area wrapping a
/// // stack of checkerboard + image + a caption row, each with its own border
/// // and fill style closure keyed off two booleans.
///
/// // rime
/// filmstrip(&items, |i| states[i], Message::Select)
/// ```
pub fn filmstrip<'a, M: 'a + Clone>(
    items: &[Item<'_>],
    state_of: impl Fn(usize) -> State,
    on_select: impl Fn(usize) -> M,
) -> Element<'a, M> {
    filmstrip_with(
        items,
        state_of,
        on_select,
        DEFAULT_THUMBNAIL_HEIGHT,
        Scaling::Smooth,
    )
}

/// The strip with an explicit thumbnail height and scaling — pixelated for pixel
/// art, taller for a coarse overview.
pub fn filmstrip_with<'a, M: 'a + Clone>(
    items: &[Item<'_>],
    state_of: impl Fn(usize) -> State,
    on_select: impl Fn(usize) -> M,
    thumbnail_height: f32,
    scaling: Scaling,
) -> Element<'a, M> {
    let (p, c) = (tokens(), chrome());

    if items.is_empty() {
        // center_y sets the height as well as the alignment, so it has to carry
        // the fixed height itself. Length::Fill here resolves against the
        // unbounded height a scrollable offers, and the empty strip then takes
        // its whole parent down with it.
        return container(text("No items").size(CAPTION_SIZE + 2.0).color(p.muted))
            .center_x(Length::Fill)
            .center_y(Length::Fixed(thumbnail_height + 34.0))
            .into();
    }

    let mut strip = row![].spacing(6);

    for (index, item) in items.iter().enumerate() {
        let state = state_of(index);
        let width = thumbnail_width(item.image, thumbnail_height);

        let thumbnail = container(checkerboard::behind_sized(
            // Half the default: at thumbnail scale the standard square reads as
            // noise rather than as a transparency cue.
            checkerboard::DEFAULT_SQUARE / 2.0,
            image_view::image_view::<M>(item.image, scaling),
        ))
        .width(Length::Fixed(width))
        .height(Length::Fixed(thumbnail_height))
        .clip(true)
        .style(move |_theme| container::Style {
            border: Border {
                color: if state.current { p.accent } else { p.hairline },
                width: if state.current { 2.0 } else { 1.0 },
                radius: c.corner(CORNER).into(),
            },
            ..container::Style::default()
        });

        let badge: Element<'_, M> = match item.badge {
            Some(badge) => text(badge.to_string())
                .size(BADGE_SIZE)
                .color(if item.badge_warns { p.warn } else { p.ink })
                .into(),
            None => Space::new().into(),
        };

        let caption = row![
            text(item.caption.to_string())
                .size(CAPTION_SIZE)
                .color(p.muted),
            Space::new().width(Length::Fill),
            badge,
        ]
        .spacing(4)
        .width(Length::Fixed(width));

        let cell = container(column![thumbnail, caption].spacing(3))
            .padding(Padding::from(4))
            .style(move |_theme| container::Style {
                background: state.selected.then(|| {
                    iced::Color {
                        a: 0.22,
                        ..p.accent
                    }
                    .into()
                }),
                border: Border {
                    radius: c.corner(CORNER + 2.0).into(),
                    ..Border::default()
                },
                ..container::Style::default()
            });

        strip = strip.push(mouse_area(cell).on_press(on_select(index)));
    }

    scrollable(container(strip).padding(Padding::from([6, 4])))
        .direction(scrollable::Direction::Horizontal(
            scrollable::Scrollbar::new().width(6).scroller_width(6),
        ))
        .width(Length::Fill)
        .into()
}

/// Width implied by an item's aspect ratio, clamped.
///
/// Public because a caller sizing a drop indicator or an insertion marker needs
/// the same number, and re-deriving it is how the two drift apart.
pub fn thumbnail_width(image: &Texture, height: f32) -> f32 {
    if image.height() == 0 || image.width() == 0 {
        return height;
    }
    let ratio = image.width() as f32 / image.height() as f32;
    (height * ratio).clamp(MIN_THUMBNAIL_WIDTH, MAX_THUMBNAIL_WIDTH)
}
