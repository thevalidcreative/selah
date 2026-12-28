#!/usr/bin/env bash
# Downloads the voice model Selah bundles into src-tauri/resources/voice/, and
# checks that the files are exactly the ones Selah was tested with.
#
# Usage: packaging/fetch-voice-model.sh
set -euo pipefail

REPO="onnx-community/moonshine-base-ONNX"
REVISION="b1e9b6aae3c3c7298f10c3798393fdf38e8fbbad"

dest="$(cd "$(dirname "${BASH_SOURCE[0]}")/../src-tauri/resources/voice" && pwd)"

if command -v sha256sum >/dev/null; then sum() { sha256sum "$1"; }; else sum() { shasum -a 256 "$1"; }; fi

while read -r hash path; do
  file="$dest/$(basename "$path")"
  if [ -f "$file" ] && [ "$(sum "$file" | cut -d' ' -f1)" = "$hash" ]; then continue; fi
  curl -sSfL --retry 5 --retry-all-errors -o "$file.part" \
    "https://huggingface.co/$REPO/resolve/$REVISION/$path"
  actual="$(sum "$file.part" | cut -d' ' -f1)"
  if [ "$actual" != "$hash" ]; then
    echo "$path is not the expected file ($actual)" >&2
    rm -f "$file.part"
    exit 1
  fi
  mv "$file.part" "$file"
done <<'FILES'
1dd9ab0a7f987113d30affcba5a068d11c8f90fa0223caa3e491ade431ad9751 onnx/encoder_model_quantized.onnx
0b02cd62e2e65c2dd41ed04ea55590ea107250d678b0ed5406d89f20d8f27018 onnx/decoder_model_quantized.onnx
7b913404bdd039af4756783218af4440bc07fb7d6d8258d677e34f95b3ec416f tokenizer.json
FILES
echo "$dest"
