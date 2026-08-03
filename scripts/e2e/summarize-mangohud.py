#!/usr/bin/env python3
# DESCRIPTION: Summarize native renderer frame timings or legacy MangoHud samples.
# USAGE: scripts/e2e/summarize-mangohud.py INPUT --output SUMMARY.json [--frame-log-duration-ns NS] [--min-average-fps FPS]

import argparse
import csv
import json
import math
import re
from pathlib import Path


def percentile(values: list[float], fraction: float) -> float:
    ordered = sorted(values)
    index = max(0, math.ceil(len(ordered) * fraction) - 1)
    return ordered[index]


def summarize_rows(rows: list[list[str]]) -> dict:
    header_index = next(
        (
            index
            for index, row in enumerate(rows)
            if "fps" in row and "frametime" in row and "elapsed" in row
        ),
        None,
    )
    if header_index is None:
        raise ValueError("MangoHud metric header not found")

    header = rows[header_index]
    fps_index = header.index("fps")
    frametime_index = header.index("frametime")
    elapsed_index = header.index("elapsed")
    samples = []
    for row in rows[header_index + 1 :]:
        if len(row) <= max(fps_index, frametime_index, elapsed_index):
            continue
        try:
            fps = float(row[fps_index])
            frametime = float(row[frametime_index])
            elapsed = float(row[elapsed_index])
        except ValueError:
            continue
        if (
            math.isfinite(fps)
            and fps >= 0
            and math.isfinite(frametime)
            and frametime > 0
            and math.isfinite(elapsed)
            and elapsed >= 0
        ):
            samples.append((fps, frametime, elapsed))

    first_real_frame = next(
        (index for index, (_, frametime, _) in enumerate(samples) if frametime <= 5_000),
        None,
    )
    if first_real_frame is None:
        raise ValueError("MangoHud captured no presented frame")
    samples = samples[first_real_frame:]

    fps_values = [sample[0] for sample in samples]
    frametimes = [sample[1] for sample in samples]
    average_frametime = sum(frametimes) / len(frametimes)
    elapsed_seconds = max(0.0, (samples[-1][2] - samples[0][2]) / 1_000_000_000)
    return {
        "sample_count": len(samples),
        "captured_seconds": round(elapsed_seconds, 3),
        "fps": {
            "average": round(1_000 / average_frametime, 3),
            "min": round(min(fps_values), 3),
            "p05": round(percentile(fps_values, 0.05), 3),
            "p50": round(percentile(fps_values, 0.50), 3),
            "p95": round(percentile(fps_values, 0.95), 3),
            "max": round(max(fps_values), 3),
        },
        "frametime_ms": {
            "average": round(average_frametime, 3),
            "p50": round(percentile(frametimes, 0.50), 3),
            "p95": round(percentile(frametimes, 0.95), 3),
            "max": round(max(frametimes), 3),
        },
        "slow_sample_count": {
            "over_16_7_ms": sum(value > 16.7 for value in frametimes),
            "over_33_3_ms": sum(value > 33.3 for value in frametimes),
            "over_50_ms": sum(value > 50 for value in frametimes),
        },
    }


FRAME_TIME_RE = re.compile(
    r"^(?:skia|vello|vello_cpu):\s+([0-9]+(?:\.[0-9]+)?)(ns|us|ms|s)\s+\("
)


def summarize_frame_log(lines: list[str], duration_ns: int) -> dict:
    if duration_ns <= 0:
        raise ValueError("frame-log duration must be positive")
    unit_to_ms = {"ns": 0.000001, "us": 0.001, "ms": 1.0, "s": 1_000.0}
    frametimes = []
    for line in lines:
        match = FRAME_TIME_RE.match(line)
        if match:
            frametimes.append(float(match.group(1)) * unit_to_ms[match.group(2)])
    if not frametimes:
        raise ValueError("native renderer captured no completed frame")

    captured_seconds = duration_ns / 1_000_000_000
    average_frametime = sum(frametimes) / len(frametimes)
    frame_rates = [1_000 / value for value in frametimes if value > 0]
    return {
        "sample_count": len(frametimes),
        "captured_seconds": round(captured_seconds, 3),
        "fps": {
            "average": round(len(frametimes) / captured_seconds, 3),
            "render_capacity_average": round(1_000 / average_frametime, 3),
            "render_capacity_p05": round(percentile(frame_rates, 0.05), 3),
        },
        "frametime_ms": {
            "average": round(average_frametime, 3),
            "p50": round(percentile(frametimes, 0.50), 3),
            "p95": round(percentile(frametimes, 0.95), 3),
            "max": round(max(frametimes), 3),
        },
        "slow_sample_count": {
            "over_16_7_ms": sum(value > 16.7 for value in frametimes),
            "over_33_3_ms": sum(value > 33.3 for value in frametimes),
            "over_50_ms": sum(value > 50 for value in frametimes),
        },
    }


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    parser.add_argument("input", type=Path)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--frame-log-duration-ns", type=int)
    parser.add_argument("--app-log", type=Path)
    parser.add_argument("--min-average-fps", type=float)
    parser.add_argument("--max-vello-nan-warnings", type=int)
    args = parser.parse_args()
    if args.max_vello_nan_warnings is not None and args.app_log is None:
        parser.error("--max-vello-nan-warnings requires --app-log")
    return args


def main() -> int:
    args = parse_args()
    if args.frame_log_duration_ns is not None:
        report = summarize_frame_log(
            args.input.read_text(encoding="utf-8", errors="replace").splitlines(),
            args.frame_log_duration_ns,
        )
    else:
        with args.input.open(newline="", encoding="utf-8") as handle:
            report = summarize_rows(list(csv.reader(handle)))
    report["source"] = args.input.name
    if args.app_log:
        app_log = args.app_log.read_text(encoding="utf-8", errors="replace")
        report["vello_nan_warning_count"] = app_log.count("A path contains NaN")

    args.output.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    print(json.dumps(report, sort_keys=True))
    if args.min_average_fps is not None and report["fps"]["average"] < args.min_average_fps:
        print(
            f"average FPS {report['fps']['average']} is below {args.min_average_fps}",
            flush=True,
        )
        return 1
    if (
        args.max_vello_nan_warnings is not None
        and report.get("vello_nan_warning_count", 0) > args.max_vello_nan_warnings
    ):
        print(
            f"Vello NaN warnings {report.get('vello_nan_warning_count', 0)} "
            f"exceed {args.max_vello_nan_warnings}",
            flush=True,
        )
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
