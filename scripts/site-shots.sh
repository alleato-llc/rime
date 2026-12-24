#!/bin/sh
# Redraw the landing page's pictures: web/public/screenshots/*.png, and the
# home-screen icon from web/public/favicon.svg.
#
# They are rendered headless by demo/examples/site_shots.rs, with no window.
# Needs a GPU. Run it after changing how a component on them looks, look at
# the result, and commit the PNGs.
set -eu

cd "$(dirname "$0")/.."
cargo run --quiet -p rime-demo --example site_shots
