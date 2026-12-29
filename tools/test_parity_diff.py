import json
import sys
import tempfile
import unittest
from pathlib import Path

if __package__ in (None, ""):
    sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from tools.parity_diff import evaluate, main, measure, parse_crop, write_png


def solid(path: Path, colour, size=(64, 48)) -> Path:
    width, height = size
    write_png(path, width, height, bytes(colour) * (width * height))
    return path


def paint_rect(path: Path, base, rect, colour, size=(64, 48)) -> Path:
    width, height = size
    pixels = bytearray(bytes(base) * (width * height))
    x0, y0, x1, y1 = rect
    for y in range(y0, y1):
        for x in range(x0, x1):
            off = (y * width + x) * 3
            pixels[off : off + 3] = bytes(colour)
    write_png(path, width, height, bytes(pixels))
    return path


THRESHOLDS = {"mae": 0.035, "changed": 0.20, "luma": 0.02}


class ParityDiffTests(unittest.TestCase):
    def test_identical_captures_pass_with_zero_error(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            ref = solid(root / "ref.png", (17, 20, 24))
            cand = solid(root / "cand.png", (17, 20, 24))
            report = evaluate(measure(ref, cand), THRESHOLDS)
            self.assertEqual(report["verdict"], "pass")
            self.assertEqual(report["metrics"]["mae"], 0.0)
            self.assertEqual(report["metrics"]["changed"], 0.0)
            self.assertEqual(report["metrics"]["changed_pixels"], 0)

    def test_a_small_tone_drift_stays_inside_the_contract(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            ref = solid(root / "ref.png", (100, 100, 100))
            cand = solid(root / "cand.png", (102, 102, 102))
            report = evaluate(measure(ref, cand), THRESHOLDS)
            self.assertEqual(report["verdict"], "pass")
            self.assertLess(report["metrics"]["mae"], 0.01)

    def test_a_local_change_over_the_changed_ratio_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            ref = solid(root / "ref.png", (17, 20, 24))
            cand = paint_rect(
                root / "cand.png", (17, 20, 24), (0, 0, 32, 48), (255, 106, 0)
            )
            report = evaluate(measure(ref, cand), THRESHOLDS)
            self.assertEqual(report["verdict"], "fail")
            self.assertEqual(report["metrics"]["changed"], 0.5)
            self.assertTrue(any(r.startswith("changed:") for r in report["reasons"]))

    def test_a_global_luma_shift_fails_even_with_few_changed_pixels(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            ref = solid(root / "ref.png", (100, 100, 100))
            cand = solid(root / "cand.png", (107, 107, 107))
            report = evaluate(measure(ref, cand), THRESHOLDS)
            self.assertEqual(
                report["metrics"]["changed"], 0.0, "below the per-pixel tolerance"
            )
            self.assertEqual(report["verdict"], "fail")
            self.assertTrue(any(r.startswith("luma:") for r in report["reasons"]))

    def test_dimension_mismatch_is_refused_not_resized(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            ref = solid(root / "ref.png", (0, 0, 0), size=(64, 48))
            cand = solid(root / "cand.png", (0, 0, 0), size=(32, 48))
            report = evaluate(measure(ref, cand), THRESHOLDS)
            self.assertEqual(report["verdict"], "fail")
            self.assertIn("dimension_mismatch", report["reasons"])

    def test_cli_writes_a_named_report_and_exit_code(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            ref = solid(root / "ref.png", (17, 20, 24))
            cand = solid(root / "cand.png", (17, 20, 24))
            out = root / "report.json"
            self.assertEqual(main([str(ref), str(cand), "--report", str(out)]), 0)
            report = json.loads(out.read_text())
            self.assertEqual(report["schema"], "gnosix.parity-report.v1")
            self.assertEqual(report["verdict"], "pass")
            self.assertEqual(len(report["reference"]["sha256"]), 64)
            other = solid(root / "other.png", (255, 255, 255))
            self.assertEqual(main([str(ref), str(other)]), 1)

    def test_a_crop_ignores_differences_outside_it_and_refuses_bad_bounds(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            ref = solid(root / "ref.png", (17, 20, 24))
            cand = paint_rect(
                root / "cand.png", (17, 20, 24), (0, 0, 8, 48), (255, 106, 0)
            )
            report = evaluate(measure(ref, cand, crop=(8, 0, 56, 48)), THRESHOLDS)
            self.assertEqual(report["verdict"], "pass")
            self.assertEqual(
                report["crop"], {"x": 8, "y": 0, "width": 56, "height": 48}
            )
            bad = evaluate(measure(ref, cand, crop=(60, 0, 8, 48)), THRESHOLDS)
            self.assertEqual(bad["verdict"], "fail")
            self.assertIn("invalid_crop", bad["reasons"][0])
            out = root / "report.json"
            self.assertEqual(
                main(
                    [str(ref), str(cand), "--crop", "8,0,56,48", "--report", str(out)]
                ),
                0,
            )
            self.assertIn("crop", json.loads(out.read_text()))
            self.assertEqual(parse_crop("1,2,3,4"), (1, 2, 3, 4))
            with self.assertRaises(ValueError):
                parse_crop("1,2,3")


if __name__ == "__main__":
    unittest.main()
