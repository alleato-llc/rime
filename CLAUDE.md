# CLAUDE.md

Guidance for working in this repo. Keep this file current as the project evolves.

## What this is

rime — a small, consistent **component kit on top of iced**. It owns the reusable
visual vocabulary (buttons, cards, inputs, …) and the theming machinery, so a host
GUI writes `button::primary("Run", msg)` and never re-styles a widget. It was
extracted from the `embate` load-tester's GUI and is meant to be shared by other
Rust GUIs.

`README.md` is the user-facing pitch + quickstart. `COMPONENTS.md` is the contract
for adding a component — **read it before adding one.**

**iced is pinned at 0.14.** Before writing widget/app iced code, read
[`ICED.md`](./ICED.md) — the patterns & gotchas (custom-`Widget` skeleton,
`application` boot fn, `Quad.snap`, `Text` `align_x/y`, `Space` builder, focus,
subscriptions, the 0.13→0.14 diff). Don't re-derive usage; consult it (and append
to it on the next version bump).

## Map

One crate, three modules, and what is behind features: `testing` (headless
rendering, golden images and the `Harness` for host GUIs' tests), `native`
(the macOS window chrome, material and Dock icon; the kit's only `unsafe`)
`app-icon` (an app's icon from one SVG)
and `retro-fonts` (`typography::retro`: two embedded typefaces for the retro themes; keep their `OFL.txt` beside them). `format` holds the plain
text helpers (`grouped`, `hex_dump`).

- `theme` — the visual language. `Palette` (nine semantic tokens), the palette
  channel (`enter`/`scope` set it, `tokens()` reads it — a thread-local, because
  `view()` is synchronous and single-threaded), built-in palettes
  (`DRACULA`/`GITHUB`, plus `MACOS_LIGHT`/`MACOS_DARK` with
  `Palette::surface_theme` for a native macOS look), `Appearance` + `Accent` (the one macOS look the apps share: System/Light/Dark over `MACOS_LIGHT`/`MACOS_DARK`, with an accent colour; what an app offers instead of the catalog), the retro palettes and `Chrome` (the *shape* of controls, a second channel beside the palette: `Chrome::SOFT` by default, frames or bevels and a painted title bar for the retro themes; `enter_chrome` sets it, `chrome()` reads it at build time), `BuiltinTheme` (the catalog as values: an app lists the ones it offers and never loops over the catalog for its picker), `ThemeChoice`, parameterized persistence (`load`/`save`
  take the path — the *host* owns where), and the style functions
  (`rounded`/`input_style`/`pick_style`/`editor_style`). Split across
  `theme/{mod,palettes,chrome,builtin,style,registry}.rs`. `theme` also carries the domain-free
  theming *machinery* a multi-theme app needs: `parse_color`/`color_hex`,
  `Palette::color`/`set` + `PALETTE_KEYS`, the derived fills every control shares
  (`Palette::fill`/`raised`/`is_dark`, `mix`, `on_fill`: use these rather than
  inventing a shade per widget), and `registry.rs`'s generic
  `ThemeRegistry<T>` + `NamedTheme` trait (built-ins + user TOML themes in a
  host-owned dir; (de)serialization delegated to the app). Domain colors
  themselves (editor caret, syntax) stay in the *app*, never here.
- `widgets` — one primitive per file (`button`, `card`, `input`, `pill`, `stat`,
  `status_bar`, `field`/`labeled`, `segmented`, `path_field`, `meter`, `header`, `section`, `chart`/`line_chart`,
  `select`, `slider`, `color_field`, `tooltip`, `toggle` (a check box in a retro chrome), `checkbox`, `scroll` (a `scrollable` whose bar has the chrome's shape; use it, or `theme::scroll_style`, for anything that scrolls), `stepper`, `modal`, `dialog`,
  `banner`, `edge` (`edged`: the active chrome's bevel around anything; nothing at all in the house look), `context_menu`, `menu` (`menu_bar` / `menu_bar_with_trailing` + `Submenu`
  flyouts), `tabs`, `settings`, `split` (two panes and a draggable divider; the host owns the size), `board` (children on a grid of weighted rows and columns, each spanning cells; `editing` freezes them and reports `Edit`s: a child moved or spanned, the shares of rows or columns, a menu asked for; the host decides and passes the arrangement back), `table` (a virtualized list of records; fixed columns resize by dragging their header edge, reported through `on_resize`/`on_resize_end`, the widths the host's; rows drag to a new place, reported through `on_move(from, to)`, the order the host's), `disclosure` (a heading that folds its content), `child_window` (a window of the app over it: the title bar's strip, a toolbar, a body; for settings and inspectors), `form` (`form_group`/`form_row`/`form_switch`: labels beside controls in rounded groups), `spectrogram` (a scrolling heat map drawn by a GPU shader from a host-owned `History` ring; blank in software renders), `bars` (a level per band, now, coloured by height through a `Gradient`), `waveform` (a signal's low and high per slice about a centre line), `level_meter` (`level_meters`: a bar per channel with a peak mark; the three are canvases, tested on the GPU in `rime/tests/signal_visuals.rs`), `graph` (cards joined by curves, laid out by the host, that zoom and pan; the host keeps the `View`; a canvas, tested on the GPU in `rime/tests/graph.rs`), `code_editor` (iced's `text_editor` at full height inside a window of its own that scrolls, because only then is the place of a `Mark` known; the host passes colours and marks as byte ranges), `grid` (virtualized spreadsheet — a custom advanced
  `Widget`: frozen headers, selection rects, per-cell `Element` overlays, per-column
  widths + resize-drag), `bit_grid` (bit editor), `autocomplete` (`autocomplete_field`
  text input + popup, plus a standalone `suggestion_list` for hosts that float the
  popup above the input instead of below), `rename` (`rename_bar`, an inline
  "rename this tab" field), `shortcut` (`shortcut_row`, a chord + description
  reference row), `secure_input` (masked password entry over a caller-owned
  `SecretHandle` — a fixed-capacity, mlock'd, zeroized buffer; the secret never
  enters the message queue or the text shaper)), each generic over the message
  type, stateless, drawing from `theme::tokens()`. The "chrome" widgets (`menu`/`tabs`/`settings`) are stateless
  too: the host owns open-menu / active-tab / hovered / active-section state and
  passes it in, so one component backs several apps. `tabs` keeps even drag-reorder
  host-side — it exposes `Reorder` (a `begin`/`drag_to`/`end` tracker) + `reorder_slice`
  so the host applies each move to its own collection, and `TabBarStyle.filled` toggles
  the raised-band vs blended-into-its-container look.
- `icons` — a small embedded icon font (a Lucide subset, ISC-licensed), so hosts
  get glyphs that always render instead of depending on the platform's emoji/PUA
  coverage. A host loads `icons::FONT_BYTES` once via `.font(..)` on the iced
  application builder; `widgets::button::icon(icons::glyph::X, on_press)` then
  renders a borderless icon button. Add more glyphs by re-subsetting the upstream
  font and extending `icons::glyph`; keep each glyph's left side bearing equal
  to its outline's `xMin`, or it renders off-centre.

`web/` is the landing page (Astro; it has its own [`web/CLAUDE.md`](./web/CLAUDE.md)).
Its pictures and its recordings (the spreadsheet, the live chart) are drawn by
`demo/examples/site_shots/`, and the code it prints is read out of those files
and `demo/examples/{quickstart,live_chart}.rs`: after changing how a component looks, run
`scripts/site-shots.sh` and commit what it writes. The page shows every
component, so a new one also needs a place in `screens.rs` and on the page.
The code behind each name there is `demo/tests/side_by_side/`: add the new
component to `kit.rs`, and to `plain.rs` too if plain iced can draw it in a
screenful. A test holds each pair to the same pixels, so changing how a
component looks means changing its plain half with it.

`iced` is re-exported at the crate root (`rime::iced`) so dependents share one
version.

## Quality gate (run before every commit)

```sh
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings   # must be clean
cargo test --all-features                   # must be green (includes the golden images)
cargo run -p rime-demo                       # the only real visual check
```

Visual *judgment* can't be automated, so `rime-demo` (the `demo/` crate) — every
component on one screen, with a theme picker — *is* the visual test. Any new or changed
component must appear there, and must re-color correctly in another theme
(proof no hardcoded color leaked) and take a retro one's shape. `RIME_DEMO_SHOT=<path> cargo run -p rime-demo`
captures it to a PNG without a display for mechanical regression diffing, but
doesn't replace looking at it.

## Golden images

`demo/src/golden_tests.rs` renders the whole gallery headlessly in six
themes and compares it, pixel for pixel, with `demo/golden/*.png`. It is what
catches an unintended change to how a component looks. When it fails it writes
`<name>.actual.png` beside the golden and reports how many pixels differ and
where: **look at that image**. If the change is what you meant, accept it and
commit the new goldens with the change that caused them:

```sh
RIME_UPDATE_GOLDENS=1 cargo test -p rime-demo
```

GPU-drawn components (the `spectrogram` shader, and the `graph`, `bars`, `waveform` and `level_meters` canvases the transport's drawn play, pause, step and speaker glyphs, and the retro themes' window buttons, which software renders do not paint faithfully) are pinned separately, in
`rime/tests/*.rs` with goldens in `rime/tests/golden/`, rendered headless on
wgpu (`testing::render_on(Backend::Gpu, ...)`) and compared with
`check_golden_within` and a small tolerance, since drivers can differ by a
little. They skip on a machine with no GPU adapter. Update them with the
same `RIME_UPDATE_GOLDENS=1`, on `cargo test -p rime --all-features`.

The gallery is `demo/src/main.rs` and, for records, pickers, window parts and
overlays, `demo/src/windowing.rs` (its own state and messages, with behaviour
tests beside it). The gallery's test runs on macOS only (a few gallery glyphs fall back to system fonts) and on
iced's software renderer, which does not paint `canvas` content faithfully, so
the chart and the transparency chequer are not really covered. It takes about
15 seconds, the themes drawn on a thread each; the workspace `Cargo.toml` optimizes the rasterizing crates so it
is not a minute. A new component must still be added to the gallery, and now
that also means regenerating the goldens.

## Conventions

- **The palette channel is the one piece of global state.** The host opens it once
  per render (`let _scope = theme::enter(pal);`); components only ever *read* it via
  `theme::tokens()`. Never set the palette from inside a component. Capture
  `tokens()` into draw-time `move` closures so styling is independent of when iced
  calls back (see `card.rs`).
- **Fixed token vocabulary.** The nine `Palette` fields are the portability
  contract — a component renders under *any* palette. Don't add a token for one
  app's need; that color is the app's (domain) concern.
- **Domain-free only.** No app types, no I/O, no state. See `COMPONENTS.md`.
- Match the surrounding comment density: doc-comment public items, explain *why* in
  prose, not *what*. Each component file opens with what-it-is / when-to-reach-for.
- Commits: imperative subject + a body explaining the change.

## Using rime from a host app

- Depend on it (`rime = { path = "../rime" }`, or a version once published).
- Open the palette once at the top of `view()`; map your theme choice to the iced
  `Theme` via `ThemeChoice::theme()` or `Palette::iced_theme(name)` and pass it to
  the iced application builder.
- Keep your *domain* visuals (a metrics chart, a per-category color scale) in the
  app, composing rime primitives. `embate`'s `style.rs` (a ~45-line adapter holding
  only its persistence path + a per-step chart palette) is the reference for how
  thin the app side becomes.

## Gotchas

- **Golden images pin the look; they do not judge it.** The golden test says
  "this changed", not "this is right". Accepting a new golden is the moment a
  human has to look, at the `.actual.png` or at `cargo run -p rime-demo` (and
  for `canvas` widgets only the latter shows the truth). `demo/src/shot.rs`
  (`RIME_DEMO_SHOT=<path> cargo run -p rime-demo`) still captures the real
  GPU render of the window, for reviewing exactly what a user sees.
- **Content taller than the window needs `scrollable`.** Without one, iced
  doesn't just let a `Length::Shrink` column overflow past the window edge —
  past some height it silently stops rendering the remaining children. See
  the "Content taller than the window needs `scrollable`" section in
  [`ICED.md`](./ICED.md).
- **iced 0.14.** Styling is `fn(&Theme, Status) -> SomeStyle`, not objects; the
  five-slot `iced::theme::Palette` is *separate* from rime's nine-token `Palette`
  (the built-in widgets follow the former, rime's components the latter — keep them
  in step via `ThemeChoice`/`iced_theme`).
- `Cargo.lock` is git-ignored (this is a library); pin versions in `Cargo.toml`.
