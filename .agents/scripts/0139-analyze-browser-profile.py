#!/usr/bin/env python3
#DESCRIPTION: Summarize Firefox/Waterfox profiler JSON exports for codex-fast-ui debugging.
#USAGE: .agents/scripts/0139-analyze-browser-profile.py ~/Downloads/profile.json.gz --filter localhost:10000

from __future__ import annotations

import argparse
import collections
import gzip
import json
import os
import sys
from typing import Any


DEFAULT_FILTERS = (
    "localhost:10000",
    "127.0.0.1:10000",
    "codex-fast-ui",
    "/api/",
    "/wasm/",
    "read_thread",
    "thread",
    "markdown",
    "dioxus",
)


def load_profile(path: str) -> dict[str, Any]:
    opener = gzip.open if path.endswith(".gz") else open
    mode = "rt"
    with opener(path, mode, encoding="utf-8") as handle:
        data = json.load(handle)
    if not isinstance(data, dict):
        raise ValueError("profile root is not an object")
    return data


def marker_rows(thread: dict[str, Any]) -> list[dict[str, Any]]:
    markers = thread.get("markers", {})
    if not isinstance(markers, dict):
        return []
    return [row for row in markers.get("data", []) if isinstance(row, dict)]


def table_rows(thread: dict[str, Any], name: str) -> list[Any]:
    table = thread.get(name, {})
    if not isinstance(table, dict):
        return []
    rows = table.get("data", [])
    return rows if isinstance(rows, list) else []


def table_schema(thread: dict[str, Any], name: str) -> dict[str, int]:
    table = thread.get(name, {})
    if not isinstance(table, dict):
        return {}
    schema = table.get("schema")
    if isinstance(schema, dict):
        return {key: value for key, value in schema.items() if isinstance(value, int)}
    fields = table.get("fields")
    if isinstance(fields, list):
        return {str(field): index for index, field in enumerate(fields)}
    return {}


def row_get(row: Any, schema: dict[str, int], key: str) -> Any:
    if isinstance(row, dict):
        return row.get(key)
    index = schema.get(key)
    if isinstance(row, list) and index is not None and index < len(row):
        return row[index]
    return None


def compact_marker(marker: dict[str, Any]) -> dict[str, Any]:
    keys = (
        "type",
        "name",
        "category",
        "eventType",
        "target",
        "latency",
        "duration",
        "URI",
        "url",
        "requestMethod",
        "responseStatus",
        "contentType",
        "count",
        "startTime",
        "endTime",
        "requestStart",
        "responseStart",
        "responseEnd",
        "entryType",
        "startMark",
        "endMark",
    )
    return {key: marker[key] for key in keys if key in marker}


def marker_text(marker: dict[str, Any]) -> str:
    return " ".join(str(value) for value in marker.values())


def print_header(title: str) -> None:
    print(f"\n== {title} ==")


def summarize_threads(threads: list[dict[str, Any]], limit: int) -> None:
    print_header("Threads")
    print(f"total={len(threads)}")
    rows = []
    for index, thread in enumerate(threads):
        sample_count = len(table_rows(thread, "samples"))
        marker_count = len(marker_rows(thread))
        frame_count = len(table_rows(thread, "frameTable"))
        func_count = len(table_rows(thread, "funcTable"))
        stack_count = len(table_rows(thread, "stackTable"))
        if sample_count or marker_count:
            rows.append((sample_count, marker_count, index, thread, frame_count, func_count, stack_count))
    rows.sort(key=lambda row: (row[0], row[1]), reverse=True)
    for sample_count, marker_count, index, thread, frame_count, func_count, stack_count in rows[:limit]:
        print(
            f"{index:>4} {thread.get('name')} process={thread.get('processType')} "
            f"pid={thread.get('pid')} tid={thread.get('tid')} "
            f"samples={sample_count} markers={marker_count} "
            f"frames={frame_count} funcs={func_count} stacks={stack_count}"
        )
    with_samples = [row for row in rows if row[0]]
    print(f"threads_with_samples={len(with_samples)}")


def summarize_marker_types(threads: list[dict[str, Any]], limit: int) -> None:
    print_header("Marker Types")
    for index, thread in enumerate(threads):
        rows = marker_rows(thread)
        if not rows:
            continue
        counts = collections.Counter(row.get("type", "?") for row in rows)
        top = ", ".join(f"{name}:{count}" for name, count in counts.most_common(8))
        if top:
            print(f"{index:>4} {thread.get('name')} process={thread.get('processType')} {top}")
            limit -= 1
        if limit <= 0:
            break


def summarize_matching_markers(threads: list[dict[str, Any]], filters: tuple[str, ...], limit: int) -> None:
    lowered = tuple(item.lower() for item in filters if item)
    if not lowered:
        return
    matches: list[tuple[int, dict[str, Any], dict[str, Any]]] = []
    counts: collections.Counter[tuple[int, str, str, str]] = collections.Counter()
    for index, thread in enumerate(threads):
        for marker in marker_rows(thread):
            text = marker_text(marker).lower()
            if any(token in text for token in lowered):
                matches.append((index, thread, marker))
                counts[
                    (
                        index,
                        str(thread.get("name")),
                        str(thread.get("processType")),
                        str(marker.get("type")),
                    )
                ] += 1

    print_header("Filter Matches")
    print(f"filters={', '.join(filters)} matches={len(matches)}")
    for (index, name, process, marker_type), count in counts.most_common(limit):
        print(f"{count:>6} thread={index} {name} process={process} type={marker_type}")
    print("\n-- samples --")
    for index, thread, marker in matches[:limit]:
        print(f"thread={index} {thread.get('name')} process={thread.get('processType')} {compact_marker(marker)}")


def summarize_latencies(threads: list[dict[str, Any]], limit: int) -> None:
    latencies: list[tuple[float, int, dict[str, Any], dict[str, Any]]] = []
    durations: list[tuple[float, int, dict[str, Any], dict[str, Any]]] = []
    for index, thread in enumerate(threads):
        for marker in marker_rows(thread):
            latency = marker.get("latency")
            if isinstance(latency, (int, float)):
                latencies.append((float(latency), index, thread, marker))
            duration = marker.get("duration")
            if isinstance(duration, (int, float)):
                durations.append((float(duration), index, thread, marker))

    print_header("Top Latency Markers")
    for latency, index, thread, marker in sorted(latencies, key=lambda row: row[0], reverse=True)[:limit]:
        print(f"{latency:>9.2f}ms thread={index} {thread.get('name')} process={thread.get('processType')} {compact_marker(marker)}")

    print_header("Top Duration Markers")
    for duration, index, thread, marker in sorted(durations, key=lambda row: row[0], reverse=True)[:limit]:
        print(f"{duration:>9.2f}ms thread={index} {thread.get('name')} process={thread.get('processType')} {compact_marker(marker)}")


def summarize_user_timing(threads: list[dict[str, Any]], limit: int) -> None:
    timings: collections.Counter[tuple[int, str, str, str, str]] = collections.Counter()
    for index, thread in enumerate(threads):
        for marker in marker_rows(thread):
            if marker.get("type") == "UserTiming":
                timings[
                    (
                        index,
                        str(thread.get("name")),
                        str(thread.get("processType")),
                        str(marker.get("name")),
                        str(marker.get("entryType")),
                    )
                ] += 1
    print_header("UserTiming")
    if not timings:
        print("none")
        return
    for (index, name, process, timing_name, entry_type), count in timings.most_common(limit):
        print(f"{count:>6} thread={index} {name} process={process} entry={entry_type} name={timing_name}")


def summarize_network(threads: list[dict[str, Any]], limit: int) -> None:
    requests: list[tuple[float, int, dict[str, Any], dict[str, Any]]] = []
    for index, thread in enumerate(threads):
        for marker in marker_rows(thread):
            if marker.get("type") != "Network" or marker.get("status") != "STATUS_STOP":
                continue
            start = marker.get("startTime")
            end = marker.get("endTime")
            if isinstance(start, (int, float)) and isinstance(end, (int, float)):
                requests.append((float(end) - float(start), index, thread, marker))
    print_header("Network STATUS_STOP")
    if not requests:
        print("none")
        return
    for elapsed, index, thread, marker in sorted(requests, key=lambda row: row[0], reverse=True)[:limit]:
        print(f"{elapsed:>9.2f}ms thread={index} {thread.get('name')} process={thread.get('processType')} {compact_marker(marker)}")


def stack_hotspots(threads: list[dict[str, Any]], keywords: tuple[str, ...], limit: int) -> None:
    lowered = tuple(keyword.lower() for keyword in keywords if keyword)
    print_header("Stack Hotspots")
    any_samples = False
    for index, thread in enumerate(threads):
        samples = table_rows(thread, "samples")
        stacks = table_rows(thread, "stackTable")
        frames = table_rows(thread, "frameTable")
        funcs = table_rows(thread, "funcTable")
        strings = thread.get("stringTable", [])
        if not samples:
            continue
        any_samples = True
        if not stacks or not frames or not funcs or not isinstance(strings, list):
            print(f"thread={index} has samples but missing stack tables")
            continue

        sample_schema = table_schema(thread, "samples")
        stack_schema = table_schema(thread, "stackTable")
        frame_schema = table_schema(thread, "frameTable")
        func_schema = table_schema(thread, "funcTable")
        counts: collections.Counter[str] = collections.Counter()
        for sample in samples:
            current = row_get(sample, sample_schema, "stack")
            seen: set[str] = set()
            depth = 0
            while isinstance(current, int) and 0 <= current < len(stacks) and depth < 512:
                stack_row = stacks[current]
                frame_index = row_get(stack_row, stack_schema, "frame")
                if isinstance(frame_index, int) and 0 <= frame_index < len(frames):
                    func_index = row_get(frames[frame_index], frame_schema, "func")
                    if isinstance(func_index, int) and 0 <= func_index < len(funcs):
                        name_index = row_get(funcs[func_index], func_schema, "name")
                        if isinstance(name_index, int) and 0 <= name_index < len(strings):
                            name = str(strings[name_index])
                            if name not in seen:
                                counts[name] += 1
                                seen.add(name)
                current = row_get(stack_row, stack_schema, "prefix")
                depth += 1

        printed = 0
        for name, count in counts.most_common():
            if lowered and not any(keyword in name.lower() for keyword in lowered):
                continue
            print(f"{count:>6} thread={index} {thread.get('name')} process={thread.get('processType')} {name}")
            printed += 1
            if printed >= limit:
                break
        if printed == 0:
            print(f"thread={index} has samples but no matching stack names")
    if not any_samples:
        print("no sample stacks in this export")


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("profile", help="Firefox/Waterfox profiler export (.json or .json.gz)")
    parser.add_argument(
        "--filter",
        action="append",
        default=[],
        help="Marker substring to count and print. Can be repeated. Defaults to codex-fast-ui/local dev substrings.",
    )
    parser.add_argument("--limit", type=int, default=20, help="Rows per section.")
    parser.add_argument(
        "--stack-keyword",
        action="append",
        default=[],
        help="Stack function substring for hotspot filtering. Can be repeated.",
    )
    parser.add_argument("--no-default-filters", action="store_true", help="Only use explicit --filter values.")
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    data = load_profile(args.profile)
    threads = data.get("threads", [])
    if not isinstance(threads, list):
        raise ValueError("profile threads field is not a list")

    meta = data.get("meta", {})
    print(f"profile={args.profile}")
    print(f"size_mb={os.path.getsize(args.profile) / 1024 / 1024:.2f}")
    if isinstance(meta, dict):
        print(
            "meta "
            f"product={meta.get('product')} version={meta.get('version')} "
            f"interval={meta.get('interval')} symbolicated={meta.get('symbolicated')}"
        )

    filters = tuple(args.filter) if args.no_default_filters else tuple(args.filter) + DEFAULT_FILTERS
    stack_keywords = tuple(args.stack_keyword) or (
        "codex",
        "dioxus",
        "markdown",
        "comrak",
        "syntect",
        "fancy",
        "render",
        "serde",
        "json",
        "localStorage",
        "scroll",
    )

    summarize_threads(threads, args.limit)
    summarize_marker_types(threads, min(args.limit, 40))
    summarize_matching_markers(threads, filters, args.limit)
    summarize_latencies(threads, args.limit)
    summarize_network(threads, args.limit)
    summarize_user_timing(threads, args.limit)
    stack_hotspots(threads, stack_keywords, args.limit)
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except BrokenPipeError:
        raise SystemExit(1)
    except Exception as exc:
        print(f"error: {exc}", file=sys.stderr)
        raise SystemExit(1)
