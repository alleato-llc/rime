# Changelog

All notable changes to **rime**. Format loosely follows
[Keep a Changelog](https://keepachangelog.com/); no tagged release has been cut yet,
so current work lives under **Unreleased**.

## [Unreleased]

### Added
- **Five retro themes**: Windows 95, 98, 2000 and XP, and System 7, in the
  systems' own default colors. Their title bars have the title and the window's
  buttons where each system had them (`TitleLayout`). They join `builtin_themes()`, so an app that
  loops over the whole catalog now shows them; `BuiltinTheme` is how to list
  the ones it wants.
- **`theme::BuiltinTheme`**: the built-in themes as values, so an app declares
  which it offers (`const OFFERED: &[BuiltinTheme]`), gives that to a `select`,
  and reads a saved choice back with `saved`, which falls back to the first when
  the theme is no longer offered. `enter` opens its palette and chrome together.
- **`theme::Chrome`** and **`theme::enter_chrome`**: the shape of the controls,
  beside the palette's colors: soft (the default, unchanged), framed or
  bevelled, with a painted title bar. **`edged`** gives a host's own panels the
  same edge.
- **Retro controls**: in a retro theme a `toggle` is a check box, a `meter` is
  a progress bar of blocks (solid in System 7), sliders have a raised thumb in
  a groove, `tabs` are notebook tabs, a dropdown has its small arrow, a group
  is a two-line groove, a pressed button's label moves with it, and System 7's
  default button has its ring. The house look is unchanged.
- **`checkbox`**: a box to tick, and its label.
- **`scroll`** and **`theme::scroll_style`**: content that scrolls, with a wide
  bar beside it in a retro theme and iced's own bar otherwise.
- **`typography::retro`**, behind the `retro-fonts` feature: W95FA and Sysfont,
  under the SIL Open Font License, and `fonts_for(theme)`.
- **`graph`**: a diagram of cards joined by curves that zooms and pans. The
  caller lays it out and keeps the view, which starts as `View::Fit`. Scroll or
  drag to pan, command and scroll to zoom about the pointer. A `Region` is a
  named frame around some of the cards, and `without_levels` leaves out the bar
  along the bottom of each card.
- **`code_editor`**: iced's text editor with coloured text (`Ink`) and marked
  text (`Mark`), which iced's own highlighting cannot give a background to. It
  scrolls by itself, follows the caret and shows a scroll bar.
- **`theme::Appearance`** and **`theme::Accent`**: the one look rime's
  macOS apps share. An appearance (System, Light, Dark) picks macOS's light
  or dark palette, and an accent (Blue, the default, Royal purple, Teal,
  Green, Orange, Red, Pink, Graphite) colours it. An app offers these two
  rather than a catalog of themes.
- **`native::set_material_appearance`**: the window's material in a chosen
  light or dark, so an app whose appearance is chosen, not followed, sits on
  a material that matches it. Only the material is told: the window keeps
  the system's appearance, so what the system says it is stays true.
- **`title_bar`**: `.translucent(true)` paints no background, so the
  window's material shows through the bar with no seam.
- **`title_bar`**: `.system_buttons(true)` keeps macOS's own red, yellow
  and green buttons: none are drawn, their room at the left is kept clear,
  and the bar is the system title bar's height (28) so they sit on its
  middle. An icon at the bar's end keeps clear of the window's corner.
- **`Palette::window_tint`**, **`Palette::translucent_surface`** and
  **`Palette::translucency`**: how see-through a window is (0 to 1, a
  chosen percentage or the palette's own default, 28% dark, 60% light) and what a
  host paints over the window's material. The tint keeps a dark material
  over a light desktop from coming out lighter than the panes on it; the
  translucent surface is for panes that let the material show, as macOS's
  sidebars do.
- **`child_window`**: a window of the app drawn over it, for settings, an
  inspector or a file's details: the title bar's strip (a close button,
  the title), an optional toolbar (a settings window's tabs), and a body,
  on the window's background, rounded and shadowed, over a light scrim. A
  click beside it does nothing; the close button sends `on_close`.
- **`form`**: `form_group`, `form_row` and `form_switch`, a settings form
  as macOS lays one out: a label on the left of each control, rows in a
  rounded group with a line between them, a caption over a group.
- **`testing`**: the `_under` helpers also find a control beside its
  label, on its right, as a form row lays them out; a container thinner
  than text is no longer taken for a dropdown.
- **`disclosure`**: `.plain()` draws the label in the body font, for a
  disclosure that is an item of a list (a playlist in a sidebar) rather
  than a section's title.
- **`typography`**: a body font and a heading font, on a channel the host
  opens at the top of `view()` (`typography::enter`) beside the palette's.
  Every component draws its text through it (`typography::text`, and
  `heading` for titles: a section's, a header's, an empty state's, a
  disclosure's heading, a table's column headings, a title bar's, a menu's
  and the settings shell's title; `Trimmed::heading`), inputs and
  dropdowns included, so a font chosen in a settings screen shows on the
  next frame. iced fixes its default font when its renderer is made; text
  that names a font does not need it. With nothing entered, nothing
  changes.
- **`title_bar`**: a window's own title bar, in the palette: round close,
  minimize and zoom buttons (each only when given a message; close turns
  danger-red under the pointer), the title centred on the window, and the
  rest of the bar to drag the window by (a double-click zooms), and the
  app's icon when given one (`.icon`, `ICON` across), before the title
  or at the bar's far right (`.icon_place(IconPlace::End)`). With
  **`native::hide_window_buttons`**, which hides the system's buttons but
  keeps the window's frame (corners, shadow, edge resizing, full screen,
  tiling), it replaces the system's title bar.
- **`Harness::pick_among_under(label, index, count)`**: picks from a
  dropdown whichever way its menu opens. iced opens a menu above its field
  when there is more room there (a field low in the window), where
  `pick_under` (which assumes below) clicked nothing; `pick_under` now says
  so instead.
- **`split`**: two panes and a draggable divider, side by side or stacked;
  the caller owns the size (of the first or the second pane), and a drag
  reports the size it asks for, within a range, and its end.
- **`disclosure`**: a heading with a chevron that folds its content away,
  with a trailing slot for a count.
- **`spectrogram`** (`widgets::spectrogram`): a scrolling heat map of
  level columns through a `Gradient` (magma, inferno, viridis, grayscale,
  or any stops), drawn by a GPU shader from a caller-owned `History` ring.
  Only new columns are uploaded; scrolling moves no data. Blank on the
  software renderer.
- **`testing`: GPU renders and tolerant goldens.** `render_on(Backend::Gpu,
  ...)` renders headless on wgpu, which draws `shader` widgets (a test
  proves it), and `gpu_available` says whether a machine can.
  `check_golden_within` compares within a `Tolerance` (per-channel
  difference, a share of pixels, masked rectangles) and writes a diff image
  on a mismatch.
- **Pieces promoted from katydid, silverfish and tardigrade**, which each
  carried a private copy:
  - **`testing` feature** (`rime::testing`): headless `render` on the
    software renderer, `read_png` / `write_png`, `difference`,
    `check_golden` (writes `<name>.actual.png` on a mismatch, accepts on the
    host's update flag), and the `Harness` trait, whose `click`, `shows`,
    `type_in`, `type_under`, `type_focusable_under` and `pick_under` drive the
    real widget tree one rebuilt view per action. The demo's golden test now
    uses it.
  - **`native` feature** (`rime::native`): the macOS window chrome
    (`window_settings`, `UNIFIED_TITLE_BAR`, `TRAFFIC_LIGHTS`), the window
    material behind the content (`apply_material`) and `set_dock_icon`;
    no-ops elsewhere. The kit's only `unsafe` code, two blocks, each with
    its reason.
  - **`app-icon` feature** (`rime::app_icon`): an app's icon from one SVG as
    the window icon, a PNG and an image handle.
  - **`notice`** (with `Tone`): a banner of several lines in a tone's color
    with a Dismiss button. **`empty_state`**: title, blurb, action and hint,
    centred. **`image_view_fitted`** and `image_view::fit`: an image fitted
    to a box, capped in enlargement. **`hex_view`**, with
    **`format::hex_dump`** and **`format::grouped`**.
  - The gallery shows the new widgets ("Notices", "Empty state", "Hex view",
    and a fitted image), and its goldens are regenerated.
- **Golden-image tests of the gallery** (`demo/src/golden_tests.rs`,
  `demo/golden/`): the whole demo rendered headlessly in macOS Light, macOS
  Dark and Dracula, and compared pixel for pixel with committed images. A
  mismatch writes the actual render beside the golden and reports how many
  pixels differ and where; `RIME_UPDATE_GOLDENS=1 cargo test -p rime-demo`
  accepts a new look. It also fails if the gallery outgrows the render, so a
  section added below the fold cannot go untested. macOS only, and on the
  software renderer, which does not paint `canvas` content faithfully (the
  chart and the chequer are the known gap). The workspace optimizes the
  rasterizing crates in the dev profile so the test takes seconds.
- **`MACOS_LIGHT` / `MACOS_DARK` palettes** ("macOS Light", "macOS Dark" in
  `builtin_themes()`): Apple's system colors, for an app that should sit
  beside native windows. The light palette's `success` / `warn` / `danger` are
  darkened from the vivid system colors, since rime uses those tokens for text
  as well as fills; a test holds them to 4.5:1 on `surface`.
- **`Palette::surface_theme`**: an alternative to `iced_theme` for hosts whose
  inputs sit inside cards. iced fills a text input with its *background* slot
  and outlines it with a derived shade; this maps the slot to `surface` and
  the outline to `hairline`, giving bordered fields and dropdowns instead of
  gray wells. The host paints the window with `bg` itself. `iced_theme` is
  unchanged.
- **`button::bordered`**: a `surface` + `hairline` + `ink` button drawn from
  the palette (SwiftUI's `.bordered`). `path_field`'s browse button uses it.
- **`segmented`, `path_field` and `meter` widgets**, promoted on their second
  consumer (dorado's GUI kit carried private versions of the first two;
  katydid's GUI needed all three). `segmented` is a joined row of exclusive
  choices, generic over the value each carries. `path_field` is a path input
  with a browse button that only emits a message: rime does no I/O, so the host
  opens its own dialog. `meter` is a labelled used-of-budget bar; it takes the
  fill color as an argument because only the caller knows where "nearly full"
  starts for its quantity. Shown in the demo ("Segmented", "Path field",
  "Meter").
- **`transport` / `player` widgets** (`transport` module) — playback controls
  over any content: play/pause, stepping, an optional seek bar, and a time
  readout. `transport` is the bar alone; `player` stacks it under a content
  slot, so it works for an image, a canvas, a waveform, or a terminal
  recording. Stateless like the rest of the kit — whether "playing" means a
  timer, a thread, or a subscription is the caller's business. Three decisions
  worth knowing: the readout takes **pre-formatted strings** rather than
  numbers, because only the caller knows whether a position is a frame index, a
  timecode, or a byte offset; the button label is the **action**, not the state,
  so a paused player offers *Play*; and seeking is **optional**, because a
  timeline with nothing to seek through should get a plain progress rail rather
  than a draggable one. The seek slider sets `.step(0.001)` explicitly — iced's
  default step of 1.0 would snap a `0..=1` range to its endpoints. Shown in the
  demo ("Player").
- **`context_menu` submenu flyouts** — a `context_menu` now renders an
  expanded `Item::submenu`'s flyout to the right of its parent row, exactly as
  `menu_bar` already did (previously only the submenu *row* drew; its nested
  items had nowhere to appear). The anchoring math is factored into a shared
  `submenu_flyout` helper used by both, so their behavior can't drift. Backward
  compatible: menus without submenus are unchanged. Shown in the demo
  ("Context menu (with submenu)") and unit-tested (`menu_tests.rs`).
- **`secure_input` widget** (`secure_input` module) — a masked password input
  whose secret never enters iced. iced's `TextInput` round-trips its value as a
  plain `String` through the message queue on every keystroke and clones it into
  internal paragraph buffers every frame, none of them wiped or locked out of
  swap; `secure_input` instead keeps the secret in exactly one caller-owned
  **`SecretHandle`** — a fixed-capacity (4096-byte, never reallocated, so no
  stale copy is left behind by a `realloc`), best-effort-`mlock`'d, and
  zeroized-on-drop heap buffer (`region` + `zeroize`, the same crates dorado's
  CLI uses; both are new rime dependencies). Because `mlock`/`munlock` act on
  whole pages, the storage is over-allocated by one page and the secret lives in
  a page-aligned, whole-page-sized window inside it, so locking never reaches
  into a neighbouring allocation and unlocking on drop cannot strip protection
  from another secret that would otherwise share the page; the lock guard is
  also declared before the storage so `munlock` runs while the pages are still
  mapped. Both properties are unit-tested, and the window is obtained with
  `align_offset` rather than a custom `Layout`, so rime stays free of `unsafe`.
  The widget (a custom advanced
  `Widget`, like `grid`) mutates the buffer in place during event handling and
  emits only *unit* `on_edit` / `on_submit` messages; it renders one uniform
  mask bullet per character as plain quads, so the real bytes never reach the
  text shaper. Editing surface v1: printable insert, Backspace/Delete,
  ←/→/Home/End over uniform-width bullets, click-to-position, paste-in (the
  intermediate clipboard `String` is wiped), Escape blurs, focusable by `Id`,
  blinking caret on `text_input`'s cadence. Deliberately **no copy-out, no
  selection, no reveal toggle** (see the module docs for why). Styled via the
  same `input_style` as `text_field`, so the two sit in one form. Host API on
  the handle: `new`/`len`/`is_empty`/`clear`/`with_bytes` (explicit guard
  scope) plus `insert`/`remove`/`push_str`. Shown in `rime-demo` with a
  char-count stat; the buffer logic is unit-tested (capacity saturation,
  multibyte cursor math, wipe-on-clear/remove, no-realloc). Built for
  `dorado-gui`'s password field, domain-free.
- **`popover`** — the non-modal cousin of `modal`: a floating card that is
  draggable (the whole card is the move handle) and border-resizable, sealed with
  `opaque` so a press on it does not fall through to the surface behind. It holds
  no position state — the caller owns where the card sits and how big it is, and
  supplies the drag messages — so the same primitive backs a status-bar drill-in,
  an inspector, or any movable panel. Ships with `resize_edges` (just the invisible
  edge/corner grab strips, for a card that overlays its own controls above them)
  and `ResizeEdge` (`Right` / `Bottom` / `Corner`, with `axes()` giving which
  dimensions a grab changes). tty's metric drill-ins and Env view both use it,
  replacing two copies of the same hand-rolled resize-strip code.
- **`button::ghost_compact`** — a borderless text button like `ghost` but with
  tight padding (`[4, 7]` vs `[7, 16]`), for a cluster of single-glyph controls
  (a card's `+` / `−` / `×` / `⊞`) that should read as one group rather than
  spaced-out words. tty's metric-popover control cluster uses it.
- **`table` gained an optional per-cell text color.**
  `Table::cell_color(Fn(row, col) -> Option<Color>)` overrides a cell's text color
  (return `None` to keep the default `ink`), consulted per visible cell at draw
  time. Backward-compatible — existing tables render unchanged. tty grades a
  process table's CPU% cell amber/red by load with it.
- **`tabs` drag-to-reorder helpers.** `Reorder` (a `begin`/`drag_to`/`end` tracker)
  plus `reorder_slice(items, from, to)` (the alloc-free subrange rotate behind a
  browser-style tab move) capture the drag bookkeeping every strip re-derived by
  hand. The `tabs` widget stays stateless — the host owns the tracker, arms it from
  `on_activate` (a mouse-down press), feeds it the hovered index, and applies each
  move — so document tabs, terminal tabs, and nested pane-tabs all drive the same
  three calls. tty routes both its window-level and its pane-tab reorder through
  them.
- **`TabBarStyle.filled`** (default `true`) — set `false` to drop the strip's
  `surface` background band so it blends into whatever it sits on (e.g. a tab strip
  nested inside a bordered pane, rather than reading as a second raised bar).

### Fixed
- **`line_chart`'s hover readout follows the pointer** in a window nothing else
  redraws. The chart never asked iced to draw it again, so the readout only
  moved when something else did.
- **`filmstrip` with no items no longer collapses its whole parent** — the empty
  branch called `.height(Length::Fixed(..))` and then `.center_y(Length::Fill)`,
  and `center_y` sets height as well as alignment, so the `Fill` won. Inside a
  `scrollable`, where the vertical limit is unbounded, that resolved to a
  degenerate height and the empty strip took its entire parent subtree down with
  it — nothing in that column drew at all. Found in Moving Pictures Studio,
  where a new project starts with no frames: the whole editing side of the
  window rendered blank and only the inspector appeared. With frames present
  everything laid out fine, which is what made it look like an app bug rather
  than a widget one.
- **`toggle` was invisible on light themes.** The off-state track (`hairline`)
  and the knob (`bg`) sat on a `surface` panel in near-identical tones —
  on Solarized Light the switch read as a faint dot, if anything (a real
  user couldn't find tty's enable toggle). Both the track and the knob now
  carry a 1px `muted` outline, keeping the switch's shape legible in every
  theme without changing the dark-theme look.

### Changed
- **`button::*` and `text_field` return rime's own `Button` and `TextField`**,
  not iced's, because a bevel is drawn around the widget. They take the same
  methods and convert into an `Element` the same way; only code that names the
  iced type changes. Calling `style` on one replaces the chrome's edge too.
- **Every icon is now horizontally centred in its box.** The icon font's
  left side bearings were all zero while the outlines started 80 to 330 units
  in, and the renderer honours the bearing, so each glyph drew left of centre
  by up to a third of its size (about 3px for a 13px chevron). The bearings
  now match the outlines. Icon buttons shift right by a pixel or two.
- **Controls restyled toward native (AppKit / SwiftUI) shapes, in every
  theme.** All still draw from the nine tokens, through two new `Palette`
  helpers: `fill(weight)`, a quiet neutral step from `surface`, and `raised()`,
  the fill of a control lifted off `surface` (on a dark palette, `surface`
  lightened, since a shadow cannot show there).
  - `segmented`: the lit segment is a raised neutral lozenge on a recessed
    track, not an accent fill.
  - `toggle`: a filled capsule (accent on, neutral gray off) with a white
    knob; the outlines are gone.
  - `stepper`: the value, then one joined `− | +` capsule. **The value moved**
    from between the buttons to their left.
  - `slider`: a thin accent rail with a white round knob.
  - `select`: a popup button, with an accent cap holding white up/down
    chevrons at its right edge (new glyphs `CHEVRONS_UP_DOWN`, `CHEVRON_UP`,
    `CHEVRON_DOWN` in the icon font, so a host must load
    `icons::FONT_BYTES`). **API change:** a pick list can only draw one glyph
    as its handle, so `select` now returns a `Select` builder (the list plus
    the cap stacked over it) instead of a bare `PickList`. It converts into an
    `Element` and keeps `.width()`, `.placeholder()` and `.text_size()`; any
    other `PickList` method chained on it no longer compiles.
  - `button::secondary`: a quiet `fill` with an `ink` label, replacing the
    mid-gray iced derived. `button::bordered` uses `raised()`.
  - `card`: on dark palettes, a brighter edge and a deeper shadow for
    elevation.
  - `surface_theme`: inputs and dropdowns use `raised()`.
  `toggle`, `stepper` and `select` are now in the demo, which they had been
  missing from.
- **`theme::on_fill`** picks a white or near-black label for a filled shape,
  by luminance, so saturated fills such as system blue take white as native
  buttons do. `surface_theme` uses it for primary / danger / success button
  labels, `segmented` for its lit segment, and `pill` for its label. **`pill`
  is a visible change in every theme**: it was always white, which was
  unreadable on bright fills (Dracula's green, macOS Dark's green).
- The demo accepts `RIME_DEMO_THEME`, `RIME_DEMO_SURFACE` and
  `RIME_DEMO_SHOT_SIZE` so any catalog theme can be captured for review.
- `color_field` and `transport` spell their slider steps as `f32` literals;
  the untyped ones tripped rustc's `float_literal_f32_fallback` lint, which
  failed the clippy gate on current toolchains.
- **`image_view` takes a `Texture` instead of borrowed pixels** *(breaking)* —
  and so does `filmstrip::Item`. iced's `Handle::from_rgba` calls `Id::unique()`,
  so every call mints a new handle id; `image_view` built one inside `view`,
  which runs on every redraw. Each repaint therefore copied the whole buffer and
  forced a fresh atlas upload — for the preview *and* every thumbnail in a
  filmstrip at once. Past a few hundred kilobytes the atlas churns faster than
  it can serve and the image intermittently draws as **nothing**; because iced
  only repaints on events, losing that race on the first paint leaves the window
  blank until something else happens to trigger a redraw. Measured in Moving
  Pictures Studio: a 1600×1200 animation drew on 2 of 5 launches, and at
  2732×4096 it never drew at all, while the 32×24 fixtures every earlier
  screenshot used were small enough to always win. `Texture::new` does the
  upload once; hold it in your state and pass it in. Migration: replace
  `image_view(Rgba::new(w, h, px).unwrap(), scaling)` with a `Texture::new(…)`
  kept in your model and `image_view(&texture, scaling)`; `thumbnail_width` now
  takes `&Texture` too. Two tests pin the invariant, including one asserting
  that rebuilding does *not* reuse the upload — if that ever fails, iced started
  caching by content and the type can go.
- **`table` gained a right-click hook.** A new `on_right_click(usize) -> M`
  callback fires on right-click of a row, mirroring `tabs`'s
  `on_tab_right_press`, so a host can anchor a per-row context menu (tty's
  Scrollback History copy/clear menu). It also now recognizes Ctrl+click
  (macOS's secondary-click convention — Control held on a *left* press, since
  a trackpad never sends a real right button for it) as equivalent to a right
  click, tracking live modifiers internally so hosts don't have to special-case
  it themselves the way `tty` already had to for panes/tabs.
- **`Sparkline` is now multi-series.** Its single `{ values, max, color }` is
  replaced by `{ series: Vec<SparkSeries>, max }` (a new `SparkSeries { values,
  color }`), so two lines can share one canvas on a common scale (tty's combined
  Net I/O / Disk I/O cells). A `Sparkline::single(values, max, color)`
  constructor keeps the common one-line case a one-liner. Breaking for literal
  constructors of the old struct.
- **`LineChart` gained an optional `y_max_label: Option<String>`.** When set, it
  labels the top of the y axis with caller-formatted text (a throughput rate, a
  percentage) instead of the raw `{ymax:.0}` number, so a chart of bytes/sec or
  percentages reads in its own units. `None` keeps the prior numeric label.
  Breaking for `LineChart` struct literals (one new field).
- **`LineChart` gained an optional `y_max: Option<f64>`.** `Some(m)` fixes the y
  axis at `0..m` so a bounded gauge (a 0..100 percentage) reads as a fraction of
  its full range — a steady 32%-memory line sits a third up the plot instead of
  being auto-scaled to the top. `None` keeps the prior behavior (auto-scale to the
  data's own peak), right for open-ended series like a byte-rate. Breaking for
  `LineChart` struct literals (one new field).
- **`LineChart` now has an on-hover point readout.** With the pointer over the
  plot it snaps to the nearest sample, draws a vertical guide, and marks + labels
  each series' value there — pure paint off the `cursor` the canvas already hands
  `draw`, so no state and no message. A second new field, `hover_format:
  Option<fn(f64) -> String>`, formats those readouts in the caller's units (a
  plain `fn` pointer, not a closure, so the widget stays trivially constructible);
  `None` shows the raw number. Breaking for `LineChart` struct literals (one more
  new field).

### Added
- **`table` widget** (`table` module) — a plain, virtualized data table: header
  row + zebra-striped scrolling body, whole-*row* selection/highlight, and
  fixed-or-fill column widths (`TableColumn::fixed`/`::fill`). The
  general-purpose "list of records" counterpart to `grid`'s spreadsheet
  semantics (per-cell selection, inline editors, resizable columns) — reach for
  `table` for anything that reads as rows of text (logs, search results, file
  lists) and `grid` only for actual spreadsheet behavior. Virtualized like
  `grid` (cost bounded by the viewport, not row count), so it comfortably holds
  thousands of rows. Stateless per the rime rule: `offset`/`selected` are
  caller-owned inputs; a click reports the row via `on_select`, a double-click
  (400ms window, mirroring `grid`'s pattern) via `on_activate`. Reuses `grid`'s
  `CellAlign` rather than a duplicate enum. Built for tty/fed-ide's terminal
  Scrollback History panel (an accordion of commands + their captured output).
- **`suggestion_list()`** — the autocomplete popup, exposed on its own so a
  host with a *bottom-anchored* input bar can place the completions *above* the
  field (a REPL prompt) instead of dropping them below the screen edge.
  `autocomplete_field()` now delegates to it; the module docs already promised
  "a host composes the two halves itself" — this makes that possible.
- **Embedded icon font** (`rime::icons`) — a tiny (~6 KB) subset of
  [Lucide](https://lucide.dev) (ISC) so hosts get consistent, always-rendering
  glyphs instead of relying on the platform's emoji/symbol coverage (iced's text
  font renders neither emoji nor PUA symbols, so they show as tofu). Load
  `icons::FONT_BYTES` once at startup, then `icons::icon(glyph)` /
  `widgets::button::icon(glyph, msg)` render toolbar/toggle/close affordances
  from the named `icons::glyph::*` codepoints.
- **`LICENSE` file (MIT)** — the crate declared `MIT OR Apache-2.0` in metadata
  but shipped no license text. Now single-licensed **MIT**, with the file
  present, in preparation for making the repository public.
- **README "rime vs. raw iced" section** + inline `# Compared to raw iced`
  rustdoc blocks on `button`, `card`, and `stat` — concrete before/after diffs
  showing what boilerplate each component collapses, framing rime as an
  opinionated convenience layer (a facade) over iced.
- **CI** (`.github/workflows/ci.yml`) — fmt · clippy `-D warnings` · test ·
  release build of the whole workspace on every push/PR (Linux, with the
  iced/winit windowing dev deps the demo links against).
- **Theme-helper tests** — round-trip coverage for the public `parse_color` /
  `color_hex` pair, `Palette::color` / `set` by key + `PALETTE_KEYS`, and
  `builtin_themes()` catalog invariants (the domain-free machinery the README
  advertises to consumers). Lifts `theme/mod.rs` 32% → 82% and `palettes.rs`
  0% → 100%. (Overall crate coverage stays low by design: the rest is pure
  `view()`-building whose only meaningful check is the visual demo.)

### Changed
- **Whole workspace is now rustfmt-clean** (`grid.rs`, `slider.rs` had drifted)
  so the new CI fmt gate passes.
- **License is now MIT only** (was `MIT OR Apache-2.0` in metadata). `Cargo.toml`
  and the README footer updated to match.
- **`BitBand` owns its label** (`label: String`, was `&'a str`; the struct
  loses its lifetime parameter and `bit_grid` takes `Vec<BitBand>`).
  `BitBand::new` accepts `impl Into<String>`, so string literals are unchanged,
  but a host can now build a band label from per-render owned data (a decoded
  field readout like `owner rwx`) without fighting the borrow checker — the
  common case, since a host derives the layout from a value each frame.

### Added
- **`menu_bar_with_trailing`** — as `menu_bar`, but pins a caller-supplied
  element (a sidebar-toggle icon, …) to the right end of the bar strip, the way
  a macOS title bar carries a toolbar item on the right. `menu_bar` is now a thin
  wrapper that passes `None`. The bar's title row is vertically centered so the
  trailing element aligns with the menu titles.
- **`grid` per-column widths + resize-drag.** `grid(…).column_widths(vec)`
  overrides individual column widths (indexed by column; a short/absent/`0.0`
  entry falls back to `metrics.column_width`), and `.on_resize_column(|col,
  width| …)` fires while the user drags a column's right border in the header
  strip — the pointer shows the ↔ resize cursor over a border, the drag reports
  the new width already clamped to a 24px minimum, and the host stores it and
  feeds it back through `column_widths`. All the virtualization math (visible
  window, content size, hit-testing, overlay placement, header/selection
  geometry) now runs off a prefix-sum over the per-column widths; with no
  overrides it matches the old uniform arithmetic exactly. Built for the
  Rust/iced Soroban port's spreadsheet, domain-free.
- **`grid` hosted cell overlays + double-click activation.** The grid can host
  widgets over cells: `grid(…).overlay(row, col, element)` (called once per
  hosted cell; `.editor(…)` is an alias that reads clearly for the single
  focus-bearing text editor) lays each element out on top of its cell and
  forwards it events, focus (`operate`), and mouse-interaction — so a cell edits
  **in place** or hosts an interactive control (slider / checkbox / dropdown /
  stepper) inline, exactly where it lives. Clicks inside an overlay no longer
  move the selection. A new `.on_activate(|row, col| …)` fires on a
  **double-click** (400ms window, tracked in widget state). The grid gained the
  `Theme`/`Renderer` type params needed to hold child elements — they default to
  iced's, so existing leaf-grid call sites (`grid(rows, cols, cell)`) are
  unchanged. This is what the Rust/iced Soroban port needs for spreadsheet-style
  in-cell editing and inline controls; built here, domain-free.

### Changed
- **`grid::Selection::bounds()` is now public** — the inclusive
  `(row_min, row_max, col_min, col_max)` span (corners normalized), so a host
  can read a selection's rectangle for copy/paste or fill operations.
- **`slider` collapses its label gutter when the label is empty.** A non-empty
  label still reserves the fixed 170px gutter (so stacked sliders align); an
  empty label omits the gutter entirely, so the slider fits a tight space — e.g.
  hosted inside a spreadsheet cell. No change for labelled call sites.
- **`slider` takes an owned label (`impl Into<String>`)** instead of a borrowed
  `&'a str`, so a caller can pass a computed label (e.g. a control's name built
  per frame) without fighting the returned element's lifetime — matching its
  siblings `stepper`/`toggle`, which already own their labels. `&str` literals
  still work unchanged.
- **`tabs` opens a new tab on a *double*-click of the empty bar area**, not a single
  click — `on_background_press` now fires from the wrapping `mouse_area`'s
  `on_double_click`, matching the widget's long-documented intent so a stray single
  click never spawns a tab. Consumers that had hand-rolled their own double-click
  timing on top of the single-press signal (fed / fed-ide) can drop it.
- **`tabs` activates on press, not release** — each tab body is now a plain container
  and the wrapping `mouse_area`'s `on_press` fires `on_activate(i)` on mouse-*down*
  (an iced `button` only reports on mouse-*up*). This lets a host begin a drag gesture
  from the press — tab **tear-off** and **reorder** both arm on press and had silently
  no-op'd before, since the drag was only armed once the gesture had already ended. The
  `×` close button still captures its own press, and the strip's background-press hook
  is unchanged. No API or pixel change (container matches `button::text`).

### Added
- **`autocomplete_field` widget** (`autocomplete` module) —
  `autocomplete_field(placeholder, value, suggestions, highlighted, on_input,
  on_accept)`: a text input with a suggestion popup. Unlike iced's `combo_box`,
  it does **not** filter — the caller computes the candidates (an engine's
  completion pass, a fuzzy matcher, a history scan) and passes the finished
  `Vec<Suggestion>` plus which row is `highlighted`; the widget draws them and
  reports a click via `on_accept(index)`. Keyboard is the host's too (a
  single-line input ignores ↑/↓, so the host drives the highlight — the
  "suggestions when open, history when closed" dual role). `Suggestion` owns its
  text + optional dim hint. Shown in `rime-demo` (prefix-matching a function
  vocabulary). Generalizes `text_field`; fed/tty want this too.
- **`bit_grid` widget** (`bit_grid` module) — a macOS-Calculator-style bit
  editor: clickable bit cells that light up in their field's color when set,
  grouped into nibbles. `bit_grid(bits, bands, on_toggle)` takes the bits as a
  `Vec<bool>` (LSB-first, drawn high→low) and optional named `BitBand` ranges
  (a `[hi:lo]` legend below); clicking a cell emits `on_toggle(bit_index)`.
  Domain-free and stateless — the host owns the value and decodes it to bits (in
  Soroban the `BinaryView`/`BitFormat` model; the planned `rust/kit` for Tama,
  whose core this is). Shown in `rime-demo` as an editable RGB565 register.
  Enum/numeric field pickers are a planned follow-up.
- **`grid` widget** (`grid` module) — a virtualized spreadsheet grid, rime's first
  custom `Widget` (advanced API). `grid(rows, cols, cell_fn)` paints only the cells
  in view with `fill_quad`/`fill_text`, so cost is bounded by the viewport, not the
  logical size; frozen row/column headers, a `GridSelection` rectangle (anchor +
  extent, corners normalize), and a `GridCell` provider (`text` + `CellAlign` +
  optional per-cell colors) keep it domain-free. Stateless per the rime rule: scroll
  `offset` and the selection are caller-owned inputs — the wheel reports a new clamped
  offset via `on_scroll`, a click reports `(row, col, extend)` via `on_select`
  (`extend` = shift held); only the live modifiers are tracked in widget state.
  `Metrics` sets the default cell/header sizes (per-column widths + resize-drag
  landed later on the same viewport math — see the entry above). Shown in
  `rime-demo` (a 200×26 table).
  This is the grid the Rust/iced Soroban port needs; built here first, domain-free.
- **`rename_bar` widget** (`rename` module) — `rename_bar(caption, placeholder,
  value, on_change, on_submit)`: an inline "rename this tab" field (muted caption
  beside a focused `text_field` on the surface), plus `rename_field_id()` so the host
  can focus it on open. Extracted from tty's hand-rolled rename bar so tty and
  fed-ide's terminal-tab rename share one implementation. Enables the `advanced`
  iced feature (for the field's `widget::Id`). Shown in `rime-demo`.
- **`window_shell` + `title_strip` widgets** (`shell` module) — chrome for a
  torn-off / secondary window: `title_strip(label, controls)` is a surface band at
  `TAB_BAR_HEIGHT` (label left, trailing controls right) that lines up with the main
  window's tab strip; `window_shell(title, controls, body, status_left, status_right)`
  stacks that strip over a body and a `status_bar` footer on the window background.
  Extracted from three near-identical hand-rolled copies — tty's detached terminal
  window and fed-ide's detached **editor** and **terminal** windows — which had begun
  to drift (strip height/padding). Shown in `rime-demo`.
- **`shortcut_row` widget** (`shortcut` module) — `shortcut_row(keys, description)`:
  a fixed-width monospace chord cell beside a muted description, for keyboard-shortcut
  reference lists. Replaces copy-pasted `chord | description` rows in tty's keys panel
  and fed's / fed-ide's keymap settings (which had drifted to 150- vs 160-px gutters).
  Shown in `rime-demo`.
- **`caption` widget** (`section` module) — `caption(label)`: a muted 11px
  sub-heading, the small group label above settings rows. Replaces the `section_label`
  helper hand-rolled identically in both `fed` and `fed-ide` (rime's `section` is a
  larger inked heading, a different visual). Shown in `rime-demo`.
- **`tabs` `TabBarStyle` parameter** — `tabs(…, style: TabBarStyle)` takes a
  host-tunable `TabBarStyle { highlight_active, text_size }` (`Default` = the prior
  look: accent-inked active tab, 13px labels). `highlight_active: false` swaps the
  accent for normal ink (a subtler active emphasis); `text_size` sizes the labels.
  tty exposes the highlight as a setting and uses 12px tabs. **Breaking:** existing
  call sites must pass a `TabBarStyle` (use `TabBarStyle::default()` to keep the look).
- **`slider` widget** — a labelled value slider with a right-aligned readout
  (`slider(label, range, value, readout, on_change)`). It sets an explicit
  hundredth-of-range `.step()` so a fractional `0.0..=1.0` range is fully
  draggable (iced's default integer step otherwise snaps such a range to its
  endpoints). tty's unfocused-transparency control uses it. Shown in `rime-demo`.
- **Shared built-in palette catalog** (`theme` module) — named chrome-palette
  consts `DRACULA`, `NORD`, `GRUVBOX_DARK`, `SOLARIZED_DARK`, `SOLARIZED_LIGHT`,
  `GITHUB`, `NEON_NIGHTS`, `PHOSPHOR`, plus `builtin_themes()` returning the
  canonical ordered set. This makes the palette catalog the single source of truth
  so `fed` (`patina`) and `tty` present one identical theme list instead of each
  maintaining its own.
- **Theming machinery beyond the palette** (`theme` module), so a second GUI
  doesn't reinvent it — extracted from fed's `patina` when a second consumer
  appeared:
  - **`parse_color` / `color_hex`** — `#rrggbb`/`#rrggbbaa` ↔ `Color`.
  - **`Palette::color(key)` / `set(key, c)` + `PALETTE_KEYS`** — read/write tokens
    by name, for a theme editor's rows and `[ui]` serialization.
  - **`ThemeRegistry<T>` + the `NamedTheme` trait** — built-in themes plus user
    themes saved as TOML in a host-owned directory: list/resolve-by-name,
    save/delete/import/export, `is_builtin`. Domain-free: it delegates parsing to
    a `parse` fn and serialization to `NamedTheme`, so it works for any theme type
    (fed's chrome+editor+syntax `Theme`, or a palette-only one).
- **More chrome from the `fed` editor**, all stateless like the rest of the kit:
  - **`dialog`** — a `modal` preset: a titled surface card with a message and an
    action-button row (the alert/confirm shape). Backdrop click → dismiss.
  - **`banner`** — a dismissible inline notification strip (a message + a close
    affordance), for non-blocking status the host wants acknowledged.
  - **`context_menu`** — a right-click popup: floats `menu::Item`s at a `Point`
    over a base element; off-click emits dismiss. Reuses the `menu` item model.
  - **`color_field`** — a swatch + read-only hex readout + R/G/B/A sliders, the
    theme-editor control; `on_change` reports the edited `Color`.
  - **`status_bar`** — a footer bar that takes its left/right ends as `&str` and
    owns the typography (uniform size + muted color across apps), with a hairline
    separating it from the content above.
  - **`settings` footer slot** — `settings` gained an optional `footer` element
    pinned to the bottom of the left rail (e.g. an "Edit settings file…" action).
- **Chrome widgets for editor-style apps**, all stateless (the host owns the
  interaction state and passes it in, so one component backs several GUIs):
  - **`modal`** — `content` on a centered surface panel over a dimmed backdrop;
    clicking the backdrop emits a dismiss message.
  - **`menu_bar`** — top-level dropdown menus (`Menu` / `MenuItem`) rendered as a
    full-window layer. Items carry an optional shortcut hint; `MenuItem::submenu`
    opens a flyout to the right. The host owns the open-menu index (`Option<usize>`).
  - **`tabs`** — a document tab strip: active highlight, dirty dot, a close button
    that appears only on the hovered tab, an `on_background_press` hook (hosts use
    a double-click there to open a tab), and horizontal scrolling when tabs
    overflow. Host owns the active + hovered index.
  - **`settings`** — a settings-panel shell: a left-rail section nav beside a
    content pane over a backdrop. The host supplies the section names and the active
    section's body, so every app's settings share one layout.
- **`toggle`** — a labelled on/off switch row (`toggle(label, value, on_flip)`).
- **`stepper`** — a `label … [−] value [+]` numeric stepper; the host owns the value
  and formats it.
- **`tooltip` widget** — wraps any element so hovering it reveals a short label in a
  surface-colored bubble (styled from the palette tokens, so it matches the active
  theme). Exported as `tooltip` plus `TooltipPosition` (re-exported from iced).
  Pairs naturally with `pill`: the chip says *what*, the tooltip says *what it
  means*. Shown in `rime-demo`.
- **`select` widget** — a single-select dropdown (a styled `pick_list` via
  `theme::pick_style`): `select(options, selected, Message::Pick)`. Shown in
  `rime-demo`.

### Changed
- **`tabs` gained a right-press hook + a published bar height.** A new
  `on_tab_right_press(usize) -> M` callback fires on right-click (or macOS
  ⌃-click) of a tab, so a host can anchor a context menu to it (fed-ide's tab
  close-menu). The strip's row height is now exported as `TAB_BAR_HEIGHT`, so a
  host can align an adjacent pane's top to the tab strip.
- **`settings` panel is now responsive** — it fills the window (capped at
  1100×860, inset by a margin) instead of a fixed 680×460, so resizing the host
  window resizes the settings panel.
- **Chrome refinement** — the menu bar is a touch taller (30→34px) with larger
  titles and a bottom hairline; the footer (`status_bar`) is taller with a top
  hairline. Both bars now read as crisply separated strips.
- Documented the full component roster in `README.md` (it had also been missing
  `line_chart`) and noted `tooltip` / `select` in `CLAUDE.md`.

## Earlier (pre-changelog)

History before this file was started, newest first:

- **Workspace restructure** — split into the `rime` library crate and a `demo`
  crate (`rime-demo`, the component showcase).
- **`line_chart`** — a generic line-chart component.
- **Docs** — `CLAUDE.md` (working guidance) and `COMPONENTS.md` (the contract for
  adding a component).
- **Initial scaffold** — the consistent iced component kit: the nine-token palette
  channel and the first widgets (button, card, input, pill, stat, field, header,
  section).
