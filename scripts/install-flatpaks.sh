#!/usr/bin/env bash
set -euo pipefail

FLATPAK_LIST="${CHELIPEDS_FLATPAK_LIST:-/etc/chelipeds/flatpaks.txt}"

if [[ ! -f "$FLATPAK_LIST" ]]; then
  echo "Flatpak manifest not found: $FLATPAK_LIST" >&2
  exit 1
fi

flatpak --system remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo

while IFS= read -r line || [[ -n "$line" ]]; do
  # Strip comments and surrounding whitespace.
  app="${line%%#*}"
  app="${app#"${app%%[![:space:]]*}"}"
  app="${app%"${app##*[![:space:]]}"}"
  [[ -z "$app" ]] && continue
  flatpak install --system -y --noninteractive flathub "$app"
done < "$FLATPAK_LIST"
