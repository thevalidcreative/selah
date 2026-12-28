#!/usr/bin/env bash
# Starts an installed copy of Selah and checks its log to prove that the
# bundled ONNX Runtime, voice model and Bible translations actually work.
#
# Usage: packaging/smoke-test.sh <path to the installed executable>
# Expects a machine where Selah has never run. Linux needs a display (xvfb-run).
set -euo pipefail

exe="$1"
[ -f "$exe" ] || { echo "Not installed: $exe" >&2; exit 1; }
unset ORT_DYLIB_PATH

case "$(uname -s)" in
  Linux) data="${XDG_DATA_HOME:-$HOME/.local/share}" ;;
  Darwin) data="$HOME/Library/Application Support" ;;
  *) data="$(cygpath "$APPDATA")" ;;
esac
data="$data/app.selah.desktop"
[ ! -e "$data" ] || { echo "Selah has already run here: $data" >&2; exit 1; }

"$exe" &
pid=$!
trap 'kill $pid 2>/dev/null || true' EXIT

log() { find "$data/logs" -type f -exec cat {} + 2>/dev/null || true; }

# The display count ends start-up; the voice model opens in the background.
for _ in $(seq 60); do
  if log | grep -q 'displays' && log | grep -q 'voice model'; then break; fi
  kill -0 $pid 2>/dev/null || break
  sleep 1
done
sleep 3
echo "--- log"; log; echo "---"

failed=0
check() { if log | grep -q "$2"; then echo "ok: $1"; else echo "FAILED: $1"; failed=1; fi; }
check "start-up finished" 'displays'
check "ONNX Runtime found in the app's own resources" 'ONNX Runtime ready.*resources.*onnxruntime'
check "voice model opened from the app's own resources" 'voice model ready.*resources.*voice'
check "three Bible translations installed" 'bundled Bible translations installed.*3'
if kill -0 $pid 2>/dev/null; then echo "ok: still running"; else echo "FAILED: app exited"; failed=1; fi
exit $failed
