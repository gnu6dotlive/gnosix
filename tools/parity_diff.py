#!/usr/bin/env python3
"""Q9 v2 parity diff: compare a web capture and a native capture of the same
frozen Agnosix state.

The metric is deliberately small and named:
  mae          mean absolute RGB error over three channels, normalised to 0..1
  changed      fraction of pixels whose worst channel differs by more than
               `--changed-tolerance` (default 8/255)
  luma         mean absolute luma error, normalised to 0..1 (catches a global
               tone shift that stays under the per-pixel tolerance)

The thresholds are the state's contract, not a suggestion: the command exits
1 when any of them is exceeded, and writes a JSON report with the input
sha256s, the metrics and the thresholds so a finding can cite it.

PNG decoding/encoding is stdlib-only (8-bit RGB/RGBA/grey, non-interlaced),
so the gate runs in the minimal CI image without an imaging dependency.

usage: tools/parity_diff.py REFERENCE CANDIDATE
       [--report REPORT.json]
       [--mae 0.035] [--changed 0.20] [--luma 0.02]
       [--changed-tolerance 8]
       [--crop X,Y,W,H]
"""
import argparse
import hashlib
import json
import struct
import sys
import zlib
from pathlib import Path

SCHEMA = "gnosix.parity-report.v1"
DEFAULT_THRESHOLDS = {
    "mae": 0.035,
    "changed": 0.20,
    "luma": 0.02,
    "changed_tolerance": 8,
}
PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def _paeth(a: int, b: int, c: int) -> int:
    p = a + b - c
    pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
    if pa <= pb and pa <= pc:
        return a
    if pb <= pc:
        return b
    return c


def read_png(path: Path):
    """Decode an 8-bit non-interlaced PNG into (width, height, RGB bytes)."""
    data = path.read_bytes()
    if not data.startswith(PNG_SIGNATURE):
        raise ValueError(f"{path}: not a PNG file")
    pos = len(PNG_SIGNATURE)
    header = None
    idat = bytearray()
    while pos + 8 <= len(data):
        length, kind = struct.unpack(">I4s", data[pos : pos + 8])
        body = data[pos + 8 : pos + 8 + length]
        pos += 12 + length
        if kind == b"IHDR":
            header = struct.unpack(">IIBBBBB", body)
        elif kind == b"IDAT":
            idat.extend(body)
        elif kind == b"IEND":
            break
    if header is None:
        raise ValueError(f"{path}: missing IHDR")
    width, height, depth, colour, compression, filter_method, interlace = header
    if depth != 8 or compression != 0 or filter_method != 0 or interlace != 0:
        raise ValueError(f"{path}: unsupported PNG (depth/compression/filter/interlace)")
    if colour not in (0, 2, 4, 6):
        raise ValueError(f"{path}: unsupported PNG colour type {colour}")
    bpp = {0: 1, 2: 3, 4: 2, 6: 4}[colour]
    raw = zlib.decompress(bytes(idat))
    stride = width * bpp
    if len(raw) != height * (stride + 1):
        raise ValueError(f"{path}: truncated PNG data")
    rgb = bytearray(width * height * 3)
    previous = bytearray(stride)
    cursor = 0
    out = 0
    for _ in range(height):
        filter_type = raw[cursor]
        cursor += 1
        line = bytearray(raw[cursor : cursor + stride])
        cursor += stride
        if filter_type == 1:
            for i in range(bpp, stride):
                line[i] = (line[i] + line[i - bpp]) & 0xFF
        elif filter_type == 2:
            for i in range(stride):
                line[i] = (line[i] + previous[i]) & 0xFF
        elif filter_type == 3:
            for i in range(stride):
                left = line[i - bpp] if i >= bpp else 0
                line[i] = (line[i] + ((left + previous[i]) >> 1)) & 0xFF
        elif filter_type == 4:
            for i in range(stride):
                left = line[i - bpp] if i >= bpp else 0
                up = previous[i]
                up_left = previous[i - bpp] if i >= bpp else 0
                line[i] = (line[i] + _paeth(left, up, up_left)) & 0xFF
        elif filter_type != 0:
            raise ValueError(f"{path}: unknown PNG filter {filter_type}")
        if colour == 2:
            rgb[out : out + stride] = line
            out += stride
        elif colour == 6:
            for i in range(0, stride, 4):
                rgb[out : out + 3] = line[i : i + 3]
                out += 3
        elif colour in (0, 4):
            step = 1 if colour == 0 else 2
            for i in range(0, stride, step):
                grey = line[i]
                rgb[out] = grey
                rgb[out + 1] = grey
                rgb[out + 2] = grey
                out += 3
        previous = line
    return width, height, rgb


def write_png(path: Path, width: int, height: int, pixels: bytes) -> None:
    """Write an 8-bit RGB PNG (used by the tests and fixture builders)."""
    if len(pixels) != width * height * 3:
        raise ValueError("pixels length does not match width*height*3")
    rows = bytearray()
    stride = width * 3
    for y in range(height):
        rows.append(0)
        rows.extend(pixels[y * stride : (y + 1) * stride])

    def chunk(kind: bytes, body: bytes) -> bytes:
        return (
            struct.pack(">I", len(body))
            + kind
            + body
            + struct.pack(">I", zlib.crc32(kind + body) & 0xFFFFFFFF)
        )

    png = (
        PNG_SIGNATURE
        + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(bytes(rows), 6))
        + chunk(b"IEND", b"")
    )
    Path(path).write_bytes(png)


def crop_rgb(width: int, height: int, pixels: bytes, crop):
    """Crop an RGB buffer to (x, y, w, h); refuses out-of-bounds rectangles."""
    x, y, w, h = crop
    if x < 0 or y < 0 or w <= 0 or h <= 0 or x + w > width or y + h > height:
        raise ValueError(f"invalid_crop {x},{y},{w},{h} outside {width}x{height}")
    out = bytearray()
    for row in range(y, y + h):
        start = (row * width + x) * 3
        out.extend(pixels[start : start + w * 3])
    return w, h, bytes(out)


def parse_crop(spec: str):
    parts = spec.split(",")
    if len(parts) != 4:
        raise ValueError(f"invalid_crop {spec}: expected X,Y,W,H")
    try:
        x, y, w, h = (int(p) for p in parts)
    except ValueError as exc:
        raise ValueError(f"invalid_crop {spec}: expected integers") from exc
    return x, y, w, h


def measure(reference: Path, candidate: Path, tolerance: int = 8, crop=None) -> dict:
    """Return the parity measurements plus a structural error when the pair
    cannot be compared (different dimensions, unreadable PNG or bad crop)."""
    report = {
        "schema": SCHEMA,
        "reference": {
            "path": str(reference),
            "sha256": sha256(reference),
        },
        "candidate": {
            "path": str(candidate),
            "sha256": sha256(candidate),
        },
    }
    try:
        ref_w, ref_h, ref = read_png(reference)
        cand_w, cand_h, cand = read_png(candidate)
    except (OSError, ValueError, zlib.error) as exc:
        report["error"] = f"unreadable_png: {exc}"
        return report
    report["reference"]["dimensions"] = [ref_w, ref_h]
    report["candidate"]["dimensions"] = [cand_w, cand_h]
    if (ref_w, ref_h) != (cand_w, cand_h):
        report["error"] = "dimension_mismatch"
        return report
    if crop is not None:
        try:
            x, y, w, h = crop
            ref_w, ref_h, ref = crop_rgb(ref_w, ref_h, ref, crop)
            _, _, cand = crop_rgb(cand_w, cand_h, cand, crop)
            cand_w, cand_h = ref_w, ref_h
            report["crop"] = {"x": x, "y": y, "width": w, "height": h}
        except ValueError as exc:
            report["error"] = str(exc)
            return report
    total_pixels = ref_w * ref_h
    total = 0
    changed_pixels = 0
    luma_sum = 0
    max_error = 0
    for i in range(0, total_pixels * 3, 3):
        r1, g1, b1 = ref[i], ref[i + 1], ref[i + 2]
        r2, g2, b2 = cand[i], cand[i + 1], cand[i + 2]
        dr = abs(r1 - r2)
        dg = abs(g1 - g2)
        db = abs(b1 - b2)
        worst = max(dr, dg, db)
        if worst > max_error:
            max_error = worst
        if worst > tolerance:
            changed_pixels += 1
        total += dr + dg + db
        luma1 = (299 * r1 + 587 * g1 + 114 * b1) // 1000
        luma2 = (299 * r2 + 587 * g2 + 114 * b2) // 1000
        luma_sum += abs(luma1 - luma2)
    report["metrics"] = {
        "mae": round(total / (3.0 * 255.0 * total_pixels), 6) if total_pixels else 0.0,
        "changed": round(changed_pixels / total_pixels, 6) if total_pixels else 0.0,
        "luma": round(luma_sum / (255.0 * total_pixels), 6) if total_pixels else 0.0,
        "changed_pixels": changed_pixels,
        "pixels": total_pixels,
        "max_channel_error": max_error / 255.0,
    }
    return report


def evaluate(report: dict, thresholds: dict) -> dict:
    """Attach thresholds, verdict and the list of violated bounds."""
    report = dict(report)
    report["thresholds"] = dict(thresholds)
    reasons = []
    if "error" in report:
        reasons.append(report["error"])
    else:
        metrics = report["metrics"]
        for key in ("mae", "changed", "luma"):
            if metrics[key] > thresholds[key]:
                reasons.append(f"{key}: {metrics[key]} > {thresholds[key]}")
        # A zero-pixel image is a degenerate capture, never a pass.
        if metrics["pixels"] <= 0:
            reasons.append("empty_image")
    report["verdict"] = "pass" if not reasons else "fail"
    report["reasons"] = reasons
    return report


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("reference", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("--report", type=Path)
    parser.add_argument("--mae", type=float, default=DEFAULT_THRESHOLDS["mae"])
    parser.add_argument("--changed", type=float, default=DEFAULT_THRESHOLDS["changed"])
    parser.add_argument("--luma", type=float, default=DEFAULT_THRESHOLDS["luma"])
    parser.add_argument(
        "--changed-tolerance",
        type=int,
        default=DEFAULT_THRESHOLDS["changed_tolerance"],
    )
    parser.add_argument("--crop", help="compare only X,Y,W,H inside both PNGs")
    args = parser.parse_args(argv)
    crop = None
    crop_error = None
    if args.crop:
        try:
            crop = parse_crop(args.crop)
        except ValueError as exc:
            crop_error = str(exc)
    if crop_error is not None:
        report = {"schema": SCHEMA, "error": crop_error}
    else:
        report = measure(args.reference, args.candidate, args.changed_tolerance, crop)
    thresholds = {
        "mae": args.mae,
        "changed": args.changed,
        "luma": args.luma,
        "changed_tolerance": args.changed_tolerance,
    }
    result = evaluate(report, thresholds)
    if args.report:
        args.report.parent.mkdir(parents=True, exist_ok=True)
        args.report.write_text(
            json.dumps(result, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
        )
    if result["verdict"] == "pass":
        m = result["metrics"]
        print(
            "PARITY PASS "
            f"mae={m['mae']:.4f} changed={m['changed']:.4f} luma={m['luma']:.4f}"
        )
        return 0
    print("PARITY FAIL " + "; ".join(result["reasons"]), file=sys.stderr)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
