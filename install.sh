#!/bin/bash
# Install or update Omareader for the current user, under ~/.local.
#
#   curl -fsSL https://raw.githubusercontent.com/silvaivanilto/omareader/main/install.sh | bash
#   curl -fsSL .../install.sh | bash -s -- --uninstall
#
# Downloads the latest release for x86-64; elsewhere, or with --source, builds
# from source instead. Either way scripts/install.py does the installing, so the
# result is the same as `make install PREFIX=~/.local` from a clone.

set -euo pipefail

REPO=silvaivanilto/omareader
PREFIX=${PREFIX:-$HOME/.local}
mode=release
for arg in "$@"; do
  case $arg in
    --source) mode=source ;;
    --uninstall) mode=uninstall ;;
    -h | --help)
      sed -n '2,9p' "$0" 2>/dev/null || true
      exit 0
      ;;
    *)
      echo "Unknown option: $arg" >&2
      exit 1
      ;;
  esac
done

say() { printf '\033[1m==>\033[0m %s\n' "$*"; }
need() { command -v "$1" >/dev/null || { echo "Omareader's installer needs $1" >&2; exit 1; }; }

need curl
need tar
need python3

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

fetch_source() {
  say "Downloading the source"
  curl -fsSL "https://github.com/$REPO/archive/refs/heads/main.tar.gz" | tar xz -C "$work"
  src=$(echo "$work"/omareader-main)
}

if [[ $mode == uninstall ]]; then
  fetch_source
  python3 "$src/scripts/install.py" --uninstall --prefix "$PREFIX"
  update-desktop-database "$PREFIX/share/applications" 2>/dev/null || true
  say "Omareader removed. Your library and settings stay in ~/.local/share/omareader and ~/.config/omareader."
  exit 0
fi

if [[ $mode == release && $(uname -m) != x86_64 ]]; then
  say "No prebuilt release for $(uname -m); building from source"
  mode=source
fi

if [[ $mode == release ]]; then
  base="https://github.com/$REPO/releases/latest/download"
  say "Downloading the latest release"
  if curl -fsSL "$base/omareader-x86_64.tar.gz" -o "$work/omareader.tar.gz" &&
    curl -fsSL "$base/omareader-x86_64.tar.gz.sha256" -o "$work/omareader.tar.gz.sha256"; then
    (cd "$work" && sed 's/omareader-x86_64.tar.gz/omareader.tar.gz/' omareader.tar.gz.sha256 | sha256sum -c --quiet -)
    tar xzf "$work/omareader.tar.gz" -C "$work"
    src=$(echo "$work"/omareader-*-x86_64)
    # A release is built on Arch; check it can find its libraries here.
    if ldd "$src/target/release/omareader" | grep -q 'not found'; then
      say "The release doesn't run on this system; building from source"
      mode=source
    fi
  else
    say "No release available; building from source"
    mode=source
  fi
fi

if [[ $mode == source ]]; then
  if ! command -v cargo >/dev/null; then
    if command -v pacman >/dev/null; then
      say "Installing build tools"
      sudo pacman -S --needed --noconfirm rust base-devel clang cmake pkgconf libxkbcommon libxkbcommon-x11
    else
      echo "Building Omareader needs Rust (https://rustup.rs), clang, cmake, pkg-config and libxkbcommon" >&2
      exit 1
    fi
  fi
  fetch_source
  say "Building (this takes a few minutes the first time)"
  (cd "$src" && cargo build --release --locked)
fi

say "Installing into $PREFIX"
python3 "$src/scripts/install.py" --prefix "$PREFIX"
update-desktop-database "$PREFIX/share/applications" 2>/dev/null || true

if command -v xdg-mime >/dev/null; then
  xdg-mime default omareader.desktop application/pdf application/epub+zip
fi

case ":$PATH:" in
  *":$PREFIX/bin:"*) ;;
  *) say "Add $PREFIX/bin to your PATH to run omareader from a terminal" ;;
esac
say "Omareader $("$PREFIX/bin/omareader" --version 2>/dev/null | awk '{print $NF}') is installed. Find it in the app launcher (Super + Space)."
