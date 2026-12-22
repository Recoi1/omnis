#!/usr/bin/env bash
# Omnis v4.0 Cross-Platform Build Helper (macOS Apple Silicon Metal & Linux/SteamOS AppImage/Flatpak)
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

OS="$(uname -s)"
echo "[Omnis v4.0] Building cross-platform bundle for $OS ($(uname -m))..."

if [ "$OS" = "Darwin" ]; then
  echo "Building macOS Apple Silicon (aarch64-apple-darwin) .dmg & .app..."
  npx --yes @tauri-apps/cli@2 build --target aarch64-apple-darwin --bundles dmg,app
elif [ "$OS" = "Linux" ]; then
  echo "Building Linux / SteamOS AppImage & .deb bundles..."
  npx --yes @tauri-apps/cli@2 build --bundles appimage,deb
else
  echo "Run on Windows via: npx.cmd --yes @tauri-apps/cli@2 build"
fi
