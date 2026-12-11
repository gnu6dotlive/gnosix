#!/usr/bin/env bash
# decklabv3's local chain (8t, DL-017): build, node tests, the browser QA on
# three seeds and the ops check, in that order, with one exit code (0 only if
# every step passes). Local only: no remote pipeline is a test bench.
#
#   tools/ci.sh
#   DECKLAB_CHROME=…  DECKLAB_PLAYWRIGHT=…  DECKLAB_QA_OUT=…  DECKLAB_SEEDS="2026 7 99"  tools/ci.sh
#
# The QA writes its captures and logs out of the repository (DECKLAB_QA_OUT).
set -u
cd "$(dirname "$0")/.." || exit 2

PW="${DECKLAB_PLAYWRIGHT:-/usr/lib/node_modules/@playwright/cli/node_modules/playwright-core}"
CHROME="${DECKLAB_CHROME:-$HOME/.cache/ms-playwright/chromium_headless_shell-1228/chrome-headless-shell-linux64/chrome-headless-shell}"
OUT="${DECKLAB_QA_OUT:-${TMPDIR:-/tmp}/decklabv3-qa}"
SEEDS="${DECKLAB_SEEDS:-2026 7 99}"
export DECKLAB_PLAYWRIGHT="$PW" DECKLAB_CHROME="$CHROME"

echo "decklabv3 ci — $(date -Iseconds)"
echo "  node      $(node --version 2>&1)"
echo "  python    $(python3 --version 2>&1)"
echo "  playwright $(node -p "require('$PW/package.json').version" 2>&1)"
echo "  chromium  $("$CHROME" --version 2>&1 | head -1)"
echo "  qa out    $OUT"

fail=0
summary=()
step() { # name, command…
  local name=$1; shift
  echo "== $name"
  if "$@"; then summary+=("ok    $name"); else summary+=("FAIL  $name"); fail=1; fi
}
qa() { # seed
  local log="$OUT/qa-$1.log"
  mkdir -p "$OUT/$1"
  QA_FUZZ_SEED="$1" node qa/run.cjs "$OUT/$1" > "$log" 2>&1
  local code=$?
  tail -1 "$log"
  grep '^FAIL' "$log" | cut -c1-300
  return $code
}

step build python3 build.py
step "node tests" node --test tests/
for s in $SEEDS; do step "qa seed $s" qa "$s"; done
step "ops check" python3 ops/tools/check_ops.py

echo "== summary"
printf '  %s\n' "${summary[@]}"
exit $fail
