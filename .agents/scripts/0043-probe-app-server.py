#!/usr/bin/env python3
#DESCRIPTION: Probe the local Codex app-server websocket and print thread/list response shapes.
#USAGE: python3 .agents/scripts/0043-probe-app-server.py [ws-url]

import json
import sys
from itertools import count

import websocket


WS_URL = sys.argv[1] if len(sys.argv) > 1 else "ws://127.0.0.1:4500"


def send(ws, counter, method, params):
    payload = {"id": next(counter), "method": method, "params": params}
    ws.send(json.dumps(payload))
    while True:
        raw = ws.recv()
        msg = json.loads(raw)
        if msg.get("id") == payload["id"]:
            if "error" in msg:
                raise RuntimeError(msg["error"])
            return msg["result"]


def probe(label, params):
    ws = websocket.create_connection(WS_URL, timeout=10)
    ids = count(1)
    try:
        send(
            ws,
            ids,
            "initialize",
            {
                "clientInfo": {
                    "name": "codex_fast_ui",
                    "title": "Codex Fast UI",
                    "version": "probe",
                },
                "capabilities": {"experimentalApi": True},
            },
        )
        send(ws, ids, "initialized", {})
        result = send(ws, ids, "thread/list", params)
        data = result.get("data") or []
        next_cursor = result.get("nextCursor")
        print(
            json.dumps(
                {
                    "label": label,
                    "count": len(data),
                    "nextCursor": next_cursor,
                    "ids": [item.get("id") for item in data[:5]],
                },
                ensure_ascii=False,
            )
        )
    finally:
        ws.close()


def main():
    variants = [
        (
            "desktop_like",
            {
                "archived": False,
                "cursor": None,
                "limit": 200,
                "modelProviders": None,
                "sortKey": "updated_at",
            },
        ),
        (
            "state_db",
            {
                "archived": False,
                "cursor": None,
                "limit": 200,
                "modelProviders": None,
                "sortKey": "updated_at",
                "useStateDbOnly": True,
            },
        ),
        (
            "current_proxy",
            {
                "archived": False,
                "cursor": None,
                "limit": 200,
                "modelProviders": None,
                "sortKey": "recency_at",
                "sortDirection": "desc",
                "useStateDbOnly": True,
            },
        ),
    ]
    for label, params in variants:
        try:
            probe(label, params)
        except Exception as exc:
            print(json.dumps({"label": label, "error": str(exc)}))


if __name__ == "__main__":
    main()
