#!/bin/sh
# Build a .tex file with Tectonic for LaTeX Workshop.
#
# Tectonic writes the PDF in place, so a viewer that refreshes mid-build loads a
# half-written file and shows a blank, 0-page document. Instead, build into a
# temporary folder next to the output and move the finished files into place;
# a rename within one folder is atomic, so the viewer only ever sees a complete PDF.
#
# Usage: latex-build.sh <file.tex> <output dir>
set -eu

doc="$1"
outdir="$2"
tectonic="${TECTONIC:-$HOME/.cargo/bin/tectonic}"

tmp=$(mktemp -d "$outdir/.latex-build.XXXXXX")
trap 'rm -rf "$tmp"' EXIT

status=0
"$tectonic" -X compile --synctex --keep-logs --outdir "$tmp" "$doc" || status=$?

# Always keep the log so errors are inspectable; only replace the PDF on success.
for log in "$tmp"/*.log; do
  [ -e "$log" ] && mv -f "$log" "$outdir/"
done
if [ "$status" -ne 0 ]; then
  exit "$status"
fi
for f in "$tmp"/*; do
  [ -e "$f" ] && mv -f "$f" "$outdir/"
done
