"""Regression checks for the bounded reference evaluator's input contract."""
import copy
import json
import unittest

from rendering_reference import ROOT, render_case


class ResamplingContractTest(unittest.TestCase):
    def setUp(self):
        cases = json.loads((ROOT / "testdata/rendering-vectors.json").read_text())
        self.case = next(case for case in cases if case["name"] == "alpha-weighted-resampling")
        self.mosaic = next(case for case in cases if case["name"] == "mosaic-mean")

    def test_invalid_alpha_is_excluded_before_weighting_and_selection(self):
        for alpha in (0, -1, 2, float("inf"), float("-inf"), float("nan")):
            with self.subTest(alpha=alpha):
                self.case["input"]["samples"][0]["alpha"] = alpha
                self.assertEqual(render_case(self.case), {"value": 100, "alpha": 1, "rgba": [100, 100, 100, 255]})
                self.mosaic["input"]["sources"][0]["alpha"] = alpha
                for method in ("mean", "first"):
                    self.mosaic["style"]["raster:mosaic"]["pixel_selection"] = method
                    self.assertEqual(render_case(self.mosaic), {"values": [4], "alpha": 1, "rgba": [4, 4, 4, 255]})

    def test_missing_alpha_is_opaque_and_no_valid_contributors_is_transparent(self):
        for case, items, key in [(self.case, "samples", "value"), (self.mosaic, "sources", "values")]:
            with self.subTest(kind=case["kind"]):
                self.assertEqual(render_case(case), case["expected"])
                first, second = case["input"][items]
                del second["alpha"]
                self.assertEqual(render_case(case), case["expected"])
                first["alpha"], second["alpha"] = 2, 0
                self.assertEqual(render_case(case), {key: None, "alpha": 0, "rgba": [0, 0, 0, 0]})

    def test_exact_mapping_compares_binary64_values(self):
        key = 2**53
        entry = {"value": key + 1, "color": "#ff0000"}
        mapping = {"mode": "exact", "entries": [entry], "fallback_color": "#0000ff"}
        renderer = {"type": "categorized", "bidx": [1], "color_mapping": mapping}
        case = {"kind": "pixel", "style": {"version": "3.0", "renderer": renderer}, "input": {"values": [key]}}
        self.assertEqual(render_case(case)["rgba"], [255, 0, 0, 255])
        entry["value"] = key
        case["input"]["values"] = [key + 1]
        self.assertEqual(render_case(case)["rgba"], [255, 0, 0, 255])
        case["input"]["values"] = [key + 2]
        self.assertEqual(render_case(case)["rgba"], [0, 0, 255, 255])
        case["input"]["alpha"] = 2
        self.assertEqual(render_case(case)["rgba"], [0, 0, 0, 0])

    def test_rejects_unknown_extension_version(self):
        self.case["style"]["extensions"] = ["https://example.test/unknown/v1.0.0/schema.json"]
        with self.assertRaisesRegex(ValueError, "Unsupported extension version"):
            render_case(self.case)

    def test_rejects_old_protocol(self):
        self.case["style"]["version"] = "2.0"
        with self.assertRaisesRegex(ValueError, "requires Raster Style 3.0"):
            render_case(self.case)

    def test_rejects_implicit_nearest(self):
        self.case["style"].pop("resampling", None)
        with self.assertRaisesRegex(ValueError, "only bilinear"):
            render_case(self.case)

    def test_rejects_unsupported_algorithms(self):
        for method in ("nearest", "mode", "average", "cubic", "cubic_spline", "lanczos"):
            for stage in ("read", "reproject"):
                with self.subTest(method=method, stage=stage):
                    self.case["input"]["stage"] = stage
                    self.case["style"]["resampling"] = {"read": "bilinear", "reproject": "bilinear", stage: method}
                    with self.assertRaisesRegex(ValueError, "only bilinear"):
                        render_case(self.case)

    def test_uses_requested_stage(self):
        for stage in ("read", "reproject"):
            with self.subTest(stage=stage):
                case = copy.deepcopy(self.case)
                case["input"]["stage"] = stage
                case["style"]["resampling"] = {"read": "nearest", "reproject": "nearest", stage: "bilinear"}
                self.assertEqual(render_case(case), case["expected"])

    def test_rejects_unknown_stage(self):
        self.case["input"]["stage"] = "overview"
        with self.assertRaisesRegex(ValueError, "stage"):
            render_case(self.case)


if __name__ == "__main__":
    unittest.main()
