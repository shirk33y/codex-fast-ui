#!/usr/bin/env python3
# DESCRIPTION: Deterministic screenshot diff metrics and optional visual artifacts.
# USAGE: scripts/visual-diff.py BASELINE.png CANDIDATE.png [--out PREFIX]
#        scripts/visual-diff.py --git-index BASELINE_PATH CANDIDATE.png [--out PREFIX]
#        scripts/visual-diff.py --normalize-subpixel SNAPSHOT.png
"""Measure screenshot changes before expensive visual inspection."""

from __future__ import annotations

import argparse
from io import BytesIO
import json
from pathlib import Path
import subprocess

from PIL import Image, ImageChops, ImageFilter


EDGE_THRESHOLD = 24
COLOR_ONLY_EDGE_RATIO = 0.03


def normalize_subpixel(image: Image.Image) -> Image.Image:
    """Drop near-neutral RGB fringes left by Chromium text rasterization."""
    normalized = image.copy()
    pixels = normalized.load()
    for y in range(normalized.height):
        for x in range(normalized.width):
            red, green, blue, alpha = pixels[x, y]
            darkest = min(red, green, blue)
            brightest = max(red, green, blue)
            spread = brightest - darkest
            if 5 <= spread <= 18 and brightest >= 160:
                # Bright LCD text fringes are slightly chromatic. Do not alter
                # dark pixels: subtle, pastel sidebar artwork lives there.
                level = ((red + green + blue) // 3) // 4 * 4
                pixels[x, y] = (level, level, level, alpha)
            elif red == 24 and green <= 35 and blue <= 80:
                # Chromium occasionally flickers a 1px antialias palette on
                # compact block edges. It is not visible layout or content.
                pixels[x, y] = (24, 24, 24, alpha)
            elif spread <= 2:
                level = darkest // 4 * 4
                pixels[x, y] = (level, level, level, alpha)
    return normalized


def changed_mask(image: Image.Image) -> Image.Image:
    return image.convert("L").point(lambda value: 255 if value else 0)


def edge_mask(image: Image.Image) -> Image.Image:
    edges = image.convert("L").filter(ImageFilter.FIND_EDGES).point(
        lambda value: 255 if value >= EDGE_THRESHOLD else 0
    )
    # FIND_EDGES includes source pixels on its outer border. Ignore that
    # implementation detail so a global tint is not misclassified as layout.
    edges.paste(0, (0, 0, edges.width, 1))
    edges.paste(0, (0, edges.height - 1, edges.width, edges.height))
    edges.paste(0, (0, 0, 1, edges.height))
    edges.paste(0, (edges.width - 1, 0, edges.width, edges.height))
    return edges


def count_nonzero(image: Image.Image) -> int:
    return sum(value != 0 for value in image.get_flattened_data())


def summarize(baseline: Image.Image, candidate: Image.Image) -> tuple[dict[str, object], Image.Image, Image.Image]:
    diff = ImageChops.difference(baseline, candidate)
    mask = changed_mask(diff)
    changed = count_nonzero(mask)
    pixels = baseline.width * baseline.height
    baseline_edges = edge_mask(baseline)
    candidate_edges = edge_mask(candidate)
    edge_delta = ImageChops.difference(baseline_edges, candidate_edges)
    edge_mismatch = count_nonzero(changed_mask(edge_delta))
    edge_union = count_nonzero(ImageChops.lighter(baseline_edges, candidate_edges))
    mean_delta = [round(value, 3) for value in sum_channel_values(diff, pixels)]
    edge_ratio = edge_mismatch / max(edge_union, 1)

    if not changed:
        verdict = "identical"
        feedback = "No screenshot difference. No image review needed."
    elif edge_ratio <= COLOR_ONLY_EDGE_RATIO:
        verdict = "likely-color-only"
        feedback = (
            "Geometry stable; likely tint/theme change. Review metrics and mask first; "
            "open images only if color change was not intended."
        )
    else:
        verdict = "layout-or-content-risk"
        feedback = "Geometry changed. Inspect candidate and generated diff before accepting baseline."

    return (
        {
            "size": [baseline.width, baseline.height],
            "changed_pixels": changed,
            "changed_ratio": round(changed / pixels, 8),
            "bbox": mask.getbbox(),
            "mean_abs_channel_delta_rgba": mean_delta,
            "edge_mismatch_pixels": edge_mismatch,
            "edge_mismatch_ratio": round(edge_ratio, 8),
            "verdict": verdict,
            "feedback": feedback,
        },
        diff,
        mask,
    )


def sum_channel_values(image: Image.Image, pixels: int) -> list[float]:
    totals = [0, 0, 0, 0]
    for pixel in image.get_flattened_data():
        for index, value in enumerate(pixel):
            totals[index] += value
    return [total / pixels for total in totals]


def write_artifacts(diff: Image.Image, mask: Image.Image, prefix: Path) -> None:
    prefix.parent.mkdir(parents=True, exist_ok=True)
    Image.eval(diff, lambda value: min(255, value * 3)).save(f"{prefix}-diff.png")
    mask.save(f"{prefix}-mask.png")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path, nargs="?")
    parser.add_argument("candidate", type=Path, nargs="?")
    parser.add_argument("--out", type=Path, help="write PREFIX-diff.png and PREFIX-mask.png")
    parser.add_argument(
        "--git-index",
        type=Path,
        help="read the baseline from the Git index; pass only CANDIDATE as a positional argument",
    )
    parser.add_argument("--normalize-subpixel", type=Path, metavar="SNAPSHOT", nargs="+")
    args = parser.parse_args()

    if args.normalize_subpixel:
        if args.baseline or args.candidate or args.out:
            parser.error("--normalize-subpixel cannot be combined with diff arguments")
        for path in args.normalize_subpixel:
            normalize_subpixel(Image.open(path).convert("RGBA")).save(path)
        return
    if args.git_index:
        if not args.baseline or args.candidate:
            parser.error("--git-index requires exactly one positional CANDIDATE")
        baseline_bytes = subprocess.run(
            ["git", "show", f":{args.git_index}"],
            check=True,
            capture_output=True,
        ).stdout
        baseline = Image.open(BytesIO(baseline_bytes)).convert("RGBA")
        candidate = Image.open(args.baseline).convert("RGBA")
    elif not args.baseline or not args.candidate:
        parser.error("baseline and candidate are required")
    else:
        baseline = Image.open(args.baseline).convert("RGBA")
        candidate = Image.open(args.candidate).convert("RGBA")
    if baseline.size != candidate.size:
        raise SystemExit(f"size mismatch: {baseline.size} != {candidate.size}")

    report, diff, mask = summarize(baseline, candidate)
    if args.out:
        write_artifacts(diff, mask, args.out)
        report["artifacts"] = [f"{args.out}-diff.png", f"{args.out}-mask.png"]
    print(json.dumps(report, sort_keys=True))


if __name__ == "__main__":
    main()
