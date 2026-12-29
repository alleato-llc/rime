# CLAUDE.md

This is the `web/` part of the rime repo: the landing page. The kit it
advertises is the Rust workspace at the repo root (see the top-level
[CLAUDE.md](../CLAUDE.md)).

## What this is

A static Astro 5 site with `@astrojs/preact` and TypeScript, deliberately
mirroring the sibling `dorado`, `katydid` and `foxtrot` sites (same stack,
theme toggle, stylesheet structure and class names).

- `src/pages/index.astro` is the page: its content is data at the top of the
  file, rendered by the markup below. `REPO` there is the one source for the
  repository URL.
- `src/layouts/Layout.astro` is the shell. An inline script resolves the theme
  before first paint: a stored choice (`localStorage["rime-theme"]`) wins,
  otherwise it follows the system.
- `src/components/` holds the islands: the theme toggle, the palette picker,
  the slides (`Slides.tsx`: a track that scrolls and snaps, and never moves on
  its own) and the recordings (`Recording.tsx`: plays while on
  screen, not at all for a visitor who asks for less motion, and can be
  paused).
- `src/lib/excerpt.ts` cuts the part between `// [page:name]` markers out of
  `../demo/examples/site_shots/*.rs`, `quickstart.rs` and `live_chart.rs`. **The code the page
  prints is code the repo compiles**; change it there, not here.
- `src/lib/code.ts` is the code behind each component's name, cut the same way
  from `../demo/tests/side_by_side/`: `kit.rs` has every component, `plain.rs`
  the short ones again in plain iced, and the test beside them fails unless
  each pair draws the same pixels. A component with no plain half shows the
  length of its file in `../rime/src/widgets/`, counted at build time.
  `Compare.tsx` draws the pair; `Slides.tsx` opens one at a time. The build
  fails if a component has code and no slide names it.
- `src/styles/global.css` is the design system. The colors are **dorado's,
  value for value**, so the sites read as one family: change them together.
- `public/screenshots/`, `public/video/` and `src/data/*.json` (where the
  recordings' parts start, and the messages the live chart's app got) are written by `../scripts/site-shots.sh`
  (`../demo/examples/site_shots/`), never by hand. A slide is a function in
  `screens.rs`, a line in `main.rs` and an entry in `index.astro`; a part of
  a recording is a `chapter` in `sheet.rs` or `live.rs` and a sentence in `index.astro`,
  and the build fails without the sentence. The script also renders
  `public/apple-touch-icon.png` from `public/favicon.svg`; keep that SVG plain
  enough for resvg (no CSS, no scripts).
- The palette list in `index.astro` follows `theme::builtin_themes()`. Adding
  a built-in palette means redrawing the pictures and adding its name there,
  and changing the "sixteen" in that section's text.

## Conventions

- No em dashes.
- Persuasive but truthful. No invented numbers, and nothing the kit does not
  do. The figures inside the pictures are sample data.
- The components section shows every component; keep it that way.
- "Used by" lists public repositories only.
- Keep the stack to Astro, Preact and TypeScript; ask before adding to it.

## Deploy

`.github/workflows/deploy-site.yml` runs `salpa deploy` on pushes to `main`
that touch the page, for `rime.alleato.dev`. Its header lists what must be
provisioned and configured first; until then the job is skipped.

## Verify

`npm run build`, then look at the page in both themes and at a phone width.
