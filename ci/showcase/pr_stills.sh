#!/usr/bin/env bash
# Keeps a PR's latest stills on the showcase-prs pre-release (spec 0005), where its comment
# links them: uploads `<dir>/*.png`, then deletes that PR's older stills (`pr<N>-*`).
# Usage: ci/showcase/pr_stills.sh <pr> <dir>   (needs GH_TOKEN and GH_REPO)
set -euo pipefail
shopt -s nullglob

pr=$1 dir=$2
release=showcase-prs
gh release view "$release" > /dev/null 2>&1 ||
  gh release create "$release" --prerelease --title "Showcase: PR stills" \
    --notes "The latest showcase stills of each PR that changes the game (spec 0005)."
stills=("$dir"/*.png)
if [ ${#stills[@]} -gt 0 ]; then
  gh release upload "$release" "${stills[@]}" --clobber
fi
kept=" "
for still in "${stills[@]}"; do kept+="$(basename "$still") "; done
gh release view "$release" --json assets --jq '.assets[].name' | grep "^pr$pr-" |
  while read -r name; do
    if [[ "$kept" != *" $name "* ]]; then gh release delete-asset "$release" "$name" -y; fi
  done || true
