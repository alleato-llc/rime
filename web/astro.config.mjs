// @ts-check
import { defineConfig } from "astro/config";
import preact from "@astrojs/preact";

// A static site: one page and two Preact islands (the theme toggle and the
// palette picker), with the pictures served from `public/`.
export default defineConfig({
  integrations: [preact()],
  // Emit flat files (about.html, not about/index.html) so extensionless URLs
  // resolve cleanly on static hosts that append `.html`.
  build: { format: "file" },
  // The page prints code from ../demo/examples; let the dev server read it.
  vite: { server: { fs: { allow: [".."] } } },
});
