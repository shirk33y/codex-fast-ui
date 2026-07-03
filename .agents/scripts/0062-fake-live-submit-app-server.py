#!/usr/bin/env python3
# DESCRIPTION: App-server WebSocket fake for conversation UI e2e coverage.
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

THREAD_ALPHA = "thread-alpha-e2e"
THREAD_BETA = "thread-beta-e2e"
THREAD_NEW = "thread-new-e2e"
THREAD_EXTRAS = [f"thread-extra-e2e-{index}" for index in range(7)]

PROMPT_TEXT = "live submit e2e prompt"
EXISTING_PROMPT_TEXT = "prompt existing beta"
NEW_PROMPT_TEXT = "new chat e2e prompt"
ASSISTANT_FINAL = "LIVE_SUBMIT_E2E_ASSISTANT_VISIBLE"
EXISTING_ASSISTANT_FINAL = "EXISTING_THREAD_PROMPT_VISIBLE"
NEW_ASSISTANT_FINAL = "NEW_CHAT_ASSISTANT_VISIBLE"

state = {
    "turns": {},
    "read_counts": {},
    "new_thread_created": False,
}


def now_ms() -> int:
    return int(time.time() * 1000)


def user_item(item_id: str, text: str):
    return {
        "type": "userMessage",
        "id": item_id,
        "content": [{"type": "text", "text": text}],
    }


def agent_item(item_id: str, text: str):
    return {"type": "agentMessage", "id": item_id, "text": text}


def command_item(item_id: str, command: str, output: str = ""):
    return {
        "type": "commandExecution",
        "id": item_id,
        "command": command,
        "status": "completed",
        "aggregatedOutput": output,
        "exitCode": 0,
        "durationMs": 1200,
    }


def chunked_text(thread_id: str, final_text: str) -> str:
    reads = state["read_counts"].get(thread_id, 0)
    if reads <= 1:
        return final_text[: max(8, len(final_text) // 3)]
    if reads == 2:
        return final_text[: max(12, (len(final_text) * 2) // 3)]
    return final_text


def generated_turns(thread_id: str):
    turns = []
    active_turn = state["turns"].get(thread_id)
    if not active_turn:
        return turns

    final_text = active_turn["final_text"]
    turns.append(
        {
            "id": active_turn["turn_id"],
            "durationMs": 100,
            "items": [
                user_item(f"user-{active_turn['turn_id']}", active_turn["prompt"]),
                agent_item(
                    f"agent-{active_turn['turn_id']}",
                    chunked_text(thread_id, final_text),
                ),
            ],
        }
    )
    return turns


def alpha_turns():
    turns = []
    for index in range(34):
        turns.append(
            {
                "id": f"alpha-history-{index}",
                "durationMs": 50,
                "items": [
                    user_item(f"alpha-user-{index}", f"Alpha history user line {index:02}"),
                    agent_item(
                        f"alpha-agent-{index}",
                        f"Alpha history assistant line {index:02}",
                    ),
                ],
            }
        )
    turns.append(
        {
            "id": "alpha-command-turn",
            "durationMs": 1200,
            "items": [
                user_item("alpha-command-user", "run a command"),
                command_item(
                    "alpha-command",
                    "printf 'alpha command output'",
                    "alpha command output",
                ),
            ],
        }
    )
    turns.extend(generated_turns(THREAD_ALPHA))
    return turns


def beta_turns():
    turns = [
        {
            "id": "beta-seed",
            "durationMs": 70,
            "items": [
                user_item("beta-user", "open beta thread"),
                agent_item("beta-agent", "BETA_THREAD_VISIBLE"),
            ],
        }
    ]
    turns.extend(generated_turns(THREAD_BETA))
    return turns


def new_turns():
    return generated_turns(THREAD_NEW)


def thread_summary(thread_id: str, name: str, preview: str, offset: int = 0):
    status = "active" if thread_id in state["turns"] else "idle"
    return {
        "id": thread_id,
        "name": name,
        "preview": preview,
        "cwd": os.getcwd(),
        "recencyAt": now_ms() - offset,
        "status": {"type": status, "activeFlags": []},
    }


def thread_payload(thread_id: str):
    if thread_id == THREAD_ALPHA:
        payload = thread_summary(THREAD_ALPHA, "Alpha long scroll", "alpha history", 0)
        payload["turns"] = alpha_turns()
        return payload
    if thread_id == THREAD_BETA:
        payload = thread_summary(THREAD_BETA, "Beta prompt target", "beta thread", 10_000)
        payload["turns"] = beta_turns()
        return payload
    if thread_id == THREAD_NEW:
        payload = thread_summary(THREAD_NEW, "New chat e2e", NEW_PROMPT_TEXT, 20_000)
        payload["turns"] = new_turns()
        return payload
    if thread_id in THREAD_EXTRAS:
        index = THREAD_EXTRAS.index(thread_id)
        payload = thread_summary(
            thread_id,
            f"Extra thread {index}",
            "extra sidebar coverage",
            30_000 + (index * 1000),
        )
        payload["turns"] = [
            {
                "id": f"extra-{index}",
                "durationMs": 40,
                "items": [
                    user_item(f"extra-user-{index}", f"open extra thread {index}"),
                    agent_item(f"extra-agent-{index}", f"EXTRA_THREAD_{index}_VISIBLE"),
                ],
            }
        ]
        return payload
    raise KeyError(thread_id)


def thread_list_payload():
    threads = [
        thread_payload(THREAD_ALPHA),
        thread_payload(THREAD_BETA),
    ]
    threads.extend(thread_payload(thread_id) for thread_id in THREAD_EXTRAS)
    if state["new_thread_created"]:
        threads.insert(0, thread_payload(THREAD_NEW))
    return threads


def start_turn(thread_id: str, prompt: str):
    if prompt == EXISTING_PROMPT_TEXT:
        final_text = EXISTING_ASSISTANT_FINAL
    elif prompt == NEW_PROMPT_TEXT:
        final_text = NEW_ASSISTANT_FINAL
    else:
        final_text = ASSISTANT_FINAL
    state["turns"][thread_id] = {
        "turn_id": f"turn-{thread_id}-{len(state['turns'])}",
        "prompt": prompt,
        "final_text": final_text,
    }
    state["read_counts"][thread_id] = 0


def prompt_from_params(params) -> str:
    direct = params.get("prompt")
    if isinstance(direct, str) and direct.strip():
        return direct
    for item in params.get("input") or []:
        if item.get("type") == "text" and isinstance(item.get("text"), str):
            return item["text"]
    return PROMPT_TEXT


def response_for(message):
    method = message.get("method")
    request_id = message.get("id")
    params = message.get("params") or {}
    print(f"{method} id={request_id} params={json.dumps(params, sort_keys=True)}", flush=True)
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
        result = {"data": thread_list_payload(), "nextCursor": None}
    elif method == "thread/read":
        thread_id = params.get("threadId") or THREAD_ALPHA
        state["read_counts"][thread_id] = state["read_counts"].get(thread_id, 0) + 1
        result = {"thread": thread_payload(thread_id)}
    elif method == "thread/start":
        state["new_thread_created"] = True
        result = {"thread": thread_payload(THREAD_NEW)}
    elif method == "turn/start":
        thread_id = params.get("threadId") or THREAD_NEW
        prompt = prompt_from_params(params)
        start_turn(thread_id, prompt)
        result = {"turn": {"id": state["turns"][thread_id]["turn_id"]}}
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
    except (asyncio.IncompleteReadError, ConnectionError, KeyError):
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
