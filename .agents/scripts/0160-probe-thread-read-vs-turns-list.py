#!/usr/bin/env python3
# DESCRIPTION: Compare app-server thread/read includeTurns with paged thread/turns/list for one thread.
# USAGE: .agents/scripts/0160-probe-thread-read-vs-turns-list.py THREAD_ID [--ws-url ws://127.0.0.1:4500]

import argparse
import json
from itertools import count

import websocket


def send(ws, ids, method, params):
    request = {"id": next(ids), "method": method, "params": params}
    ws.send(json.dumps(request))
    while True:
        msg = json.loads(ws.recv())
        if msg.get("id") != request["id"]:
            continue
        if "error" in msg:
            raise RuntimeError(msg["error"])
        return msg.get("result") or {}


def initialize(ws, ids):
    send(
        ws,
        ids,
        "initialize",
        {
            "clientInfo": {
                "name": "codex_fast_ui_probe",
                "title": "Codex Fast UI Probe",
                "version": "0.1.0",
            },
            "capabilities": {"experimentalApi": True},
        },
    )
    ws.send(json.dumps({"method": "initialized", "params": {}}))


def paged_turns(ws, ids, thread_id, limit, items_view):
    turns = []
    cursor = None
    pages = 0
    while True:
        result = send(
            ws,
            ids,
            "thread/turns/list",
            {
                "threadId": thread_id,
                "cursor": cursor,
                "limit": limit,
                "sortDirection": None,
                "itemsView": items_view,
            },
        )
        data = result.get("data") or []
        pages += 1
        turns.extend(data)
        cursor = result.get("nextCursor")
        if not cursor:
            return turns, pages


def summarize_turns(turns):
    return {
        "count": len(turns),
        "last": [
            {
                "id": turn.get("id"),
                "status": turn.get("status"),
                "durationMs": turn.get("durationMs"),
                "itemCount": len(turn.get("items") or []),
            }
            for turn in turns[-5:]
        ],
    }


def item_preview(item):
    for key in ("text", "command", "aggregatedOutput", "output"):
        value = item.get(key)
        if isinstance(value, str) and value.strip():
            return value.replace("\n", "\\n")[:180]
    return ""


def last_turn_items(turns):
    if not turns:
        return []
    return [
        {
            "type": item.get("type"),
            "id": item.get("id"),
            "status": item.get("status"),
            "preview": item_preview(item),
        }
        for item in (turns[-1].get("items") or [])
    ]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("thread_id")
    parser.add_argument("--ws-url", default="ws://127.0.0.1:4500")
    parser.add_argument("--limit", type=int, default=25)
    parser.add_argument("--items-view", default="full")
    parser.add_argument("--details", action="store_true")
    args = parser.parse_args()

    ws = websocket.create_connection(args.ws_url, timeout=20, suppress_origin=True)
    ids = count(1)
    try:
        initialize(ws, ids)
        read = send(
            ws,
            ids,
            "thread/read",
            {"threadId": args.thread_id, "includeTurns": True},
        )
        read_thread = read.get("thread") or {}
        listed_turns, pages = paged_turns(ws, ids, args.thread_id, args.limit, args.items_view)
    finally:
        ws.close()

    read_turns = read_thread.get("turns") or []
    report = {
        "threadId": args.thread_id,
        "threadRead": summarize_turns(read_turns),
        "threadTurnsList": {
            **summarize_turns(listed_turns),
            "pages": pages,
            "limit": args.limit,
            "itemsView": args.items_view,
        },
    }
    if args.details:
        report["threadReadLastTurnItems"] = last_turn_items(read_turns)
        report["threadTurnsListNewestTurnItems"] = last_turn_items(listed_turns[:1])
    print(json.dumps(report, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
