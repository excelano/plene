#!/bin/sh
# Renders the window's icon from the drawing, packaging/linux/plene-gui.svg, which is
# the one to edit. The PNG is committed because plene-gui is built with it inside.
#
#     ./packaging/icon.sh
#
# Author: David M. Anderson
# Built with AI assistance (Claude, Anthropic)
set -eu

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)

command -v rsvg-convert >/dev/null || { echo "icon.sh: needs rsvg-convert" >&2; exit 1; }
rsvg-convert --width 256 --height 256 --output "${here}/plene-gui.png" "${here}/linux/plene-gui.svg"
echo "wrote ${here}/plene-gui.png"
