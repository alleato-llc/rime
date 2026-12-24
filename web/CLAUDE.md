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
- `src/components/` holds the two islands: the theme toggle and the palette
  picker.
- `src/lib/excerpt.ts` cuts the part between `// [page]` markers out of
  `../demo/examples/{site_shots,quickstart}.rs`. **The code the page prints is
  code the repo compiles**; change it there, not here.
- `src/styles/global.css` is the design system. The colors are **dorado's,
  value for value**, so the sites read as one family: change them together.
- `public/screenshots/` is written by `../scripts/site-shots.sh`
  (`../demo/examples/site_shots.rs`), never by hand. The script also renders
  `public/apple-touch-icon.png` from `public/favicon.svg`; keep that SVG plain
  enough for resvg (no CSS, no scripts).
- The palette list in `index.astro` follows `theme::builtin_themes()`. Adding
  a built-in palette means redrawing the pictures and adding its name there,
  and changing the "ten" in that section's text.

## Conventions

- No em dashes.
- Persuasive but truthful. No invented numbers, and nothing the kit does not
  do. The figures inside the pictures are sample data.
- "Used by" lists public repositories only.
- Keep the stack to Astro, Preact and TypeScript; ask before adding to it.

## Deploy

`.github/workflows/deploy-site.yml` runs `salpa deploy` on pushes to `main`
that touch the page, for `rime.alleato.dev`. Its header lists what must be
provisioned and configured first; until then the job is skipped.

## Verify

`npm run build`, then look at the page in both themes and at a phone width.
