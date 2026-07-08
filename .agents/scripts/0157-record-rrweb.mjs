#!/usr/bin/env node
// DESCRIPTION: Launch Chromium and append rrweb DOM events to the dev --record JSONL trace.
// USAGE: .agents/scripts/0157-record-rrweb.mjs --url http://127.0.0.1:10000/ --out .agents/artifacts/dev-events.jsonl

import { appendFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import path from "node:path";
import { spawn } from "node:child_process";

const args = parseArgs(process.argv.slice(2));
const url = requiredArg(args, "url");
const out = requiredArg(args, "out");
const repoRoot = path.resolve(import.meta.dirname, "../..");
const tmpRoot = path.join(repoRoot, ".tmp", "rrweb-record");
const cdpPort = Number(args.port || process.env.CODEX_FAST_UI_RRWEB_CDP_PORT || 9229);
const rrwebUrl = args.rrwebUrl || process.env.CODEX_FAST_UI_RRWEB_URL || "https://unpkg.com/rrweb@2.1.0/dist/rrweb.min.js";
const rrwebCache = path.join(tmpRoot, "rrweb.min.js");
const profileDir = path.join(tmpRoot, "profile");

mkdirSync(tmpRoot, { recursive: true });
mkdirSync(path.dirname(out), { recursive: true });

const rrwebSource = await cachedText(rrwebCache, rrwebUrl);
rmSync(profileDir, { recursive: true, force: true });
mkdirSync(profileDir, { recursive: true });

await waitForHttp(url);
const chrome = spawn(chromePath(), [
  `--remote-debugging-port=${cdpPort}`,
  `--user-data-dir=${profileDir}`,
  "--no-first-run",
  "--no-default-browser-check",
  "--disable-background-networking",
  "--disable-features=Translate,MediaRouter",
  url,
], {
  stdio: ["ignore", "ignore", "pipe"],
});

chrome.stderr.on("data", (chunk) => {
  const text = chunk.toString();
  if (text.includes("DevTools listening")) return;
  process.stderr.write(text);
});

let socket;
const shutdown = () => {
  try {
    socket?.close();
  } catch {
  }
  if (!chrome.killed) chrome.kill("SIGTERM");
};
process.on("SIGINT", shutdown);
process.on("SIGTERM", shutdown);
process.on("exit", shutdown);

const pageWs = await waitForPageWebSocket(cdpPort, url);
socket = new WebSocket(pageWs);
await onceOpen(socket);

let nextId = 1;
const pending = new Map();
socket.addEventListener("message", (message) => {
  const payload = JSON.parse(message.data.toString());
  if (payload.id && pending.has(payload.id)) {
    pending.get(payload.id)(payload);
    pending.delete(payload.id);
    return;
  }
  if (payload.method === "Runtime.bindingCalled" && payload.params?.name === "codexFastUiRecordRrweb") {
    appendRrwebEvent(out, payload.params.payload);
  }
});

function send(method, params = {}) {
  const id = nextId++;
  const body = JSON.stringify({ id, method, params });
  const done = new Promise((resolve) => pending.set(id, resolve));
  socket.send(body);
  return done;
}

await send("Runtime.enable");
await send("Page.enable");
await send("Runtime.addBinding", { name: "codexFastUiRecordRrweb" });
const installScript = recorderInstallScript(rrwebSource);
await send("Page.addScriptToEvaluateOnNewDocument", { source: installScript });
await send("Runtime.evaluate", { expression: installScript, awaitPromise: false });
appendTrace(out, "rrweb:started", { url, cdpPort });

await new Promise((resolve) => chrome.on("exit", resolve));

function appendRrwebEvent(file, rawPayload) {
  let event;
  try {
    event = JSON.parse(rawPayload);
  } catch (error) {
    appendTrace(file, "rrweb:invalid_event", { error: String(error), raw: rawPayload });
    return;
  }
  appendTrace(file, "rrweb:event", event);
}

function appendTrace(file, event, data) {
  appendFileSync(file, `${JSON.stringify({
    ts_ms: Date.now(),
    source: "rrweb",
    event,
    data,
  })}\n`);
}

function recorderInstallScript(source) {
  return `
(() => {
  if (window.__codexFastUiRrwebRecording) return;
  window.__codexFastUiRrwebRecording = true;
  ${source}
  const record = window.rrweb && window.rrweb.record;
  if (typeof record !== "function") {
    window.codexFastUiRecordRrweb(JSON.stringify({ type: "error", message: "rrweb.record missing" }));
    return;
  }
  record({
    emit(event) {
      window.codexFastUiRecordRrweb(JSON.stringify(event));
    },
    recordCanvas: false,
    collectFonts: false,
  });
})();
`;
}

async function cachedText(cachePath, remoteUrl) {
  if (existsSync(cachePath)) return readFileSync(cachePath, "utf8");
  const response = await fetch(remoteUrl);
  if (!response.ok) throw new Error(`failed to download rrweb from ${remoteUrl}: ${response.status}`);
  const text = await response.text();
  writeFileSync(cachePath, text);
  return text;
}

async function waitForPageWebSocket(port, targetUrl) {
  const deadline = Date.now() + 15000;
  while (Date.now() < deadline) {
    try {
      const response = await fetch(`http://127.0.0.1:${port}/json/list`);
      const pages = await response.json();
      const page = pages.find((entry) => entry.type === "page" && entry.url.startsWith(targetUrl))
        || pages.find((entry) => entry.type === "page");
      if (page?.webSocketDebuggerUrl) return page.webSocketDebuggerUrl;
    } catch {
    }
    await sleep(200);
  }
  throw new Error(`Chromium DevTools did not expose a page on port ${port}`);
}

async function waitForHttp(targetUrl) {
  const deadline = Date.now() + 60000;
  while (Date.now() < deadline) {
    try {
      const response = await fetch(targetUrl, { redirect: "manual" });
      if (response.status < 500) return;
    } catch {
    }
    await sleep(500);
  }
  throw new Error(`URL did not become reachable before rrweb recording: ${targetUrl}`);
}

function onceOpen(ws) {
  return new Promise((resolve, reject) => {
    ws.addEventListener("open", resolve, { once: true });
    ws.addEventListener("error", reject, { once: true });
  });
}

function sleep(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

function chromePath() {
  const candidates = [
    process.env.CHROME,
    process.env.CHROMIUM,
    path.join(homedir(), ".agent-browser/browsers/chrome-149.0.7827.115/chrome"),
    path.join(homedir(), ".cache/puppeteer/chrome/linux-148.0.7778.167/chrome-linux64/chrome"),
    "/usr/bin/google-chrome",
    "/usr/bin/chromium",
    "/usr/bin/chromium-browser",
  ].filter(Boolean);
  const found = candidates.find((candidate) => existsSync(candidate));
  if (!found) throw new Error("Chromium not found; set CHROME=/path/to/chrome");
  return found;
}

function parseArgs(argv) {
  const parsed = {};
  for (let index = 0; index < argv.length; index += 1) {
    const arg = argv[index];
    if (!arg.startsWith("--")) continue;
    const [key, value] = arg.slice(2).split("=", 2);
    parsed[key] = value ?? argv[++index];
  }
  return parsed;
}

function requiredArg(args, name) {
  if (!args[name]) throw new Error(`missing --${name}`);
  return args[name];
}
