# rime

A small, consistent component kit on top of [iced](https://iced.rs) — an
opinionated convenience layer (a facade) that trades iced's full flexibility for
consistency and a fraction of the call-site boilerplate.

`rime` is the answer to "I don't want to style every button." The corner radius,
padding, surface colors, and text sizes live in one place, so a screen writes
`button::primary("Run", Message::Run)` and never repeats `.padding(..).style(..)`.
Components are pure builders — generic over your `Message` type, returning
`iced::Element`s — that hold no state and know nothing about your domain.

```toml
[dependencies]
rime = { path = "../rime" } # or a version, once published
```

## Quickstart

Open a palette once per render, then build from the components. They read the
active palette themselves, so call sites stay clean:

```rust
use rime::theme::{self, ThemeChoice};
use rime::widgets::{button, card, header_row, stat};

fn view(&self) -> iced::Element<'_, Message> {
    // Open the palette for this whole render pass; it restores on drop.
    let _scope = theme::enter(self.theme_choice.palette());

    card(iced::widget::column![
        header_row("Dashboard", ""),
        stat("p50", "12 ms".to_string()),
        button::primary("Refresh", Message::Refresh),
    ]).into()
}

// and wire the iced theme for the built-in widgets:
fn theme(&self) -> iced::Theme { self.theme_choice.theme() }
```

## rime vs. raw iced

Every rime component is a thin builder over the exact iced you'd otherwise write
by hand — it just writes the styling, padding, and sizing once so your call sites
don't. The point is the diff:

**A button.** Raw iced makes you re-specify size, padding, and style at every call:

```rust
// raw iced
use iced::widget::{button, text};
button(text("Run").size(13))
    .on_press(Message::Run)
    .padding([7, 16])
    .style(rounded(button::primary))   // your own house style fn, threaded everywhere

// rime
use rime::widgets::button;
button::primary("Run", Message::Run)
```

**A card surface.** The raw version is a style closure you copy-paste onto every
container; rime bakes the border, radius, shadow, and palette-aware surface in:

```rust
// raw iced
use iced::widget::container;
use iced::{Border, Shadow};
container(content)
    .padding(16)
    .style(|_| container::Style {
        background: Some(surface.into()),
        border: Border { color: hairline, width: 1.0, radius: 12.0.into() },
        shadow: Shadow { /* offset, blur, palette-aware alpha … */ },
        ..Default::default()
    })

// rime
use rime::widgets::card;
card(content)
```

**A stat readout.** A big number over a muted caption — two `text`s, two sizes,
two palette colors, one `column`:

```rust
// raw iced
use iced::widget::{column, text};
column![
    text(value).size(22).color(ink),
    text(label).size(12).color(muted),
].spacing(2)

// rime
use rime::widgets::stat;
stat("p50", "12 ms".to_string())
```

The trade is deliberate: rime **narrows** iced's API. When a component's fixed
sizing/style is wrong for a call site, drop back to raw iced (or reach for the
lower-level seam the component is built on — `theme::rounded`, `theme::tokens`) —
rime returns plain `iced::Element`s, so the two compose freely in the same tree.
`iced` is re-exported as `rime::iced` so dependents pin one version.

## The palette channel

Components draw with nine semantic tokens — `bg`, `surface`, `ink`, `muted`,
`hairline`, `accent`, `success`, `warn`, `danger` — more than iced's five-slot
`Palette` carries. Rather than thread the palette through every call, the host
opens it once with `theme::enter` (RAII) or `theme::scope` (closure); components
read the active one via `theme::tokens()`. `view()` is synchronous and
single-threaded, so the channel is a thread-local: set by the host, only ever read
by components.

`rime` owns the theming *system* and ships defaults (`DRACULA`, `GITHUB`); your app
overrides the *content* — construct your own `Palette`, pick which is active, and
choose where the choice persists (`theme::load` / `theme::save` take the path).
The token *vocabulary* is fixed: that is exactly what lets a component render
correctly under any palette.

### Looking native on macOS

`MACOS_LIGHT` / `MACOS_DARK` are Apple's system colors (window gray, white or
dark content, system blue). For the rest of the look, build the iced theme with
`Palette::surface_theme(name)` instead of `iced_theme`: inputs and dropdowns
then take the `surface` fill with a `hairline` border, like AppKit / SwiftUI
form fields, rather than iced's derived gray wells. The host paints its own
window background with the `bg` token in exchange. Use `button::bordered` for
standard actions beside fields, and follow the OS appearance with `iced::system::theme()` and
`theme_changes()` (katydid's GUI is the worked example).

The window itself is the `native` feature (`rime::native`, no-ops off
macOS): `window_settings` for a transparent, full-size content window with
the traffic lights over it, `apply_material` for the system window-background
material behind the content, `set_dock_icon`, and `TRAFFIC_LIGHTS` for the
header to leave clear. The `app-icon` feature (`rime::app_icon`) draws the
window icon, the Dock PNG and a header mark from one SVG. None of it shows in
a headless render: run the app and look.

### Shades between the tokens

Controls need a few colors the nine tokens do not name: a recessed track, a
raised control, a label on a filled button. Rather than each widget inventing
one, they share three derivations, public so a host's own composites match:

- `Palette::fill(weight)` — a quiet neutral step from `surface` (tracks,
  secondary buttons); a larger `weight` for hover or a stronger step.
- `Palette::raised()` — the fill of a control lifted off `surface`: `surface`
  itself on a light palette, lightened on a dark one, where a shadow cannot
  show elevation.
- `theme::on_fill(color)` — white or near-black for a label on a filled shape,
  chosen so saturated fills such as system blue take white.

### Choosing which themes your app offers

rime ships a catalog; what a person can pick from is your app's decision. Write
the list down, and give that to your picker:

```rust
use rime::theme::BuiltinTheme;

/// The themes this app offers, the first being the default.
const OFFERED: &[BuiltinTheme] = &[
    BuiltinTheme::Dracula,
    BuiltinTheme::GitHubLight,
    BuiltinTheme::Windows95,
];

// at startup: what was saved, if it is still offered, else the first
let theme = BuiltinTheme::saved(&saved_name, OFFERED);

// at the top of view(): its colors and its shape, together
let _theme = self.theme.enter();

// in the settings screen
select(OFFERED, Some(self.theme), Message::Theme)
```

Save `theme.name()`. A theme added to rime later stays out of the app until it is
listed. Looping over `builtin_themes()` or `BuiltinTheme::ALL` does the opposite:
it offers whatever rime ships, today's and tomorrow's.

### Retro themes, and the chrome channel

`Windows 95`, `Windows 98`, `Windows 2000`, `Windows XP` and `System 7` have the
systems' own default colors. (XP and 7 with the classic theme switched on looked
like 2000.) Their character is shape as much as color, so each has a `Chrome`
beside its `Palette`: bevels or frames in place of soft shadows, square corners,
white fields sunk into a gray window, and a painted title bar with the title and
the window's buttons where that system had them. `BuiltinTheme::enter` opens both.
By hand:

```rust
let _palette = theme::enter(palette);
let _chrome = theme::enter_chrome(Chrome::for_theme(name));
```

Without the second line a retro theme is its colors in the house shape. Every
other theme's chrome is `Chrome::SOFT`, the house look, and the default. A
composite of your own follows along with `edged(content, Surface::Raised)` and
`theme::chrome().border(..)`. Build the iced theme with `surface_theme`. Widgets
you style yourself keep your style; for a `scrollable` use `widgets::scroll`, or
`theme::scroll_style()` on your own.

A theme does not choose the fonts. The `retro-fonts` feature embeds two that suit
(45 KB): W95FA for Windows 95 and 98, and Sysfont for System 7. Load
`typography::retro::FONT_BYTES`, then beside the theme:

```rust
let _fonts = typography::enter(typography::retro::fonts_for(theme));
```

Windows 2000 and XP name Tahoma and Trebuchet, which are not free to embed: Windows
and macOS have them, and elsewhere another sans-serif stands in. The embedded two are
by Alina Sava, under the SIL Open Font License; ship its text
(`rime/src/assets/retro/OFL.txt`) with an app that uses them. They have few
characters beyond Western European ones, and what they lack is drawn in another font.

### Beyond the palette: a user-theme registry

For an app that ships several named themes and lets users add their own, `theme`
also provides the domain-free *machinery* so you don't reinvent it:

- `parse_color` / `color_hex` — `#rrggbb`(`aa`) ↔ `Color`.
- `Palette::color(key)` / `set(key, c)` + `PALETTE_KEYS` — read/write tokens by name
  (for a theme-editor's rows and `[ui]` serialization).
- `ThemeRegistry<T>` + the `NamedTheme` trait — built-ins plus user themes saved as
  TOML in a directory *you* own: list, resolve-by-name, save/delete/import/export,
  `is_builtin`. It delegates parsing (a `parse` fn you pass) and serialization
  (`NamedTheme::to_toml`) to you, so it's generic over *your* theme type — whether
  that's a palette plus syntax colors, or just a palette.
- `builtin_themes()` + the named palette consts (`DRACULA`, `NORD`, `GRUVBOX_DARK`,
  `SOLARIZED_DARK`, `SOLARIZED_LIGHT`, `GITHUB`, `NEON_NIGHTS`, `PHOSPHOR`,
  `MACOS_LIGHT`, `MACOS_DARK`, and the retro ones below) — the
  canonical chrome-palette catalog shared by every consumer, so `fed` and `tty` offer
  one identical theme list instead of each maintaining its own.

## Icons

A small embedded icon font (a [Lucide](https://lucide.dev) subset, ISC-licensed)
so hosts get glyphs that always render, instead of depending on the platform's
emoji/symbol coverage (iced's default text font renders neither emoji nor
box-drawing/PUA symbols — they show as tofu). Load it once at startup, then draw
glyphs anywhere:

```rust
iced::application(..).font(rime::icons::FONT_BYTES).run()

// then, anywhere in a view:
rime::widgets::button::icon(rime::icons::glyph::SETTINGS, Message::OpenSettings)
```

The glyphs live in the Private Use Area; `rime::icons::glyph` names the ones this
kit ships. Add more by re-subsetting the upstream font and extending `glyph`.
When you do, make each glyph's left side bearing equal its outline's `xMin`:
the renderer honors the bearing, and a zero bearing draws the icon left of
centre.

## Components

All are stateless builders — the host owns selection / open / hover / active
state and passes it in, so the same component backs multiple apps. See them
all on one screen:

```sh
cargo run -p rime-demo
```

### Actions & inputs

- `button` — primary/secondary/bordered/danger/ghost variants (`bordered` is
  the palette-drawn surface + hairline button that matches inputs in a form), plus `button::icon` for a
  borderless icon-only button (see [Icons](#icons))
- `text_field` — text input
- `secure_input` — masked password input over a caller-owned `SecretHandle`
  (a fixed-capacity, mlock'd, zeroized-on-drop buffer): the secret never
  enters the message queue, the widget tree, or the text shaper — the field
  emits only unit `on_edit`/`on_submit` messages and renders uniform mask
  bullets. Deliberately no copy-out, no selection, no reveal toggle
- `labeled` — label + control row
- `segmented` — two to four exclusive choices shown side by side, the chosen
  one a raised lozenge
- `path_field` — a file-path input with a trailing browse button; the host
  opens its own native dialog (rime does no I/O)
- `select` — dropdown shaped like a native popup button: an accent cap with
  up/down chevrons (load `icons::FONT_BYTES`). Returns a `Select` builder
  with `.width()` / `.placeholder()` / `.text_size()`
- `slider` — labelled value slider with a readout
- `color_field` — swatch + hex readout + R/G/B/A sliders
- `date_field` / `calendar` — a date text field with a button that opens a
  month calendar (Sunday first) under it; stateless (the host owns the
  text, whether it is open and the month shown); `Ymd` carries the day and
  its calendar arithmetic, so rime takes no date library
- `autocomplete_field` — text input with a suggestion popup; `suggestion_list`
  is the popup alone, for hosts that need it floated above the input instead
  of below
- `toggle` — switch row; a check box in a retro theme
- `checkbox` — a box to tick, and its label
- `stepper` — value, then a joined − | + control
- `code_editor` — iced's text editor with parts of its text in other colours
  (`Ink`) and parts marked with a background (`Mark`), given as byte ranges;
  it scrolls by itself and keeps the caret in sight
- `rename_bar` — inline "rename this tab" field

### Layout & surfaces

- `card` — bordered, radius, shadow, palette-aware surface
- `scroll` — content that scrolls, with a bar in the theme's shape
- `header_row`
- `section` / `caption` (muted sub-heading)
- `status_bar` — left/right footer bar
- `title_strip` — tab-bar-height header band: label + trailing controls
- `window_shell` — `title_strip` + body + `status_bar`, the chrome of a
  torn-off / detached window
- `settings` — a left-rail section shell apps fill with their own controls,
  with an optional pinned footer slot

### Media & playback

- `image_view` / `image_view_actual_size` — decoded RGBA on screen, scaled to
  fit or at 1:1, with `Scaling` forcing the smooth-vs-pixelated choice iced
  gets wrong half the time. Both take a **`Texture`**: build one when the
  pixels change and keep it in your state. That is not an optimisation —
  iced's `Handle::from_rgba` mints a fresh id on every call, so building one
  inside `view` re-uploads the whole buffer on every redraw and, past a few
  hundred kilobytes, the image intermittently draws as nothing
- `image_view_fitted` — the image fitted inside a box you give it, at exactly
  that size and never enlarged past a cap (`fit` computes the size). For a
  preview that shares a pane: `image_view` fills whatever it is given and can
  spill over its neighbours
- `checkerboard` / `checkerboard::behind` — the transparency chequer, so a
  transparent region and an opaque white one stop looking identical
- `filmstrip` — horizontal strip of selectable thumbnails with captions and
  badges, for any ordered sequence the user picks from: frames, pages, takes.
  Selection and order stay with the caller
- `transport` / `player` — play/pause, stepping, a seek bar and a time readout,
  either on their own or stacked under a content slot. The readout takes
  pre-formatted strings, because only the caller knows whether a position is a
  frame index, a timecode, or a byte offset

### Data & feedback

- `stat` — big number over a muted caption
- `hex_view` — bytes as offset, hex and ASCII in monospace, capped at a
  length (the text is `format::hex_dump`, and `format::grouped` writes
  `1,234,567`, so a host's sentences read the same)
- `empty_state` — what a window shows before it has anything: title, blurb,
  the one action, a hint, centred; `.push` adds anything else
- `meter` — used-of-a-fixed-budget bar with a label and readout; the caller
  formats the readout and picks the color (accent / warn / danger)
- `pill`
- `tooltip`
- `shortcut_row` — chord + description reference row
- `line_chart`
- `graph` — cards joined by curves, laid out by the caller, that zoom and pan;
  the caller keeps the `View` (`Fit`, or a zoom about a point), the selected
  card and the hovered one
- `grid` — virtualized spreadsheet grid: frozen row/column headers,
  anchor+extent selection rectangles (click, shift-click, drag, or a row
  header, column header or the corner for a whole row, column or sheet),
  a `fn(row, col) -> GridCell` factory (with an optional muted `detail`
  after a cell's text),
  per-cell `Element` overlays for in-place editors/controls, double-click
  activation, and per-column widths with resize-drag
- `table` — virtualized data table: header row + zebra-striped scrolling body,
  whole-*row* selection/highlight, fixed or fill-width columns. The
  general-purpose "list of records" counterpart to `grid`'s spreadsheet
  semantics — reach for `table` for logs, search results, or file lists (e.g.
  tty/fed-ide's terminal Scrollback History), and `grid` only for actual
  spreadsheet behavior
- `bit_grid` — macOS-Calculator-style bit editor: labeled bit buttons +
  colored `BitBand`s that own their label, so a host passes a per-render
  decode like `owner rwx`; per-field editors are the host's job

### Overlays & chrome

- `modal` — dimmed overlay panel
- `dialog` — titled modal + message + action-button row, the alert/confirm
  shape
- `popover` — the non-modal cousin of `modal`: a draggable, border-resizable
  floating card that leaves the surface behind it live. The caller owns its
  position/size and supplies the drag messages; `resize_edges` exposes just the
  border grips, and `ResizeEdge` names which one (with `axes()` for its dimensions)
- `banner` — dismissible notification strip; `notice` is the fuller one, for
  the result of an action: several lines in a `Tone` (info, success, warning,
  error) with a Dismiss button
- `context_menu` — right-click popup, floated at a point, with submenu flyouts
- `menu_bar` — top-level dropdown menus with optional submenu flyouts, plus a
  `_with_trailing` variant that pins a toolbar item to the right of the bar
- `tabs` — document tab strip with hover-reveal close + right-press / background-press
  hooks; `TabBarStyle.filled` toggles the raised background band, and `Reorder` +
  `reorder_slice` are the shared drag-to-reorder helpers a host drives

## Testing a host GUI

The `testing` feature (`rime::testing`, for a host's `[dev-dependencies]`)
renders a view headless through `iced_test`'s simulator on the software
renderer: no window, no GPU, no display. `render` gives the pixels,
`check_golden` compares them with a committed PNG (writing
`<name>.actual.png` on a mismatch), and the `Harness` trait, implemented by a
test's session with `view` and `send`, clicks, types and picks like a person:
`click`, `shows`, `type_in` (by id), `type_under` / `type_focusable_under` /
`pick_under` (by the label above the control). Typing goes one key per
rebuilt view, as the real event loop does; the trait's docs say why.

```toml
[dev-dependencies]
rime = { path = "../rime/rime", features = ["testing"] }
```

## What belongs here

Domain-free, reusable visual primitives. Anything that knows about *your* data —
a chart that understands your metrics, a per-category color scale — stays in your
app and composes rime primitives. See `COMPONENTS.md` for the contract a new
component must meet.

## Development

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
cargo run -p rime-demo        # the only real visual check
```

License: [MIT](LICENSE).
