#!/bin/sh
# Redraw the landing page's pictures (web/public/screenshots/*.png), its
# recording of the spreadsheet (web/public/video/sheet-*.mp4), and the
# home-screen icon from web/public/favicon.svg.
#
# They are rendered headless by demo/examples/site_shots/, with no window.
# Needs a GPU, macOS (for the fonts in the type samples) and, for the
# recording, ffmpeg. Run it after changing how a component on them looks,
# look at the result, and commit it.
#
#   scripts/site-shots.sh           everything
#   scripts/site-shots.sh stills    the pictures only
set -eu

cd "$(dirname "$0")/.."
cargo run --quiet --release -p rime-demo --example site_shots -- "$@"

if [ "${1:-}" = stills ]; then
    exit 0
fi

mkdir -p web/public/video
# A key frame where each part starts, so the page's chapter buttons land on it.
starts=$(sed -n 's/.*"at": \([0-9.]*\).*/\1/p' web/src/data/sheet.json | paste -s -d , -)
for mode in light dark; do
    frames=target/site-sheet/$mode
    ffmpeg -v error -y -f concat -i "$frames/frames.txt" \
        -vf "fps=30,scale=out_color_matrix=bt709:out_range=tv,format=yuv420p" \
        -c:v libx264 -preset veryslow -crf 21 -force_key_frames "$starts" \
        -colorspace bt709 -color_primaries bt709 -color_trc iec61966-2-1 \
        -movflags +faststart "web/public/video/sheet-$mode.mp4"
    # What shows before it plays: a moment with something selected.
    ffmpeg -v error -y -ss 3 -i "web/public/video/sheet-$mode.mp4" -frames:v 1 -q:v 3 \
        "web/public/video/sheet-$mode.jpg"
done
