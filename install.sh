#!/bin/sh
# Installs Keyledge on a Mac, or updates it:
#   curl -fsSL https://raw.githubusercontent.com/Iamreyansh/keyledge/main/install.sh | sh
# It downloads the newest release from GitHub and puts Keyledge.app in Applications. No password, nothing else is changed.
set -eu

say() { printf '%s\n' "$*"; }
stop() { say "Keyledge was not installed: $*" >&2; exit 1; }

# Everything sits in one function, so a download that breaks off halfway runs nothing.
main() {
  [ "$(uname -s)" = Darwin ] || stop "this command is for Macs."
  # An Intel answer can also come from a Terminal running under Rosetta.
  [ "$(uname -m)" = arm64 ] || [ "$(sysctl -n hw.optional.arm64 2>/dev/null)" = 1 ] || stop "it needs an Apple chip (M1 or newer)."
  [ "$(sw_vers -productVersion | cut -d. -f1)" -ge 13 ] || stop "it needs macOS 13 or newer."

  tmp=$(mktemp -d)
  trap 'hdiutil detach "$tmp/disk" -quiet >/dev/null 2>&1 || true; rm -rf "$tmp"' EXIT

  if [ -n "${KEYLEDGE_DMG:-}" ]; then
    cp "$KEYLEDGE_DMG" "$tmp/k.dmg" # used by our own tests
  else
    say "Looking for the newest version..."
    url=$(curl -fsSL "https://api.github.com/repos/Iamreyansh/keyledge/releases?per_page=20" | grep -o 'https://github.com/Iamreyansh/keyledge/releases/download/[^"]*_aarch64\.dmg' | head -n 1) || true
    [ -n "$url" ] || stop "no Mac version was found, or GitHub could not be reached."
    say "Downloading ${url##*/}..."
    curl -fL --progress-bar -o "$tmp/k.dmg" "$url" || stop "the download failed."
  fi

  mkdir "$tmp/disk"
  hdiutil attach "$tmp/k.dmg" -nobrowse -readonly -quiet -mountpoint "$tmp/disk" || stop "the download is damaged."
  codesign --verify --deep --strict "$tmp/disk/Keyledge.app" || stop "the download is damaged."

  dir=/Applications
  [ -w "$dir" ] || { dir="$HOME/Applications"; mkdir -p "$dir"; }
  # Copy first, then swap, so a failed copy never leaves you without the app.
  rm -rf "$dir/.Keyledge.new"
  cp -R "$tmp/disk/Keyledge.app" "$dir/.Keyledge.new" || stop "could not write to $dir."
  pkill -x keyledge 2>/dev/null && sleep 1 || true
  rm -rf "$dir/Keyledge.app"
  mv "$dir/.Keyledge.new" "$dir/Keyledge.app"

  [ -n "${KEYLEDGE_NO_OPEN:-}" ] || open "$dir/Keyledge.app"
  say "Keyledge is in $dir. Its menu is at the top right of your screen."
  say "macOS asks once before the deck may press keys. To remove Keyledge, quit it and drag it to the Bin."
}
main "$@"
