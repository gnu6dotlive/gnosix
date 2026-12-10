#!/usr/bin/env python3
"""Check the ops suite: unique ids, valid cross references, resolvable code
references, conforming JSON, and no attribution marker.

Run from the werkboom (the worktree) or from this directory:

    python3 docs/prototypes/decklabv3/ops/tools/check_ops.py

Exit code 0 when the suite is coherent, 1 otherwise. Standard library only.
"""

from __future__ import annotations

import json
import os
import re
import sys
from pathlib import Path

OPS = Path(__file__).resolve().parent.parent
V3 = OPS.parent
V2 = V3.parent / "decklabv2"
WORKTREE = V3.parents[2]
HOME = Path.home()

BASES = {
    "v3": V3,
    "v2": V2,
    "shell": WORKTREE,
    "ds": HOME / "Projects" / "gnosix.ds",
    "cael": HOME / "Projects" / "caelestia",
    "ops": OPS,
}

DELIVERABLES = [
    "00-INDEX.md",
    "STATUS.md",
    "ROADMAP.md",
    "CAPABILITY_MATRIX.md",
    "data/capabilities.json",
    "ISSUES.md",
    "data/issues.json",
    "FOCUS-AUDIT.md",
    "REDESIGN-BRIEF.md",
    "DEVOPS.md",
    "QA-STRATEGY.md",
    "DECISIONS.md",
    "RISKS.md",
    "SOURCES.md",
    "tools/check_ops.py",
]

TYPES = {"bogue", "manque", "refonte", "dette", "question"}
STATUSES = {"open", "decided", "done"}
EVIDENCE = {"observed", "source-qualified", "qualified", "hypothesis", "absent", "partial", "n/a"}
CAP_STATES = {"yes", "partial", "no", "diverges", "n/a"}
SHELL_STATES = {"proven", "qualified", "source-qualified", "experimental", "open", "not-claimed", "n/a"}

REF = re.compile(r"\b(v2|v3|shell|ds|cael|ops):([A-Za-z0-9_./~-]+\.(?:js|cjs|md|json|html|py|qml|rs|css|toml|yaml|yml)):(\d+)")
ID = re.compile(r"\b(DL-\d{3}|CAP-\d{2}|Q-\d{2})\b")
# built from fragments so this file does not itself contain the markers it looks for
_MARKERS = ["".join(p) for p in (("cl", "au", "de"), ("anth", "ropic"), ("open", "ai"), ("g", "pt"), ("gener", "ated by"), ("co-", "authored"))]
ATTRIBUTION = re.compile("|".join(_MARKERS), re.IGNORECASE)

errors: list[str] = []
warnings: list[str] = []


def fail(message: str) -> None:
    errors.append(message)


def warn(message: str) -> None:
    warnings.append(message)


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def load_json(name: str):
    path = OPS / "data" / name
    try:
        return json.loads(read(path))
    except Exception as exc:  # noqa: BLE001 - report, do not crash
        fail(f"{path}: invalid JSON ({exc})")
        return []


def line_count(path: Path) -> int:
    text = read(path)
    return text.count("\n") + (0 if text.endswith("\n") else 1)


def check_refs(path: Path) -> int:
    """Every `prefix:file:line` must resolve and stay inside its file."""
    checked = 0
    for n, line in enumerate(read(path).splitlines(), 1):
        for prefix, rel, num in REF.findall(line):
            base = BASES[prefix]
            target = (base / rel).resolve()
            checked += 1
            if not target.is_file():
                fail(f"{path}:{n}: missing {prefix}:{rel}:{num} ({target})")
                continue
            want = int(num)
            count = line_count(target)
            if want < 1 or want > count:
                fail(f"{path}:{n}: line {want} outside {prefix}:{rel} (1..{count})")
    return checked


def markdown_files() -> list[Path]:
    return sorted(p for p in OPS.rglob("*.md"))


def main() -> int:
    for name in DELIVERABLES:
        if not (OPS / name).is_file():
            fail(f"missing deliverable: {name}")

    caps = load_json("capabilities.json")
    issues = load_json("issues.json")

    # --- capabilities -------------------------------------------------------
    cap_ids = []
    for c in caps:
        if not isinstance(c, dict):
            fail("capabilities: entry is not an object")
            continue
        cid = c.get("id", "?")
        cap_ids.append(cid)
        for key in ("id", "name", "v2", "v3", "shell", "proof", "note"):
            if key not in c:
                fail(f"{cid}: missing field {key}")
        for key in ("v2", "v3"):
            if c.get(key) not in CAP_STATES:
                fail(f"{cid}: {key} state {c.get(key)!r} not in {sorted(CAP_STATES)}")
        if c.get("shell") not in SHELL_STATES:
            fail(f"{cid}: shell state {c.get('shell')!r} not in {sorted(SHELL_STATES)}")
        proof = c.get("proof") or {}
        if not isinstance(proof, dict):
            fail(f"{cid}: proof is not an object")
    if len(cap_ids) != len(set(cap_ids)):
        fail("capabilities: duplicate id")

    # --- issues -------------------------------------------------------------
    issue_ids = []
    signals = set()
    for i in issues:
        if not isinstance(i, dict):
            fail("issues: entry is not an object")
            continue
        iid = i.get("id", "?")
        issue_ids.append(iid)
        for key in ("id", "title", "type", "versions", "reproduction", "cause", "cause_text", "acceptance", "tranche", "status"):
            if key not in i:
                fail(f"{iid}: missing field {key}")
        if i.get("type") not in TYPES:
            fail(f"{iid}: type {i.get('type')!r} not in {sorted(TYPES)}")
        if i.get("status") not in STATUSES:
            fail(f"{iid}: status {i.get('status')!r} not in {sorted(STATUSES)}")
        versions = i.get("versions") or {}
        if not isinstance(versions, dict) or "v2" not in versions or "v3" not in versions:
            fail(f"{iid}: versions must name v2 and v3")
        else:
            for v in versions.values():
                if v not in EVIDENCE:
                    fail(f"{iid}: evidence {v!r} not in {sorted(EVIDENCE)}")
        if i.get("signal"):
            signals.add(i["signal"])
            if "observed" not in versions.values():
                fail(f"{iid}: signal {i['signal']} has no observed version")
    if len(issue_ids) != len(set(issue_ids)):
        fail("issues: duplicate id")
    for n in range(1, 9):
        if f"I{n}" not in signals:
            fail(f"issues: signal I{n} has no entry")

    # --- cross references ---------------------------------------------------
    known = set(issue_ids) | set(cap_ids)
    questions = set()
    for path in markdown_files():
        for n, line in enumerate(read(path).splitlines(), 1):
            for ref in ID.findall(line):
                if ref.startswith("Q-"):
                    questions.add(ref)
                elif ref not in known:
                    fail(f"{path}:{n}: unknown id {ref}")
    # questions are defined in DECISIONS.md
    decisions = read(OPS / "DECISIONS.md") if (OPS / "DECISIONS.md").is_file() else ""
    for q in questions:
        if not re.search(rf"\b{q}\b", decisions):
            fail(f"{q} is cited but not defined in DECISIONS.md")
    q_defined = sorted(set(re.findall(r"^### (Q-\d{2})\b", decisions, re.MULTILINE)))
    if len(q_defined) != len(set(q_defined)):
        fail("DECISIONS.md: duplicate question id")
    for q in q_defined:
        if q not in questions and not re.search(rf"\b{q}\b", read(OPS / "00-INDEX.md")):
            warn(f"{q} defined but never cited outside DECISIONS.md")

    # --- JSON vs Markdown ---------------------------------------------------
    issues_md = read(OPS / "ISSUES.md") if (OPS / "ISSUES.md").is_file() else ""
    caps_md = read(OPS / "CAPABILITY_MATRIX.md") if (OPS / "CAPABILITY_MATRIX.md").is_file() else ""
    for iid in issue_ids:
        if not re.search(rf"\b{iid}\b", issues_md):
            fail(f"ISSUES.md: {iid} missing")
    for cid in cap_ids:
        if not re.search(rf"\b{cid}\b", caps_md):
            fail(f"CAPABILITY_MATRIX.md: {cid} missing")

    # --- code references ----------------------------------------------------
    refs = 0
    for path in markdown_files() + [OPS / "data" / "capabilities.json", OPS / "data" / "issues.json"]:
        refs += check_refs(path)

    # --- index lists every deliverable --------------------------------------
    index = read(OPS / "00-INDEX.md") if (OPS / "00-INDEX.md").is_file() else ""
    for name in DELIVERABLES:
        if Path(name).name not in index and name not in index:
            fail(f"00-INDEX.md: does not list {name}")

    # --- no attribution -----------------------------------------------------
    for path in sorted(OPS.rglob("*")):
        if path.is_file() and path.suffix in {".md", ".json", ".py"}:
            hit = ATTRIBUTION.search(read(path))
            if hit:
                fail(f"{path}: attribution marker {hit.group(0)!r}")

    if errors:
        print(f"check_ops: {len(errors)} error(s)")
        for e in errors:
            print(f"  ✖ {e}")
    for w in warnings:
        print(f"  ! {w}")
    if not errors:
        print(f"check_ops: ok — {len(caps)} capabilities, {len(issues)} issues, "
              f"{len(q_defined)} questions (decided 2026-12-10), {refs} code references")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
