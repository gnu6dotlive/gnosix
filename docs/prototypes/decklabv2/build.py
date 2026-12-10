#!/usr/bin/env python3
"""Assemble decklabv2.html: one standalone page that opens from file://.

The pure modules (tested with `node --test tests/`) and the UI files are
concatenated in order inside one block scope, with their import/export lines
removed; the Tabler icons they name are inlined from the gnos-icons data, and
every translation key the code names is checked against the dictionary.
"""
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
SRC = HERE / "src"
REPO = HERE.parents[2]
ICON_TSV = REPO / "crates/gnos-icons/data/outline.tsv"
OUT = HERE.parent / "decklabv2.html"

PURE = ["springs.js", "motion.js", "material.js", "wm.js", "focus.js", "cards.js", "sha256.js", "controls.js", "catalog.js", "i18n.js"]


def strip_module(text: str) -> str:
    out = []
    for line in text.splitlines():
        if re.match(r"^import\s", line):
            continue
        out.append(re.sub(r"^export\s+", "", line))
    return "\n".join(out)


def main() -> int:
    parts = []
    for name in PURE:
        parts.append(f"/* ===== {name} ===== */\n" + strip_module((SRC / name).read_text()))
    for path in sorted((SRC / "ui").glob("*.js")):
        parts.append(f"/* ===== ui/{path.name} ===== */\n" + path.read_text())
    code = "\n\n".join(parts)

    # one block scope: a name declared twice at the top level silently replaces the
    # first (a function) or throws (const/let). Refuse both.
    names = re.findall(r"^(?:function\*?|const|let|class)\s+([A-Za-z_$][\w$]*)", code, re.M)
    dupes = sorted({n for n in names if names.count(n) > 1})
    if dupes:
        print("top-level names declared twice:\n  " + "\n  ".join(dupes), file=sys.stderr)
        return 1

    # icons: every quoted token that names a Tabler outline icon
    icons = {}
    for row in ICON_TSV.read_text().splitlines():
        cols = row.split("\t")
        if len(cols) >= 4:
            icons[cols[0]] = cols[3]
    named = set(re.findall(r"""['"`]([a-z0-9]+(?:-[a-z0-9]+)*)['"`]""", code))
    used = {n: icons[n] for n in sorted(named) if n in icons}
    if "app-window" not in used:
        print("missing fallback icon app-window", file=sys.stderr)
        return 1
    icon_js = "const ICONS = " + json.dumps(used, separators=(",", ":")) + ";\n"

    # translations: every literal key in a known namespace must exist
    dict_src = (SRC / "i18n.js").read_text()
    keys = set(re.findall(r"^\s*'([^']+)': \[", dict_src, re.M)) | set(re.findall(r"[{,]\s*'([^']+)': \[", dict_src))
    spaces = {k.split(".")[0] for k in keys}
    ui_code = "\n".join(p for p in parts if "i18n.js" not in p.splitlines()[0])
    missing = set()
    action_ids = set(re.findall(r"'([a-z]+\.[a-z0-9.\-]+)': \{ kind:", (SRC / "controls.js").read_text()))
    for lit in re.findall(r"'([a-zA-Z]+\.[A-Za-z0-9_.+-]*[A-Za-z0-9_])'(?!\s*\+)", ui_code):
        if lit.split(".")[0] in spaces and lit not in keys and lit not in action_ids:
            missing.add(lit)
    # families built at run time
    inspector = (SRC / "ui/10-inspector.js").read_text()
    for k in re.findall(r"\['(\w+)', '(?:range|select|toggle|color)'", inspector):
        missing |= {f"p.{k}"} - keys
    for sec in re.findall(r"^  \['(\w+)', \[", inspector, re.M):
        missing |= {f"sec.{sec}"} - keys
    controls = (SRC / "controls.js").read_text()
    for aid, body in re.findall(r"'([a-z]+\.[a-z.\-]+)': \{ (kind: '(?:shell|dispatch)'[^}]*)\}", controls):
        if "name:" not in body:
            missing |= {f"act.{aid}"} - keys
    for g in set(re.findall(r"group: '(\w+)'", controls)) | {"adopted"}:
        missing |= {f"grp.{g}"} - keys
    for s in ["owned", "adopted", "external", "conflict", "missing"]:
        missing |= {f"st.{s}", f"st.{s}.hint"} - keys
    catalog = (SRC / "catalog.js").read_text()
    for m in re.findall(r"mod: '(\w+)'", catalog):
        missing |= {f"mod.{m}"} - keys
    for c in ["all", "internet", "dev", "media", "system", "jokers"]:
        missing |= {f"cat.{c}"} - keys
    core = (SRC / "ui/00-core.js").read_text()
    for p in re.findall(r"\{ id: '(\w+)', p:", core):
        missing |= {f"preset.{p}", f"preset.{p}.hint"} - keys
    for n in range(4):
        missing |= {f"p.followMouse.hint{n}", f"o.followMouse.{n}"} - keys
    families = {
        "pol": ["persist", "leave", "idle", "outside"], "sess": ["lock", "logout", "suspend", "reboot", "poweroff"],
        "dir": list("lrud"), "ctl": ["binds", "macros", "commands", "cards", "hyprland"],
        "set": ["deck", "windows", "surfaces", "controls", "lang"], "media": ["prev", "next"],
        "wg": ["general", "focus", "dwindle", "master", "groups", "workspaces", "decoration", "animations", "rules"],
        "chk": ["margin", "wm", "focusVisible", "keyboardNode", "reach", "landing", "block", "config", "corner", "i18n"],
    }
    for ns, vals in families.items():
        missing |= {f"{ns}.{v}" for v in vals} - keys
    if missing:
        print("missing translations:\n  " + "\n  ".join(sorted(missing)), file=sys.stderr)
        return 1

    template = (HERE / "template.html").read_text()
    page = template.replace("/*SCRIPT*/", "'use strict';\n" + icon_js + code)
    OUT.write_text(page)
    print(f"wrote {OUT.relative_to(REPO)}: {len(page) // 1024} KiB, {len(used)} icons, {len(keys)} keys")
    return 0


if __name__ == "__main__":
    sys.exit(main())
