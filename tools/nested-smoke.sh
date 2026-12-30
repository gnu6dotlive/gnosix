#!/usr/bin/env bash
# GNOSIX nested smoke harness: starts an isolated Hyprland (start-hyprland,
# private session bus, private XDG dirs), runs gnos-ux-scene in product mode,
# waits for READY/HEALTHY, checks the layer set and captures a screenshot.
#
#   tools/nested-smoke.sh <gnos-ux-scene binary>
#   GNOS_NESTED_PINS="a.desktop,b.desktop" tools/nested-smoke.sh <binary>
#
# Output: .ci-cache/nested/smoke-<timestamp>-<pid>/ (scene.out, scene.png, logs).
set -euo pipefail
if [ -z "${GNOS_NESTED_PRIVATE_BUS:-}" ] && command -v dbus-run-session >/dev/null; then
  export GNOS_NESTED_PRIVATE_BUS=1
  exec dbus-run-session -- "$0" "$@"
fi
SCENE="${1:?scene binary}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT_ROOT="${GNOS_NESTED_OUT:-$ROOT/.ci-cache/nested}"
mkdir -p "$OUT_ROOT"
RUN="$OUT_ROOT/smoke-$(date +%Y%m%d-%H%M%S)-$$"
mkdir -p "$RUN"/{config,state,cache,data,home,logs}
cleanup() {
  [ -n "${SCENE_PID:-}" ] && kill "$SCENE_PID" 2>/dev/null || true
  [ -n "${HYPR_PID:-}" ] && kill -TERM "$HYPR_PID" 2>/dev/null || true
  sleep 0.3
  [ -n "${HYPR_PID:-}" ] && kill -KILL "$HYPR_PID" 2>/dev/null || true
  wait "${SCENE_PID:-}" 2>/dev/null || true
  wait "${HYPR_PID:-}" 2>/dev/null || true
  if [ -n "${SIG_DIR:-}" ] && [ -d "$SIG_DIR" ]; then
    cp "$SIG_DIR/hyprland.log" "$RUN/logs/hyprland.log" 2>/dev/null || true
    rm -rf "$SIG_DIR" 2>/dev/null || true
  fi
}
trap cleanup EXIT
export XDG_CONFIG_HOME="$RUN/config"
export XDG_STATE_HOME="$RUN/state"
export XDG_CACHE_HOME="$RUN/cache"
export XDG_DATA_HOME="$RUN/data"
if [ -n "${GNOS_NESTED_SURFACES_JSON:-}" ]; then
  mkdir -p "$XDG_CONFIG_HOME/gnosix"
  printf '%s\n' "$GNOS_NESTED_SURFACES_JSON" > "$XDG_CONFIG_HOME/gnosix/surfaces.json"
fi
if [ -n "${GNOS_NESTED_PINS:-}" ]; then
  mkdir -p "$XDG_STATE_HOME/gnosix"
  python3 - "$XDG_STATE_HOME/gnosix/deck.json" "$GNOS_NESTED_PINS" <<'PY'
import json, sys
pins = [p.strip() for p in sys.argv[2].split(',') if p.strip()]
open(sys.argv[1], 'w').write(json.dumps({"schema": "gnosix.deck.v1", "pinned": pins}) + "\n")
PY
fi
mkdir -p "$XDG_CONFIG_HOME/hypr"
cat > "$XDG_CONFIG_HOME/hypr/hyprland.lua" <<'CONF'
hl.config({
    general = {
        gaps_in = 0,
        gaps_out = 0,
        border_size = 0,
    },
    decoration = {
        rounding = 0,
        blur = { enabled = false },
        shadow = { enabled = false },
    },
    misc = {
        disable_hyprland_logo = true,
        disable_splash_rendering = true,
        force_default_wallpaper = 0,
        background_color = "rgba(000000FF)",
    },
    cursor = {
        no_hardware_cursors = true,
    },
})
hl.monitor({ output = "", mode = "preferred", position = "auto", scale = 1 })
CONF
LIST_BEFORE=$(ls -1 "$XDG_RUNTIME_DIR/hypr" 2>/dev/null | sort)
WAYLAND_BEFORE=$(ls -1 "$XDG_RUNTIME_DIR"/wayland-* 2>/dev/null | sort)
env -u HYPRLAND_INSTANCE_SIGNATURE \
  WAYLAND_DISPLAY="${WAYLAND_DISPLAY:-wayland-1}" \
  XDG_SESSION_TYPE=wayland XDG_CURRENT_DESKTOP=Hyprland \
  start-hyprland -- -c "$XDG_CONFIG_HOME/hypr/hyprland.lua" \
  >"$RUN/logs/hyprland.out" 2>"$RUN/logs/hyprland.err" &
HYPR_PID=$!
SIG=""
SOCK=""
for _ in $(seq 1 150); do
  if ! kill -0 "$HYPR_PID" 2>/dev/null; then
    echo "HYPR_EXITED" >&2
    cat "$RUN/logs/hyprland.err" >&2 || true
    exit 1
  fi
  LIST_NOW=$(ls -1 "$XDG_RUNTIME_DIR/hypr" 2>/dev/null | sort)
  NEW=$(comm -13 <(printf '%s\n' "$LIST_BEFORE") <(printf '%s\n' "$LIST_NOW") | head -1)
  WAYLAND_NOW=$(ls -1 "$XDG_RUNTIME_DIR"/wayland-* 2>/dev/null | sort)
  NEWSOCK=$(comm -13 <(printf '%s\n' "$WAYLAND_BEFORE") <(printf '%s\n' "$WAYLAND_NOW") | head -1)
  if [ -n "$NEW" ] && [ -n "$NEWSOCK" ]; then SIG="$NEW"; SOCK="$(basename "$NEWSOCK")"; break; fi
  sleep 0.1
done
if [ -z "$SIG" ] || [ -z "$SOCK" ]; then echo "NO_SIGNATURE_OR_SOCKET" >&2; cat "$RUN/logs/hyprland.err" >&2 || true; exit 1; fi
SIG_DIR="$XDG_RUNTIME_DIR/hypr/$SIG"
export HYPRLAND_INSTANCE_SIGNATURE="$SIG"
export WAYLAND_DISPLAY="$SOCK"
for _ in $(seq 1 100); do
  if hyprctl monitors -j >"$RUN/logs/monitors.json" 2>"$RUN/logs/hyprctl.err"; then break; fi
  if ! kill -0 "$HYPR_PID" 2>/dev/null; then echo "HYPR_DIED" >&2; cat "$RUN/logs/hyprland.err" >&2 || true; exit 1; fi
  sleep 0.1
done
echo "SIG=$SIG SOCK=$SOCK MONITORS=$(cat "$RUN/logs/monitors.json" | head -c 300)"
"$SCENE" --sdk8-topology-reconcile --product-scene --review-native-rail \
  >"$RUN/logs/scene.out" 2>"$RUN/logs/scene.err" &
SCENE_PID=$!
# Wait for the scene to report HEALTHY (max 25 s), then capture.
READY=0
for _ in $(seq 1 250); do
  if ! kill -0 "$SCENE_PID" 2>/dev/null; then break; fi
  if grep -qE 'GNOS_UX_HEALTH_RECEIPT .*phase=READY .*health=HEALTHY' "$RUN/logs/scene.out"; then READY=1; break; fi
  sleep 0.1
done
for _ in $(seq 1 50); do
  hyprctl layers -j >"$RUN/logs/layers.json" 2>"$RUN/logs/layers.err" || true
  grep -q '"namespace": "gnos.ux:scene"' "$RUN/logs/layers.json" && break
  sleep 0.1
done
# A capture taken the instant the layer appears sees the compositor's
# fade-in (roughly 60 % brightness on the wallpaper). Let the first frames
# settle before measuring the resting scene.
sleep 1.2
if command -v grim >/dev/null; then
  grim "$RUN/scene.png" 2>"$RUN/logs/grim.err" || true
fi
echo "RUN=$RUN"
if [ "$READY" != 1 ] || ! grep -q '"namespace": "gnos.ux:scene"' "$RUN/logs/layers.json"; then
  echo "SMOKE_FAIL ready=$READY" >&2
  tail -30 "$RUN/logs/scene.out" >&2 || true
  tail -20 "$RUN/logs/scene.err" >&2 || true
  exit 1
fi
echo "SMOKE_OK layers=$(grep -c '"namespace"' "$RUN/logs/layers.json") screenshot=$RUN/scene.png"
