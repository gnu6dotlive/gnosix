#!/usr/bin/env python3
"""Render the README's images from the repository's own sources.

Three images, each in a dark and a light variant, as self-contained SVG:

- ``gnosix-hero-*.svg``: the wordmark, and the Bar travelling along a frame;
- ``gnosix-planes-*.svg``: the four planes of ARCHITECTURE.md;
- ``gnosix-claims-*.svg``: the claim boundary, read from docs/status/STATUS.md.

Every SVG embeds a subset of the shell's own typeface (Gnosix Reference Sans,
SIL OFL 1.1), so the README reads in the product's type on any machine.

The claims board is the reason this script exists: a hand-drawn status image
drifts from STATUS.md (the previous PNG did). Each board carries the digest of
the rows it was drawn from, and ``--check`` recomputes that digest with the
standard library alone, so the hermetic check runs anywhere ``python3`` does.

    python3 tools/readme_assets.py --write   # needs fontTools and brotli
    python3 tools/readme_assets.py --check   # standard library only
"""

from __future__ import annotations

import argparse
import base64
import hashlib
import io
import re
import sys
from dataclasses import dataclass
from pathlib import Path
from xml.sax.saxutils import escape

ROOT = Path(__file__).resolve().parent.parent
STATUS = ROOT / "docs/status/STATUS.md"
ASSETS = ROOT / ".github/assets"
FONT = (
    ROOT
    / "crates/gnos-ux-gpui/assets/fonts/gnosix-reference-sans-01f"
    / "GnosixReferenceSans01F-Regular.ttf"
)
DIGEST_MARK = "gnosix-claims-digest:"
STATES = ("PROVEN", "QUALIFIED", "SOURCE-QUALIFIED", "EXPERIMENTAL", "OPEN")


# --------------------------------------------------------------------------
# Claims, read from STATUS.md (standard library only)
# --------------------------------------------------------------------------


@dataclass(frozen=True)
class Claim:
    section: str
    capability: str
    state: str


def read_claims(text: str) -> tuple[str, list[Claim]]:
    """The release line and every capability row of STATUS.md's tables."""
    release = re.search(r"Gnosix (\d\d\.\d\d) « ([^»]+?) »", text)
    if release is None:
        raise SystemExit("STATUS.md names no release (« Gnosix YY.MM « Name » »)")
    claims: list[Claim] = []
    section = ""
    for line in text.splitlines():
        heading = re.match(r"^## (.+)$", line)
        if heading:
            section = heading.group(1).strip()
            continue
        row = re.match(r"^\| ([^|]+?) \| \*\*([A-Z-]+)\*\* \|", line)
        if row and section != "State vocabulary":
            state = row.group(2)
            if state not in STATES:
                raise SystemExit(f"STATUS.md: unknown state {state!r}")
            claims.append(Claim(section, row.group(1).replace("`", ""), state))
    if not claims:
        raise SystemExit("STATUS.md has no capability rows")
    return f"{release.group(1)} « {release.group(2)} »", claims


def claims_digest(release: str, claims: list[Claim]) -> str:
    material = release + "\n" + "\n".join(
        f"{c.section}\t{c.capability}\t{c.state}" for c in claims
    )
    return hashlib.sha256(material.encode()).hexdigest()


# --------------------------------------------------------------------------
# Typeface: measured and subset with fontTools (only for --write)
# --------------------------------------------------------------------------


class Face:
    def __init__(self, path: Path) -> None:
        from fontTools.ttLib import TTFont

        self.path = path
        self.font = TTFont(path)
        self.cmap = self.font.getBestCmap()
        self.hmtx = self.font["hmtx"]
        self.upem = self.font["head"].unitsPerEm

    def width(self, text: str, size: float, tracking: float = 0.0) -> float:
        units = 0
        for ch in text:
            glyph = self.cmap.get(ord(ch))
            units += self.hmtx[glyph][0] if glyph else self.upem // 2
        return units * size / self.upem + tracking * max(len(text) - 1, 0)

    def woff2(self, characters: str) -> str:
        from fontTools import subset

        options = subset.Options()
        options.flavor = "woff2"
        options.hinting = False
        options.layout_features = ["kern", "liga", "calt"]
        options.name_IDs = [0, 1, 2, 4, 6, 13, 14]
        font = subset.load_font(str(self.path), options)
        subsetter = subset.Subsetter(options)
        subsetter.populate(text=characters)
        subsetter.subset(font)
        buffer = io.BytesIO()
        subset.save_font(font, buffer, options)
        return base64.b64encode(buffer.getvalue()).decode()


# --------------------------------------------------------------------------
# Themes
# --------------------------------------------------------------------------

THEMES = {
    "dark": {
        "bg": "#0E1115",
        "panel": "#141920",
        "ink": "#F2EEE7",
        "muted": "#8B94A3",
        "faint": "#4A525E",
        "line": "#252B33",
        "grid": "#1C222A",
        "accent": "#FF6A13",
        "accent2": "#FFA25C",
        "window": "#171D25",
        "PROVEN": "#8CC084",
        "QUALIFIED": "#5CC8BA",
        "SOURCE-QUALIFIED": "#93A9FF",
        "EXPERIMENTAL": "#FF8A3D",
        "OPEN": "#8B94A3",
    },
    "light": {
        "bg": "#F6F3EE",
        "panel": "#FFFFFF",
        "ink": "#14171C",
        "muted": "#5F6773",
        "faint": "#A3A9B2",
        "line": "#DDD8CF",
        "grid": "#E6E1D8",
        "accent": "#EE5800",
        "accent2": "#FF8E3F",
        "window": "#FBF9F6",
        "PROVEN": "#3D7A36",
        "QUALIFIED": "#18806F",
        "SOURCE-QUALIFIED": "#3553C4",
        "EXPERIMENTAL": "#D24E00",
        "OPEN": "#6B7280",
    },
}

FAMILY = "'Gnosix Reference Sans 01F', ui-sans-serif, system-ui, sans-serif"


class Canvas:
    """A small SVG writer that also records the characters it draws."""

    def __init__(self, face: Face, width: int, height: int, title: str) -> None:
        self.face = face
        self.width = width
        self.height = height
        self.title = title
        self.body: list[str] = []
        self.style: list[str] = []
        self.chars: set[str] = set(title)

    def add(self, fragment: str) -> None:
        self.body.append(fragment)

    def text(
        self,
        x: float,
        y: float,
        value: str,
        size: float,
        fill: str,
        anchor: str = "start",
        tracking: float = 0.0,
    ) -> float:
        self.chars.update(value)
        spacing = f' letter-spacing="{tracking:g}"' if tracking else ""
        self.add(
            f'<text x="{x:g}" y="{y:g}" font-size="{size:g}" fill="{fill}"'
            f' text-anchor="{anchor}"{spacing}>{escape(value)}</text>'
        )
        return self.face.width(value, size, tracking)

    def fit(self, value: str, size: float, room: float, tracking: float = 0.0) -> float:
        """The largest size up to ``size`` at which ``value`` fits ``room``."""
        while size > 8 and self.face.width(value, size, tracking) > room:
            size -= 0.5
        return size

    def render(self, comment: str = "") -> str:
        font = self.face.woff2("".join(sorted(self.chars | set(" "))))
        style = (
            "@font-face{font-family:'Gnosix Reference Sans 01F';"
            f"src:url(data:font/woff2;base64,{font}) format('woff2');}}"
            f"text{{font-family:{FAMILY};}}" + "".join(self.style)
        )
        head = (
            f'<svg xmlns="http://www.w3.org/2000/svg" width="{self.width}"'
            f' height="{self.height}" viewBox="0 0 {self.width} {self.height}"'
            f' role="img" aria-label="{escape(self.title)}">'
        )
        note = f"<!-- {comment} -->" if comment else ""
        return (
            head
            + note
            + f"<title>{escape(self.title)}</title><style>{style}</style>"
            + "".join(self.body)
            + "</svg>\n"
        )


def pill(c: Canvas, x: float, y: float, label: str, colour: str, fill: str) -> float:
    """An outlined capsule; returns its width."""
    size, tracking = 13.5, 2.2
    width = c.face.width(label, size, tracking) + 36
    c.add(
        f'<rect x="{x:g}" y="{y:g}" width="{width:.1f}" height="34" rx="17"'
        f' fill="{fill}" stroke="{colour}" stroke-width="1.5"/>'
    )
    c.text(x + 18, y + 22, label, size, colour, tracking=tracking)
    return width


# --------------------------------------------------------------------------
# Hero: the Bar travels between edges, its modules riding with it
# --------------------------------------------------------------------------


def frame_path(x: float, y: float, w: float, h: float, r: float) -> tuple[str, list[float]]:
    """A rounded rectangle drawn clockwise from the middle of its left edge.

    Returns the path and the distance along it of each edge's middle
    (left, top, right, bottom) and the full length.
    """
    arc = 3.141592653589793 * r / 2
    side, across = h - 2 * r, w - 2 * r
    path = (
        f"M{x:g} {y + h / 2:g}V{y + r:g}A{r:g} {r:g} 0 0 1 {x + r:g} {y:g}"
        f"H{x + w - r:g}A{r:g} {r:g} 0 0 1 {x + w:g} {y + r:g}"
        f"V{y + h - r:g}A{r:g} {r:g} 0 0 1 {x + w - r:g} {y + h:g}"
        f"H{x + r:g}A{r:g} {r:g} 0 0 1 {x:g} {y + h - r:g}Z"
    )
    left = 0.0
    top = side / 2 + arc + across / 2
    right = top + across / 2 + arc + side / 2
    bottom = right + side / 2 + arc + across / 2
    total = bottom + across / 2 + arc + side / 2
    return path, [left, top, right, bottom, total]


def hero(face: Face, theme: dict[str, str], release: str) -> str:
    t = theme
    c = Canvas(face, 1600, 600, "gnosix — local-first Linux computing platform")
    c.add(f'<rect width="1600" height="600" rx="28" fill="{t["bg"]}"/>')
    c.add(
        '<defs><linearGradient id="bar" x1="0" y1="0" x2="1" y2="1">'
        f'<stop offset="0" stop-color="{t["accent2"]}"/>'
        f'<stop offset="1" stop-color="{t["accent"]}"/></linearGradient></defs>'
    )

    # Left: identity.
    c.text(96, 132, f"RELEASE {release.upper()}", 15, t["muted"], tracking=3.2)
    wordmark = c.text(88, 284, "gnosix", 156, t["ink"], tracking=-4)
    c.add(f'<circle cx="{88 + wordmark + 22:.1f}" cy="270" r="13" fill="{t["accent"]}"/>')
    c.text(96, 380, "Local-first Linux computing platform.", 34, t["ink"], tracking=-0.4)
    c.text(
        96,
        422,
        "Native Wayland surfaces · explicit system state · bounded authority.",
        20,
        t["muted"],
    )
    x = 96
    x += pill(c, x, 466, "EXPERIMENTAL RELEASE", t["accent"], "none") + 12
    x += pill(c, x, 466, "RUST · GPUI · WAYLAND", t["muted"], "none") + 12
    pill(c, x, 466, "MIT", t["muted"], "none")

    # Right: an output, its windows, the Deck, and the travelling Bar.
    fx, fy, fw, fh = 1000, 96, 504, 384
    c.add(f'<rect x="{fx}" y="{fy}" width="{fw}" height="{fh}" rx="22" fill="{t["panel"]}" stroke="{t["line"]}" stroke-width="1.5"/>')
    dots = []
    for gy in range(fy + 30, fy + fh - 20, 24):
        for gx in range(fx + 30, fx + fw - 20, 24):
            dots.append(f"M{gx} {gy}h0.01")
    c.add(f'<path d="{"".join(dots)}" stroke="{t["grid"]}" stroke-width="2.4" stroke-linecap="round"/>')
    c.add(f'<rect x="{fx + 44}" y="{fy + 40}" width="226" height="246" rx="12" fill="{t["window"]}" stroke="{t["line"]}"/>')
    c.add(f'<rect x="{fx + 282}" y="{fy + 40}" width="178" height="118" rx="12" fill="{t["window"]}" stroke="{t["line"]}"/>')
    c.add(f'<rect x="{fx + 282}" y="{fy + 168}" width="178" height="118" rx="12" fill="{t["window"]}" stroke="{t["line"]}"/>')
    deck_w = 196
    deck_x = fx + (fw - deck_w) / 2
    c.add(f'<rect x="{deck_x:g}" y="{fy + 300}" width="{deck_w}" height="40" rx="12" fill="{t["window"]}" stroke="{t["line"]}"/>')
    for i in range(5):
        c.add(
            f'<rect x="{deck_x + 14 + i * 35:g}" y="{fy + 309}" width="22" height="22" rx="6"'
            f' fill="{t["accent"] if i == 1 else t["faint"]}"/>'
        )

    inset = 11
    path, marks = frame_path(fx + inset, fy + inset, fw - 2 * inset, fh - 2 * inset, 12)
    modules, gap = [52, 30, 120, 44], 20
    length = sum(modules) + gap * (len(modules) - 1)
    total = marks[-1]
    dashes = []
    for i, module in enumerate(modules):
        dashes.append(f"{module}")
        dashes.append(f"{gap if i < len(modules) - 1 else total - length:.2f}")
    c.add(
        f'<path class="bar" d="{path}" fill="none" stroke="url(#bar)" stroke-width="14"'
        f' stroke-linecap="round" stroke-dasharray="{" ".join(dashes)}"'
        f' stroke-dashoffset="{length / 2:.2f}"/>'
    )
    # Rest on an edge, travel to the next, rest again: no redraw at rest.
    frames = []
    for i, at in enumerate(marks):
        offset = -(at - length / 2)
        start = i * 25
        if i < 4:
            frames.append(f"{start}%,{start + 17}%{{stroke-dashoffset:{offset:.2f}px}}")
        else:
            frames.append(f"100%{{stroke-dashoffset:{offset:.2f}px}}")
    c.style.append(
        "@keyframes travel{" + "".join(frames) + "}"
        ".bar{animation:travel 22s cubic-bezier(.7,0,.3,1) infinite;}"
        "@media (prefers-reduced-motion: reduce){.bar{animation:none;}}"
    )
    c.add(f'<rect x="{fx}" y="{fy + fh + 30}" width="18" height="6" rx="3" fill="{t["accent"]}"/>')
    c.text(fx + 30, fy + fh + 37, "THE BAR TRAVELS BETWEEN EDGES; ITS MODULES RIDE WITH IT", 12, t["muted"], tracking=1.6)
    return c.render()


# --------------------------------------------------------------------------
# Planes: ARCHITECTURE.md's four planes, and the rendering plane beside them
# --------------------------------------------------------------------------

PLANES = [
    (
        "Semantic observation",
        "gnosix-hyprland → desktop-model",
        ["Compositor facts become typed state.", "Fresh snapshots are the truth;", "events only wake the reader."],
        "OBSERVED",
    ),
    (
        "Durable state",
        "output-identity · desktop-profiles",
        ["Logical output identities.", "Profiles behind CAS and revisions.", "Stale or damaged state fails closed."],
        "STORED",
    ),
    (
        "Presentation",
        "gnos.ux · gnos-ux-scene",
        ["Bar, Deck, AppStack, Settings, lock.", "Paint and input share one geometry.", "Reads projections, never writers."],
        "PROJECTED",
    ),
    (
        "Mutation authority",
        "in.gnu.os services",
        ["Typed requests, typed targets.", "Callers authenticated by pidfd.", "Workspace, launch, profile, keyboard."],
        "AUTHORIZED",
    ),
]


def planes(face: Face, theme: dict[str, str]) -> str:
    t = theme
    c = Canvas(face, 1600, 800, "gnosix — four planes; authority never travels with data")
    c.add(f'<rect width="1600" height="800" rx="28" fill="{t["bg"]}"/>')
    c.text(96, 116, "ARCHITECTURE", 15, t["accent"], tracking=3.2)
    c.text(92, 178, "Four planes. One rule.", 52, t["ink"], tracking=-1.2)
    c.text(
        96,
        222,
        "Passing data between planes does not transfer authority between them.",
        22,
        t["muted"],
    )
    left, right, top, height, gap = 96, 1504, 276, 330, 28
    width = (right - left - gap * 3) / 4
    room = width - 56
    # One size per role across all four columns, so the planes read as a set.
    name_size = min(c.fit(p[0], 28, room) for p in PLANES)
    domain_size = min(c.fit(p[1], 15, room) for p in PLANES)
    line_size = min(c.fit(line, 17.5, room) for p in PLANES for line in p[2])
    for i, (name, domain, lines, verb) in enumerate(PLANES):
        x = left + i * (width + gap)
        c.add(
            f'<rect x="{x:.1f}" y="{top}" width="{width:.1f}" height="{height}" rx="18"'
            f' fill="{t["panel"]}" stroke="{t["line"]}" stroke-width="1.5"/>'
        )
        c.text(x + 28, top + 46, f"0{i + 1}", 15, t["accent"], tracking=2.4)
        c.text(x + 28, top + 92, name, name_size, t["ink"], tracking=-0.4)
        c.text(x + 28, top + 124, domain, domain_size, t["muted"])
        c.add(f'<path d="M{x + 28:.1f} {top + 146}H{x + width - 28:.1f}" stroke="{t["line"]}"/>')
        for j, line in enumerate(lines):
            c.text(x + 28, top + 186 + j * 30, line, line_size, t["ink"])
        c.add(f'<circle cx="{x + 34:.1f}" cy="{top + height - 40}" r="5" fill="{t["accent"]}"/>')
        c.text(x + 50, top + height - 35, verb, 13, t["muted"], tracking=2.6)
        if i < 3:
            ax = x + width + gap / 2
            c.add(
                f'<path d="M{ax - 7:.1f} {top + height / 2 - 9}l9 9-9 9" fill="none"'
                f' stroke="{t["accent"]}" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>'
            )
    lane = top + height + 30
    c.add(
        f'<rect x="{left}" y="{lane}" width="{right - left}" height="72" rx="18" fill="none"'
        f' stroke="{t["line"]}" stroke-width="1.5" stroke-dasharray="6 7"/>'
    )
    c.text(left + 28, lane + 45, "05", 15, t["accent"], tracking=2.4)
    c.text(left + 76, lane + 46, "Rendering plane", 22, t["ink"])
    c.text(
        left + 268,
        lane + 46,
        "gnoshow — an independent rear-plane renderer, its own failure domain.",
        18,
        t["muted"],
    )
    pill(c, right - 28 - face.width("EXPERIMENTAL", 13.5, 2.2) - 36, lane + 19, "EXPERIMENTAL", t["EXPERIMENTAL"], "none")
    c.text(
        96,
        756,
        "Names, package paths and running processes never grant authority.",
        15,
        t["faint"],
        tracking=0.4,
    )
    return c.render()


# --------------------------------------------------------------------------
# Claims: the board drawn from STATUS.md
# --------------------------------------------------------------------------


def board(face: Face, theme: dict[str, str], release: str, claims: list[Claim]) -> str:
    t = theme
    sections: dict[str, list[Claim]] = {}
    for claim in claims:
        sections.setdefault(claim.section, []).append(claim)
    rows = max(len(v) for v in sections.values())
    row_h, top = 46, 300
    height = top + rows * row_h + 96
    c = Canvas(face, 1600, height, f"gnosix {release} — claim boundary")
    c.add(f'<rect width="1600" height="{height}" rx="28" fill="{t["bg"]}"/>')
    c.text(96, 116, "CLAIM BOUNDARY", 15, t["accent"], tracking=3.2)
    c.text(92, 178, f"What {release} proves, and how far.", 46, t["ink"], tracking=-1)
    c.text(96, 220, "Drawn from docs/status/STATUS.md. A claim is never stronger than its evidence.", 20, t["muted"])

    counts = {s: sum(1 for c_ in claims if c_.state == s) for s in STATES}
    x = 1504
    # Open obligations are not table rows; a state with no row is left out
    # rather than shown as "0", which would read as "nothing is open".
    for state in reversed([s for s in STATES if counts[s]]):
        label = f"{state}  {counts[state]}"
        w = face.width(label, 13, 2) + 22
        x -= w
        c.add(f'<rect x="{x:.1f}" y="104" width="10" height="10" rx="3" fill="{t[state]}"/>')
        c.text(x + 18, 114, label, 13, t["muted"], tracking=2)
        x -= 18

    left, gap = 96, 40
    width = (1408 - gap) / 2
    for i, (section, items) in enumerate(sections.items()):
        x = left + i * (width + gap)
        c.text(x, top - 26, section.upper(), 13, t["muted"], tracking=2.6)
        c.add(f'<path d="M{x:.1f} {top - 8}H{x + width:.1f}" stroke="{t["ink"]}" stroke-width="1.5"/>')
        for j, claim in enumerate(items):
            y = top + j * row_h
            chip = face.width(claim.state, 12, 1.8) + 34
            room = width - chip - 24
            c.text(x, y + 31, claim.capability, c.fit(claim.capability, 19, room), t["ink"])
            cx = x + width - chip
            colour = t[claim.state]
            c.add(
                f'<rect x="{cx:.1f}" y="{y + 12}" width="{chip:.1f}" height="26" rx="13"'
                f' fill="none" stroke="{colour}" stroke-width="1.3"/>'
            )
            c.add(f'<circle cx="{cx + 14:.1f}" cy="{y + 25}" r="3.5" fill="{colour}"/>')
            c.text(cx + 24, y + 29.5, claim.state, 12, colour, tracking=1.8)
            c.add(f'<path d="M{x:.1f} {y + row_h:g}H{x + width:.1f}" stroke="{t["line"]}"/>')
    c.text(96, height - 44, "PROVEN · observed in the author's live session · QUALIFIED · proven in an isolated nested session · SOURCE-QUALIFIED · proven in source", 13, t["faint"], tracking=0.6)
    return c.render(f"{DIGEST_MARK}{claims_digest(release, claims)}")


# --------------------------------------------------------------------------
# Entry point
# --------------------------------------------------------------------------


def expected_digest() -> str:
    release, claims = read_claims(STATUS.read_text(encoding="utf-8"))
    return claims_digest(release, claims)


def check() -> int:
    digest = expected_digest()
    stale = []
    for theme in THEMES:
        path = ASSETS / f"gnosix-claims-{theme}.svg"
        found = re.search(DIGEST_MARK + r"([0-9a-f]{64})", path.read_text(encoding="utf-8")) if path.is_file() else None
        if found is None or found.group(1) != digest:
            stale.append(path.relative_to(ROOT))
    if stale:
        print("README claims board is out of date with docs/status/STATUS.md:", file=sys.stderr)
        for path in stale:
            print(f"  {path}", file=sys.stderr)
        print("Regenerate: python3 tools/readme_assets.py --write", file=sys.stderr)
        return 1
    print("readme assets: claims board matches docs/status/STATUS.md")
    return 0


def write() -> int:
    face = Face(FONT)
    release, claims = read_claims(STATUS.read_text(encoding="utf-8"))
    for name, theme in THEMES.items():
        outputs = {
            f"gnosix-hero-{name}.svg": hero(face, theme, release),
            f"gnosix-planes-{name}.svg": planes(face, theme),
            f"gnosix-claims-{name}.svg": board(face, theme, release, claims),
        }
        for filename, svg in outputs.items():
            (ASSETS / filename).write_text(svg, encoding="utf-8")
            print(f"wrote .github/assets/{filename} ({len(svg) // 1024} KiB)")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--write", action="store_true", help="render every image")
    mode.add_argument("--check", action="store_true", help="verify the claims board is current")
    args = parser.parse_args()
    return write() if args.write else check()


if __name__ == "__main__":
    sys.exit(main())
