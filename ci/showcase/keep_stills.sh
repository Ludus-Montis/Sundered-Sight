#!/usr/bin/env bash
# Keeps one set of showcase stills and clips on a pre-release (specs 0005 and 0006): uploads
# `<dir>/<prefix>*.png` and `<dir>/<prefix>*.webm`, then deletes that pre-release's other
# `<prefix>*` assets, the older captures of the same PR (`pr<N>-`) or of main (`showcase-`).
# A clip's frames are in a folder under <dir>, so they are never uploaded. Makes the
# pre-release, titled <title>, if missing.
# Usage: ci/showcase/keep_stills.sh <release> <title> <prefix> <dir>   (needs GH_TOKEN, GH_REPO)
set -euo pipefail
shopt -s nullglob

release=$1 title=$2 prefix=$3 dir=$4
gh release view "$release" > /dev/null 2>&1 ||
  gh release create "$release" --prerelease --title "$title" \
    --notes "Showcase stills (spec 0005), kept by ci/showcase/keep_stills.sh."
stills=("$dir/$prefix"*.png "$dir/$prefix"*.webm)
if [ ${#stills[@]} -gt 0 ]; then
  gh release upload "$release" "${stills[@]}" --clobber
fi
kept=" "
for still in "${stills[@]}"; do kept+="$(basename "$still") "; done
gh release view "$release" --json assets --jq '.assets[].name' | grep "^$prefix" |
  while read -r name; do
    if [[ "$kept" != *" $name "* ]]; then gh release delete-asset "$release" "$name" -y; fi
  done || true
