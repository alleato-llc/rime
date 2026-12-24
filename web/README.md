# rime web

The landing page. A static [Astro](https://astro.build/) site with Preact
islands, on the same setup as the sibling `dorado`, `katydid` and `foxtrot`
sites.

```sh
npm install
npm run dev      # local dev server
npm run build    # static output to dist/
npm run preview  # serve the built dist/
```

The pictures in `public/screenshots/` are drawn by the kit itself, headless:
`../scripts/site-shots.sh` redraws them all (it needs a GPU). Run it when a
component on them changes, look at the result, and commit it.

Conventions and deployment are in [CLAUDE.md](CLAUDE.md).
