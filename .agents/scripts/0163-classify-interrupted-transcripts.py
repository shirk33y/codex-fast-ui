#!/usr/bin/env python3
# DESCRIPTION: Classify Codex JSONL rollouts by whether records continue after interrupted turns.
# USAGE: .agents/scripts/0163-classify-interrupted-transcripts.py THREAD_ID [THREAD_ID ...] [--json]

import argparse
import json
import sqlite3
from pathlib import Path


DEFAULT_DB = Path("/var/home/shirk3y/.codex/state_5.sqlite")


def compact(value, limit=180):
    value = " ".join(str(value or "").split())
    if len(value) <= limit:
        return value
    return value[: limit - 1] + "…"


def iter_text(value):
    if isinstance(value, str):
        yield value
    elif isinstance(value, list):
        for item in value:
            yield from iter_text(item)
    elif isinstance(value, dict):
        for key in ("text", "input_text", "output_text", "last_agent_message", "message", "output"):
            if key in value:
                yield from iter_text(value[key])
        if "content" in value:
            yield from iter_text(value["content"])


def visible_record(line_no, record):
    payload = record.get("payload") or {}
    record_type = record.get("type")
    if record_type == "event_msg":
        event_type = payload.get("type")
        if event_type in {"turn_aborted", "task_complete", "agent_message"}:
            text = compact(payload.get("last_agent_message") or payload.get("message") or payload.get("reason"))
            return {
                "line": line_no,
                "timestamp": record.get("timestamp"),
                "kind": f"event:{event_type}",
                "text": text,
            }
        return None
    if record_type != "response_item":
        return None
    payload_type = payload.get("type")
    if payload_type == "message":
        role = payload.get("role")
        phase = payload.get("phase")
        if role not in {"user", "assistant"}:
            return None
        text = compact(" ".join(iter_text(payload.get("content"))))
        return {
            "line": line_no,
            "timestamp": record.get("timestamp"),
            "kind": f"message:{role}" + (f":{phase}" if phase else ""),
            "text": text,
        }
    if payload_type in {"function_call", "function_call_output", "local_shell_call", "custom_tool_call"}:
        text = compact(payload.get("name") or payload.get("call_id") or " ".join(iter_text(payload)))
        return {
            "line": line_no,
            "timestamp": record.get("timestamp"),
            "kind": f"item:{payload_type}",
            "text": text,
        }
    return None


def classify_rollout(path):
    abort_lines = []
    interrupted_text_lines = []
    visible = []
    total = 0
    parse_errors = 0

    with open(path, "r", encoding="utf-8") as handle:
        for line_no, line in enumerate(handle, 1):
            total = line_no
            try:
                record = json.loads(line)
            except json.JSONDecodeError:
                parse_errors += 1
                continue

            payload = record.get("payload") or {}
            if record.get("type") == "event_msg" and payload.get("type") == "turn_aborted":
                abort_lines.append(line_no)

            text_blob = "\n".join(iter_text(payload))
            if "Interrupted" in text_blob or "interrupted" in text_blob:
                interrupted_text_lines.append(line_no)

            entry = visible_record(line_no, record)
            if entry:
                visible.append(entry)

    last_abort = abort_lines[-1] if abort_lines else None
    last_interrupted_text = interrupted_text_lines[-1] if interrupted_text_lines else None
    marker = last_abort or last_interrupted_text
    visible_after_abort = [entry for entry in visible if last_abort and entry["line"] > last_abort]
    visible_after_marker = [entry for entry in visible if marker and entry["line"] > marker]

    return {
        "path": str(path),
        "records": total,
        "parseErrors": parse_errors,
        "turnAbortLines": abort_lines,
        "lastAbortLine": last_abort,
        "interruptedTextLines": interrupted_text_lines[-10:],
        "lastInterruptedTextLine": last_interrupted_text,
        "recordsAfterLastAbort": total - last_abort if last_abort else None,
        "visibleAfterLastAbortCount": len(visible_after_abort),
        "visibleAfterLastAbortTail": visible_after_abort[-6:],
        "recordsAfterLastInterruptedMarker": total - marker if marker else None,
        "visibleAfterLastInterruptedMarkerCount": len(visible_after_marker),
        "visibleAfterLastInterruptedMarkerTail": visible_after_marker[-6:],
        "visibleTail": visible[-8:],
    }


def load_threads(db_path, thread_ids):
    placeholders = ",".join("?" for _ in thread_ids)
    query = f"""
        SELECT id,title,source,model_provider,updated_at,rollout_path
        FROM threads
        WHERE id IN ({placeholders})
    """
    connection = sqlite3.connect(f"file:{db_path}?mode=ro", uri=True)
    connection.row_factory = sqlite3.Row
    try:
        rows = connection.execute(query, thread_ids).fetchall()
    finally:
        connection.close()
    by_id = {row["id"]: dict(row) for row in rows}
    return [by_id[thread_id] for thread_id in thread_ids if thread_id in by_id]


def print_table(reports):
    header = (
        "thread source abort records_after_abort visible_after_abort "
        "last_visible_kind last_visible_text"
    )
    print(header)
    for report in reports:
        transcript = report["transcript"]
        tail = transcript["visibleTail"][-1] if transcript["visibleTail"] else {}
        abort = transcript["lastAbortLine"] or "-"
        after = transcript["recordsAfterLastAbort"]
        after = "-" if after is None else str(after)
        visible_after = str(transcript["visibleAfterLastAbortCount"])
        print(
            "\t".join(
                [
                    report["id"],
                    report["source"],
                    str(abort),
                    after,
                    visible_after,
                    tail.get("kind", "-"),
                    compact(tail.get("text", ""), 120),
                ]
            )
        )


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("thread_ids", nargs="+")
    parser.add_argument("--db", type=Path, default=DEFAULT_DB)
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()

    reports = []
    for thread in load_threads(args.db, args.thread_ids):
        rollout_path = Path(thread["rollout_path"])
        report = dict(thread)
        report["transcript"] = classify_rollout(rollout_path)
        reports.append(report)

    if args.json:
        print(json.dumps(reports, ensure_ascii=False, indent=2))
    else:
        print_table(reports)


if __name__ == "__main__":
    main()
