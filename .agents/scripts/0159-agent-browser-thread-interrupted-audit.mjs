#!/usr/bin/env node
// DESCRIPTION: Measure agent-browser thread load time and report threads whose final tail contains text.
// USAGE: .agents/scripts/0159-agent-browser-thread-interrupted-audit.mjs [--url http://localhost:10000/] [--out .agents/artifacts/0159-agent-browser-thread-interrupted-audit/report.json] [--needle Interrupted]

import { mkdirSync, writeFileSync } from "node:fs";
import path from "node:path";
import { spawnSync } from "node:child_process";

const repoRoot = path.resolve(import.meta.dirname, "../..");
const args = parseArgs(process.argv.slice(2));
const url = args.url || "http://localhost:10000/";
const out = args.out || path.join(
  repoRoot,
  ".agents/artifacts/0159-agent-browser-thread-interrupted-audit/report.json",
);
const browserBin = args.browser || process.env.AGENT_BROWSER || "agent-browser";
const session = args.session || process.env.AGENT_BROWSER_SESSION || `cfu-interrupted-audit-${Date.now()}`;
const needle = args.needle || "Interrupted";
const timeoutMs = numberArg(args, "timeout-ms", 30_000);
const settleMs = numberArg(args, "settle-ms", 250);
const tailChars = numberArg(args, "tail-chars", 8_000);
const maxThreads = numberArg(args, "max-threads", 0);

const startedAt = new Date().toISOString();
const agentBaseArgs = ["--session", session];

runAgent(["open", url]);
runAgent(["wait", "--load", "networkidle"], { allowFailure: true });
runAgent(["wait", "1000"], { allowFailure: true });

const conversations = evalJson(discoverConversationsScript());
if (!Array.isArray(conversations) || conversations.length === 0) {
  throw new Error("no sidebar conversations found at target URL");
}

const selectedConversations = maxThreads > 0 ? conversations.slice(0, maxThreads) : conversations;
const results = [];
for (const [index, conversation] of selectedConversations.entries()) {
  const result = evalJson(measureThreadScript({
    threadId: conversation.threadId,
    title: conversation.title,
    timeoutMs,
    settleMs,
    tailChars,
    needle,
  }));
  result.index = index + 1;
  results.push(result);
  const marker = result.containsNeedleAtEnd ? "INTERRUPTED" : "ok";
  console.log(`${index + 1}/${selectedConversations.length} ${marker} ${result.loadMs}ms ${result.title || result.threadId}`);
}

const interrupted = results.filter((result) => result.containsNeedleAtEnd);
const report = {
  url,
  session,
  needle,
  timeoutMs,
  settleMs,
  tailChars,
  startedAt,
  finishedAt: new Date().toISOString(),
  totalConversationsDiscovered: conversations.length,
  totalConversationsMeasured: results.length,
  interruptedCount: interrupted.length,
  interrupted: interrupted.map(({ index, threadId, title, loadMs, loaded, tailPreview }) => ({
    index,
    threadId,
    title,
    loadMs,
    loaded,
    tailPreview,
  })),
  results,
};

mkdirSync(path.dirname(out), { recursive: true });
writeFileSync(out, `${JSON.stringify(report, null, 2)}\n`);

console.log("");
console.log(`wrote ${out}`);
console.log(`measured ${results.length}/${conversations.length} conversations`);
console.log(`found ${interrupted.length} ending with ${JSON.stringify(needle)}`);
for (const result of interrupted) {
  console.log(`- ${result.loadMs}ms ${result.title || result.threadId} (${result.threadId})`);
}

function runAgent(argsList, options = {}) {
  const result = spawnSync(browserBin, [...agentBaseArgs, ...argsList], {
    cwd: repoRoot,
    encoding: "utf8",
    maxBuffer: 16 * 1024 * 1024,
  });
  if (result.status !== 0 && !options.allowFailure) {
    throw new Error([
      `agent-browser failed: ${browserBin} ${[...agentBaseArgs, ...argsList].join(" ")}`,
      result.stdout.trim(),
      result.stderr.trim(),
    ].filter(Boolean).join("\n"));
  }
  return result.stdout;
}

function evalJson(expression) {
  const output = runAgent(["eval", expression]);
  const candidates = [
    output.trim(),
    ...output.trim().split("\n").map((line) => line.trim()).filter(Boolean).reverse(),
  ];
  for (const candidate of candidates) {
    try {
      const parsed = JSON.parse(candidate);
      return typeof parsed === "string" ? JSON.parse(parsed) : parsed;
    } catch {
    }
  }
  throw new Error(`could not parse agent-browser eval output as JSON:\n${output}`);
}

function discoverConversationsScript() {
  return `(${asyncBrowserFunction(async () => {
    const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
    const search = document.querySelector('[data-testid="sidebar-search-input"]');
    if (search && search.value) {
      search.value = "";
      search.dispatchEvent(new Event("input", { bubbles: true }));
      await sleep(150);
    }
    const deadline = performance.now() + 30_000;
    while (performance.now() < deadline) {
      if (document.querySelector('[data-testid="sidebar-thread-row"]')) break;
      await sleep(100);
    }
    for (let pass = 0; pass < 200; pass += 1) {
      const buttons = Array.from(document.querySelectorAll('[data-testid="sidebar-show-more"]'));
      if (buttons.length === 0) break;
      for (const button of buttons) button.click();
      await sleep(80);
    }
    const seen = new Set();
    const conversations = [];
    for (const row of document.querySelectorAll('[data-testid="sidebar-thread-row"]')) {
      const threadId = row.getAttribute("data-thread-id") || "";
      if (!threadId || seen.has(threadId)) continue;
      seen.add(threadId);
      const title = row.querySelector('[data-testid="sidebar-thread-select"]')?.innerText?.trim()
        || row.innerText.trim()
        || threadId;
      conversations.push({ threadId, title });
    }
    return JSON.stringify(conversations);
  })})()`;
}

function measureThreadScript({ threadId, title, timeoutMs, settleMs, tailChars, needle }) {
  return `(${asyncBrowserFunction(async ({ threadId, title, timeoutMs, settleMs, tailChars, needle }) => {
    const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
    const cssEscape = window.CSS?.escape || ((value) => value.replace(/[^a-zA-Z0-9_-]/g, "\\\\$&"));
    const row = document.querySelector(`[data-testid="sidebar-thread-row"][data-thread-id="${cssEscape(threadId)}"]`);
    const button = row?.querySelector('[data-testid="sidebar-thread-select"]');
    const started = performance.now();
    if (!button) {
      return JSON.stringify({
        threadId,
        title,
        loaded: false,
        loadMs: 0,
        containsNeedleAtEnd: false,
        error: "sidebar row not found",
      });
    }
    button.click();
    let loaded = false;
    let loadMs = 0;
    const deadline = started + timeoutMs;
    while (performance.now() < deadline) {
      const scroll = document.querySelector('[data-testid="conversation-scroll"]');
      if (scroll?.getAttribute("data-thread-id") === threadId) {
        loaded = true;
        loadMs = Math.round(performance.now() - started);
        break;
      }
      await sleep(50);
    }
    if (!loaded) {
      return JSON.stringify({
        threadId,
        title,
        loaded,
        loadMs: Math.round(performance.now() - started),
        containsNeedleAtEnd: false,
        error: `timed out waiting for conversation-scroll data-thread-id after ${timeoutMs}ms`,
      });
    }
    await sleep(settleMs);
    const scroll = document.querySelector('[data-testid="conversation-scroll"]');
    if (scroll) {
      scroll.scrollTop = scroll.scrollHeight;
      await sleep(50);
    }
    const textRoot = scroll || document.querySelector("main") || document.body;
    const fullText = textRoot?.innerText || "";
    const tail = fullText.slice(-tailChars);
    const needleIndex = tail.indexOf(needle);
    const previewStart = needleIndex >= 0 ? Math.max(0, needleIndex - 160) : Math.max(0, tail.length - 320);
    const previewEnd = needleIndex >= 0 ? Math.min(tail.length, needleIndex + needle.length + 240) : tail.length;
    return JSON.stringify({
      threadId,
      title,
      loaded,
      loadMs,
      containsNeedleAtEnd: needleIndex >= 0,
      tailLength: tail.length,
      tailPreview: tail.slice(previewStart, previewEnd),
    });
  })})(${JSON.stringify({ threadId, title, timeoutMs, settleMs, tailChars, needle })})`;
}

function asyncBrowserFunction(fn) {
  return fn.toString();
}

function parseArgs(argv) {
  const parsed = {};
  for (let index = 0; index < argv.length; index += 1) {
    const arg = argv[index];
    if (!arg.startsWith("--")) {
      throw new Error(`unknown arg: ${arg}`);
    }
    const [rawKey, rawValue] = arg.slice(2).split("=", 2);
    parsed[rawKey] = rawValue ?? argv[++index];
  }
  return parsed;
}

function numberArg(parsed, name, fallback) {
  if (parsed[name] === undefined) return fallback;
  const value = Number(parsed[name]);
  if (!Number.isFinite(value) || value < 0) {
    throw new Error(`--${name} must be a non-negative number`);
  }
  return value;
}
