import importlib.util
import unittest
from pathlib import Path


module_path = Path(__file__).with_name("summarize-mangohud.py")
module_spec = importlib.util.spec_from_file_location("summarize_mangohud", module_path)
summarize_mangohud = importlib.util.module_from_spec(module_spec)
module_spec.loader.exec_module(summarize_mangohud)
percentile = summarize_mangohud.percentile
summarize_rows = summarize_mangohud.summarize_rows
summarize_frame_log = summarize_mangohud.summarize_frame_log


class SummarizeMangoHudTest(unittest.TestCase):
    def test_percentile_uses_nearest_rank(self):
        self.assertEqual(percentile([40.0, 10.0, 30.0, 20.0], 0.50), 20.0)
        self.assertEqual(percentile([40.0, 10.0, 30.0, 20.0], 0.95), 40.0)

    def test_summary_discards_only_leading_pre_frame_sentinel(self):
        rows = [
            ["os", "cpu"],
            ["Bazzite", "Example CPU"],
            ["fps", "frametime", "elapsed"],
            ["0.0001", "10000000", "100000000"],
            ["20", "50", "200000000"],
            ["10", "100", "300000000"],
            ["5", "200", "400000000"],
        ]

        report = summarize_rows(rows)

        self.assertEqual(report["sample_count"], 3)
        self.assertEqual(report["captured_seconds"], 0.2)
        self.assertEqual(report["fps"]["average"], 8.571)
        self.assertEqual(report["fps"]["p50"], 10.0)
        self.assertEqual(report["frametime_ms"]["p95"], 200.0)
        self.assertEqual(report["slow_sample_count"]["over_50_ms"], 2)

    def test_summary_requires_a_presented_frame(self):
        rows = [
            ["fps", "frametime", "elapsed"],
            ["0.0001", "10000000", "100000000"],
        ]

        with self.assertRaisesRegex(ValueError, "no presented frame"):
            summarize_rows(rows)

    def test_frame_log_summary_uses_completed_frames_in_measurement_window(self):
        report = summarize_frame_log(
            [
                "skia: 8.0ms (cmd: 2.0ms, render: 6.0ms)",
                "unrelated output",
                "vello: 20ms (cmd: 5.0ms, render: 10ms, present: 3ms, wait: 2ms)",
                "softbuffer: 20ms (buffer_mut: 1us, render: 19ms)",
                "skia: 500us (cmd: 200us, render: 300us)",
            ],
            50_000_000,
        )

        self.assertEqual(report["sample_count"], 3)
        self.assertEqual(report["fps"]["average"], 60.0)
        self.assertEqual(report["frametime_ms"]["p95"], 20.0)
        self.assertEqual(report["slow_sample_count"]["over_16_7_ms"], 1)

    def test_frame_log_summary_requires_a_completed_frame(self):
        with self.assertRaisesRegex(ValueError, "no completed frame"):
            summarize_frame_log(["unrelated output"], 1_000_000_000)


if __name__ == "__main__":
    unittest.main()
