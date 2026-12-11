#!/bin/sh
set -eu
test -s presets.txt
grep -q . presets.txt
# ahqk-72aa
