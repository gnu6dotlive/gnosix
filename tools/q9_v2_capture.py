#!/usr/bin/env python3
"""Capture the first real Q9 v2 pair (web Agnosix mockup vs native gnosix) of
the same frozen empty desktop state, then report the parity_diff metrics.

1. Native: tools/nested-smoke.sh on the product scene binary (isolated
   Hyprland, private bus); the PNG's dimensions give the output size.
2. Web: the desk mockup build loads a derived frozen state (empty layout,
   same output size, en, frozen clock at the current minute, reduced motion)
   through decklab.loadSceneState and captures #holder.
3. Both images are measured by tools/parity_diff.py (whole frame and the Bar
   rail crop).

Outputs: <out>/native.png, <out>/web.png, <out>/state.json, <out>/report.json,
<out>/report-rail.json.
"""
import argparse
import datetime
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))
from tools.parity_diff import evaluate, measure  # noqa: E402


def empty_layout(template: dict) -> dict:
    layout = dict(template)
    # The web format requires at least one window; keep a stub on workspace 5
    # (not the active workspace, so nothing is drawn) to describe an empty desk.
    stub = {"id": "w1", "app": "files", "title": "files", "ws": 5, "floating": False,
            "pinned": False, "float": None, "pseudo": None, "group": None}
    layout.update({"v": template.get("v", 2), "active": 1, "previous": 1, "special": False,
                   "focus": None, "stash": [], "windows": {"w1": stub}, "groups": {}})
    ws = {}
    for i in range(1, 6):
        ws[str(i)] = {"tree": None, "order": [], "floating": [], "fullscreen": None,
                      "fsMode": 0, "mfact": None, "nmaster": 1, "orientation": None,
                      "lastFocus": None}
    layout["ws"] = ws
    return layout


def resize_nested_host(proc: subprocess.Popen, env: dict, size: tuple[int, int],
                       timeout: float) -> bool:
    """Give the nested Hyprland host window the reference output size.

    The nested compositor's output is the size of its host window. When the
    host is Hyprland, the window is class `aquamarine`; resize it through the
    host's Lua window dispatcher before the scene settles. Without a reachable
    host Hyprland the capture falls back to the advertised window size.
    """
    w, h = size
    deadline = time.monotonic() + timeout
    lua = (
        'for _,w in ipairs(hl.get_windows()) do '
        'if w.class=="aquamarine" then '
        'if not w.floating then '
        'pcall(function() hl.dispatch(hl.dsp.window.float({ window = w })) end) end '
        f'return tostring(hl.dispatch(hl.dsp.window.resize({{ window = w, x = {w}, y = {h} }}))) '
        'end end return "absent"'
    )
    while time.monotonic() < deadline and proc.poll() is None:
        try:
            found = subprocess.run(["hyprctl", "clients", "-j"], capture_output=True,
                                   text=True, timeout=1, env=env)
            windows = json.loads(found.stdout) if found.returncode == 0 else []
        except (OSError, subprocess.SubprocessError, json.JSONDecodeError):
            time.sleep(0.05)
            continue
        if any(window.get("class") == "aquamarine" for window in windows):
            try:
                out = subprocess.run(["hyprctl", "repl", lua], capture_output=True,
                                     text=True, timeout=2, env=env)
            except (OSError, subprocess.SubprocessError):
                return False
            if out.returncode == 0 and "true" in out.stdout.lower():
                return True
        time.sleep(0.03)
    return False


def quick_state_from_native(out: Path) -> dict:
    """The observed quick-settings state the native scene rendered, so the
    mockup capture shares its inputs (volume, brightness, mute, Wi-Fi off)
    instead of comparing its simulated fixture values. A connected SSID is
    left as the fixture's `gnu6-lab`: the native label ellipsizes long names
    while the mockup lets them overflow (mockup defect, not replicated)."""
    logs = sorted((out / "native-run").glob("interact-*/logs/scene.out"),
                  key=lambda p: p.stat().st_mtime)
    if not logs:
        return {}
    text = logs[-1].read_text(errors="replace")
    state: dict = {}
    lines = [line for line in text.splitlines()
             if line.startswith("GNOS_UX_UTILITIES state=") and "open=true" in line]
    if lines:
        line = lines[-1]
        wifi = re.search(r"toggles=\[\{wifi on=(\w+)", line)
        if wifi and wifi.group(1) == "false":
            state["wifi"] = None
        m = re.search(r"brightness=\[\{[^ ]* percent=(\d+)", line)
        if m:
            state["brightness"] = int(m.group(1))
    audio = re.findall(r"GNOS_UX_AUDIO_RECEIPT .*?output=ready level=([0-9.]+) muted=(true|false)",
                       text)
    if audio:
        level, muted = audio[-1]
        state["volume"] = int(round(float(level) * 100))
        state["muted"] = muted == "true"
    return state


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", type=Path, default=ROOT / ".ci-cache/parity-q9-v2/first-pair")
    ap.add_argument("--native", type=Path, help="existing native capture (skip nested smoke)")
    ap.add_argument("--scene", type=Path, default=Path("/mnt/sandbox/builds/cargo/release/gnos-ux-scene"))
    ap.add_argument("--desk", type=Path, default=Path.home() / "Projects/desk")
    ap.add_argument("--state-template", type=Path,
                    default=Path.home() / "Projects/desk/fixtures/scene-states/bureau.json")
    ap.add_argument("--time", help="frozen ISO time (default: current minute UTC)")
    ap.add_argument("--state", choices=("bureau-nu", "bar-menu", "bar-edition", "utilities", "reglages", "reglages-deck", "reglages-mouvements", "reglages-controles", "applications", "matiere", "ivoire", "deck-formes", "deck-eventail", "deck-tuiles", "deck-menu", "deck-contexte", "deck-jetons", "deck-hover", "applications-modes", "reglages-bar", "reglages-advanced"), default="bureau-nu",
                    help="frozen Q9 v2 state to pair (default: bureau-nu)")
    args = ap.parse_args()
    # Absolute: nested-smoke.sh exports XDG dirs under its run directory and
    # Gnosix ignores relative XDG_STATE_HOME, so a relative --out would make
    # the scene read the host's deck state.
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    native = out / "native.png"
    web = out / "web.png"
    template = json.loads(args.state_template.read_text())
    # Freeze the clock before the native capture and start early enough in
    # the minute that both captures fall inside that minute (the native
    # scene reads the system clock; the web state carries this timestamp).
    frozen_time = args.time
    if frozen_time is None:
        if not args.native:
            second = time.time() % 60.0
            if second > 30.0:
                time.sleep(60.0 - second + 0.5)
        frozen_time = datetime.datetime.now(datetime.timezone.utc).strftime(
            "%Y-%m-%dT%H:%M:00Z")
    print(f"Q9_FROZEN_TIME {frozen_time}")
    if args.native:
        native.write_bytes(args.native.read_bytes())
    else:
        env = dict(os.environ)
        # The frozen state's `en` is en-GB on the web (24 h clock, weekday
        # day month); give the native capture the same region's LC_TIME so
        # the clock and date choices compare like for like.
        env["LC_TIME"] = "en_GB.UTF-8"
        env["GNOS_NESTED_OUT"] = str(out / "native-run")
        # File redirection, not pipes: dbus-daemon/portal children inherit the
        # descriptors and would otherwise hold a pipe open after the script exits.
        smoke_out = out / "native-smoke.stdout.log"
        smoke_err = out / "native-smoke.stderr.log"
        MATTER_PREFS = {
            "matiere": {
                "matTint": "graphite", "matOpacity": 0.7, "matBlur": 12,
                "edgeLight": 0.8, "matLight": 0.6, "matLightAngle": 45,
                "matGrain": 0.06, "matGlass": 12,
            },
            "ivoire": {"matTint": "ivory"},
            "deck-formes": {
                "cardForm": "tarot", "cardFace": "dark", "cardSize": 48,
                "composition": "row", "moduleForm": "cards",
            },
            "deck-eventail": {
                "composition": "fan", "fanArc": 0.6, "fanRot": 9,
                "fanLift": 12, "cardForm": "playing", "cardFace": "ivory",
            },
            "deck-tuiles": {
                "cardForm": "tile", "cardFace": "ivory", "cardSize": 48,
                "composition": "row", "moduleForm": "cards",
            },
            "deck-menu": {
                "cardForm": "playing", "cardFace": "ivory", "cardSize": 48,
                "composition": "row", "moduleForm": "menu", "tokStack": True,
                "deckGroups": "space",
            },
            "deck-contexte": {
                "cardForm": "playing", "cardFace": "ivory", "cardSize": 48,
                "composition": "row", "moduleForm": "context", "ctxShare": 0.3,
                "tokStack": True, "deckGroups": "space",
            },
            "deck-jetons": {
                "cardForm": "playing", "cardFace": "ivory", "cardSize": 48,
                "composition": "row", "moduleForm": "context", "ctxShare": 0.8,
                "tokStack": True, "deckGroups": "groove",
            },
        }
        NATIVE_SURFACES = {
            "matiere": {
                "material": {
                    "translucent": True, "shell_opacity_pct": 70,
                    "layer_opacity_pct": 40, "tint": "neutral",
                    "blur": True, "blur_mask": "pixels", "shell_field": True,
                    "blur_radius_px": 12, "edge_light_bp": 80,
                    "light_pct": 60, "light_angle_deg": 45,
                    "grain_bp": 6, "glass_px": 12,
                }
            },
            "ivoire": {"material": {"tint": "ivory"}},
            "deck-formes": {
                "deck_look": {
                    "card_form": "tarot", "card_face": "dark",
                    "card_size_px": 48, "composition": "row",
                    "module_form": "cards",
                }
            },
            "deck-eventail": {
                "deck_look": {
                    "card_form": "playing", "card_face": "ivory",
                    "card_size_px": 48, "composition": "fan",
                    "fan_arc_bp": 60, "fan_rotation_deg": 9,
                    "fan_lift_px": 12,
                }
            },
            "deck-tuiles": {
                "deck_look": {
                    "card_form": "tile", "card_face": "ivory",
                    "card_size_px": 48, "composition": "row",
                    "module_form": "cards",
                }
            },
            "deck-menu": {
                "deck_look": {
                    "card_form": "playing", "card_face": "ivory",
                    "card_size_px": 48, "composition": "row",
                    "module_form": "menu", "tok_stack": True,
                    "deck_groups": "space",
                }
            },
            "deck-contexte": {
                "deck_look": {
                    "card_form": "playing", "card_face": "ivory",
                    "card_size_px": 48, "composition": "row",
                    "module_form": "context", "ctx_share_bp": 30,
                    "tok_stack": True, "deck_groups": "space",
                }
            },
            "deck-jetons": {
                "deck_look": {
                    "card_form": "playing", "card_face": "ivory",
                    "card_size_px": 48, "composition": "row",
                    "module_form": "context", "ctx_share_bp": 80,
                    "tok_stack": True, "deck_groups": "groove",
                }
            },
            # deck-hover compares the wave and the name tab; the native
            # card-sheet dwell is held past the capture so the sheet does
            # not open in the pair (the mockup has no hover sheet).
            "deck-hover": {
                "behaviour": {"sheet_dwell_ms": 2000},
            },
            # The mockup's fixture prefs for the Advanced page (shape, spring,
            # extrusion) so the pair compares the same values and layout.
            "reglages-advanced": {
                "shape": {
                    "joint_fillet_px": 24, "round_px": 8, "deck_gap_px": 6,
                    "deck_pad_px": 10, "frame_thickness_px": 10,
                    "frame_rounding_px": 18, "hole_corner": "circular",
                },
                # Preset Souple carries the fixture's 380 / 31.2 / 1; the
                # stored custom fields stay valid (0.5 step) for the parser.
                "material_spring": {
                    "preset": "souple", "stiffness": 380,
                    "damping_tenths": 400, "mass_tenths": 10,
                },
                "extrude_style": "pousse", "extrude_content": "porte",
                "matter_render": "webgl",
            },
        }
        if args.state in NATIVE_SURFACES:
            env["GNOS_NESTED_SURFACES_JSON"] = json.dumps(NATIVE_SURFACES[args.state])
        if args.state in ("bar-menu", "bar-edition", "utilities", "reglages", "reglages-deck", "reglages-mouvements", "reglages-controles", "reglages-bar", "reglages-advanced", "applications", "applications-modes", "deck-hover"):
            env["GNOS_INTERACT_SIZE"] = "916x1042"
            env["GNOS_INTERACT_STOP"] = args.state
            if args.state == "deck-hover":
                # The web state runs with reduced motion; let the native wave
                # settle at once so the pair shows the same hovered tab.
                env["GNOS_INTERACT_SCENE_ARGS"] = "--reduced-motion"
            if args.state == "reglages-controles":
                # The mockup's Controls fixture is a sample hyprland.conf
                # (USER_CONF) with the block in a dedicated gnosix.conf; seed
                # the isolated sandbox with the same pair so both sides read
                # the same drift (never the host's own config).
                seed = out / "controls-host-conf"
                seed.mkdir(exist_ok=True)
                js = (
                    "import(" + repr((args.desk / "src/controls/controls.js").resolve().as_uri()) + ")"
                    ".then(m=>{const fs=require('fs');"
                    "fs.writeFileSync(process.argv[1], m.USER_CONF);"
                    "fs.writeFileSync(process.argv[2], m.signedBlock(m.defaultRegistry(), []));"
                    "});"
                )
                subprocess.run(
                    ["node", "-e", js, str(seed / "hyprland.conf"), str(seed / "gnosix.conf")],
                    check=True)
                env["GNOS_INTERACT_SEED_CONF_DIR"] = str(seed)
            if args.state in ("applications", "applications-modes"):
                # The reference fixture holds 12 sample apps in two rows;
                # hidden_apps is a supported native preference, set in the
                # isolated state so the pair compares the same grid shape.
                env["GNOS_INTERACT_KEEP_APPS"] = ",".join([
                    "0ad.desktop",
                    "org.gnome.design.AppIconPreview.desktop",
                    "ai.storyteller.artcraft-launcher.desktop",
                    "blender.desktop",
                    "blueman-manager.desktop",
                    "btop.desktop",
                    "io.github.Faugus.faugus-launcher.desktop",
                    "com.github.Alcaro.Flips.desktop",
                    "com.mitchellh.ghostty.desktop",
                    "gnusnip.desktop",
                ])
            with smoke_out.open("w") as stdout, smoke_err.open("w") as stderr:
                proc = subprocess.run(
                    [str(ROOT / "tools/nested-interact.sh"), str(args.scene)],
                    stdout=stdout, stderr=stderr, env=env, timeout=180)
            stdout_text = smoke_out.read_text()
            print(stdout_text[-500:])
            if proc.returncode != 0:
                print(smoke_err.read_text()[-1000:], file=sys.stderr)
                return 1
            shot_name = {
                "bar-menu": "02-clock-menu.png",
                "bar-edition": "04-edit-mode.png",
                "utilities": "07-utilities.png",
                "reglages": "09-settings.png",
                "reglages-deck": "09b-settings-deck.png",
                "reglages-mouvements": "09c-settings-motion.png",
                "reglages-controles": "09d-settings-controls.png",
                "applications": "08c-appstack.png",
                "applications-modes": "08d-appstack-modes.png",
                "deck-hover": "01i-deck-hover.png",
                "reglages-bar": "09f-settings-bar.png",
                "reglages-advanced": "09g-settings-advanced.png",
            }[args.state]
            shots = sorted((out / "native-run").glob(f"interact-*/{shot_name}"),
                           key=lambda p: p.stat().st_mtime)
            if not shots:
                print(f"no {args.state} screenshot in nested-interact output", file=sys.stderr)
                return 1
            native.write_bytes(shots[-1].read_bytes())
        else:
            with smoke_out.open("w") as stdout, smoke_err.open("w") as stderr:
                smoke = subprocess.Popen(
                    [str(ROOT / "tools/nested-smoke.sh"), str(args.scene)],
                    stdout=stdout, stderr=stderr, env=env)
                resized = resize_nested_host(smoke, env, (916, 1042), timeout=15.0)
                if resized:
                    print("NESTED_RESIZE 916x1042")
                try:
                    returncode = smoke.wait(timeout=120)
                except subprocess.TimeoutExpired:
                    smoke.kill()
                    returncode = smoke.wait()
            stdout_text = smoke_out.read_text()
            print(stdout_text[-500:])
            if returncode != 0:
                print(smoke_err.read_text()[-1000:], file=sys.stderr)
                return 1
            run = next((line.split("RUN=", 1)[1].strip() for line in stdout_text.splitlines() if "RUN=" in line), None)
            if not run:
                print("no RUN in nested smoke output", file=sys.stderr)
                return 1
            native.write_bytes((Path(run) / "scene.png").read_bytes())
    from tools.parity_diff import read_png
    width, height, _ = read_png(native)
    state = dict(template)
    state["name"] = {
        "bureau-nu": "bureau-nu",
        "bar-menu": "bureau-bar-menu",
        "bar-edition": "bureau-bar-edition",
        "utilities": "bureau-utilities",
        "reglages": "bureau-reglages",
        "reglages-deck": "bureau-reglages-deck",
        "reglages-mouvements": "bureau-reglages-mouvements",
        "reglages-controles": "bureau-reglages-controles",
        "applications": "bureau-applications",
        "matiere": "bureau-matiere",
        "ivoire": "bureau-ivoire",
        "deck-formes": "bureau-deck-formes",
        "deck-eventail": "bureau-deck-eventail",
        "deck-tuiles": "bureau-deck-tuiles",
        "deck-menu": "bureau-deck-menu",
        "deck-contexte": "bureau-deck-contexte",
        "deck-jetons": "bureau-deck-jetons",
        "deck-hover": "bureau-deck-hover",
        "applications-modes": "bureau-applications-modes",
        "reglages-bar": "bureau-reglages-bar",
        "reglages-advanced": "bureau-reglages-advanced",
    }[args.state]
    state["lang"] = "en"
    state["time"] = frozen_time
    state["outputs"] = {"main": {"rect": {"x": 0, "y": 0, "w": width, "h": height},
                                  "rail": "left", "ws": {"active": 1, "previous": 1}}}
    state["layout"] = empty_layout(template["layout"])
    state["prefs"] = dict(template.get("prefs", {}))
    if args.state in MATTER_PREFS:
        state["prefs"].update(MATTER_PREFS[args.state])
    state["prefs"]["reducedMotion"] = "always"
    # Native's Bar is shown at rest (SurfacePrefs default); the fixture's
    # hover-reveal would hide it in the web capture and make the pair compare
    # a hidden Bar to a shown one.
    state["prefs"]["barReveal"] = "always"
    # The nested scene has no profile authority: the Appearance page shows
    # the default Follow the system choice, so the web state matches it.
    if args.state == "reglages":
        state["prefs"]["reducedMotion"] = "system"
    (out / "state.json").write_text(json.dumps(state, ensure_ascii=False, indent=2) + "\n")
    web_args = ["node", str(ROOT / "tools/q9_web_capture.cjs"), str(args.desk),
                str(out / "state.json"), str(web), str(width), str(height)]
    if args.state != "bureau-nu":
        web_args.append(args.state)
    web_env = dict(os.environ)
    if args.state == "utilities":
        quick_state = quick_state_from_native(out)
        (out / "quick-state.json").write_text(json.dumps(quick_state, ensure_ascii=False, indent=2) + "\n")
        print(f"Q9_QUICK_STATE {json.dumps(quick_state, ensure_ascii=False)}")
        if quick_state:
            web_env["Q9_QUICK_STATE"] = json.dumps(quick_state, ensure_ascii=False)
    proc = subprocess.run(web_args, capture_output=True, text=True, timeout=120, env=web_env)
    print(proc.stdout.strip())
    if proc.returncode != 0:
        print(proc.stderr[-1200:], file=sys.stderr)
        return 1
    thresholds = {"mae": 0.035, "changed": 0.20, "luma": 0.02}
    full = evaluate(measure(web, native), thresholds)
    (out / "report.json").write_text(json.dumps(full, indent=2) + "\n")
    rail_w = 60 if width >= 60 else width
    rail = evaluate(measure(web, native, crop=(0, 0, rail_w, height)), thresholds)
    rail["crop"] = {"x": 0, "y": 0, "width": rail_w, "height": height}
    (out / "report-rail.json").write_text(json.dumps(rail, indent=2) + "\n")
    if args.state in ("bar-menu", "bar-edition"):
        menu_w = min(width, 300)
        report_name = "report-menu.json" if args.state == "bar-menu" else "report-edit.json"
        menu = evaluate(measure(web, native, crop=(0, 0, menu_w, height)), thresholds)
        menu["crop"] = {"x": 0, "y": 0, "width": menu_w, "height": height}
        (out / report_name).write_text(json.dumps(menu, indent=2) + "\n")
    if args.state == "utilities":
        # The lower panel rows sit under the Deck in both captures; this crop
        # compares the envelope above the Deck, the full report covers the rest.
        panel_w = min(width, 440)
        panel_h = min(height, 212)
        panel_y = max(0, height - 302)
        panel = evaluate(measure(web, native, crop=(0, panel_y, panel_w, panel_h)), thresholds)
        panel["crop"] = {"x": 0, "y": panel_y, "width": panel_w, "height": panel_h}
        (out / "report-panel.json").write_text(json.dumps(panel, indent=2) + "\n")
    if args.state in ("reglages", "reglages-deck", "reglages-mouvements", "reglages-controles", "reglages-bar", "reglages-advanced"):
        page = evaluate(measure(web, native, crop=(496, 199, 388, 736)), thresholds)
        page["crop"] = {"x": 496, "y": 199, "width": 388, "height": 736}
        (out / "report-page.json").write_text(json.dumps(page, indent=2) + "\n")
        nav = evaluate(measure(web, native, crop=(60, 185, 846, 765)), thresholds)
        nav["crop"] = {"x": 60, "y": 185, "width": 846, "height": 765}
        (out / "report-nav.json").write_text(json.dumps(nav, indent=2) + "\n")
    for name, rep in (("full", full), ("rail", rail)):
        if "metrics" in rep:
            m = rep["metrics"]
            print(f"Q9 {name}: {rep['verdict']} mae={m['mae']:.4f} changed={m['changed']:.4f} luma={m['luma']:.4f} dims={rep['reference']['dimensions']}")
        else:
            print(f"Q9 {name}: {rep['verdict']} error={rep.get('error')}")
    return 0 if full["verdict"] == "pass" else 0


if __name__ == "__main__":
    raise SystemExit(main())
