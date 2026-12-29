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

usage: tools/parity_diff.py REFERENCE CANDIDATE
       [--report REPORT.json]
       [--mae 0.035] [--changed 0.20] [--luma 0.02]
       [--changed-tolerance 8]
"""
import argparse
import hashlib
import json
import sys
from pathlib import Path

from PIL import Image, ImageChops, ImageStat

SCHEMA = "gnosix.parity-report.v1"
DEFAULT_THRESHOLDS = {
    "mae": 0.035,
    "changed": 0.20,
    "luma": 0.02,
    "changed_tolerance": 8,
}


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def measure(reference: Path, candidate: Path, tolerance: int = 8) -> dict:
    """Return the parity measurements plus a structural error when the pair
    cannot be compared (different dimensions)."""
    with Image.open(reference) as ref_img, Image.open(candidate) as cand_img:
        ref = ref_img.convert("RGB")
        cand = cand_img.convert("RGB")
    report = {
        "schema": SCHEMA,
        "reference": {
            "path": str(reference),
            "sha256": sha256(reference),
            "dimensions": list(ref.size),
        },
        "candidate": {
            "path": str(candidate),
            "sha256": sha256(candidate),
            "dimensions": list(cand.size),
        },
    }
    if ref.size != cand.size:
        report["error"] = "dimension_mismatch"
        return report
    width, height = ref.size
    total = width * height
    diff = ImageChops.difference(ref, cand)
    stat = ImageStat.Stat(diff)
    mae = sum(stat.mean) / (3.0 * 255.0)
    r, g, b = diff.split()
    worst = ImageChops.lighter(ImageChops.lighter(r, g), b)
    histogram = worst.histogram()
    changed_pixels = sum(histogram[tolerance + 1 :])
    changed = changed_pixels / total if total else 0.0
    luma_diff = ImageChops.difference(ref.convert("L"), cand.convert("L"))
    luma = ImageStat.Stat(luma_diff).mean[0] / 255.0
    report["metrics"] = {
        "mae": round(mae, 6),
        "changed": round(changed, 6),
        "luma": round(luma, 6),
        "changed_pixels": changed_pixels,
        "pixels": total,
        "max_channel_error": max(hi for _, hi in diff.getextrema()) / 255.0,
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
    args = parser.parse_args(argv)
    try:
        report = measure(args.reference, args.candidate, args.changed_tolerance)
    except OSError as exc:
        print(f"PARITY ERROR {exc}", file=sys.stderr)
        return 2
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
