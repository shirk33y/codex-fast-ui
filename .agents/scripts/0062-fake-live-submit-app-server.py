#!/usr/bin/env python3
# DESCRIPTION: Minimal app-server WebSocket fake for live submit refresh e2e.
# USAGE: .agents/scripts/0062-fake-live-submit-app-server.py [host] [port]

import asyncio
import base64
import hashlib
import json
import os
import struct
import sys
import time


HOST = sys.argv[1] if len(sys.argv) > 1 else "127.0.0.1"
PORT = int(sys.argv[2]) if len(sys.argv) > 2 else 4567
THREAD_ID = "thread-live-submit-e2e"
TURN_ID = "turn-live-submit-e2e"
PROMPT_TEXT = "live submit e2e prompt"
ASSISTANT_TEXT = "LIVE_SUBMIT_E2E_ASSISTANT_VISIBLE"

state = {"started": False}


def now_ms() -> int:
    return int(time.time() * 1000)


def thread_payload():
    items = []
    if state["started"]:
        items = [
            {
                "type": "userMessage",
                "id": "user-live-submit-e2e",
                "content": [{"type": "text", "text": PROMPT_TEXT}],
            },
            {
                "type": "agentMessage",
                "id": "agent-live-submit-e2e",
                "text": ASSISTANT_TEXT,
            },
        ]
    return {
        "id": THREAD_ID,
        "name": "Live submit e2e",
        "preview": PROMPT_TEXT,
        "cwd": os.getcwd(),
        "recencyAt": now_ms(),
        "status": {"type": "active" if state["started"] else "idle", "activeFlags": []},
        "turns": [{"id": TURN_ID, "durationMs": 100, "items": items}] if items else [],
    }


def response_for(message):
    method = message.get("method")
    request_id = message.get("id")
    if request_id is None:
        return None
    if method == "initialize":
        result = {}
    elif method == "model/list":
        result = {
            "data": [
                {
                    "id": "e2e-model",
                    "model": "opencode-zen/big-pickle",
                    "displayName": "E2E Model",
                    "isDefault": True,
                    "supportedReasoningEfforts": ["low", "medium", "high"],
                }
            ],
            "nextCursor": None,
        }
    elif method == "thread/list":
        result = {"data": [thread_payload()], "nextCursor": None}
    elif method == "thread/read":
        result = {"thread": thread_payload()}
    elif method == "thread/start":
        result = {"thread": thread_payload()}
    elif method == "turn/start":
        state["started"] = True
        result = {"turn": {"id": TURN_ID}}
    else:
        result = {}
    return {"id": request_id, "result": result}


async def read_http_headers(reader):
    data = b""
    while b"\r\n\r\n" not in data:
        chunk = await reader.read(1024)
        if not chunk:
            raise ConnectionError("connection closed during handshake")
        data += chunk
    return data.decode("utf-8", "replace")


async def write_handshake(writer, headers):
    key = None
    for line in headers.split("\r\n"):
        if line.lower().startswith("sec-websocket-key:"):
            key = line.split(":", 1)[1].strip()
            break
    if not key:
        raise ValueError("missing websocket key")
    accept = base64.b64encode(
        hashlib.sha1((key + "258EAFA5-E914-47DA-95CA-C5AB0DC85B11").encode()).digest()
    ).decode()
    writer.write(
        (
            "HTTP/1.1 101 Switching Protocols\r\n"
            "Upgrade: websocket\r\n"
            "Connection: Upgrade\r\n"
            f"Sec-WebSocket-Accept: {accept}\r\n"
            "\r\n"
        ).encode()
    )
    await writer.drain()


async def read_frame(reader):
    header = await reader.readexactly(2)
    opcode = header[0] & 0x0F
    masked = bool(header[1] & 0x80)
    length = header[1] & 0x7F
    if length == 126:
        length = struct.unpack("!H", await reader.readexactly(2))[0]
    elif length == 127:
        length = struct.unpack("!Q", await reader.readexactly(8))[0]
    mask = await reader.readexactly(4) if masked else b""
    payload = await reader.readexactly(length)
    if masked:
        payload = bytes(byte ^ mask[index % 4] for index, byte in enumerate(payload))
    return opcode, payload


async def write_text_frame(writer, payload):
    data = payload.encode()
    if len(data) < 126:
        header = bytes([0x81, len(data)])
    elif len(data) < 65536:
        header = bytes([0x81, 126]) + struct.pack("!H", len(data))
    else:
        header = bytes([0x81, 127]) + struct.pack("!Q", len(data))
    writer.write(header + data)
    await writer.drain()


async def handle_connection(reader, writer):
    try:
        headers = await read_http_headers(reader)
        await write_handshake(writer, headers)
        while True:
            opcode, payload = await read_frame(reader)
            if opcode == 0x8:
                break
            if opcode != 0x1:
                continue
            message = json.loads(payload.decode())
            response = response_for(message)
            if response is not None:
                await write_text_frame(writer, json.dumps(response))
    except (asyncio.IncompleteReadError, ConnectionError):
        pass
    finally:
        writer.close()
        await writer.wait_closed()


async def main():
    server = await asyncio.start_server(handle_connection, HOST, PORT)
    print(f"fake app-server listening on ws://{HOST}:{PORT}", flush=True)
    async with server:
        await server.serve_forever()


if __name__ == "__main__":
    asyncio.run(main())
