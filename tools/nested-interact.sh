#!/usr/bin/env bash
# GNOSIX nested interaction harness: an isolated Hyprland (start-hyprland,
# private session bus, private XDG dirs) drives gnos-ux-scene with real
# pointer presses via ydotool and captures screenshots + telemetry.
#
#   tools/nested-interact.sh <gnos-ux-scene binary>
#
# Checks: menu open, lock/unlock rows, Utilities, edit mode, + zone 0, add
# Notifications, Settings; restores the host pointer at exit.
set -euo pipefail
if [ -z "${GNOS_NESTED_PRIVATE_BUS:-}" ] && command -v dbus-run-session >/dev/null; then
  export GNOS_NESTED_PRIVATE_BUS=1
  exec dbus-run-session -- "$0" "$@"
fi
SCENE="${1:?scene binary}"
# ADR-027: the window→card helper ships beside the scene binary.
export PATH="$(dirname "$SCENE"):$PATH"
SCENE_HELPER="$(cd "$(dirname "$SCENE")" && pwd)/gnosix-window-card-helper"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT_ROOT="${GNOS_NESTED_OUT:-$ROOT/.ci-cache/nested}"
mkdir -p "$OUT_ROOT"
RUN="$OUT_ROOT/interact-$(date +%Y%m%d-%H%M%S)-$$"
mkdir -p "$RUN"/{config,state,cache,data,logs}
# ADR-027: keep the nested shell's gesture socket (and clipboard watcher)
# private from the live scene; the helper inherits this through Hyprland.
export GNOSIX_WINDOW_CARD_SOCKET="$RUN/window-card.sock"
cat > "$RUN/window-card-helper" <<WRAP
#!/bin/sh
exec "$SCENE_HELPER" hold --socket "$RUN/window-card.sock" "\$@"
WRAP
chmod +x "$RUN/window-card-helper"
PARENT_SIG="${HYPRLAND_INSTANCE_SIGNATURE:-}"
PARENT_WAYLAND="${WAYLAND_DISPLAY:-wayland-1}"
parent_hypr() {
  env -u HYPRLAND_INSTANCE_SIGNATURE WAYLAND_DISPLAY="$PARENT_WAYLAND" HYPRLAND_INSTANCE_SIGNATURE="$PARENT_SIG" hyprctl "$@"
}
nested_hypr() {
  env HYPRLAND_INSTANCE_SIGNATURE="$SIG" WAYLAND_DISPLAY="$SOCK" hyprctl "$@"
}
SOCKET_DIR="${GNOS_NESTED_SOCKET_DIR:-/tmp/opencode}"
mkdir -p "$SOCKET_DIR"
YD_SOCK="$SOCKET_DIR/ydotool-$$.sock"
yd() {
  YDOTOOL_SOCKET="$YD_SOCK" ydotool "$@"
}
move_host_abs() {
  local tx="$1" ty="$2" pos cx cy dx dy sx sy i
  for i in $(seq 1 240); do
    pos=$(parent_hypr cursorpos 2>/dev/null | tr -d ' ') || break
    cx="${pos%,*}"; cy="${pos#*,}"
    dx=$(( tx - cx )); dy=$(( ty - cy ))
    if [ "${dx#-}" -le 2 ] && [ "${dy#-}" -le 2 ]; then return 0; fi
    sx=$(( dx / 2 )); sy=$(( dy / 2 ))
    [ "$sx" -gt 80 ] && sx=80; [ "$sx" -lt -80 ] && sx=-80
    [ "$sy" -gt 80 ] && sy=80; [ "$sy" -lt -80 ] && sy=-80
    [ "$sx" -eq 0 ] && [ "$dx" -ne 0 ] && sx=$(( dx > 0 ? 1 : -1 ))
    [ "$sy" -eq 0 ] && [ "$dy" -ne 0 ] && sy=$(( dy > 0 ? 1 : -1 ))
    yd mousemove -x "$sx" -y "$sy" >/dev/null 2>&1 || return 0
    sleep 0.018
  done
}
click_nested() {
  local nx="$1" ny="$2" button="${3:-0xC0}"
  # The parent may move our window (layout/focus changes): read where it
  # stands now before aiming.
  local origin
  origin=$(parent_hypr clients -j 2>/dev/null | python3 -c 'import json,sys; a=sys.argv[1]; d=json.load(sys.stdin); w=next((x for x in d if x["address"]==a),None); print(w["at"][0], w["at"][1]) if w else None' "$WADDR" 2>/dev/null || true)
  if [ -n "$origin" ] && [ "$origin" != "None" ]; then
    read -r WX WY <<<"$origin"
  fi
  local hx=$(( WX + ${nx%.*} )) hy=$(( WY + ${ny%.*} ))
  move_host_abs "$hx" "$hy"
  # The host and the nested compositor exchange relative pointer motion:
  # a large sweep can lose a step on the way, leaving the nested cursor
  # short of the host cursor. Close the gap on the nested position before
  # pressing, or a narrow target (the stash handle) gets a click beside it.
  local i pos cx cy dx dy sx sy
  for i in $(seq 1 40); do
    pos=$(nested_hypr cursorpos 2>/dev/null | tr -d ' ') || break
    cx="${pos%,*}"; cy="${pos#*,}"
    dx=$(( ${nx%.*} - cx )); dy=$(( ${ny%.*} - cy ))
    if [ "${dx#-}" -le 1 ] && [ "${dy#-}" -le 1 ]; then break; fi
    sx=$dx; sy=$dy
    [ "$sx" -gt 24 ] && sx=24; [ "$sx" -lt -24 ] && sx=-24
    [ "$sy" -gt 24 ] && sy=24; [ "$sy" -lt -24 ] && sy=-24
    yd mousemove -x "$sx" -y "$sy" >/dev/null 2>&1 || break
    sleep 0.04
  done
  sleep 0.2
  yd click "$button" >/dev/null 2>&1
  sleep 0.45
}
screenshot() {
  grim "$RUN/$1" 2>>"$RUN/logs/grim.err" || true
}
scroll_page_to() {
  local slug="$1" sign="$2" line
  for _ in $(seq 1 40); do
    line=$(grep 'GNOS_UX_UXE05_SETTINGS .*page=windows' "$RUN/logs/scene.out" | tail -1)
    if printf '%s' "$line" | grep -q "$slug@"; then return 0; fi
    YDOTOOL_SOCKET="$YD_SOCK" ydotool mousemove --wheel -x 0 -y "$sign" >/dev/null 2>&1 || true
    sleep 0.15
  done
  return 1
}

scroll_settings_to() {
  local page="$1" slug="$2" sign="$3" line=""
  for _ in $(seq 1 60); do
    line=$(grep "GNOS_UX_UXE05_SETTINGS .*page=$page" "$RUN/logs/scene.out" | tail -1)
    y=$(printf '%s' "$line" | grep -o "$slug@\[[0-9.-]*,[0-9.-]*" | head -1 | cut -d, -f2)
    if [ -n "$y" ] && awk -v y="$y" 'BEGIN { exit !(y > 240 && y < 850) }'; then return 0; fi
    YDOTOOL_SOCKET="$YD_SOCK" ydotool mousemove --wheel -x 0 -y "$sign" >/dev/null 2>&1 || true
    sleep 0.15
  done
  return 1
}

stabilize_stash() {
  local count="$1" prev="" same=0 cur i
  for i in $(seq 1 160); do
    cur=$(grep "GNOS_UX_STASH state=observed count=$count" "$RUN/logs/scene.out" | tail -1 | sed 's/.*rect=//')
    if [ -n "$cur" ] && [ "$cur" = "$prev" ]; then
      same=$((same + 1))
      [ "$same" -ge 10 ] && return 0
    else
      same=0
    fi
    prev="$cur"
    YDOTOOL_SOCKET="$YD_SOCK" ydotool mousemove -x $(( (i % 2) * 8 - 4 )) -y 0 >/dev/null 2>&1 || true
    sleep 0.08
  done
  return 1
}

log_has() {
  grep -qE "$1" "$RUN/logs/scene.out" 2>/dev/null
}
wait_log() {
  local pat="$1" timeout="${2:-20}"
  for _ in $(seq 1 $((timeout * 10))); do
    if log_has "$pat"; then return 0; fi
    sleep 0.1
  done
  return 1
}
cleanup() {
  [ -n "${WESTON_PID:-}" ] && kill "$WESTON_PID" 2>/dev/null || true
  [ -f "$RUN/weston2.pid" ] && kill "$(cat "$RUN/weston2.pid")" 2>/dev/null || true
  if [ -n "${CURSOR_SAVED:-}" ] && [ -S "${YD_SOCK:-/nonexistent}" ]; then
    local cx cy
    cx="${CURSOR_SAVED%,*}"; cy="${CURSOR_SAVED#*,}"
    move_host_abs "$cx" "$cy" || true
  fi
  [ -n "${YD_PID:-}" ] && kill "$YD_PID" 2>/dev/null || true
  rm -f "${YD_SOCK:-}" 2>/dev/null || true
  [ -n "${SCENE_PID:-}" ] && kill "$SCENE_PID" 2>/dev/null || true
  [ -n "${HYPR_PID:-}" ] && kill -TERM "$HYPR_PID" 2>/dev/null || true
  sleep 0.2
  [ -n "${HYPR_PID:-}" ] && kill -KILL "$HYPR_PID" 2>/dev/null || true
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
pins = [x.strip() for x in sys.argv[2].split(',') if x.strip()]
open(sys.argv[1], 'w').write(json.dumps({"schema": "gnosix.deck.v1", "pinned": pins}) + "\n")
PY
fi
# Q9 applications: keep the reference fixture's 12 apps (two rows) by hiding
# the others in the isolated test config; hidden_apps is a native preference.
if [ -n "${GNOS_INTERACT_WALLPAPER:-}" ]; then
  mkdir -p "$XDG_CONFIG_HOME/gnosix"
  python3 - "$XDG_CONFIG_HOME/gnosix/wallpaper.json" "$GNOS_INTERACT_WALLPAPER" <<'PY'
import json, sys
open(sys.argv[1], 'w').write(json.dumps({"enabled": True, "picture": sys.argv[2], "fit": "cover"}) + "\n")
PY
fi
if [ -n "${GNOS_INTERACT_KEEP_APPS:-}" ]; then
  mkdir -p "$XDG_CONFIG_HOME/gnosix"
  python3 - "$XDG_CONFIG_HOME/gnosix/surfaces.json" "$GNOS_INTERACT_KEEP_APPS" <<'PY'
import json, os, sys
keep = {x.strip() for x in sys.argv[2].split(',') if x.strip()}
roots = [os.path.join(d, 'applications') for d in
         [os.environ.get('XDG_DATA_HOME', os.path.expanduser('~/.local/share'))]
         + os.environ.get('XDG_DATA_DIRS', '/usr/local/share:/usr/share').split(':')
         + [os.path.expanduser('~/.local/share')]]
ids = set()
for root in roots:
    if os.path.isdir(root):
        for name in os.listdir(root):
            if name.endswith('.desktop'):
                ids.add(name)
hidden = sorted(ids - keep)
open(sys.argv[1], 'w').write(json.dumps({'appstack': {'hidden_apps': hidden}}) + '\n')
print('Q9_KEEP_APPS hidden=%d keep=%d' % (len(hidden), len(ids & keep)))
PY
fi
mkdir -p "$XDG_CONFIG_HOME/hypr"
if [ -n "${GNOS_INTERACT_SEED_CONF_DIR:-}" ]; then
  cp "$GNOS_INTERACT_SEED_CONF_DIR/hyprland.conf" "$XDG_CONFIG_HOME/hypr/hyprland.conf"
  cp "$GNOS_INTERACT_SEED_CONF_DIR/gnosix.conf" "$XDG_CONFIG_HOME/hypr/gnosix.conf"
fi
cat > "$XDG_CONFIG_HOME/hypr/hyprland.lua" <<CONF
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
        inactive_timeout = 1,
    },
})
hl.monitor({ output = "", mode = "preferred", position = "auto", scale = 1 })
-- ADR-027: SUPER+CTRL+hold on an open window arms the window→card gesture.
hl.bind("SUPER + CTRL + mouse:272", function() hl.exec_cmd("$RUN/window-card-helper") end, { mouse = true })
-- ADR-030: retuile Hyprland délégué (snippet géré par le shell).
pcall(dofile, "$XDG_CONFIG_HOME/hypr/gnosix-retile.lua")
CONF
# Parent state before nested
parent_hypr clients -j > "$RUN/logs/parent-clients-before.json" 2>/dev/null || echo '[]' > "$RUN/logs/parent-clients-before.json"
CURSOR_SAVED=$(parent_hypr cursorpos 2>/dev/null | tr -d ' ' || true)
LIST_BEFORE=$(ls -1 "$XDG_RUNTIME_DIR/hypr" 2>/dev/null | sort)
WAYLAND_BEFORE=$(ls -1 "$XDG_RUNTIME_DIR"/wayland-* 2>/dev/null | sort)
env -u HYPRLAND_INSTANCE_SIGNATURE \
  WAYLAND_DISPLAY="$PARENT_WAYLAND" \
  XDG_SESSION_TYPE=wayland XDG_CURRENT_DESKTOP=Hyprland \
  start-hyprland -- -c "$XDG_CONFIG_HOME/hypr/hyprland.lua" \
  >"$RUN/logs/hyprland.out" 2>"$RUN/logs/hyprland.err" &
HYPR_PID=$!
SIG=""; SOCK=""
for _ in $(seq 1 150); do
  kill -0 "$HYPR_PID" 2>/dev/null || { echo HYPR_EXITED; cat "$RUN/logs/hyprland.err"; exit 1; }
  LIST_NOW=$(ls -1 "$XDG_RUNTIME_DIR/hypr" 2>/dev/null | sort)
  NEW=$(comm -13 <(printf '%s\n' "$LIST_BEFORE") <(printf '%s\n' "$LIST_NOW") | head -1)
  WAYLAND_NOW=$(ls -1 "$XDG_RUNTIME_DIR"/wayland-* 2>/dev/null | sort)
  NEWSOCK=$(comm -13 <(printf '%s\n' "$WAYLAND_BEFORE") <(printf '%s\n' "$WAYLAND_NOW") | head -1)
  if [ -n "$NEW" ] && [ -n "$NEWSOCK" ]; then SIG="$NEW"; SOCK="$(basename "$NEWSOCK")"; break; fi
  sleep 0.1
done
[ -n "$SIG" ] && [ -n "$SOCK" ] || { echo NO_SIGNATURE; cat "$RUN/logs/hyprland.err"; exit 1; }
SIG_DIR="$XDG_RUNTIME_DIR/hypr/$SIG"
export HYPRLAND_INSTANCE_SIGNATURE="$SIG"
export WAYLAND_DISPLAY="$SOCK"
for _ in $(seq 1 100); do
  if nested_hypr monitors -j >"$RUN/logs/monitors.json" 2>/dev/null; then break; fi
  sleep 0.1
done
if [ -n "${GNOS_INTERACT_SIZE:-}" ]; then
  RESIZE_W="${GNOS_INTERACT_SIZE%x*}"
  RESIZE_H="${GNOS_INTERACT_SIZE#*x}"
  for _ in $(seq 1 100); do
    if parent_hypr repl "for _,w in ipairs(hl.get_windows()) do if w.class==\"aquamarine\" then if not w.floating then pcall(function() hl.dispatch(hl.dsp.window.float({ window = w })) end) end return tostring(hl.dispatch(hl.dsp.window.resize({ window = w, x = $RESIZE_W, y = $RESIZE_H }))) end end return \"absent\"" 2>/dev/null | grep -q true; then
      echo "INTERACT_RESIZE ${RESIZE_W}x${RESIZE_H}"
      break
    fi
    sleep 0.05
  done
  for _ in $(seq 1 100); do
    nested_hypr monitors -j >"$RUN/logs/monitors.json" 2>/dev/null || true
    if python3 - "$RUN/logs/monitors.json" "$RESIZE_W" "$RESIZE_H" <<'PY2'
import json,sys
try:
 wh=json.load(open(sys.argv[1]))[0]
 ok=int(wh['width'])==int(sys.argv[2]) and int(wh['height'])==int(sys.argv[3])
except Exception:
 ok=False
raise SystemExit(0 if ok else 1)
PY2
    then break; fi
    sleep 0.05
  done
fi
SCENE_ENV=()
if [ -n "${GNOS_INTERACT_SCENE_DATA_DIRS:-}" ]; then
  SCENE_ENV=(env XDG_DATA_DIRS="$GNOS_INTERACT_SCENE_DATA_DIRS")
fi
SCENE_EXTRA=()
if [ -n "${GNOS_INTERACT_SCENE_ARGS:-}" ]; then
  read -r -a SCENE_EXTRA <<< "$GNOS_INTERACT_SCENE_ARGS"
fi
"${SCENE_ENV[@]}" "$SCENE" --sdk8-topology-reconcile --product-scene --review-native-rail \
  "${SCENE_EXTRA[@]}" \
  >"$RUN/logs/scene.out" 2>"$RUN/logs/scene.err" &
SCENE_PID=$!
wait_log 'GNOS_UX_HEALTH_RECEIPT .*phase=READY .*health=HEALTHY' 25 || { echo NO_READY; tail -30 "$RUN/logs/scene.out"; exit 1; }
sleep 1
screenshot 01-startup.png
# Find nested window in parent and map coordinates
parent_hypr clients -j > "$RUN/logs/parent-clients-after.json"
read -r WADDR WX WY WIDTH HEIGHT < <(python3 - "$RUN/logs/parent-clients-before.json" "$RUN/logs/parent-clients-after.json" <<'PY'
import json,sys
before={c['address'] for c in json.load(open(sys.argv[1]))}
after=json.load(open(sys.argv[2]))
new=[c for c in after if c['address'] not in before]
assert len(new)==1, new
c=new[0]
print(c['address'], c['at'][0], c['at'][1], c['size'][0], c['size'][1])
PY
)
echo "WINDOW=$WADDR at=$WX,$WY size=$WIDTH x $HEIGHT"
if [ -n "${GNOS_INTERACT_PARK:-1}" ]; then
  # The operator's live shell (gnos.ux:scene, layer-shell top) sits above
  # normal windows on the host: where its Bar or Deck claims pointer input
  # it intercepts clicks meant for the nested window. Park the ephemeral
  # nested window on a free spot of the largest host output (top-centre,
  # clear of the left Bar, the bottom Deck and the top-right desktop clock).
  parent_hypr monitors -j > "$RUN/logs/parent-monitors.json" 2>/dev/null || echo '[]' > "$RUN/logs/parent-monitors.json"
  read -r PARK_WS PARK_X PARK_Y < <(python3 - "$RUN/logs/parent-monitors.json" "$WIDTH" "$HEIGHT" <<'PY'
import json, sys
w, h = int(sys.argv[2]), int(sys.argv[3])
mons = json.load(open(sys.argv[1]))
def logical(m):
    if int(m.get("transform", 0)) in (1, 3):
        return m["height"], m["width"]
    return m["width"], m["height"]
ok = [m for m in mons if logical(m)[0] >= w + 200 and logical(m)[1] >= h + 200]
m = max(ok or mons, key=lambda m: logical(m)[0] * logical(m)[1])
mw, mh = logical(m)
ws = (m.get("activeWorkspace") or {}).get("name") or "1"
x = m["x"] + max(70, (mw - w) // 2)
y = m["y"] + 40
print(ws, x, y)
PY
)
  if [ -n "${PARK_X:-}" ] && [ -n "${PARK_Y:-}" ]; then
    parent_hypr repl "for _,w in ipairs(hl.get_windows()) do if w.class==\"aquamarine\" then if not w.floating then pcall(function() hl.dispatch(hl.dsp.window.float({ window = w })) end) end hl.dispatch(hl.dsp.window.move({ window = w, workspace = \"$PARK_WS\" })) return tostring(hl.dispatch(hl.dsp.window.move({ window = w, x = $PARK_X, y = $PARK_Y }))) end end return \"absent\"" >/dev/null 2>&1 || true
    sleep 0.4
    parent_hypr clients -j > "$RUN/logs/parent-clients-parked.json" 2>/dev/null || echo '[]' > "$RUN/logs/parent-clients-parked.json"
    read -r WX WY WIDTH HEIGHT < <(python3 - "$RUN/logs/parent-clients-parked.json" "$WADDR" <<'PY'
import json, sys
d = json.load(open(sys.argv[1]))
w = next((c for c in d if c["address"] == sys.argv[2]), None)
if w:
    print(w["at"][0], w["at"][1], w["size"][0], w["size"][1])
PY
)
    echo "WINDOW_PARKED at=$WX,$WY size=$WIDTH x $HEIGHT workspace=$PARK_WS"
  fi
fi
# start ydotool daemon
YDOTOOL_SOCKET="$YD_SOCK" ydotoold -p "$YD_SOCK" -P 0600 >"$RUN/logs/ydotoold.log" 2>&1 &
YD_PID=$!
for _ in $(seq 1 50); do [ -S "$YD_SOCK" ] && break; sleep 0.05; done
[ -S "$YD_SOCK" ] || { echo NO_YDOTOOL; cat "$RUN/logs/ydotoold.log"; exit 1; }
# Focus the nested window: click an empty patch of it once.
HOME_ADDR=$(parent_hypr -j activewindow 2>/dev/null | python3 -c 'import json,sys; print(json.load(sys.stdin).get("address",""))' || true)
if [ "$HOME_ADDR" != "$WADDR" ]; then
  echo "focusing nested window (active=$HOME_ADDR wanted=$WADDR)"
  click_nested 700 500 0xC0
  sleep 0.4
fi
ACTIVE_NOW=$(parent_hypr -j activewindow 2>/dev/null | python3 -c 'import json,sys; print(json.load(sys.stdin).get("address",""))' || true)
echo "ACTIVE_PARENT=$ACTIVE_NOW"
# Parse latest module rects from scene log
if ! python3 - "$RUN/logs/scene.out" <<'PY' > "$RUN/logs/layout.txt"
import re,sys
lines=open(sys.argv[1]).read().splitlines()
mods=[]
for line in lines:
    if line.startswith('GNOS_UX_BAR_MODULES'):
        mods=re.findall(r'\{(\w+) rect=\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]\}', line)
if not mods:
    sys.exit('no modules')
for name,x,y,w,h in mods:
    print(f'{name} {float(x):.1f} {float(y):.1f} {float(w):.1f} {float(h):.1f}')
PY
then
  if [ "${GNOS_INTERACT_STOP:-}" = "bar-travel" ]; then
    : > "$RUN/logs/layout.txt"
  else
    echo NO_MODULES >&2
    exit 1
  fi
fi
cat "$RUN/logs/layout.txt"
# 0v2) ciblé : survol d'une carte du Deck (vague + étiquette + nom).
if [ "${GNOS_INTERACT_STOP:-}" = "deck-hover" ]; then
  DECK_LINE=$(grep '^GNOS_UX_DECK ' "$RUN/logs/scene.out" | tail -1)
  read -r CX CY < <(python3 - "$DECK_LINE" <<'PYD'
import re,sys
m=re.search(r'cards=\[\{[^}]*rect=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x+w/2), int(y+h/2))
PYD
)
  echo "DECK_HOVER_CARD=$CX,$CY"
  move_host_abs $(( WX + CX )) $(( WY + CY )) || true
  for _ in $(seq 1 40); do
    pos=$(nested_hypr cursorpos 2>/dev/null | tr -d ' ') || break
    cx="${pos%,*}"; cy="${pos#*,}"
    dx=$(( CX - cx )); dy=$(( CY - cy ))
    if [ "${dx#-}" -le 1 ] && [ "${dy#-}" -le 1 ]; then break; fi
    sx=$dx; sy=$dy
    [ "$sx" -gt 24 ] && sx=24; [ "$sx" -lt -24 ] && sx=-24
    [ "$sy" -gt 24 ] && sy=24; [ "$sy" -lt -24 ] && sy=-24
    yd mousemove -x "$sx" -y "$sy" >/dev/null 2>&1 || break
    sleep 0.04
  done
  if ! wait_log 'GNOS_UX_DECK_HOVER card=[^ ]+ pointer=' 5; then
    echo DECK_HOVER_NO_CARD >&2
    grep -E 'GNOS_UX_DECK_HOVER|GNOS_UX_DECK_WAVE' "$RUN/logs/scene.out" | tail -4 >&2
    exit 1
  fi
  if ! wait_log 'GNOS_UX_DECK_WAVE state=settled amount=1.000 frames=[0-9]+ hovered=[^N]' 5; then
    echo DECK_HOVER_WAVE_FAILED >&2
    grep 'GNOS_UX_DECK_WAVE' "$RUN/logs/scene.out" | tail -4 >&2
    exit 1
  fi
  sleep 0.7
  screenshot 01i-deck-hover.png
  grep -E 'GNOS_UX_DECK_HOVER|GNOS_UX_DECK_WAVE state=settled' "$RUN/logs/scene.out" | tail -2
  echo DECK_HOVER_OK
  exit 0
fi
# 0w) V-009: the Bar travelling between edges, arms in the material field.
if [ "${GNOS_INTERACT_STOP:-}" = "bar-travel" ]; then
  sleep 2.0
  screenshot 01g-bar-travel.png
  grep 'GNOS_UX_TOPO_TRANSITION' "$RUN/logs/scene.out" | tail -3 || true
  grep 'GNOS_UX_SHELL_FIELD' "$RUN/logs/scene.out" | tail -4 || true
  echo BAR_TRAVEL_CAPTURE_OK
  exit 0
fi
# 0x) V-009: the material law over a picture wallpaper.
if [ "${GNOS_INTERACT_STOP:-}" = "matiere-photo" ]; then
  if ! wait_log 'GNOS_UX_WALLPAPER .*outcome=ready' 15; then
    echo MATIERE_PHOTO_WALLPAPER_FAILED >&2
    grep 'GNOS_UX_WALLPAPER' "$RUN/logs/scene.out" | tail -4 >&2
    exit 1
  fi
  move_host_abs $(( WX + 700 )) $(( WY + 500 )) || true
  sleep 1.4
  screenshot 01f-matiere-photo.png
  echo MATIERE_PHOTO_OK
  exit 0
fi
# 0y) V-008: a Joker card of the default hand plays its macro (run with an
# empty application catalog so no launch step starts an external app).
if [ "${GNOS_INTERACT_STOP:-}" = "joker-run" ]; then
  DECK_LINE=$(grep '^GNOS_UX_DECK ' "$RUN/logs/scene.out" | tail -1)
  read -r JX JY < <(python3 - "$DECK_LINE" <<'PYD'
import re,sys
m=re.search(r'\{joker:macro\.focus-mode[^}]*rect=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x+w/2), int(y+h/2))
PYD
)
  echo "JOKER_CARD=$JX,$JY"
  click_nested "$JX" "$JY" 0xC0
  if ! wait_log 'GNOS_UX_MACRO state=run id=macro.focus-mode name="Focus mode" steps=4' 5; then
    echo JOKER_RUN_FAILED >&2
    grep -E 'GNOS_UX_MACRO' "$RUN/logs/scene.out" | tail -6 >&2
    exit 1
  fi
  grep 'GNOS_UX_MACRO_STEP id=macro.focus-mode' "$RUN/logs/scene.out" | tail -4
  STEP_TIMES=$(grep 'GNOS_UX_MACRO_STEP id=macro.focus-mode' "$RUN/logs/scene.out" | tail -4 | sed -n 's/.*elapsed_ms=//p' | paste -sd, -)
  if ! python3 - "$STEP_TIMES" <<'PYD'
import sys
v = [int(x) for x in sys.argv[1].split(',') if x]
if len(v) != 4:
    raise SystemExit(1)
gaps = [b - a for a, b in zip(v, v[1:])]
assert all(110 <= g <= 400 for g in gaps), gaps
assert v[-1] >= 330, v
PYD
  then
    echo JOKER_GAP_FAILED >&2
    echo "JOKER_GAP=$STEP_TIMES" >&2
    exit 1
  fi
  echo "JOKER_GAP=$STEP_TIMES"
  echo JOKER_RUN_OK
  exit 0
fi
# 0y2) V-008: a Joker tile pulled out of the AppStack onto the desktop
# plays its macro (K6/O8): the AppStack retracts with the ghost, the drop
# on the desktop runs the macro and the AppStack stays closed.
if [ "${GNOS_INTERACT_STOP:-}" = "joker-drag" ]; then
  DECK=$(grep '^GNOS_UX_DECK deck=' "$RUN/logs/scene.out" | tail -1)
  read -r ASX ASY < <(python3 - "$DECK" <<'PYD'
import re,sys
m=re.search(r'gnosix\.appstack rect=\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PYD
)
  echo "JOKER_DRAG_DECK=$ASX,$ASY"
  move_host_abs $(( WX + ASX )) $(( WY + ASY )) || true
  sleep 0.5
  DECK=$(grep '^GNOS_UX_DECK ' "$RUN/logs/scene.out" | tail -1)
  read -r ASX ASY < <(python3 - "$DECK" <<'PYD'
import re,sys
m=re.search(r'gnosix\.appstack rect=\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PYD
)
  click_nested "$ASX" "$ASY" 0xC0
  if ! wait_log 'GNOS_UX_APPSTACK state=opened' 5; then
    echo JOKER_DRAG_OPEN_FAILED >&2
    grep '^GNOS_UX_APPSTACK ' "$RUN/logs/scene.out" | tail -3 >&2
    exit 1
  fi
  APP_LINE=""
  for _ in $(seq 1 50); do
    APP_LINE=$(grep '^GNOS_UX_APPSTACK ' "$RUN/logs/scene.out" | grep 'rail=\[' | tail -1 || true)
    [ -n "$APP_LINE" ] && break
    sleep 0.1
  done
  read -r JRX JRY < <(python3 - "$APP_LINE" <<'PYD'
import re,sys
m=re.search(r'\{jokers rect=\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PYD
)
  echo "JOKER_DRAG_RAIL=$JRX,$JRY"
  click_nested "$JRX" "$JRY" 0xC0
  if ! wait_log 'GNOS_UX_APPSTACK state=.*scope=jokers.*tiles=\[.*joker-macro-focus-mode' 5; then
    echo JOKER_DRAG_TAB_FAILED >&2
    grep '^GNOS_UX_APPSTACK ' "$RUN/logs/scene.out" | tail -3 | cut -c1-400 >&2
    exit 1
  fi
  JOKER_TILE_LINE=$(grep '^GNOS_UX_APPSTACK state=.*scope=jokers.*entry=joker-macro-focus-mode' "$RUN/logs/scene.out" | tail -1)
  read -r TX TY < <(python3 - "$JOKER_TILE_LINE" <<'PYD'
import re,sys
m=re.search(r'entry=joker-macro-focus-mode[^{}]*rect=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x+w/2), int(y+h/2))
PYD
)
  echo "JOKER_TILE=$TX,$TY"
  move_host_abs $(( WX + TX )) $(( WY + TY )) || true
  sleep 0.25
  YDOTOOL_SOCKET="$YD_SOCK" ydotool click 0x40 >/dev/null 2>&1
  sleep 0.15
  move_host_abs $(( WX + 600 )) $(( WY + 320 )) || true
  sleep 0.4
  screenshot 01h-joker-drag.png
  YDOTOOL_SOCKET="$YD_SOCK" ydotool click 0x80 >/dev/null 2>&1
  if ! wait_log 'GNOS_UX_MACRO state=run id=macro.focus-mode' 5; then
    echo JOKER_DRAG_RUN_FAILED >&2
    grep -E 'GNOS_UX_DECK_DRAG|GNOS_UX_MACRO|GNOS_UX_APPSTACK' "$RUN/logs/scene.out" | tail -8 >&2
    exit 1
  fi
  if ! grep -q 'GNOS_UX_DECK_DRAG state=start source=tile key=joker:macro\.focus-mode' "$RUN/logs/scene.out" \
     || ! grep -q 'GNOS_UX_DECK_DRAG state=drop key=joker:macro\.focus-mode target=launch' "$RUN/logs/scene.out"; then
    echo JOKER_DRAG_RECEIPT_FAILED >&2
    grep 'GNOS_UX_DECK_DRAG' "$RUN/logs/scene.out" | tail -6 >&2
    exit 1
  fi
  if ! grep -q 'GNOS_UX_MACRO_PLACE id=macro.focus-mode ws=Some([0-9]*) activated=' "$RUN/logs/scene.out" \
     || ! grep -q 'GNOS_UX_MACRO_STEP id=macro.focus-mode index=0 action=wm.ws.3 outcome=Ok detail=place_decides' "$RUN/logs/scene.out"; then
    echo JOKER_PLACE_FAILED >&2
    grep -E 'GNOS_UX_MACRO_PLACE|GNOS_UX_MACRO_STEP' "$RUN/logs/scene.out" | tail -5 >&2
    exit 1
  fi
  grep 'GNOS_UX_DECK_DRAG' "$RUN/logs/scene.out" | tail -4
  grep -E 'GNOS_UX_MACRO_PLACE|GNOS_UX_MACRO_STEP id=macro.focus-mode' "$RUN/logs/scene.out" | tail -5
  echo JOKER_DRAG_OK
  exit 0
fi
# 0z) V-006: the keyboard standing on a Deck module token spreads the tokens
# (the mockup's `deckmodule` focus), and Tab returns to the Bar.
deck_pitch() {
  python3 - "$RUN/logs/scene.out" <<'PYD'
import re,sys
mods=[]
for line in open(sys.argv[1]).read().splitlines():
    if line.startswith('GNOS_UX_DECK '):
        part=line.split('modules=[',1)[1].split('] menu=',1)[0]
        mods=[float(m.group(1)) for m in re.finditer(r'rect=\[([\d.-]+)', part)]
print(f'{mods[1]-mods[0]:.1f}' if len(mods)>=2 else '')
PYD
}
if [ "${GNOS_INTERACT_STOP:-}" = "deck-keys" ]; then
  REST_PITCH=$(deck_pitch)
  echo "DECK_KEYS_REST_PITCH=$REST_PITCH"
  move_host_abs $(( WX + 700 )) $(( WY + 500 )) || true
  sleep 0.3
  kill -USR1 "$SCENE_PID"
  if ! wait_log 'GNOS_UX_BAR_KEYS state=start' 5; then
    echo DECK_KEYS_SIGNAL_FAILED >&2
    grep -E 'GNOS_UX_BAR_KEYS' "$RUN/logs/scene.out" | tail -4 >&2
    exit 1
  fi
  sleep 0.3
  YDOTOOL_SOCKET="$YD_SOCK" ydotool key 15:1 15:0 >/dev/null 2>&1
  if ! wait_log 'GNOS_UX_BAR_KEYS state=focus region=deck module=' 5; then
    echo DECK_KEYS_TAB_FAILED >&2
    grep -E 'GNOS_UX_BAR_KEYS' "$RUN/logs/scene.out" | tail -4 >&2
    exit 1
  fi
  if ! wait_log 'GNOS_UX_DECK_SPREAD state=settled value=1.000 frames=' 5; then
    echo DECK_KEYS_SPREAD_SPRING_FAILED >&2
    grep -E 'GNOS_UX_DECK_SPREAD' "$RUN/logs/scene.out" | tail -4 >&2
    exit 1
  fi
  SPREAD_LINE=$(grep 'GNOS_UX_DECK_SPREAD state=settled value=1.000 frames=' "$RUN/logs/scene.out" | tail -1)
  SPREAD_FRAMES=$(printf '%s' "$SPREAD_LINE" | sed 's/.*frames=//')
  echo "DECK_KEYS_SPREAD_FRAMES=$SPREAD_FRAMES"
  if [ "${SPREAD_FRAMES:-0}" -lt 2 ]; then
    echo DECK_KEYS_SPREAD_NOT_ANIMATED >&2
    exit 1
  fi
  SPREAD_PITCH=""
  for _ in $(seq 1 40); do
    SPREAD_PITCH=$(deck_pitch)
    if [ -n "$SPREAD_PITCH" ] && python3 -c "import sys; sys.exit(0 if float('$SPREAD_PITCH') > float('$REST_PITCH') + 8 else 1)"; then break; fi
    sleep 0.1
  done
  echo "DECK_KEYS_SPREAD_PITCH=$SPREAD_PITCH"
  if [ -z "$SPREAD_PITCH" ] || ! python3 -c "import sys; sys.exit(0 if float('$SPREAD_PITCH') > float('$REST_PITCH') + 8 else 1)"; then
    echo DECK_KEYS_SPREAD_FAILED >&2
    grep '^GNOS_UX_DECK ' "$RUN/logs/scene.out" | tail -3 >&2
    exit 1
  fi
  sleep 0.4
  screenshot 01e-deck-keys.png
  # Right arrow moves to the next Deck module.
  FIRST_FOCUS=$(grep 'GNOS_UX_BAR_KEYS state=focus region=deck' "$RUN/logs/scene.out" | tail -1)
  YDOTOOL_SOCKET="$YD_SOCK" ydotool key 106:1 106:0 >/dev/null 2>&1
  sleep 0.3
  SECOND_FOCUS=$(grep 'GNOS_UX_BAR_KEYS state=focus region=deck' "$RUN/logs/scene.out" | tail -1)
  if [ "$FIRST_FOCUS" = "$SECOND_FOCUS" ]; then
    echo DECK_KEYS_ARROW_FAILED >&2; exit 1
  fi
  # Tab returns to the Bar and the tokens close up again.
  YDOTOOL_SOCKET="$YD_SOCK" ydotool key 15:1 15:0 >/dev/null 2>&1
  if ! wait_log 'GNOS_UX_BAR_KEYS state=focus region=bar' 5; then
    echo DECK_KEYS_BACK_FAILED >&2; exit 1
  fi
  if ! wait_log 'GNOS_UX_DECK_SPREAD state=settled value=0.000 frames=' 5; then
    echo DECK_KEYS_CLOSE_SPRING_FAILED >&2
    grep -E 'GNOS_UX_DECK_SPREAD' "$RUN/logs/scene.out" | tail -4 >&2
    exit 1
  fi
  BACK_PITCH=""
  for _ in $(seq 1 40); do
    BACK_PITCH=$(deck_pitch)
    if [ -n "$BACK_PITCH" ] && python3 -c "import sys; sys.exit(0 if float('$BACK_PITCH') < float('$SPREAD_PITCH') - 8 else 1)"; then break; fi
    sleep 0.1
  done
  echo "DECK_KEYS_BACK_PITCH=$BACK_PITCH"
  if [ -z "$BACK_PITCH" ] || ! python3 -c "import sys; sys.exit(0 if float('$BACK_PITCH') < float('$SPREAD_PITCH') - 8 else 1)"; then
    echo DECK_KEYS_CLOSE_FAILED >&2
    grep '^GNOS_UX_DECK ' "$RUN/logs/scene.out" | tail -3 >&2
    exit 1
  fi
  YDOTOOL_SOCKET="$YD_SOCK" ydotool key 1:1 1:0 >/dev/null 2>&1
  if ! wait_log 'GNOS_UX_BAR_KEYS state=stop' 5; then
    echo DECK_KEYS_STOP_FAILED >&2; exit 1
  fi
  echo DECK_KEYS_OK
  exit 0
fi
# 0a) ADR-018: the « Modules » menu token opens its sheet of pinned modules.
if [ "${GNOS_INTERACT_STOP:-}" = "deck-menu" ]; then
  DECK_MENU=$(grep '^GNOS_UX_DECK ' "$RUN/logs/scene.out" | tail -1 | grep -o 'menu=\[[^]]*\]' | head -1 | sed 's/menu=\[//;s/\]//')
  if [ -z "$DECK_MENU" ]; then echo DECK_MENU_TOKEN_MISSING >&2; exit 1; fi
  read -r MX MY < <(python3 - "$DECK_MENU" <<'PYD'
import sys
x,y,w,h=map(float,sys.argv[1].split(',')); print(int(x+w/2), int(y+h/2))
PYD
)
  echo "DECK_MENU_TOKEN=$MX,$MY"
  click_nested "$MX" "$MY" 0xC0
  if ! wait_log 'GNOS_UX_DECK_SHEET state=open trigger=press key=modmenu items=\[module:gnosix.dictation;module:gnosix.settings' 5; then
    echo DECK_MENU_SHEET_OPEN_FAILED >&2
    grep -E 'GNOS_UX_DECK_SHEET|GNOS_UX_DECK ' "$RUN/logs/scene.out" | tail -4 >&2
    exit 1
  fi
  if ! wait_log 'GNOS_UX_SHELL_FIELD .*members=3 edge_loops=1 continuous=true' 5; then
    echo DECK_MENU_FIELD_FAILED >&2
    grep 'GNOS_UX_SHELL_FIELD' "$RUN/logs/scene.out" | tail -3 >&2
    exit 1
  fi
  move_host_abs $(( WX + 700 )) $(( WY + 500 )) || true
  sleep 1.4
  screenshot 01c-deck-menu-sheet.png
  # Clicking the menu token again closes the sheet.
  click_nested "$MX" "$MY" 0xC0
  if ! wait_log 'GNOS_UX_DECK_SHEET state=closed reason=press' 5; then
    echo DECK_MENU_SHEET_CLOSE_FAILED >&2
    exit 1
  fi
  echo DECK_MENU_OK
  exit 0
fi
# 0a2) ADR-025: a Deck card dropped on the Deck lands on a flight under the
# resolved held.card->deck.* contract (duration/path/turn from Mouvements).
if [ "${GNOS_INTERACT_STOP:-}" = "deck-flight" ]; then
  DECK_LINE=$(grep '^GNOS_UX_DECK ' "$RUN/logs/scene.out" | tail -1)
  read -r CX CY < <(python3 - "$DECK_LINE" <<'PYD'
import re,sys
m=re.search(r'cards=\[\{[^}]*rect=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x+w/2), int(y+h/2))
PYD
)
  echo "DECK_FLIGHT_CARD=$CX,$CY"
  move_host_abs $(( WX + CX )) $(( WY + CY )) || true
  sleep 0.15
  YDOTOOL_SOCKET="$YD_SOCK" ydotool click 0x40 >/dev/null 2>&1
  sleep 0.15
  move_host_abs $(( WX + CX + 150 )) $(( WY + CY )) || true
  if ! wait_log 'GNOS_UX_DECK_DRAG state=start source=card' 5; then
    echo DECK_FLIGHT_DRAG_FAILED >&2
    grep -E 'GNOS_UX_DECK_DRAG|GNOS_UX_DECK ' "$RUN/logs/scene.out" | tail -4 >&2
    exit 1
  fi
  sleep 0.15
  YDOTOOL_SOCKET="$YD_SOCK" ydotool click 0x80 >/dev/null 2>&1
  if ! wait_log 'GNOS_UX_FLIGHT state=start key=.* contract=held.card->deck.* dur_ms=800 path=Arc turn=FlipY' 3; then
    echo DECK_FLIGHT_START_FAILED >&2
    grep -E 'GNOS_UX_FLIGHT|GNOS_UX_DECK_DRAG' "$RUN/logs/scene.out" | tail -6 >&2
    exit 1
  fi
  if ! wait_log 'GNOS_UX_RETILE state=start dur_ms=140 contract=desktop.layout->desktop.layout' 3; then
    echo DECK_RETILE_START_FAILED >&2
    grep -E 'GNOS_UX_RETILE|GNOS_UX_FLIGHT' "$RUN/logs/scene.out" | tail -6 >&2
    exit 1
  fi
  sleep 0.25
  screenshot 01i-deck-flight.png
  if ! wait_log 'GNOS_UX_FLIGHT state=settled key=.* contract=held.card->deck.*' 3; then
    echo DECK_FLIGHT_SETTLE_FAILED >&2
    grep 'GNOS_UX_FLIGHT' "$RUN/logs/scene.out" | tail -4 >&2
    exit 1
  fi
  if ! wait_log 'GNOS_UX_RETILE state=settled' 3; then
    echo DECK_RETILE_SETTLE_FAILED >&2
    grep 'GNOS_UX_RETILE' "$RUN/logs/scene.out" | tail -4 >&2
    exit 1
  fi
  grep -E 'GNOS_UX_FLIGHT|GNOS_UX_RETILE' "$RUN/logs/scene.out" | tail -4
  echo DECK_FLIGHT_OK
  exit 0
fi
# 0a3) ADR-025: a running window card dropped on the stash handle flies under
# the resolved desktop.window->deck.stash.card contract (override from Mouvements).
if [ "${GNOS_INTERACT_STOP:-}" = "stash-flight" ]; then
  YDOTOOL_SOCKET="$YD_SOCK" ydotool key 1:1 1:0 >/dev/null 2>&1 || true
  sleep 0.4
  setsid weston-terminal >/dev/null 2>&1 &
  if ! wait_log 'GNOS_UX_DECK .*class:org\.freedesktop\.weston\.wayland-terminal' 15; then
    echo STASH_FLIGHT_WINDOW_MISSING >&2
    grep 'GNOS_UX_DECK' "$RUN/logs/scene.out" | tail -2 >&2
    exit 1
  fi
  sleep 0.6
  DECK_LINE=$(grep 'GNOS_UX_DECK deck=.*class:org.freedesktop.weston.wayland-terminal' "$RUN/logs/scene.out" | tail -1)
  read -r TCX TCY < <(python3 - "$DECK_LINE" <<'PYD'
import re,sys
m=re.search(r'\{class:org\.freedesktop\.weston\.wayland-terminal[^}]*rect=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x+w/2), int(y+h/2))
PYD
)
  STASH_LINE=$(grep 'GNOS_UX_STASH state=observed' "$RUN/logs/scene.out" | tail -1)
  read -r SHX SHY < <(python3 - "$STASH_LINE" <<'PYD'
import re,sys
m=re.search(r'rect=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x+w/2), int(y+h/2))
PYD
)
  echo "STASH_FLIGHT_CARD=$TCX,$TCY HANDLE=$SHX,$SHY"
  move_host_abs $(( WX + TCX )) $(( WY + TCY )) || true
  sleep 0.2
  YDOTOOL_SOCKET="$YD_SOCK" ydotool click 0x40 >/dev/null 2>&1
  sleep 0.2
  move_host_abs $(( WX + SHX )) $(( WY + SHY )) || true
  if ! wait_log 'GNOS_UX_DECK_DRAG state=start source=card' 5; then
    echo STASH_FLIGHT_DRAG_FAILED >&2
    grep -E 'GNOS_UX_DECK_DRAG|GNOS_UX_DECK ' "$RUN/logs/scene.out" | tail -4 >&2
    exit 1
  fi
  sleep 0.2
  YDOTOOL_SOCKET="$YD_SOCK" ydotool click 0x80 >/dev/null 2>&1
  if ! wait_log 'GNOS_UX_FLIGHT state=start key=class:.* contract=desktop.window->deck.stash.card dur_ms=700 path=Straight turn=FlipX' 4; then
    echo STASH_FLIGHT_START_FAILED >&2
    grep -E 'GNOS_UX_FLIGHT|GNOS_UX_DECK_DRAG' "$RUN/logs/scene.out" | tail -6 >&2
    exit 1
  fi
  sleep 0.25
  screenshot 01j-stash-flight.png
  if ! wait_log 'GNOS_UX_FLIGHT state=settled key=class:.* contract=desktop.window->deck.stash.card' 3; then
    echo STASH_FLIGHT_SETTLE_FAILED >&2
    grep 'GNOS_UX_FLIGHT' "$RUN/logs/scene.out" | tail -4 >&2
    exit 1
  fi
  if ! wait_log 'GNOS_UX_STASH state=observed count=1' 5; then
    echo STASH_FLIGHT_NOT_STASHED >&2
    grep 'GNOS_UX_STASH' "$RUN/logs/scene.out" | tail -3 >&2
    exit 1
  fi
  grep -E 'GNOS_UX_FLIGHT|GNOS_UX_STASH state=observed' "$RUN/logs/scene.out" | tail -4
  echo STASH_FLIGHT_OK
  exit 0
fi
# 0a4) ADR-025: a card dropped on the desktop launches under
# held.card->desktop.window / appstack.card->desktop.window.
if [ "${GNOS_INTERACT_STOP:-}" = "launch-flight" ]; then
  DECK_LINE=$(grep '^GNOS_UX_DECK ' "$RUN/logs/scene.out" | tail -1)
  read -r CX CY < <(python3 - "$DECK_LINE" <<'PYD'
import re,sys
m=re.search(r'cards=\[\{[^}]*rect=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x+w/2), int(y+h/2))
PYD
)
  echo "LAUNCH_FLIGHT_CARD=$CX,$CY"
  move_host_abs $(( WX + CX )) $(( WY + CY )) || true
  sleep 0.15
  YDOTOOL_SOCKET="$YD_SOCK" ydotool click 0x40 >/dev/null 2>&1
  sleep 0.15
  move_host_abs $(( WX + 150 )) $(( WY + 360 )) || true
  if ! wait_log 'GNOS_UX_DECK_DRAG state=start source=card' 5; then
    echo LAUNCH_FLIGHT_DRAG_FAILED >&2
    grep -E 'GNOS_UX_DECK_DRAG|GNOS_UX_DECK ' "$RUN/logs/scene.out" | tail -4 >&2
    exit 1
  fi
  sleep 0.15
  YDOTOOL_SOCKET="$YD_SOCK" ydotool click 0x80 >/dev/null 2>&1
  if ! wait_log 'GNOS_UX_FLIGHT state=start key=.* contract=held.card->desktop.window dur_ms=650 path=Arc turn=FlipY' 4; then
    echo LAUNCH_FLIGHT_START_FAILED >&2
    grep -E 'GNOS_UX_FLIGHT|GNOS_UX_DECK_DRAG' "$RUN/logs/scene.out" | tail -6 >&2
    exit 1
  fi
  sleep 0.2
  screenshot 01k-launch-flight.png
  if ! wait_log 'GNOS_UX_FLIGHT state=settled key=.* contract=held.card->desktop.window' 3; then
    echo LAUNCH_FLIGHT_SETTLE_FAILED >&2
    grep 'GNOS_UX_FLIGHT' "$RUN/logs/scene.out" | tail -3 >&2
    exit 1
  fi
  grep -E 'GNOS_UX_FLIGHT|GNOS_UX_DECK_LAUNCH' "$RUN/logs/scene.out" | tail -4
  echo LAUNCH_FLIGHT_OK
  exit 0
fi
# 0a4y) ADR-027: real helper evdev path on the isolated nested compositor
# while the host bind stays active. The nested bind command is invoked through
# Hyprland's own exec path with a FIFO-backed evdev directory (synthetic key
# events drive the real helper's evdev reader; cursor moves go through the
# nested compositor's cursor dispatcher). GNOS_INTERACT_STOP=window-card-evdev[-discard].
if [ "${GNOS_INTERACT_STOP:-}" = "window-card-evdev" ] || [ "${GNOS_INTERACT_STOP:-}" = "window-card-evdev-discard" ]; then
  YDOTOOL_SOCKET="$YD_SOCK" ydotool key 1:1 1:0 >/dev/null 2>&1 || true
  sleep 0.4
  mkdir -p "$RUN/evdev"; rm -f "$RUN/evdev/event0"; mkfifo "$RUN/evdev/event0"
  cat > "$RUN/window-card-helper-evdev" <<WRAP
#!/bin/sh
exec "$SCENE_HELPER" hold --socket "$RUN/window-card.sock" --evdev "$RUN/evdev"
WRAP
  chmod +x "$RUN/window-card-helper-evdev"
  setsid weston-terminal >/dev/null 2>&1 &
  for _ in $(seq 1 150); do
    if nested_hypr clients -j 2>/dev/null | grep -q 'weston'; then break; fi
    sleep 0.1
  done
  sleep 0.8
  TARGET=deck
  if [ "${GNOS_INTERACT_STOP:-}" = "window-card-evdev-discard" ]; then TARGET=discard; fi
  DECK_LINE=$(grep '^GNOS_UX_DECK ' "$RUN/logs/scene.out" | tail -1)
  read -r DX DY DW DH < <(python3 - "$DECK_LINE" <<'PYD'
import re,sys
m=re.search(r'deck=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x),int(y),int(w),int(h))
PYD
)
  read -r CX CY < <(nested_hypr clients -j | python3 -c 'import json,sys
d=json.load(sys.stdin)
w=next((x for x in d if "weston" in x.get("class","") or "terminal" in x.get("class","")), None)
print(int(w["at"][0]+w["size"][0]/2), int(w["at"][1]+w["size"][1]/2))' 2>/dev/null || true)
  nested_hypr repl "return tostring(hl.dispatch(hl.dsp.cursor.move({x=$CX,y=$CY})))" >/dev/null 2>&1 || true
  sleep 0.15
  echo "WINDOW_CARD_EVDEV target=$TARGET cursor=$CX,$CY deck=$DX,$DY,$DW,$DH"
  python3 - "$RUN/evdev/event0" "$RUN/logs/scene.out" "$TARGET" "$DX" "$DY" "$DW" "$DH" <<'PYE' &
import os,re,struct,subprocess,sys,time
fifo, log_path, target, dx, dy, dw, dh = sys.argv[1:]
dx,dy,dw,dh = map(float,(dx,dy,dw,dh))
fd = os.open(fifo, os.O_WRONLY)
def key(code, value):
    os.write(fd, struct.pack("<qqHHi", 0, 0, 1, code, value))
def move(x, y):
    subprocess.run(["hyprctl", "repl", f"return tostring(hl.dispatch(hl.dsp.cursor.move({{x={x},y={y}}})))"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
time.sleep(0.95)
key(29, 0)   # KEY_LEFTCTRL up
key(125, 0)  # KEY_LEFTMETA up
time.sleep(0.35)
if target == "discard":
    m = None
    for _ in range(80):
        try:
            text = open(log_path, errors="ignore").read()
            found = list(re.finditer(r"GNOS_UX_WINDOW_CARD state=discard rect=\[([^\]]+)\] dwell_ms=(\d+)", text))
            if found:
                m = found[-1]; break
        except OSError:
            pass
        time.sleep(0.05)
    if m is None:
        os._exit(2)
    rx,ry,rw,rh = map(float, m.group(1).split(','))
    dwell = int(m.group(2)) / 1000.0
    move(rx + rw/2, ry + rh/2)
    time.sleep(dwell + 0.35)
else:
    move(dx + dw/2, dy + dh/2)
    time.sleep(0.3)
key(272, 0)  # BTN_LEFT up
time.sleep(0.2)
os.close(fd)
PYE
  WRITER_PID=$!
  nested_hypr repl "hl.exec_cmd('$RUN/window-card-helper-evdev'); return 'ok'" >/dev/null 2>&1 || true
  if ! wait_log 'GNOS_UX_WINDOW_CARD state=armed' 6; then
    echo WINDOW_CARD_EVDEV_NOT_ARMED >&2
    grep -E 'GNOS_UX_WINDOW_CARD|GNOS_UX_STASH' "$RUN/logs/scene.out" | tail -8 >&2
    tail -8 "$RUN/window-card-helper.log" >&2 2>/dev/null || true
    kill "$WRITER_PID" 2>/dev/null || true
    exit 1
  fi
  if ! wait_log 'GNOS_UX_WINDOW_CARD state=grab' 6; then
    echo WINDOW_CARD_EVDEV_NOT_GRABBED >&2
    grep -E 'GNOS_UX_WINDOW_CARD|GNOS_UX_STASH' "$RUN/logs/scene.out" | tail -8 >&2
    kill "$WRITER_PID" 2>/dev/null || true
    exit 1
  fi
  if ! wait_log 'GNOS_UX_WINDOW_CARD state=flight .*contract=desktop.window->held.card' 5; then
    echo WINDOW_CARD_EVDEV_FLIGHT_MISSING >&2
    grep -E 'GNOS_UX_WINDOW_CARD' "$RUN/logs/scene.out" | tail -8 >&2
    kill "$WRITER_PID" 2>/dev/null || true
    exit 1
  fi
  if [ "$TARGET" = "discard" ]; then
    if ! wait_log 'GNOS_UX_WINDOW_CARD state=drop target=discard armed=true' 6; then
      echo WINDOW_CARD_EVDEV_DISCARD_FAILED >&2
      grep -E 'GNOS_UX_WINDOW_CARD' "$RUN/logs/scene.out" | tail -10 >&2
      tail -8 "$RUN/window-card-helper.log" >&2 2>/dev/null || true
      kill "$WRITER_PID" 2>/dev/null || true
      exit 1
    fi
  else
    if ! wait_log 'GNOS_UX_WINDOW_CARD state=drop target=deck' 6; then
      echo WINDOW_CARD_EVDEV_DECK_FAILED >&2
      grep -E 'GNOS_UX_WINDOW_CARD' "$RUN/logs/scene.out" | tail -10 >&2
      tail -8 "$RUN/window-card-helper.log" >&2 2>/dev/null || true
      kill "$WRITER_PID" 2>/dev/null || true
      exit 1
    fi
  fi
  wait "$WRITER_PID" 2>/dev/null || true
  if grep -q 'GNOS_UX_WINDOW_CARD state=cancel' "$RUN/logs/scene.out"; then
    echo WINDOW_CARD_EVDEV_CANCELLED >&2; exit 1
  fi
  if ! grep -q 'left_up' "$RUN/window-card-helper.log" 2>/dev/null || ! grep -q 'mod_up code=29' "$RUN/window-card-helper.log" 2>/dev/null || ! grep -q 'mod_up code=125' "$RUN/window-card-helper.log" 2>/dev/null; then
    echo WINDOW_CARD_EVDEV_HELPER_LOG_MISSING >&2
    tail -10 "$RUN/window-card-helper.log" >&2 2>/dev/null || true
    exit 1
  fi
  echo "WINDOW_CARD_EVDEV_OK target=$TARGET"
  grep -E 'GNOS_UX_WINDOW_CARD' "$RUN/logs/scene.out" | tail -8
  tail -8 "$RUN/window-card-helper.log"
  exit 0
fi

# 0a4z) ADR-027: scripted scene-level replay (works while the host bind is
# active: no host mouse:272 event is needed; JSON helper lines go straight to
# the nested scene socket). Tests arming -> grab -> flight -> drop (Deck or
# armed discard). GNOS_INTERACT_STOP=window-card-scripted[-discard].
if [ "${GNOS_INTERACT_STOP:-}" = "window-card-scripted" ] || [ "${GNOS_INTERACT_STOP:-}" = "window-card-scripted-discard" ]; then
  YDOTOOL_SOCKET="$YD_SOCK" ydotool key 1:1 1:0 >/dev/null 2>&1 || true
  sleep 0.4
  setsid weston-terminal >/dev/null 2>&1 &
  for _ in $(seq 1 150); do
    if nested_hypr clients -j 2>/dev/null | grep -q 'weston'; then break; fi
    sleep 0.1
  done
  sleep 0.8
  read -r WADDR WX0 WY0 WW WH < <(nested_hypr clients -j | python3 -c 'import json,sys
d=json.load(sys.stdin)
w=next((x for x in d if "weston" in x.get("class","") or "terminal" in x.get("class","")), None)
print(w["address"], w["at"][0], w["at"][1], w["size"][0], w["size"][1])' 2>/dev/null || true)
  CX=$(( WX0 + WW / 2 )); CY=$(( WY0 + WH / 2 ))
  DECK_LINE=$(grep '^GNOS_UX_DECK ' "$RUN/logs/scene.out" | tail -1)
  read -r DX DY DW DH < <(python3 - "$DECK_LINE" <<'PYD'
import re,sys
m=re.search(r'deck=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x),int(y),int(w),int(h))
PYD
)
  TARGET=deck
  if [ "${GNOS_INTERACT_STOP:-}" = "window-card-scripted-discard" ]; then TARGET=discard; fi
  echo "WINDOW_CARD_SCRIPTED target=$TARGET window=$WADDR rect=$WX0,$WY0 ${WW}x${WH} deck=$DX,$DY,$DW,$DH"
  python3 - "$GNOSIX_WINDOW_CARD_SOCKET" "$RUN/logs/scene.out" "$TARGET" "$DX" "$DY" "$DW" "$DH" <<'PYC'
import json,re,socket,subprocess,sys,time
sock_path, log_path, target, dx, dy, dw, dh = sys.argv[1:]
dx,dy,dw,dh = map(float, (dx,dy,dw,dh))
clients = json.loads(subprocess.check_output(["hyprctl", "clients", "-j"]))
w = next((x for x in clients if "weston" in x.get("class","") or "terminal" in x.get("class","")), None)
cls, title, addr = w["class"], w.get("title","") or "term", w["address"]
wx, wy = float(w["at"][0]), float(w["at"][1])
ww, wh = float(w["size"][0]), float(w["size"][1])
cx, cy = wx + ww/2, wy + wh/2
s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
s.connect(sock_path)
f = s.makefile("w")
def send(ev):
    f.write(json.dumps(ev) + "\n"); f.flush()
send({"event":"press","x":cx,"y":cy,"class":cls,"title":title,"address":addr,"rect":[wx,wy,ww,wh]})
time.sleep(1.05)
# Modifiers released after the grab must not cancel the held card.
send({"event":"mod_up"})
time.sleep(0.35)
if target == "discard":
    text = open(log_path, errors="ignore").read()
    m = list(re.finditer(r"GNOS_UX_WINDOW_CARD state=discard rect=\[([^\]]+)\] dwell_ms=(\d+)", text))[-1]
    rx,ry,rw,rh = map(float, m.group(1).split(','))
    dwell = int(m.group(2)) / 1000.0
    tx, ty = rx + rw/2, ry + rh/2
    send({"event":"move","x":tx,"y":ty})
    time.sleep(dwell + 0.3)
    send({"event":"move","x":tx+0.1,"y":ty+0.1})
    time.sleep(0.1)
else:
    tx, ty = dx + dw/2, dy + dh/2
    send({"event":"move","x":tx,"y":ty})
    time.sleep(0.25)
send({"event":"left_up"})
time.sleep(0.4)
PYC
  if ! wait_log 'GNOS_UX_WINDOW_CARD state=armed' 5; then
    echo WINDOW_CARD_SCRIPTED_NOT_ARMED >&2
    grep -E 'GNOS_UX_WINDOW_CARD|GNOS_UX_STASH' "$RUN/logs/scene.out" | tail -8 >&2
    exit 1
  fi
  if ! wait_log 'GNOS_UX_WINDOW_CARD state=grab' 5; then
    echo WINDOW_CARD_SCRIPTED_NOT_GRABBED >&2
    grep -E 'GNOS_UX_WINDOW_CARD|GNOS_UX_STASH' "$RUN/logs/scene.out" | tail -8 >&2
    exit 1
  fi
  if ! wait_log 'GNOS_UX_WINDOW_CARD state=flight .*contract=desktop.window->held.card' 5; then
    echo WINDOW_CARD_SCRIPTED_FLIGHT_MISSING >&2
    grep -E 'GNOS_UX_WINDOW_CARD|GNOS_UX_FLIGHT' "$RUN/logs/scene.out" | tail -8 >&2
    exit 1
  fi
  if grep -q 'GNOS_UX_WINDOW_CARD state=cancel' "$RUN/logs/scene.out"; then
    echo WINDOW_CARD_SCRIPTED_CANCELLED >&2; exit 1
  fi
  if [ "$TARGET" = "discard" ]; then
    if ! wait_log 'GNOS_UX_WINDOW_CARD state=drop target=discard armed=true' 5; then
      echo WINDOW_CARD_SCRIPTED_DISCARD_FAILED >&2
      grep -E 'GNOS_UX_WINDOW_CARD' "$RUN/logs/scene.out" | tail -10 >&2
      exit 1
    fi
  else
    if ! wait_log 'GNOS_UX_WINDOW_CARD state=drop target=deck' 5; then
      echo WINDOW_CARD_SCRIPTED_DECK_FAILED >&2
      grep -E 'GNOS_UX_WINDOW_CARD' "$RUN/logs/scene.out" | tail -10 >&2
      exit 1
    fi
  fi
  sleep 0.3
  echo "WINDOW_CARD_SCRIPTED_OK target=$TARGET"
  grep -E 'GNOS_UX_WINDOW_CARD' "$RUN/logs/scene.out" | tail -10
  exit 0
fi

# 0a4a) ADR-027: SUPER+CTRL+hold on an open window arms the ring; once the
# card is grabbed (window moved to special:stash), releasing SUPER and CTRL
# keeps it grabbed while the left button stays down; releasing over the Deck
# leaves it in the one cache.
if [ "${GNOS_INTERACT_STOP:-}" = "window-card" ]; then
  YDOTOOL_SOCKET="$YD_SOCK" ydotool key 1:1 1:0 >/dev/null 2>&1 || true
  sleep 0.4
  setsid weston-terminal >/dev/null 2>&1 &
  SID=""
  for _ in $(seq 1 150); do
    SID=$(nested_hypr clients -j 2>/dev/null | python3 -c 'import json,sys
try: d=json.load(sys.stdin)
except Exception: d=[]
print(next((c.get("stableId","") for c in d if "weston" in c.get("class","") or "terminal" in c.get("class","")), ""))' 2>/dev/null || true)
    [ -n "$SID" ] && break
    sleep 0.1
  done
  sleep 0.8
  read -r WCX WCY < <(nested_hypr clients -j 2>/dev/null | python3 -c 'import json,sys
d=json.load(sys.stdin)
w=next((x for x in d if "weston" in x.get("class","") or "terminal" in x.get("class","")), None)
if w: print(int(w["at"][0]+w["size"][0]/2), int(w["at"][1]+w["size"][1]/2))
else: print(320, 240)')
  # Move the nested pointer onto the window (host sweep + nested closure).
  origin=$(parent_hypr clients -j 2>/dev/null | python3 -c 'import json,sys; a=sys.argv[1]; d=json.load(sys.stdin); w=next((x for x in d if x["address"]==a),None); print(w["at"][0], w["at"][1]) if w else None' "$WADDR" 2>/dev/null || true)
  if [ -n "$origin" ] && [ "$origin" != "None" ]; then read -r WX WY <<<"$origin"; fi
  move_host_abs $(( WX + WCX )) $(( WY + WCY )) || true
  for _ in $(seq 1 40); do
    pos=$(nested_hypr cursorpos 2>/dev/null | tr -d ' ') || break
    cx="${pos%,*}"; cy="${pos#*,}"
    dx=$(( WCX - cx )); dy=$(( WCY - cy ))
    if [ "${dx#-}" -le 1 ] && [ "${dy#-}" -le 1 ]; then break; fi
    sx=$dx; sy=$dy
    [ "$sx" -gt 24 ] && sx=24; [ "$sx" -lt -24 ] && sx=-24
    [ "$sy" -gt 24 ] && sy=24; [ "$sy" -lt -24 ] && sy=-24
    yd mousemove -x "$sx" -y "$sy" >/dev/null 2>&1 || break
    sleep 0.04
  done
  sleep 0.2
  # SUPER+CTRL then left button down; hold past the ring (650 ms).
  yd key 125:1 >/dev/null 2>&1; sleep 0.06
  yd key 29:1 >/dev/null 2>&1; sleep 0.06
  yd key 272:1 >/dev/null 2>&1
  if ! wait_log 'GNOS_UX_WINDOW_CARD state=armed' 5; then
    echo WINDOW_CARD_NOT_ARMED >&2
    grep -E 'GNOS_UX_WINDOW_CARD|GNOS_UX_STASH' "$RUN/logs/scene.out" | tail -6 >&2
    tail -5 "$XDG_RUNTIME_DIR/gnosix/window-card-helper.log" >&2 2>/dev/null || true
    yd key 272:0 >/dev/null 2>&1; yd key 29:0 >/dev/null 2>&1; yd key 125:0 >/dev/null 2>&1
    exit 1
  fi
  if ! wait_log 'GNOS_UX_WINDOW_CARD state=grab' 5; then
    echo WINDOW_CARD_NOT_GRABBED >&2
    grep -E 'GNOS_UX_WINDOW_CARD|GNOS_UX_STASH' "$RUN/logs/scene.out" | tail -6 >&2
    yd key 272:0 >/dev/null 2>&1; yd key 29:0 >/dev/null 2>&1; yd key 125:0 >/dev/null 2>&1
    exit 1
  fi
  if ! wait_log 'GNOS_UX_STASH state=observed count=1' 5; then
    echo WINDOW_CARD_NOT_STASHED >&2
    yd key 272:0 >/dev/null 2>&1; yd key 29:0 >/dev/null 2>&1; yd key 125:0 >/dev/null 2>&1
    exit 1
  fi
  # Release SUPER and CTRL while the left button stays down: the card must
  # stay grabbed (no cancel, no drop).
  yd key 29:0 >/dev/null 2>&1; sleep 0.05
  yd key 125:0 >/dev/null 2>&1; sleep 0.3
  if grep -q 'GNOS_UX_WINDOW_CARD state=cancel' "$RUN/logs/scene.out"; then
    echo WINDOW_CARD_CANCELLED_ON_MOD_RELEASE >&2
    yd key 272:0 >/dev/null 2>&1
    exit 1
  fi
  # Move onto the Deck/cache area and release: it stays cached.
  STASH_LINE=$(grep 'GNOS_UX_STASH state=observed count=1' "$RUN/logs/scene.out" | tail -1)
  read -r SHX SHY < <(python3 - "$STASH_LINE" <<'PYD'
import re,sys
m=re.search(r'rect=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x+w/2), int(y+h/2))
PYD
)
  move_host_abs $(( WX + SHX )) $(( WY + SHY )) || true
  for _ in $(seq 1 40); do
    pos=$(nested_hypr cursorpos 2>/dev/null | tr -d ' ') || break
    cx="${pos%,*}"; cy="${pos#*,}"
    dx=$(( SHX - cx )); dy=$(( SHY - cy ))
    if [ "${dx#-}" -le 1 ] && [ "${dy#-}" -le 1 ]; then break; fi
    sx=$dx; sy=$dy
    [ "$sx" -gt 24 ] && sx=24; [ "$sx" -lt -24 ] && sx=-24
    [ "$sy" -gt 24 ] && sy=24; [ "$sy" -lt -24 ] && sy=-24
    yd mousemove -x "$sx" -y "$sy" >/dev/null 2>&1 || break
    sleep 0.04
  done
  sleep 0.25
  yd key 272:0 >/dev/null 2>&1
  if ! wait_log 'GNOS_UX_WINDOW_CARD state=drop target=deck' 5; then
    echo WINDOW_CARD_DROP_FAILED >&2
    grep -E 'GNOS_UX_WINDOW_CARD|GNOS_UX_STASH' "$RUN/logs/scene.out" | tail -8 >&2
    exit 1
  fi
  sleep 0.3
  screenshot 01h-window-card-drop.png
  grep -E 'GNOS_UX_WINDOW_CARD|GNOS_UX_STASH state=observed' "$RUN/logs/scene.out" | tail -6
  echo WINDOW_CARD_OK
  exit 0
fi
# 0a4b) ADR-029: the one global cache state (open + order) shared by all
# outputs/scenes, persisted in $XDG_STATE_HOME/gnosix/stash-state.
if [ "${GNOS_INTERACT_STOP:-}" = "stash-drawer" ]; then
  YDOTOOL_SOCKET="$YD_SOCK" ydotool key 1:1 1:0 >/dev/null 2>&1 || true
  sleep 0.4
  setsid weston-terminal >/dev/null 2>&1 &
  SID=""
  for _ in $(seq 1 150); do
    SID=$(nested_hypr clients -j 2>/dev/null | python3 -c 'import json,sys
try: d=json.load(sys.stdin)
except Exception: d=[]
print(next((c.get("stableId","") for c in d if "weston" in c.get("class","") or "terminal" in c.get("class","")), ""))' 2>/dev/null || true)
    [ -n "$SID" ] && break
    sleep 0.1
  done
  sleep 0.8
  for _ in $(seq 1 30); do
    grep -q 'GNOS_UX_STASH state=observed count=1' "$RUN/logs/scene.out" && break
    nested_hypr repl "return tostring(hl.dispatch(hl.dsp.window.move({ workspace = \"special:stash\", window = \"stableid:$SID\", follow = false })))" >/dev/null 2>&1 || true
    sleep 0.3
  done
  if ! wait_log 'GNOS_UX_STASH state=observed count=1' 15; then
    echo STASH_DRAWER_NOT_STASHED >&2
    grep -E 'GNOS_UX_STASH|GNOS_UX_PRODUCT_CONTENT' "$RUN/logs/scene.out" | tail -5 >&2
    exit 1
  fi
  stabilize_stash 1 || true
  STASH_LINE=$(grep 'GNOS_UX_STASH state=observed count=1' "$RUN/logs/scene.out" | tail -1)
  read -r SHX SHY < <(python3 - "$STASH_LINE" <<'PYD'
import re,sys
m=re.search(r'rect=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x+w/2), int(y+h/2))
PYD
)
  click_nested "$SHX" "$SHY" 0xC0
  if ! wait_log 'GNOS_UX_STASH_DRAWER state=open count=1 .*cards=\[\{0 ' 10; then
    echo STASH_DRAWER_NOT_OPEN >&2
    exit 1
  fi
  STATE_FILE="$XDG_STATE_HOME/gnosix/stash-state"
  grep -q '^open=true$' "$STATE_FILE" || { echo STASH_DRAWER_STATE_NOT_OPEN >&2; cat "$STATE_FILE" >&2; exit 1; }
  grep -q '^order=' "$STATE_FILE" || { echo STASH_DRAWER_STATE_NO_ORDER >&2; cat "$STATE_FILE" >&2; exit 1; }
  click_nested "$SHX" "$SHY" 0xC0
  if ! wait_log 'GNOS_UX_STASH_DRAWER state=closed' 10; then
    echo STASH_DRAWER_NOT_CLOSED >&2
    exit 1
  fi
  grep -q '^open=false$' "$STATE_FILE" || { echo STASH_DRAWER_STATE_NOT_CLOSED >&2; cat "$STATE_FILE" >&2; exit 1; }
  echo "STASH_DRAWER_STATE=$(tr '\n' ';' < "$STATE_FILE")"
  echo STASH_DRAWER_OK
  exit 0
fi
# 0a5) ADR-025: a window restored from the stash drawer flies under
# deck.stash.card->desktop.window (override from Mouvements).
if [ "${GNOS_INTERACT_STOP:-}" = "stash-restore-flight" ]; then
  YDOTOOL_SOCKET="$YD_SOCK" ydotool key 1:1 1:0 >/dev/null 2>&1 || true
  sleep 0.4
  setsid weston-terminal >/dev/null 2>&1 &
  if ! wait_log 'GNOS_UX_DECK .*class:org\.freedesktop\.weston\.wayland-terminal' 15; then
    echo STASH_RESTORE_WINDOW_MISSING >&2
    exit 1
  fi
  sleep 0.6
  DECK_LINE=$(grep 'GNOS_UX_DECK deck=.*class:org.freedesktop.weston.wayland-terminal' "$RUN/logs/scene.out" | tail -1)
  read -r TCX TCY < <(python3 - "$DECK_LINE" <<'PYD'
import re,sys
m=re.search(r'\{class:org\.freedesktop\.weston\.wayland-terminal[^}]*rect=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x+w/2), int(y+h/2))
PYD
)
  click_nested "$TCX" "$TCY" 0xC1
  if ! wait_log 'GNOS_UX_DECK_SHEET state=settled .*stash:0' 10; then
    echo STASH_RESTORE_SHEET_MISSING >&2
    exit 1
  fi
  SHEET_LINE=$(grep 'GNOS_UX_DECK_SHEET state=settled .*stash:0' "$RUN/logs/scene.out" | tail -1)
  read -r SSX SSY < <(python3 - "$SHEET_LINE" <<'PYD'
import re,sys
m=re.search(r'\{stash:0 rect=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x+w/2), int(y+h/2))
PYD
)
  click_nested "$SSX" "$SSY" 0xC0
  if ! wait_log 'GNOS_UX_STASH state=observed count=1' 10; then
    echo STASH_RESTORE_STASH_FAILED >&2
    exit 1
  fi
  move_host_abs $(( WX + 700 )) $(( WY + 500 )) || true
  sleep 1.2
  STASH_LINE=$(grep 'GNOS_UX_STASH state=observed count=1' "$RUN/logs/scene.out" | tail -1)
  read -r SHX SHY < <(python3 - "$STASH_LINE" <<'PYD'
import re,sys
m=re.search(r'rect=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x+w/2), int(y+h/2))
PYD
)
  click_nested "$SHX" "$SHY" 0xC0
  if ! wait_log 'GNOS_UX_STASH_DRAWER state=open count=1 .*cards=\[\{0 ' 10; then
    echo STASH_RESTORE_DRAWER_FAILED >&2
    exit 1
  fi
  DRAWER_LINE=$(grep 'GNOS_UX_STASH_DRAWER state=open count=1' "$RUN/logs/scene.out" | tail -1)
  read -r DCX DCY < <(python3 - "$DRAWER_LINE" <<'PYD'
import re,sys
m=re.search(r'\{0 [^}]*rect=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x+w/2), int(y+h/2))
PYD
)
  click_nested "$DCX" "$DCY" 0xC0
  if ! wait_log 'GNOS_UX_FLIGHT state=start key=.* contract=deck.stash.card->desktop.window dur_ms=680 path=Arc turn=Fold' 5; then
    echo STASH_RESTORE_FLIGHT_START_FAILED >&2
    grep -E 'GNOS_UX_FLIGHT|GNOS_UX_STASH' "$RUN/logs/scene.out" | tail -5 >&2
    exit 1
  fi
  sleep 0.25
  screenshot 01l-stash-restore-flight.png
  if ! wait_log 'GNOS_UX_FLIGHT state=settled key=.* contract=deck.stash.card->desktop.window' 4; then
    echo STASH_RESTORE_FLIGHT_SETTLE_FAILED >&2
    exit 1
  fi
  grep -E 'GNOS_UX_FLIGHT|GNOS_UX_STASH state=restore' "$RUN/logs/scene.out" | tail -4
  echo STASH_RESTORE_FLIGHT_OK
  exit 0
fi
# 0a6) ADR-025: a running window card dropped on a Bar workspace cell flies
# under held.card->bar.ws and asks to move its window to that workspace.
if [ "${GNOS_INTERACT_STOP:-}" = "bar-ws-flight" ]; then
  YDOTOOL_SOCKET="$YD_SOCK" ydotool key 1:1 1:0 >/dev/null 2>&1 || true
  sleep 0.4
  setsid weston-terminal >/dev/null 2>&1 &
  if ! wait_log 'GNOS_UX_DECK .*class:org\.freedesktop\.weston\.wayland-terminal' 15; then
    echo BAR_WS_WINDOW_MISSING >&2
    exit 1
  fi
  sleep 0.6
  DECK_LINE=$(grep 'GNOS_UX_DECK deck=.*class:org.freedesktop.weston.wayland-terminal' "$RUN/logs/scene.out" | tail -1)
  read -r TCX TCY < <(python3 - "$DECK_LINE" <<'PYD'
import re,sys
m=re.search(r'\{class:org\.freedesktop\.weston\.wayland-terminal[^}]*rect=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x+w/2), int(y+h/2))
PYD
)
  read -r WX0 WY0 < <(awk '$1=="Workspaces" { printf "%d %d\n", $2+$4/2, $3+$5/2 }' "$RUN/logs/layout.txt")
  echo "BAR_WS_CARD=$TCX,$TCY CELL=$WX0,$WY0"
  move_host_abs $(( WX + TCX )) $(( WY + TCY )) || true
  sleep 0.2
  YDOTOOL_SOCKET="$YD_SOCK" ydotool click 0x40 >/dev/null 2>&1
  sleep 0.2
  move_host_abs $(( WX + WX0 )) $(( WY + WY0 )) || true
  if ! wait_log 'GNOS_UX_DECK_DRAG state=start source=card' 5; then
    echo BAR_WS_DRAG_FAILED >&2
    grep -E 'GNOS_UX_DECK_DRAG|GNOS_UX_DECK ' "$RUN/logs/scene.out" | tail -4 >&2
    exit 1
  fi
  sleep 0.2
  YDOTOOL_SOCKET="$YD_SOCK" ydotool click 0x80 >/dev/null 2>&1
  if ! wait_log 'GNOS_UX_FLIGHT state=start key=.* contract=held.card->bar.ws dur_ms=520 path=Arc turn=None' 5; then
    echo BAR_WS_FLIGHT_START_FAILED >&2
    grep -E 'GNOS_UX_FLIGHT|GNOS_UX_DECK_DRAG|GNOS_UX_BAR_WS' "$RUN/logs/scene.out" | tail -6 >&2
    exit 1
  fi
  sleep 0.2
  screenshot 01m-bar-ws-flight.png
  if ! wait_log 'GNOS_UX_FLIGHT state=settled key=.* contract=held.card->bar.ws' 3; then
    echo BAR_WS_FLIGHT_SETTLE_FAILED >&2
    exit 1
  fi
  if ! wait_log 'GNOS_UX_BAR_WS action=move' 3; then
    echo BAR_WS_MOVE_MISSING >&2
    exit 1
  fi
  grep -E 'GNOS_UX_FLIGHT|GNOS_UX_BAR_WS' "$RUN/logs/scene.out" | tail -5
  echo BAR_WS_FLIGHT_OK
  exit 0
fi
# 0b) V-006: a held card keeps the Deck's form and face (capture mid-drag).
if [ "${GNOS_INTERACT_STOP:-}" = "deck-held" ]; then
  DECK_LINE=$(grep '^GNOS_UX_DECK ' "$RUN/logs/scene.out" | tail -1)
  read -r CX CY < <(python3 - "$DECK_LINE" <<'PYD'
import re,sys
m=re.search(r'cards=\[\{[^}]*rect=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x+w/2), int(y+h/2))
PYD
)
  echo "DECK_HELD_CARD=$CX,$CY"
  move_host_abs $(( WX + CX )) $(( WY + CY )) || true
  sleep 0.15
  YDOTOOL_SOCKET="$YD_SOCK" ydotool click 0x40 >/dev/null 2>&1
  sleep 0.2
  move_host_abs $(( WX + CX + 40 )) $(( WY + CY - 30 )) || true
  if ! wait_log 'GNOS_UX_DECK_DRAG state=start source=card' 5; then
    echo DECK_HELD_DRAG_FAILED >&2
    grep -E 'GNOS_UX_DECK_DRAG|GNOS_UX_DECK ' "$RUN/logs/scene.out" | tail -4 >&2
    exit 1
  fi
  sleep 1.3
  screenshot 01d-deck-held.png
  YDOTOOL_SOCKET="$YD_SOCK" ydotool click 0x80 >/dev/null 2>&1
  sleep 0.2
  echo DECK_HELD_OK
  exit 0
fi
rect_center() {
  awk -v k="$1" '$1==k { printf "%d %d\n", $2+$4/2, $3+$5/2 }' "$RUN/logs/layout.txt"
}
# 0) Hover the active-window module (no popout): the hover layer follows the pointer
read -r HX HY < <(rect_center ActiveWindow)
move_host_abs $(( WX + HX )) $(( WY + HY )) || true
sleep 0.4
screenshot 01b-hover-active.png
# Put the pointer back on the window body before the rest of the scenario
move_host_abs $(( WX + 700 )) $(( WY + 500 )) || true
sleep 0.2
# 1) Right-click Clock -> menu, click Lock row, verify, unlock
read -r CX CY < <(rect_center Clock)
echo "CLOCK=$CX,$CY"
click_nested "$CX" "$CY" 0xC1
wait_log 'GNOS_UX_BAR_MENU state=open target=Some\(Clock\)' 5 || { echo NO_CLOCK_MENU; exit 1; }
if [ "${GNOS_INTERACT_STOP:-}" = "bar-menu" ]; then
  move_host_abs $(( WX + 700 )) $(( WY + 500 )) || true
  sleep 1.6
fi
screenshot 02-clock-menu.png
if [ "${GNOS_INTERACT_STOP:-}" = "bar-menu" ]; then
  if ! grep 'GNOS_UX_SHELL_FIELD' "$RUN/logs/scene.out" | tail -1 | grep -q 'members=2 edge_loops=1 continuous=true'; then
    echo BAR_MENU_FIELD_FAILED >&2
    grep 'GNOS_UX_SHELL_FIELD' "$RUN/logs/scene.out" | tail -3 >&2
    exit 1
  fi
  echo BAR_MENU_CAPTURE_OK
  exit 0
fi
# The module menu opens on the Clock: row 1 ("Bar menu") switches to the
# Bar's own menu, whose row 1 locks the layout.
python3 - "$CX" "$CY" 4 "$WIDTH" "$HEIGHT" 1 <<'PY' > "$RUN/logs/click-barmenu.txt"
import sys
atx,aty,n,vw,vh,row=map(int,sys.argv[1:])
PAD=12; H=18; HGAP=6; R=32; RG=2; RAIL=60
height=H+HGAP+n*R+max(n-1,0)*RG
x=RAIL+PAD
y=min(max(aty-height/2,8),max(8,vh-height-8))
print(int(x+80), int(y+H+HGAP+row*(R+RG)+R/2))
PY
read -r MX MY < "$RUN/logs/click-barmenu.txt"
echo "MENU_BARMENU_CLICK=$MX,$MY"
click_nested "$MX" "$MY" 0xC0
wait_log 'GNOS_UX_BAR_MENU state=open target=None' 5 || { echo BAR_MENU_SWITCH_FAILED; tail -20 "$RUN/logs/scene.out"; exit 1; }
python3 - "$CX" "$CY" 3 "$WIDTH" "$HEIGHT" 1 <<'PY' > "$RUN/logs/click-lock.txt"
import sys
atx,aty,n,vw,vh,row=map(int,sys.argv[1:])
PAD=12; H=18; HGAP=6; R=32; RG=2; RAIL=60
height=H+HGAP+n*R+max(n-1,0)*RG
x=RAIL+PAD
y=min(max(aty-height/2,8),max(8,vh-height-8))
print(int(x+80), int(y+H+HGAP+row*(R+RG)+R/2))
PY
read -r MX MY < "$RUN/logs/click-lock.txt"
echo "MENU_LOCK_CLICK=$MX,$MY"
click_nested "$MX" "$MY" 0xC0
wait_log 'GNOS_UX_BAR_MENU action=lock locked=true' 5 || { echo LOCK_CLICK_FAILED; tail -20 "$RUN/logs/scene.out"; exit 1; }
screenshot 03-after-lock.png
# Reopen the Clock menu -> Bar menu (locked: 2 rows, unlock row 0)
click_nested "$CX" "$CY" 0xC1
wait_log 'GNOS_UX_BAR_MENU state=open target=Some\(Clock\)' 5 || true
python3 - "$CX" "$CY" 2 "$WIDTH" "$HEIGHT" 1 <<'PY' > "$RUN/logs/click-barmenu2.txt"
import sys
atx,aty,n,vw,vh,row=map(int,sys.argv[1:])
PAD=12; H=18; HGAP=6; R=32; RG=2; RAIL=60
height=H+HGAP+n*R+max(n-1,0)*RG
x=RAIL+PAD
y=min(max(aty-height/2,8),max(8,vh-height-8))
print(int(x+80), int(y+H+HGAP+row*(R+RG)+R/2))
PY
read -r BX BY < "$RUN/logs/click-barmenu2.txt"
click_nested "$BX" "$BY" 0xC0
wait_log 'GNOS_UX_BAR_MENU state=open target=None' 5 || { echo BAR_MENU_SWITCH_FAILED; tail -20 "$RUN/logs/scene.out"; exit 1; }
python3 - "$CX" "$CY" 2 "$WIDTH" "$HEIGHT" 0 <<'PY' > "$RUN/logs/click-unlock.txt"
import sys
atx,aty,n,vw,vh,row=map(int,sys.argv[1:])
PAD=12; H=18; HGAP=6; R=32; RG=2; RAIL=60
height=H+HGAP+n*R+max(n-1,0)*RG
x=RAIL+PAD
y=min(max(aty-height/2,8),max(8,vh-height-8))
print(int(x+80), int(y+H+HGAP+row*(R+RG)+R/2))
PY
read -r UX UY < "$RUN/logs/click-unlock.txt"
echo "MENU_UNLOCK_CLICK=$UX,$UY"
click_nested "$UX" "$UY" 0xC0
wait_log 'GNOS_UX_BAR_MENU action=lock locked=false' 5 || { echo UNLOCK_CLICK_FAILED; tail -20 "$RUN/logs/scene.out"; exit 1; }
# 2) Left-click status icons -> Utilities
read -r SX SY < <(rect_center StatusIcons)
echo "STATUS=$SX,$SY"
click_nested "$SX" "$SY" 0xC0
wait_log 'GNOS_UX_UTILITIES state=opened open=true' 5 || { echo UTILITIES_FAILED; tail -20 "$RUN/logs/scene.out"; }
if [ "${GNOS_INTERACT_STOP:-}" = "utilities" ]; then
  move_host_abs $(( WX + 700 )) $(( WY + 500 )) || true
  wait_log 'GNOS_UX_UTILITIES state=settled_open' 5 || true
  wait_log 'GNOS_UX_UTILITIES_BRIGHTNESS state=detected' 6 || true
  sleep 1.2
fi
screenshot 07-utilities.png
if [ "${GNOS_INTERACT_STOP:-}" = "utilities" ]; then
  if ! grep 'GNOS_UX_SHELL_FIELD' "$RUN/logs/scene.out" | tail -1 | grep -q 'members=2 edge_loops=1 continuous=true'; then
    echo UTILITIES_FIELD_FAILED >&2
    grep 'GNOS_UX_SHELL_FIELD' "$RUN/logs/scene.out" | tail -3 >&2
    exit 1
  fi
  echo UTILITIES_CAPTURE_OK
  exit 0
fi
# click outside to close utilities
click_nested 700 500 0xC0
sleep 0.4
screenshot 08-after-outside.png
# 2) Edit layout: Clock menu -> Bar menu -> edit row 0
click_nested "$CX" "$CY" 0xC1
sleep 0.4
python3 - "$CX" "$CY" 4 "$WIDTH" "$HEIGHT" 1 <<'PY' > "$RUN/logs/click-barmenu3.txt"
import sys
atx,aty,n,vw,vh,row=map(int,sys.argv[1:])
PAD=12; H=18; HGAP=6; R=32; RG=2; RAIL=60
height=H+HGAP+n*R+max(n-1,0)*RG
x=RAIL+PAD
y=min(max(aty-height/2,8),max(8,vh-height-8))
print(int(x+80), int(y+H+HGAP+row*(R+RG)+R/2))
PY
read -r BX BY < "$RUN/logs/click-barmenu3.txt"
click_nested "$BX" "$BY" 0xC0
wait_log 'GNOS_UX_BAR_MENU state=open target=None' 5 || { echo BAR_MENU_SWITCH_FAILED; tail -20 "$RUN/logs/scene.out"; exit 1; }
python3 - "$CX" "$CY" 3 "$WIDTH" "$HEIGHT" 0 <<'PY' > "$RUN/logs/click-edit.txt"
import sys
atx,aty,n,vw,vh,row=map(int,sys.argv[1:])
PAD=12; H=18; HGAP=6; R=32; RG=2; RAIL=60
height=H+HGAP+n*R+max(n-1,0)*RG
x=RAIL+PAD
y=min(max(aty-height/2,8),max(8,vh-height-8))
print(int(x+80), int(y+H+HGAP+row*(R+RG)+R/2))
PY
read -r EX EY < "$RUN/logs/click-edit.txt"
echo "MENU_EDIT_CLICK=$EX,$EY"
click_nested "$EX" "$EY" 0xC0
wait_log 'GNOS_UX_BAR_EDIT state=start' 5 || { echo EDIT_CLICK_FAILED; tail -20 "$RUN/logs/scene.out"; exit 1; }
if [ "${GNOS_INTERACT_STOP:-}" = "bar-edition" ]; then
  move_host_abs $(( WX + 700 )) $(( WY + 500 )) || true
  sleep 1.6
fi
sleep 0.3
screenshot 04-edit-mode.png
if [ "${GNOS_INTERACT_STOP:-}" = "bar-edition" ]; then echo BAR_EDITION_CAPTURE_OK; exit 0; fi
# 2a) Keyboard: Tab twice focuses slot1, Enter opens its add menu, Escape closes it
yd key 15:1 15:0 >/dev/null 2>&1; sleep 0.25
yd key 15:1 15:0 >/dev/null 2>&1; sleep 0.25
wait_log 'GNOS_UX_BAR_EDIT focus=slot1' 5 || { echo KEY_TAB_FAILED; tail -20 "$RUN/logs/scene.out"; exit 1; }
screenshot 04a-edit-focus.png
yd key 28:1 28:0 >/dev/null 2>&1; sleep 0.3
wait_log 'GNOS_UX_BAR_EDIT action=slot zone=1 hidden=[0-9]+' 5 || { echo KEY_SLOT_FAILED; tail -20 "$RUN/logs/scene.out"; exit 1; }
screenshot 04b-keyboard-add-menu.png
yd key 1:1 1:0 >/dev/null 2>&1; sleep 0.3
wait_log 'GNOS_UX_BAR_MENU state=closed reason=escape' 5 || { echo KEY_ESC_FAILED; tail -20 "$RUN/logs/scene.out"; exit 1; }
# 3) Click the + slot of zone 0 (after Workspaces) and choose its first hidden module
python3 - "$RUN/logs/layout.txt" "$WIDTH" "$HEIGHT" <<'PY' > "$RUN/logs/slot0.txt"
import sys
rows={}
for line in open(sys.argv[1]):
 p=line.split()
 if len(p)==5: rows[p[0]]=tuple(map(float,p[1:]))
end=rows['Workspaces'][1]+rows['Workspaces'][3]
print(30, int(end+4+13))
PY
read -r ZX ZY < "$RUN/logs/slot0.txt"
echo "EDIT_SLOT=$ZX,$ZY"
click_nested "$ZX" "$ZY" 0xC0
wait_log 'GNOS_UX_BAR_EDIT action=slot zone=0 hidden=[0-9]+' 5 || { echo SLOT_CLICK_FAILED; tail -20 "$RUN/logs/scene.out"; exit 1; }
screenshot 05-edit-add-menu.png
N_HIDDEN=$(grep -oE 'GNOS_UX_BAR_EDIT action=slot zone=0 hidden=[0-9]+' "$RUN/logs/scene.out" | tail -1 | grep -oE '[0-9]+$')
python3 - "$ZX" "$ZY" "$N_HIDDEN" "$WIDTH" "$HEIGHT" <<'PY2' > "$RUN/logs/click-add-row.txt"
import sys
atx,aty,n,vw,vh=map(int,sys.argv[1:])
PAD=12; H=18; HGAP=6; R=32; RG=2; RAIL=60
height=H+HGAP+n*R+max(n-1,0)*RG
x=RAIL+PAD
y=min(max(aty-height/2,8),max(8,vh-height-8))
print(int(x+80), int(y+H+HGAP+R/2))
PY2
read -r AX AY < "$RUN/logs/click-add-row.txt"
echo "ADD_ROW_CLICK=$AX,$AY"
click_nested "$AX" "$AY" 0xC0
wait_log 'GNOS_UX_BAR_EDIT action=add module=' 5 || { echo ADD_CLICK_FAILED; tail -20 "$RUN/logs/scene.out"; exit 1; }
screenshot 06-after-add.png
# 2c) Escape leaves the edit mode (the maquette has no floating Done pill;
# its « Terminer » row lives in the slot's add menu)
echo "EDIT_DONE=escape"
yd key 1:1 1:0 >/dev/null 2>&1
wait_log 'GNOS_UX_BAR_EDIT state=stop reason=escape' 5 || { echo EDIT_ESCAPE_FAILED; tail -20 "$RUN/logs/scene.out"; exit 1; }
screenshot 06b-after-done.png
# 3b) Applications: open the AppStack from its Deck module
if [ "${GNOS_INTERACT_STOP:-}" = "applications" ]; then
  DECK=$(grep '^GNOS_UX_DECK deck=' "$RUN/logs/scene.out" | tail -1)
  read -r ASX ASY < <(python3 - "$DECK" <<'PY3'
import re,sys
m=re.search(r'gnosix\.appstack rect=\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PY3
)
  echo "APPSTACK_DECK=$ASX,$ASY"
  # ADR-018: approaching the token group spreads the stacked tokens; aim
  # again where the AppStack token stands once they are out.
  move_host_abs $(( WX + ASX )) $(( WY + ASY )) || true
  sleep 0.5
  DECK=$(grep '^GNOS_UX_DECK ' "$RUN/logs/scene.out" | tail -1)
  read -r ASX ASY < <(python3 - "$DECK" <<'PY3'
import re,sys
m=re.search(r'gnosix\.appstack rect=\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PY3
)
  click_nested "$ASX" "$ASY" 0xC0
  if ! wait_log 'GNOS_UX_APPSTACK state=opened' 5; then
    echo APPLICATIONS_OPEN_FAILED >&2
    grep 'GNOS_UX_APPSTACK' "$RUN/logs/scene.out" | tail -3 >&2
    exit 1
  fi
  move_host_abs $(( WX + 700 )) $(( WY + 500 )) || true
  sleep 1.6
  if ! grep 'GNOS_UX_SHELL_FIELD' "$RUN/logs/scene.out" | tail -1 | grep -q 'members=2 edge_loops=1 continuous=true'; then
    echo APPLICATIONS_FIELD_FAILED >&2
    grep 'GNOS_UX_SHELL_FIELD' "$RUN/logs/scene.out" | tail -3 >&2
    exit 1
  fi
  screenshot 08c-appstack.png
  echo APPLICATIONS_CAPTURE_OK
  exit 0
fi
# 3b2) ciblé : recherche AppStack et propositions de modes (`@`).
if [ "${GNOS_INTERACT_STOP:-}" = "applications-modes" ]; then
  DECK=$(grep '^GNOS_UX_DECK deck=' "$RUN/logs/scene.out" | tail -1)
  read -r ASX ASY < <(python3 - "$DECK" <<'PY3'
import re,sys
m=re.search(r'gnosix\.appstack rect=\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PY3
)
  move_host_abs $(( WX + ASX )) $(( WY + ASY )) || true
  sleep 0.5
  DECK=$(grep '^GNOS_UX_DECK ' "$RUN/logs/scene.out" | tail -1)
  read -r ASX ASY < <(python3 - "$DECK" <<'PY3'
import re,sys
m=re.search(r'gnosix\.appstack rect=\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PY3
)
  click_nested "$ASX" "$ASY" 0xC0
  if ! wait_log 'GNOS_UX_APPSTACK state=opened' 5; then
    echo APPLICATIONS_MODES_OPEN_FAILED >&2; exit 1
  fi
  APP_LINE=""
  for _ in $(seq 1 50); do
    APP_LINE=$(grep '^GNOS_UX_APPSTACK ' "$RUN/logs/scene.out" | grep 'search=\[' | tail -1 || true)
    [ -n "$APP_LINE" ] && break
    sleep 0.1
  done
  read -r QX QY < <(python3 - "$APP_LINE" <<'PY3'
import re,sys
m=re.search(r'search=\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PY3
)
  echo "APPSTACK_SEARCH=$QX,$QY"
  click_nested "$QX" "$QY" 0xC0
  sleep 0.2
  YDOTOOL_SOCKET="$YD_SOCK" ydotool type --next-delay 40 '@' >/dev/null 2>&1
  if ! wait_log 'GNOS_UX_APPSTACK state=.*intent=proposing.*modes=\[\{@n' 5; then
    echo APPLICATIONS_MODES_PROPOSAL_FAILED >&2
    grep '^GNOS_UX_APPSTACK ' "$RUN/logs/scene.out" | tail -3 | cut -c1-500 >&2
    exit 1
  fi
  sleep 0.8
  screenshot 08d-appstack-modes.png
  grep '^GNOS_UX_APPSTACK ' "$RUN/logs/scene.out" | tail -2 | cut -c1-700
  echo APPLICATIONS_MODES_OK
  exit 0
fi
# 3c) V-008: the AppStack's ★ Jokers rail lists the macro table's Jokers.
if [ "${GNOS_INTERACT_STOP:-}" = "jokers" ]; then
  DECK=$(grep '^GNOS_UX_DECK deck=' "$RUN/logs/scene.out" | tail -1)
  read -r ASX ASY < <(python3 - "$DECK" <<'PY3'
import re,sys
m=re.search(r'gnosix\.appstack rect=\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PY3
)
  move_host_abs $(( WX + ASX )) $(( WY + ASY )) || true
  sleep 0.5
  DECK=$(grep '^GNOS_UX_DECK ' "$RUN/logs/scene.out" | tail -1)
  read -r ASX ASY < <(python3 - "$DECK" <<'PY3'
import re,sys
m=re.search(r'gnosix\.appstack rect=\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PY3
)
  click_nested "$ASX" "$ASY" 0xC0
  if ! wait_log 'GNOS_UX_APPSTACK state=opened' 5; then
    echo JOKERS_APPSTACK_OPEN_FAILED >&2
    exit 1
  fi
  APP_LINE=""
  for _ in $(seq 1 50); do
    APP_LINE=$(grep '^GNOS_UX_APPSTACK ' "$RUN/logs/scene.out" | grep 'rail=\[' | tail -1 || true)
    [ -n "$APP_LINE" ] && break
    sleep 0.1
  done
  if [ -z "$APP_LINE" ]; then
    echo JOKERS_FRAME_FAILED >&2
    exit 1
  fi
  read -r JRX JRY < <(python3 - "$APP_LINE" <<'PY3'
import re,sys
m=re.search(r'\{jokers rect=\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PY3
)
  echo "JOKERS_RAIL=$JRX,$JRY"
  click_nested "$JRX" "$JRY" 0xC0
  if ! wait_log 'GNOS_UX_APPSTACK state=.*scope=jokers.*tiles=\[.*joker-macro-focus-mode' 5; then
    echo JOKERS_TAB_FAILED >&2
    grep '^GNOS_UX_APPSTACK ' "$RUN/logs/scene.out" | tail -3 | cut -c1-400 >&2
    exit 1
  fi
  if ! grep '^GNOS_UX_APPSTACK state=.*scope=jokers.*tiles=\[' "$RUN/logs/scene.out" | tail -1 | grep -q 'joker-macro-morning'; then
    echo JOKERS_MORNING_MISSING >&2
    grep '^GNOS_UX_APPSTACK ' "$RUN/logs/scene.out" | tail -2 | cut -c1-400 >&2
    exit 1
  fi
  move_host_abs $(( WX + 700 )) $(( WY + 500 )) || true
  sleep 0.8
  screenshot 08d-appstack-jokers.png
  echo JOKERS_CAPTURE_OK
  exit 0
fi
# 4) Click settings deck module
DECK=$(grep '^GNOS_UX_DECK deck=' "$RUN/logs/scene.out" | tail -1)
read -r DSX DSY < <(python3 - "$DECK" <<'PY'
import re,sys
m=re.search(r'gnosix\.settings rect=\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PY
)
echo "SETTINGS_DECK=$DSX,$DSY"
move_host_abs $(( WX + DSX )) $(( WY + DSY )) || true
sleep 0.5
DECK=$(grep '^GNOS_UX_DECK ' "$RUN/logs/scene.out" | tail -1)
read -r DSX DSY < <(python3 - "$DECK" <<'PY'
import re,sys
m=re.search(r'gnosix\.settings rect=\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PY
)
click_nested "$DSX" "$DSY" 0xC0
if [ "${GNOS_INTERACT_STOP:-}" = "reglages" ]; then
  move_host_abs $(( WX + 700 )) $(( WY + 500 )) || true
  wait_log 'GNOS_UX_UXE05_SETTINGS state=opened' 5 || { echo SETTINGS_CLICK_FAILED >&2; tail -20 "$RUN/logs/scene.out" >&2; exit 1; }
  sleep 1.2
fi
sleep 0.8
screenshot 09-settings.png
# 4a2) ciblé : pages Réglages Bar et Avancé (contrôles denses).
for TARGET_PAGE in bar advanced; do
  if [ "${GNOS_INTERACT_STOP:-}" = "reglages-$TARGET_PAGE" ]; then
    SET_LINE=$(grep 'GNOS_UX_UXE05_SETTINGS .*open=true page=' "$RUN/logs/scene.out" | tail -1)
    read -r NDX NDY < <(python3 - "$SET_LINE" "$TARGET_PAGE" <<'PYD'
import re,sys
m=re.search(r'\{'+re.escape(sys.argv[2])+r' rect=\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PYD
)
    echo "SETTINGS_PAGE_NAV=$TARGET_PAGE@$NDX,$NDY"
    click_nested "$NDX" "$NDY" 0xC0
    if ! wait_log "GNOS_UX_UXE05_SETTINGS .*open=true page=$TARGET_PAGE" 5; then
      echo SETTINGS_PAGE_NAV_FAILED >&2
      grep 'GNOS_UX_UXE05_SETTINGS' "$RUN/logs/scene.out" | tail -3 >&2
      exit 1
    fi
    move_host_abs $(( WX + 700 )) $(( WY + 500 )) || true
    sleep 1.2
    if [ "$TARGET_PAGE" = "bar" ]; then SHOT=09f-settings-bar.png; else SHOT=09g-settings-advanced.png; fi
    screenshot "$SHOT"
    echo "SETTINGS_PAGE_OK page=$TARGET_PAGE"
    exit 0
  fi
done
# 4b) ADR-017: the Deck page and one Deck look control (Card form -> Tarot).
if [ "${GNOS_INTERACT_STOP:-}" = "reglages-deck" ]; then
  SET_LINE=$(grep 'GNOS_UX_UXE05_SETTINGS .*open=true page=' "$RUN/logs/scene.out" | tail -1)
  read -r NDX NDY < <(python3 - "$SET_LINE" <<'PYD'
import re,sys
m=re.search(r'\{deck rect=\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PYD
)
  echo "SETTINGS_DECK_NAV=$NDX,$NDY"
  click_nested "$NDX" "$NDY" 0xC0
  if ! wait_log 'GNOS_UX_UXE05_SETTINGS .*open=true page=deck' 5; then
    echo SETTINGS_DECK_NAV_FAILED >&2
    grep 'GNOS_UX_UXE05_SETTINGS' "$RUN/logs/scene.out" | tail -3 >&2
    exit 1
  fi
  move_host_abs $(( WX + 700 )) $(( WY + 500 )) || true
  sleep 1.2
  screenshot 09b-settings-deck.png
  DECK_LINE=$(grep 'GNOS_UX_UXE05_SETTINGS .*open=true page=deck' "$RUN/logs/scene.out" | tail -1)
  read -r CX CY < <(python3 - "$DECK_LINE" <<'PYD'
import re,sys
m=re.search(r'surface_deckcardform_2@\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PYD
)
  echo "DECK_CARD_FORM=$CX,$CY"
  click_nested "$CX" "$CY" 0xC0
  if ! wait_log 'GNOS_UX_SETTINGS_LIVE surface=DeckCardForm choice=2 outcome=Ok' 5; then
    echo SETTINGS_DECK_FORM_FAILED >&2
    grep -E 'GNOS_UX_SETTINGS_LIVE|GNOS_UX_UXE05_SETTINGS' "$RUN/logs/scene.out" | tail -4 >&2
    exit 1
  fi
  if ! grep -q '"card_form": "tarot"' "$XDG_CONFIG_HOME/gnosix/surfaces.json"; then
    echo SETTINGS_DECK_STORE_FAILED >&2
    cat "$XDG_CONFIG_HOME/gnosix/surfaces.json" >&2 || true
    exit 1
  fi
  echo REGLAGES_DECK_CAPTURE_OK
  exit 0
fi
# 4c) ADR-025: the Mouvements page (37 controls, 12 contracts + retile).
if [ "${GNOS_INTERACT_STOP:-}" = "reglages-mouvements" ]; then
  SET_LINE=$(grep 'GNOS_UX_UXE05_SETTINGS .*open=true page=' "$RUN/logs/scene.out" | tail -1)
  read -r NDX NDY < <(python3 - "$SET_LINE" <<'PYD'
import re,sys
m=re.search(r'\{motion rect=\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PYD
)
  echo "SETTINGS_MOTION_NAV=$NDX,$NDY"
  click_nested "$NDX" "$NDY" 0xC0
  if ! wait_log 'GNOS_UX_UXE05_SETTINGS .*open=true page=motion' 5; then
    echo SETTINGS_MOTION_NAV_FAILED >&2
    grep 'GNOS_UX_UXE05_SETTINGS' "$RUN/logs/scene.out" | tail -3 >&2
    exit 1
  fi
  move_host_abs $(( WX + 700 )) $(( WY + 500 )) || true
  sleep 1.2
  screenshot 09c-settings-motion.png
  MOVE_LINE=$(grep 'GNOS_UX_UXE05_SETTINGS .*open=true page=motion' "$RUN/logs/scene.out" | tail -1)
  read -r MX MY < <(python3 - "$MOVE_LINE" <<'PYD'
import re,sys
m=re.search(r'surface_motionpath\(0\)_1@\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PYD
)
  echo "MOTION_PATH_0_ARC=$MX,$MY"
  click_nested "$MX" "$MY" 0xC0
  if ! wait_log 'GNOS_UX_SETTINGS_LIVE surface=MotionPath\(0\) choice=1 outcome=Ok' 5; then
    echo SETTINGS_MOTION_PATH_FAILED >&2
    grep -E 'GNOS_UX_SETTINGS_LIVE|GNOS_UX_UXE05_SETTINGS' "$RUN/logs/scene.out" | tail -4 >&2
    exit 1
  fi
  if ! grep -q '"path": "arc"' "$XDG_CONFIG_HOME/gnosix/surfaces.json"; then
    echo SETTINGS_MOTION_STORE_FAILED >&2
    cat "$XDG_CONFIG_HOME/gnosix/surfaces.json" >&2 || true
    exit 1
  fi
  echo REGLAGES_MOUVEMENTS_CAPTURE_OK
  exit 0
fi
# 4d) ADR-025: the Contrôles page (93 controls) — reach it, edit the first
# macro name from the keyboard, commit with Enter, read the table back.
if [ "${GNOS_INTERACT_STOP:-}" = "reglages-controles" ]; then
  SET_LINE=$(grep 'GNOS_UX_UXE05_SETTINGS .*open=true page=' "$RUN/logs/scene.out" | tail -1)
  read -r NDX NDY < <(python3 - "$SET_LINE" <<'PYD'
import re,sys
m=re.search(r'\{controls rect=\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PYD
)
  echo "SETTINGS_CONTROLS_NAV=$NDX,$NDY"
  click_nested "$NDX" "$NDY" 0xC0
  if ! wait_log 'GNOS_UX_UXE05_SETTINGS .*open=true page=controls' 5; then
    echo SETTINGS_CONTROLS_NAV_FAILED >&2
    grep 'GNOS_UX_UXE05_SETTINGS' "$RUN/logs/scene.out" | tail -3 >&2
    exit 1
  fi
  move_host_abs $(( WX + 700 )) $(( WY + 500 )) || true
  sleep 1.2
  screenshot 09d-settings-controls.png
  if ! scroll_settings_to controls shortcut_text_macro_name_0 -2; then
    echo SETTINGS_CONTROLS_FIELD_NOT_VISIBLE >&2
    exit 1
  fi
  sleep 0.2
  FIELD_LINE=$(grep 'GNOS_UX_UXE05_SETTINGS .*page=controls' "$RUN/logs/scene.out" | grep 'shortcut_text_macro_name_0' | tail -1)
  read -r CX CY < <(python3 - "$FIELD_LINE" <<'PYD'
import re,sys
m=re.search(r'shortcut_text_macro_name_0@\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PYD
)
  echo "CONTROLS_MACRO_FIELD=$CX,$CY"
  click_nested "$CX" "$CY" 0xC0
  if ! wait_log 'GNOS_UX_SHORTCUT_TEXT op=prompt field=macro_name:0' 5; then
    echo SETTINGS_CONTROLS_PROMPT_FAILED >&2
    grep -E 'GNOS_UX_SHORTCUT_TEXT' "$RUN/logs/scene.out" | tail -3 >&2
    exit 1
  fi
  sleep 0.2
  YDOTOOL_SOCKET="$YD_SOCK" ydotool type --next-delay 40 'Essai' >/dev/null 2>&1
  sleep 0.2
  YDOTOOL_SOCKET="$YD_SOCK" ydotool key 28:1 28:0 >/dev/null 2>&1
  if ! wait_log 'GNOS_UX_SHORTCUT_TEXT op=commit field=macro_name:0 value="Essai" changed=true outcome=Ok' 5; then
    echo SETTINGS_CONTROLS_COMMIT_FAILED >&2
    grep -E 'GNOS_UX_SHORTCUT_TEXT' "$RUN/logs/scene.out" | tail -4 >&2
    exit 1
  fi
  if ! grep -q '"name": "Essai"' "$XDG_CONFIG_HOME/gnosix/surfaces.json"; then
    echo SETTINGS_CONTROLS_STORE_FAILED >&2
    cat "$XDG_CONFIG_HOME/gnosix/surfaces.json" >&2 || true
    exit 1
  fi
  sleep 0.3
  screenshot 09e-settings-controls-edited.png
  echo REGLAGES_CONTROLES_CAPTURE_OK
  exit 0
fi
if ! grep -q 'GNOS_UX_UXE05_SETTINGS state=opened' "$RUN/logs/scene.out"; then
  echo SETTINGS_CLICK_FAILED >&2
  tail -20 "$RUN/logs/scene.out" >&2
  exit 1
fi
if [ "${GNOS_INTERACT_STOP:-}" = "reglages" ]; then echo REGLAGES_CAPTURE_OK; exit 0; fi
# 5) Settings > Windows (ADR-006): reach the page from the nav column, step
# the Gap between windows option, and read the value back from Hyprland.
SET_LINE=$(grep 'GNOS_UX_UXE05_SETTINGS .*open=true page=' "$RUN/logs/scene.out" | tail -1)
read -r BX BY < <(python3 - "$SET_LINE" <<'PY2'
import re,sys
m=re.search(r'\{bar rect=\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PY2
)
click_nested "$BX" "$BY" 0xC0
for _ in $(seq 1 7); do
  YDOTOOL_SOCKET="$YD_SOCK" ydotool key 108:1 108:0 >/dev/null 2>&1
  sleep 0.18
done
if ! wait_log 'GNOS_UX_UXE05_SETTINGS .*page=windows' 10; then
  echo SETTINGS_WINDOWS_NAV_FAILED >&2
  grep 'GNOS_UX_UXE05_SETTINGS' "$RUN/logs/scene.out" | tail -3 >&2
  exit 1
fi
screenshot 10-settings-windows.png
WIN_LINE=$(grep 'GNOS_UX_UXE05_SETTINGS .*page=windows' "$RUN/logs/scene.out" | tail -1)
read -r WX2 WY2 < <(python3 - "$WIN_LINE" <<'PY2'
import re,sys
m=re.search(r'wm_gaps_in_up@\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PY2
)
click_nested "$WX2" "$WY2" 0xC0
if ! wait_log 'GNOS_UX_WM_SETTING option=gaps_in .*outcome=Ok' 10; then
  echo SETTINGS_WM_STEP_FAILED >&2
  grep -E 'GNOS_UX_WM_SETTING|GNOS_UX_SETTINGS_LIVE' "$RUN/logs/scene.out" | tail -3 >&2
  exit 1
fi
readback=$(nested_hypr repl 'local v=hl.get_config("general:gaps_in"); if type(v)=="table" then v=v.top or v[1] else v=v end; return tostring(v)' 2>/dev/null | tr -d ' ')
echo "WM_GAPS_IN_READBACK=$readback"
if [ "$readback" != "6" ]; then
  echo SETTINGS_WM_PROJECTION_FAILED >&2
  exit 1
fi
if ! grep -q '"gapsIn": 6' "$XDG_CONFIG_HOME/gnosix/wm.json"; then
  echo SETTINGS_WM_STORE_FAILED >&2
  cat "$XDG_CONFIG_HOME/gnosix/wm.json" >&2
  exit 1
fi
# ADR-007/ADR-009: scroll the page to the focus frame, type a custom hex
# into the active colour and read the projected border back from Hyprland.
if ! scroll_page_to wm_frame_colour_active_a -2; then
  echo SETTINGS_WM_FRAME_NOT_VISIBLE >&2
  exit 1
fi
sleep 0.2
FRAME_LINE=$(grep 'GNOS_UX_UXE05_SETTINGS .*page=windows' "$RUN/logs/scene.out" | grep 'wm_frame_colour_active_a' | tail -1)
read -r FX FY < <(python3 - "$FRAME_LINE" <<'PY2'
import re,sys
m=re.search(r'wm_frame_colour_active_a@\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PY2
)
click_nested "$FX" "$FY" 0xC0
if ! wait_log 'GNOS_UX_WM_FRAME_COLOUR op=prompt field=active_a' 10; then
  echo SETTINGS_WM_FRAME_PROMPT_FAILED >&2
  grep -E 'GNOS_UX_WM_FRAME' "$RUN/logs/scene.out" | tail -3 >&2
  exit 1
fi
sleep 0.2
YDOTOOL_SOCKET="$YD_SOCK" ydotool type --next-delay 40 '123456' >/dev/null 2>&1
sleep 0.2
YDOTOOL_SOCKET="$YD_SOCK" ydotool key 28:1 28:0 >/dev/null 2>&1
if ! wait_log 'GNOS_UX_WM_FRAME_COLOUR field=active_a colour=#123456 changed=true outcome=Ok' 10; then
  echo SETTINGS_WM_FRAME_STEP_FAILED >&2
  grep -E 'GNOS_UX_WM_FRAME|GNOS_UX_WM_SETTING' "$RUN/logs/scene.out" | tail -5 >&2
  exit 1
fi
sleep 0.3
screenshot 11-settings-windows-frame.png
frame_readback=$(nested_hypr repl 'local v=hl.get_config("general:col.active_border"); local c=v.colors and v.colors[1] or 0; return string.format("%x",c).."|"..tostring(v.angle)' 2>/dev/null | tr -d ' ')
echo "WM_FRAME_ACTIVE_A_READBACK=$frame_readback"
case "$frame_readback" in
  ee123456*) ;;
  *) echo SETTINGS_WM_FRAME_PROJECTION_FAILED >&2; exit 1 ;;
esac
if ! grep -q '"active_a": "#123456"' "$XDG_CONFIG_HOME/gnosix/wm.json"; then
  echo SETTINGS_WM_FRAME_STORE_FAILED >&2
  cat "$XDG_CONFIG_HOME/gnosix/wm.json" >&2
  exit 1
fi
echo "WM_FRAME_OK active_a=#123456 reading=$frame_readback"
# ADR-008: application rules: add one for the first free application, turn
# it floating, widen it, then remove it.
if ! scroll_page_to wm_rule_add_0 -2; then
  echo SETTINGS_WM_RULE_ADD_NOT_VISIBLE >&2
  exit 1
fi
read -r AX AY < <(python3 - "$(grep 'GNOS_UX_UXE05_SETTINGS .*page=windows' "$RUN/logs/scene.out" | grep 'wm_rule_add_0@' | tail -1)" <<'PY2'
import re,sys
m=re.search(r'wm_rule_add_0@\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PY2
)
click_nested "$AX" "$AY" 0xC0
if ! wait_log 'GNOS_UX_WM_RULE op=add app=.* outcome=Ok' 10; then
  echo SETTINGS_WM_RULE_ADD_FAILED >&2
  grep -E 'GNOS_UX_WM_RULE' "$RUN/logs/scene.out" | tail -3 >&2
  exit 1
fi
if ! grep -q '"rules": \[' "$XDG_CONFIG_HOME/gnosix/wm.json"; then
  echo SETTINGS_WM_RULE_STORE_MISSING >&2
  cat "$XDG_CONFIG_HOME/gnosix/wm.json" >&2
  exit 1
fi
if ! scroll_page_to wm_rule_0_float_up -2; then
  echo SETTINGS_WM_RULE_FLOAT_NOT_VISIBLE >&2
  exit 1
fi
read -r FX2 FY2 < <(python3 - "$(grep 'GNOS_UX_UXE05_SETTINGS .*page=windows' "$RUN/logs/scene.out" | grep 'wm_rule_0_float_up@' | tail -1)" <<'PY2'
import re,sys
m=re.search(r'wm_rule_0_float_up@\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PY2
)
click_nested "$FX2" "$FY2" 0xC0
if ! wait_log 'GNOS_UX_WM_RULE op=step index=0 field=float .*outcome=Ok' 10; then
  echo SETTINGS_WM_RULE_FLOAT_FAILED >&2
  grep -E 'GNOS_UX_WM_RULE' "$RUN/logs/scene.out" | tail -3 >&2
  exit 1
fi
if ! grep -q '"float": true' "$XDG_CONFIG_HOME/gnosix/wm.json"; then
  echo SETTINGS_WM_RULE_FLOAT_STORE_FAILED >&2
  cat "$XDG_CONFIG_HOME/gnosix/wm.json" >&2
  exit 1
fi
if ! scroll_page_to wm_rule_0_width_up -2; then
  echo SETTINGS_WM_RULE_WIDTH_NOT_VISIBLE >&2
  exit 1
fi
read -r WX3 WY3 < <(python3 - "$(grep 'GNOS_UX_UXE05_SETTINGS .*page=windows' "$RUN/logs/scene.out" | grep 'wm_rule_0_width_up@' | tail -1)" <<'PY2'
import re,sys
m=re.search(r'wm_rule_0_width_up@\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PY2
)
click_nested "$WX3" "$WY3" 0xC0
if ! wait_log 'GNOS_UX_WM_RULE op=step index=0 field=width .*outcome=Ok' 10; then
  echo SETTINGS_WM_RULE_WIDTH_FAILED >&2
  exit 1
fi
if ! grep -q '"width": 820' "$XDG_CONFIG_HOME/gnosix/wm.json"; then
  echo SETTINGS_WM_RULE_WIDTH_STORE_FAILED >&2
  cat "$XDG_CONFIG_HOME/gnosix/wm.json" >&2
  exit 1
fi
if ! grep -q 'gnosix.wm.' "$XDG_STATE_HOME/gnosix/wm-projected.json"; then
  echo SETTINGS_WM_RULE_PROJECTION_STATE_FAILED >&2
  cat "$XDG_STATE_HOME/gnosix/wm-projected.json" >&2
  exit 1
fi
screenshot 12-settings-windows-rule.png
if ! scroll_page_to wm_rule_remove_0 -2; then
  echo SETTINGS_WM_RULE_REMOVE_NOT_VISIBLE >&2
  exit 1
fi
read -r RX RY < <(python3 - "$(grep 'GNOS_UX_UXE05_SETTINGS .*page=windows' "$RUN/logs/scene.out" | grep 'wm_rule_remove_0@' | tail -1)" <<'PY2'
import re,sys
m=re.search(r'wm_rule_remove_0@\[([\d.-]+),([\d.-]+),([\d.-]+),([\d.-]+)\]', sys.argv[1])
x,y,w,h=map(float,m.groups()); print(int(x+w/2), int(y+h/2))
PY2
)
click_nested "$RX" "$RY" 0xC0
if ! wait_log 'GNOS_UX_WM_RULE op=remove index=0 outcome=Ok' 10; then
  echo SETTINGS_WM_RULE_REMOVE_FAILED >&2
  grep -E 'GNOS_UX_WM_RULE' "$RUN/logs/scene.out" | tail -3 >&2
  exit 1
fi
if ! grep -q '"rules": \[\]' "$XDG_CONFIG_HOME/gnosix/wm.json"; then
  echo SETTINGS_WM_RULE_REMOVE_STORE_FAILED >&2
  cat "$XDG_CONFIG_HOME/gnosix/wm.json" >&2
  exit 1
fi
if [ "$(tr -d ' \n' < "$XDG_STATE_HOME/gnosix/wm-projected.json")" != "[]" ]; then
  echo SETTINGS_WM_RULE_PROJECTION_STATE_EMPTY_FAILED >&2
  cat "$XDG_STATE_HOME/gnosix/wm-projected.json" >&2
  exit 1
fi
screenshot 13-settings-windows-rules-removed.png
echo "WM_RULES_OK add=Ok float=true width=820 remove=Ok"
echo "WM_SETTINGS_OK gaps_in=$readback store=$(tr -d ' \n' < "$XDG_CONFIG_HOME/gnosix/wm.json" | cut -c1-80)"
# 6) ADR-011/V-006: a running window -> stash from its card sheet -> Deck
# handle -> restore to the active workspace.
YDOTOOL_SOCKET="$YD_SOCK" ydotool key 1:1 1:0 >/dev/null 2>&1
sleep 0.5
setsid weston-terminal >/dev/null 2>&1 &
WESTON_PID=$!
if ! wait_log 'GNOS_UX_DECK .*class:org\.freedesktop\.weston\.wayland-terminal' 15; then
  echo STASH_WINDOW_CARD_MISSING >&2
  grep 'GNOS_UX_DECK' "$RUN/logs/scene.out" | tail -2 >&2
  exit 1
fi
DECK_LINE=$(grep 'GNOS_UX_DECK deck=.*class:org.freedesktop.weston.wayland-terminal' "$RUN/logs/scene.out" | tail -1)
read -r TCX TCY < <(python3 - "$DECK_LINE" <<'PY2'
import re,sys
m=re.search(r'\{class:org\.freedesktop\.weston\.wayland-terminal[^}]*rect=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x+w/2), int(y+h/2))
PY2
)
click_nested "$TCX" "$TCY" 0xC1
if ! wait_log 'GNOS_UX_DECK_SHEET state=settled .*stash:0' 10; then
  echo STASH_SHEET_MISSING >&2
  grep 'GNOS_UX_DECK_SHEET' "$RUN/logs/scene.out" | tail -3 >&2
  exit 1
fi
screenshot 14a-deck-sheet.png
SHEET_LINE=$(grep 'GNOS_UX_DECK_SHEET state=settled .*stash:0' "$RUN/logs/scene.out" | tail -1)
read -r SSX SSY < <(python3 - "$SHEET_LINE" <<'PY2'
import re,sys
m=re.search(r'\{stash:0 rect=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x+w/2), int(y+h/2))
PY2
)
click_nested "$SSX" "$SSY" 0xC0
if ! wait_log 'GNOS_UX_STASH state=observed count=1' 10; then
  echo STASH_MOVE_FAILED >&2
  grep -E 'GNOS_UX_STASH|GNOS_UX_DECK_SHEET_ACTION' "$RUN/logs/scene.out" | tail -4 >&2
  exit 1
fi
STASH_WS=$(nested_hypr clients -j | python3 -c 'import json,sys; d=json.load(sys.stdin); print(";".join(w["workspace"]["name"] for w in d if "weston" in w["class"]))')
if [ "$STASH_WS" != "special:stash" ]; then
  echo STASH_HYPRLAND_MOVE_FAILED ws=$STASH_WS >&2
  exit 1
fi
# The Deck re-centres when the card leaves: park the pointer over the empty
# desktop, nudge it so the frame loop advances, then wait until the handle
# rect stands still.
move_host_abs $(( WX + 700 )) $(( WY + 500 )) || true
sleep 0.2
PREV_RECT=""; SAME=0
for i in $(seq 1 160); do
  CUR_RECT=$(grep 'GNOS_UX_STASH state=observed count=1' "$RUN/logs/scene.out" | tail -1 | sed 's/.*rect=//')
  if [ -n "$CUR_RECT" ] && [ "$CUR_RECT" = "$PREV_RECT" ]; then
    SAME=$((SAME + 1))
    [ "$SAME" -ge 10 ] && break
  else
    SAME=0
  fi
  PREV_RECT="$CUR_RECT"
  YDOTOOL_SOCKET="$YD_SOCK" ydotool mousemove -x $(( (i % 2) * 8 - 4 )) -y 0 >/dev/null 2>&1 || true
  sleep 0.08
done
screenshot 14-stash-handle.png
STASH_LINE=$(grep 'GNOS_UX_STASH state=observed count=1' "$RUN/logs/scene.out" | tail -1)
read -r SHX SHY < <(python3 - "$STASH_LINE" <<'PY2'
import re,sys
m=re.search(r'rect=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x+w/2), int(y+h/2))
PY2
)
echo "STASH_CLICK=$SHX,$SHY"
click_nested "$SHX" "$SHY" 0xC0
if ! wait_log 'GNOS_UX_STASH state=drawer open=true' 10; then
  echo STASH_DRAWER_FAILED >&2
  grep -E 'GNOS_UX_STASH' "$RUN/logs/scene.out" | tail -4 >&2
  exit 1
fi
if ! wait_log 'GNOS_UX_STASH_DRAWER state=open count=1 .*cards=\[\{0 ' 10; then
  echo STASH_DRAWER_ROWS_FAILED >&2
  grep -E 'GNOS_UX_STASH_DRAWER' "$RUN/logs/scene.out" | tail -4 >&2
  exit 1
fi
sleep 0.2
screenshot 14b-stash-drawer.png
DRAWER_LINE=$(grep 'GNOS_UX_STASH_DRAWER state=open count=1' "$RUN/logs/scene.out" | tail -1)
read -r DRX DRY < <(python3 - "$DRAWER_LINE" <<'PY2'
import re,sys
m=re.search(r'\{0 [^{}]*rect=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x+w/2), int(y+h/2))
PY2
)
echo "STASH_ROW_CLICK=$DRX,$DRY"
# Launch a second running window (in /tmp, so its title differs), put it in
# the stash, and reorder the two drawer entries by dragging row 0 onto row 1.
(cd /tmp && setsid bash -c 'echo $$ > "$1"; exec weston-terminal' _ "$RUN/weston2.pid" >/dev/null 2>&1 &)
for _ in $(seq 1 100); do
  N=$(nested_hypr clients -j | python3 -c 'import json,sys; print(sum(1 for w in json.load(sys.stdin) if "weston" in w["class"]))')
  [ "$N" -ge 2 ] && break
  sleep 0.1
done
SID2=$(nested_hypr clients -j | python3 -c 'import json,sys; d=json.load(sys.stdin); w=next(x for x in d if "weston" in x["class"] and x["workspace"]["name"] != "special:stash"); print(w.get("stableId",""))')
TITLE2=$(nested_hypr clients -j | python3 -c 'import json,sys; d=json.load(sys.stdin); w=next(x for x in d if "weston" in x["class"] and x["workspace"]["name"] != "special:stash"); print(w["title"])')
echo "STASH_TITLE2=$TITLE2"
nested_hypr repl "return tostring(hl.dispatch(hl.dsp.window.move({ workspace = \"special:stash\", window = \"stableid:$SID2\", follow = false })))" >/dev/null
if ! wait_log 'GNOS_UX_STASH state=observed count=2' 10; then
  echo STASH_SECOND_MOVE_FAILED >&2
  grep 'GNOS_UX_STASH' "$RUN/logs/scene.out" | tail -4 >&2
  exit 1
fi
if ! wait_log 'GNOS_UX_STASH_DRAWER state=open count=2 .*cards=\[\{0 ' 10; then
  echo STASH_DRAWER_TWO_FAILED >&2
  grep 'GNOS_UX_STASH_DRAWER' "$RUN/logs/scene.out" | tail -4 >&2
  exit 1
fi
DRAWER2_LINE=$(grep 'GNOS_UX_STASH_DRAWER state=open count=2' "$RUN/logs/scene.out" | tail -1)
read -r R0X R0Y R1X R1Y < <(python3 - "$DRAWER2_LINE" <<'PY2'
import re,sys
s=sys.argv[1]
def c(i):
    m=re.search(r'\{%d [^{}]*rect=\[([^\]]+)\]' % i, s)
    x,y,w,h=map(float,m.group(1).split(',')); return int(x+w/2), int(y+h/2)
print(*c(0), *c(1))
PY2
)
origin=$(parent_hypr clients -j 2>/dev/null | python3 -c 'import json,sys; a=sys.argv[1]; d=json.load(sys.stdin); w=next((x for x in d if x["address"]==a),None); print(w["at"][0], w["at"][1]) if w else None' "$WADDR" 2>/dev/null || true)
if [ -n "$origin" ] && [ "$origin" != "None" ]; then read -r WX WY <<<"$origin"; fi
move_host_abs $(( WX + R0X )) $(( WY + R0Y ))
sleep 0.2
YDOTOOL_SOCKET="$YD_SOCK" ydotool click 0x40 >/dev/null 2>&1
sleep 0.15
move_host_abs $(( WX + R1X )) $(( WY + R1Y ))
sleep 0.35
YDOTOOL_SOCKET="$YD_SOCK" ydotool click 0x80 >/dev/null 2>&1
sleep 0.3
if ! wait_log 'GNOS_UX_STASH state=reorder from=0 to=1 ' 10; then
  echo STASH_REORDER_FAILED >&2
  grep 'GNOS_UX_STASH' "$RUN/logs/scene.out" | tail -5 >&2
  exit 1
fi
REORDER_LINE=$(grep 'GNOS_UX_STASH state=reorder from=0 to=1 ' "$RUN/logs/scene.out" | tail -1)
python3 - "$REORDER_LINE" "$TITLE2" <<'PY2'
import re,sys
m=re.search(r'order=\[(.*)\]', sys.argv[1])
first=(m.group(1).split(';')[0] if m else '').strip()
assert first==sys.argv[2].strip(), (first, sys.argv[2])
PY2
for _ in $(seq 1 50); do
  DL=$(grep 'GNOS_UX_STASH_DRAWER state=open count=2' "$RUN/logs/scene.out" | tail -1)
  if python3 - "$DL" "$TITLE2" <<'PY2'
import re,sys,json
m=re.search(r'\{0 [^{}]*title=("(?:[^"\\]|\\.)*")', sys.argv[1])
title=json.loads(m.group(1)) if m else None
sys.exit(0 if title==sys.argv[2] else 1)
PY2
  then break; fi
  sleep 0.1
done
screenshot 14c-stash-reordered.png
read -r DRX2 DRY2 < <(python3 - "$(grep 'GNOS_UX_STASH_DRAWER state=open count=2' "$RUN/logs/scene.out" | tail -1)" <<'PY2'
import re,sys
m=re.search(r'\{0 [^{}]*rect=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x+w/2), int(y+h/2))
PY2
)
click_nested "$DRX2" "$DRY2" 0xC0
if ! wait_log 'GNOS_UX_STASH state=restore entry=0 .*outcome=Ok\("restored:' 10; then
  echo STASH_RESTORE_FAILED >&2
  grep 'GNOS_UX_STASH' "$RUN/logs/scene.out" | tail -5 >&2
  exit 1
fi
if ! wait_log 'GNOS_UX_STASH state=observed count=1' 10; then
  echo STASH_RESTORE_NOT_OBSERVED >&2
  grep 'GNOS_UX_STASH' "$RUN/logs/scene.out" | tail -4 >&2
  exit 1
fi
nested_hypr clients -j | python3 -c 'import json,sys; t2=sys.argv[1]; d=json.load(sys.stdin); westons=[w for w in d if "weston" in w["class"]]; restored=[w["workspace"]["name"] for w in westons if w["title"]==t2]; rest=[w["workspace"]["name"] for w in westons if w["title"]!=t2]; assert restored==["1"], (t2, westons); assert rest==["special:stash"], rest' "$TITLE2"
REMAINING_WS=$(nested_hypr clients -j | python3 -c 'import json,sys; d=json.load(sys.stdin); print(";".join(w["workspace"]["name"] for w in d if "weston" in w["class"]))')
echo "STASH_OK stashed=special:stash restored=1 title2_restored=1 drawer=1 reorder=1 remaining=$REMAINING_WS"
# 6c) ADR-014/V-006: drag the restored running card onto the stash handle
# (stashes it), then drag a drawer row out to the desktop (restores it).
move_host_abs $(( WX + 700 )) $(( WY + 500 )) || true
sleep 0.2
stabilize_stash 1 || true
DECK_CARD_LINE=$(grep 'GNOS_UX_DECK deck=.*class:org.freedesktop.weston.wayland-terminal' "$RUN/logs/scene.out" | tail -1)
read -r CX CY < <(python3 - "$DECK_CARD_LINE" <<'PY2'
import re,sys
m=re.search(r'\{class:org\.freedesktop\.weston\.wayland-terminal[^}]*rect=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x+w/2), int(y+h/2))
PY2
)
HANDLE_LINE=$(grep 'GNOS_UX_STASH state=observed count=1' "$RUN/logs/scene.out" | tail -1)
read -r HX HY < <(python3 - "$HANDLE_LINE" <<'PY2'
import re,sys
m=re.search(r'rect=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x+w/2), int(y+h/2))
PY2
)
origin=$(parent_hypr clients -j 2>/dev/null | python3 -c 'import json,sys; a=sys.argv[1]; d=json.load(sys.stdin); w=next((x for x in d if x["address"]==a),None); print(w["at"][0], w["at"][1]) if w else None' "$WADDR" 2>/dev/null || true)
if [ -n "$origin" ] && [ "$origin" != "None" ]; then read -r WX WY <<<"$origin"; fi
move_host_abs $(( WX + CX )) $(( WY + CY ))
sleep 0.2
YDOTOOL_SOCKET="$YD_SOCK" ydotool click 0x40 >/dev/null 2>&1
sleep 0.15
move_host_abs $(( WX + HX )) $(( WY + HY ))
sleep 0.5
YDOTOOL_SOCKET="$YD_SOCK" ydotool click 0x80 >/dev/null 2>&1
sleep 0.3
if ! wait_log 'GNOS_UX_DECK_DRAG state=drop .*target=stash .*outcome=Ok\("stashed"\)' 10; then
  echo STASH_CARD_DRAG_FAILED >&2
  grep -E 'GNOS_UX_DECK_DRAG' "$RUN/logs/scene.out" | tail -6 >&2
  exit 1
fi
if ! wait_log 'GNOS_UX_STASH state=observed count=2' 10; then
  echo STASH_CARD_DRAG_COUNT_FAILED >&2
  grep 'GNOS_UX_STASH' "$RUN/logs/scene.out" | tail -4 >&2
  exit 1
fi
move_host_abs $(( WX + 700 )) $(( WY + 500 )) || true
sleep 0.2
stabilize_stash 2 || true
HANDLE_LINE=$(grep 'GNOS_UX_STASH state=observed count=2' "$RUN/logs/scene.out" | tail -1)
read -r HX2 HY2 < <(python3 - "$HANDLE_LINE" <<'PY2'
import re,sys
m=re.search(r'rect=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x+w/2), int(y+h/2))
PY2
)
click_nested "$HX2" "$HY2" 0xC0
if ! wait_log 'GNOS_UX_STASH_DRAWER state=open count=2 .*cards=\[\{0 ' 10; then
  echo STASH_DRAWER_DRAG_OPEN_FAILED >&2
  grep 'GNOS_UX_STASH_DRAWER' "$RUN/logs/scene.out" | tail -4 >&2
  exit 1
fi
DRAWER3_LINE=$(grep 'GNOS_UX_STASH_DRAWER state=open count=2' "$RUN/logs/scene.out" | tail -1)
read -r DX DY < <(python3 - "$DRAWER3_LINE" <<'PY2'
import re,sys
m=re.search(r'\{0 [^{}]*rect=\[([^\]]+)\]', sys.argv[1])
x,y,w,h=map(float,m.group(1).split(',')); print(int(x+w/2), int(y+h/2))
PY2
)
origin=$(parent_hypr clients -j 2>/dev/null | python3 -c 'import json,sys; a=sys.argv[1]; d=json.load(sys.stdin); w=next((x for x in d if x["address"]==a),None); print(w["at"][0], w["at"][1]) if w else None' "$WADDR" 2>/dev/null || true)
if [ -n "$origin" ] && [ "$origin" != "None" ]; then read -r WX WY <<<"$origin"; fi
move_host_abs $(( WX + DX )) $(( WY + DY ))
sleep 0.2
YDOTOOL_SOCKET="$YD_SOCK" ydotool click 0x40 >/dev/null 2>&1
sleep 0.15
move_host_abs $(( WX + 700 )) $(( WY + 500 ))
sleep 0.4
YDOTOOL_SOCKET="$YD_SOCK" ydotool click 0x80 >/dev/null 2>&1
sleep 0.3
if ! wait_log 'GNOS_UX_STASH state=restore entry=0 via=drag .*outcome=Ok\("restored:' 10; then
  echo STASH_ROW_DRAG_OUT_FAILED >&2
  grep 'GNOS_UX_STASH' "$RUN/logs/scene.out" | tail -6 >&2
  exit 1
fi
if ! wait_log 'GNOS_UX_STASH state=observed count=1' 10; then
  echo STASH_ROW_DRAG_OUT_COUNT_FAILED >&2
  grep 'GNOS_UX_STASH' "$RUN/logs/scene.out" | tail -4 >&2
  exit 1
fi
echo "STASH_DRAG_OK card_to_stash=1 row_to_desktop=1 remaining=special:stash"
echo "INTERACT_OK"
echo "== LOG RECEIPTS =="
grep -E "GNOS_UX_BAR_MENU|GNOS_UX_BAR_EDIT|GNOS_UX_UTILITIES state=opened|GNOS_UX_ATTENTION surface=|GNOS_UX_UXE05_SETTINGS|GNOS_UX_STASH|GNOS_UX_HEALTH_RECEIPT .*phase=READY" "$RUN/logs/scene.out" | tail -80
echo "RUN=$RUN"
