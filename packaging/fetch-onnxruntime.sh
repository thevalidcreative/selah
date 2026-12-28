#!/usr/bin/env bash
# Downloads the ONNX Runtime library Selah bundles into src-tauri/resources/.
#
# Usage: packaging/fetch-onnxruntime.sh [linux-x64|win-x64|osx-arm64|osx-x86_64]
# The platform defaults to the current machine. Prints the library's path.
set -euo pipefail

# `ort` is built with its api-23 feature, so this must be 1.23 or newer.
# Speech recognition hangs on older versions.
VERSION="1.23.2"

if [ $# -gt 0 ]; then
  platform="$1"
else
  case "$(uname -s)-$(uname -m)" in
    Linux-x86_64) platform=linux-x64 ;;
    Darwin-arm64) platform=osx-arm64 ;;
    Darwin-x86_64) platform=osx-x86_64 ;;
    MINGW*-x86_64 | MSYS*-x86_64) platform=win-x64 ;;
    *) echo "Unsupported machine: $(uname -s) $(uname -m)" >&2; exit 1 ;;
  esac
fi

case "$platform" in
  linux-x64) ext=tgz lib=libonnxruntime.so ;;
  osx-arm64 | osx-x86_64) ext=tgz lib=libonnxruntime.dylib ;;
  win-x64) ext=zip lib=onnxruntime.dll ;;
  *) echo "Unknown platform: $platform" >&2; exit 1 ;;
esac

dest="$(cd "$(dirname "${BASH_SOURCE[0]}")/../src-tauri/resources" && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
name="onnxruntime-${platform}-${VERSION}"

cd "$work"
curl -sSfL --retry 3 -o "ort.$ext" \
  "https://github.com/microsoft/onnxruntime/releases/download/v${VERSION}/${name}.${ext}"
if [ "$ext" = zip ]; then
  # Git Bash may lack unzip; Windows' own bsdtar reads zip files.
  if command -v unzip >/dev/null; then unzip -q ort.zip; else /c/Windows/System32/tar.exe -xf ort.zip; fi
else
  tar -xzf ort.tgz
fi
cp -L "$name/lib/$lib" "$dest/$lib"
echo "$dest/$lib"
