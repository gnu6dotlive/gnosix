#!/usr/bin/env python3
"""Assemble decklabv3.html: one standalone page that opens from file://.

Unlike v2 there is no shared scope. Every module under src/ keeps its own
scope: it is wrapped in a function that receives the modules it imports and
returns its exports. Imports are resolved at build time, in dependency order;
a cycle or a missing name stops the build.
"""
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
SRC = HERE / "src"
OUT = HERE.parent / "decklabv3.html"
ENTRY = "render/main.js"
ICON_TSV = HERE.parents[2] / "crates/gnos-icons/data/outline.tsv"

IMPORT = re.compile(r"^import\s+(?:(\*\s+as\s+\w+)|\{([^}]*)\})\s+from\s+'([^']+)';\s*$")
EXPORT = re.compile(r"^export\s+(?:(?:async\s+)?function\*?|const|let|class)\s+(\w+)")


def resolve(frm: Path, spec: str) -> str:
    return str((frm.parent / spec).resolve().relative_to(SRC))


def load(rel: str, mods: dict, order: list, stack: list) -> None:
    if rel in mods:
        return
    if rel in stack:
        sys.exit(f"import cycle: {' -> '.join(stack + [rel])}")
    path = SRC / rel
    if not path.exists():
        sys.exit(f"missing module {rel} (from {stack[-1] if stack else 'entry'})")
    stack.append(rel)
    lines, deps, exports = [], [], []
    for line in path.read_text().splitlines():
        m = IMPORT.match(line)
        if m:
            dep = resolve(path, m.group(3))
            load(dep, mods, order, stack)
            deps.append(dep)
            if m.group(1):
                lines.append(f"const {m.group(1).split()[-1]} = __m[{dep!r}];")
            else:
                names = []
                for part in [p.strip() for p in m.group(2).split(",") if p.strip()]:
                    a = re.split(r"\s+as\s+", part)
                    names.append(a[0] if len(a) == 1 else f"{a[0]}: {a[1]}")
                lines.append(f"const {{ {', '.join(names)} }} = __m[{dep!r}];")
            continue
        if line.startswith("import "):
            sys.exit(f"{rel}: unsupported import form: {line}")
        e = EXPORT.match(line)
        if e:
            exports.append(e.group(1))
            line = line[len("export "):]
        elif line.startswith("export "):
            sys.exit(f"{rel}: unsupported export form: {line}")
        lines.append(line)
    stack.pop()
    mods[rel] = (lines, exports)
    order.append(rel)


def main() -> int:
    mods, order = {}, []
    load(ENTRY, mods, order, [])
    for rel in order:
        lines, exports = mods[rel]
        text = "\n".join(lines)
        for dep_line in re.findall(r"const \{ ([^}]*) \} = __m\['([^']+)'\];", text):
            names, dep = dep_line
            for n in names.split(","):
                n = n.split(":")[0].strip()
                if n and n not in mods[dep][1]:
                    sys.exit(f"{rel}: {dep} does not export {n}")
    parts = []
    for rel in order:
        lines, exports = mods[rel]
        body = "\n".join(lines)
        parts.append(f"/* ===== {rel} ===== */\n__m[{rel!r}] = (() => {{\n{body}\nreturn {{ {', '.join(exports)} }};\n}})();")
    # Tabler icons named as icon(<name>) in any module
    icons = {}
    for row in ICON_TSV.read_text().splitlines():
        cols = row.split("\t")
        if len(cols) >= 4:
            icons[cols[0]] = cols[3]
    named = set()
    for rel in order:
        text = "\n".join(mods[rel][0])
        named |= set(re.findall(r"icon\('([a-z0-9-]+)'\)", text))
        # a name passed through a variable would never be inlined
        for call in re.findall(r"\bicon\(([^)]*)\)", text):
            if rel != "icons.js" and not re.fullmatch(r"'[a-z0-9-]+'", call.strip()):
                sys.exit(f"{rel}: icon({call}) — name icons literally, so the build can inline them")
    unknown = sorted(n for n in named if n not in icons)
    if unknown:
        sys.exit("unknown Tabler icons: " + ", ".join(unknown))
    used = {n: icons[n] for n in sorted(named)}
    code = "globalThis.__ICONS = " + json.dumps(used, separators=(",", ":")) + ";\nconst __m = {};\n" + "\n\n".join(parts)
    page = (HERE / "template.html").read_text().replace("/*__CODE__*/", code)
    OUT.write_text(page)
    print(f"wrote {OUT.relative_to(HERE.parents[2])}: {len(page) // 1024} KiB, {len(order)} modules, {len(used)} icons")
    return 0


if __name__ == "__main__":
    sys.exit(main())
