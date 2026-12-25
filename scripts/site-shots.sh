#!/bin/sh
# Redraw the landing page's pictures (web/public/screenshots/*.png), its
# recordings of the spreadsheet and the live chart
# (web/public/video/{sheet,live}-*.mp4), and the
# home-screen icon from web/public/favicon.svg.
#
# They are rendered headless by demo/examples/site_shots/, with no window.
# Needs a GPU, macOS (for the fonts in the type samples) and, for the
# recordings, ffmpeg. Run it after changing how a component on them looks,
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
# join NAME SECOND: the frames as a video in each mode, and the still that shows
# before it plays, taken at SECOND.
join() {
    # A key frame where each part starts, so the page's chapter buttons land
    # on it.
    starts=$(sed -n 's/.*"at": \([0-9.]*\).*/\1/p' "web/src/data/$1.json" | paste -s -d , -)
    for mode in light dark; do
        frames=target/site-$1/$mode
        ffmpeg -v error -y -f concat -i "$frames/frames.txt" \
            -vf "fps=30,scale=out_color_matrix=bt709:out_range=tv,format=yuv420p" \
            -c:v libx264 -preset veryslow -crf 21 -force_key_frames "$starts" \
            -colorspace bt709 -color_primaries bt709 -color_trc iec61966-2-1 \
            -movflags +faststart "web/public/video/$1-$mode.mp4"
        ffmpeg -v error -y -ss "$2" -i "web/public/video/$1-$mode.mp4" -frames:v 1 -q:v 3 \
            "web/public/video/$1-$mode.jpg"
    done
}
join sheet 3 # something is selected
join live 7  # the limit is down among the readings
