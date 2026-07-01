#!/usr/bin/env node
//DESCRIPTION: Summarize Codex session JSON/JSONL record types, tool names, roles, and renderer-relevant events.
//USAGE: node .agents/scripts/0033-analyze-session-types.mjs INPUT [--out PATH]
import { readFileSync, writeFileSync } from "node:fs";

const args = process.argv.slice(2);
const input = args[0];
const outIndex = args.indexOf("--out");
const out = outIndex >= 0 ? args[outIndex + 1] : "";

if (!input) {
  console.error("usage: node .agents/scripts/0033-analyze-session-types.mjs INPUT [--out PATH]");
  process.exit(2);
}

const raw = readFileSync(input, "utf8");
let records = [];
try {
  const parsed = JSON.parse(raw);
  records = Array.isArray(parsed) ? parsed : parsed.records || [];
} catch {
  records = raw
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean)
    .map((line) => JSON.parse(line));
}

function inc(map, key) {
  map[key] = (map[key] || 0) + 1;
}

const report = {
  input,
  totalRecords: records.length,
  recordTypes: {},
  payloadTypes: {},
  roles: {},
  functionCalls: {},
  customToolCalls: {},
  eventTypes: {},
  visibleRendererChecklist: {
    userMessage: 0,
    assistantMessage: 0,
    reasoning: 0,
    functionCall: 0,
    functionCallOutput: 0,
    customToolCall: 0,
    customToolCallOutput: 0,
    webSearch: 0,
    mcpToolEnd: 0,
    patchApplyEnd: 0,
    contextCompaction: 0,
  },
};

for (const record of records) {
  const recordType = record.type || "";
  const payload = record.payload || {};
  const payloadType = payload.type || "";
  inc(report.recordTypes, recordType || "(missing)");
  if (payloadType) inc(report.payloadTypes, recordType + ":" + payloadType);
  if (payload.role) inc(report.roles, payload.role);

  if (recordType === "event_msg") {
    inc(report.eventTypes, payloadType || "(missing)");
    if (payloadType === "user_message") report.visibleRendererChecklist.userMessage++;
    if (payloadType === "agent_message") report.visibleRendererChecklist.assistantMessage++;
    if (payloadType === "mcp_tool_call_end") report.visibleRendererChecklist.mcpToolEnd++;
    if (payloadType === "patch_apply_end") report.visibleRendererChecklist.patchApplyEnd++;
    if (payloadType === "context_compacted") report.visibleRendererChecklist.contextCompaction++;
  }

  if (recordType === "response_item") {
    if (payloadType === "message" && payload.role === "assistant") report.visibleRendererChecklist.assistantMessage++;
    if (payloadType === "message" && payload.role === "user") report.visibleRendererChecklist.userMessage++;
    if (payloadType === "reasoning") report.visibleRendererChecklist.reasoning++;
    if (payloadType === "function_call") {
      inc(report.functionCalls, payload.name || "(missing)");
      report.visibleRendererChecklist.functionCall++;
      if (payload.name === "tool_search") report.visibleRendererChecklist.webSearch++;
    }
    if (payloadType === "function_call_output") report.visibleRendererChecklist.functionCallOutput++;
    if (payloadType === "custom_tool_call") {
      inc(report.customToolCalls, payload.name || "(missing)");
      report.visibleRendererChecklist.customToolCall++;
    }
    if (payloadType === "custom_tool_call_output") report.visibleRendererChecklist.customToolCallOutput++;
    if (payloadType === "tool_search_call" || payloadType === "tool_search_output") {
      report.visibleRendererChecklist.webSearch++;
    }
  }
}

const json = JSON.stringify(report, null, 2);
if (out) {
  writeFileSync(out, json + "\n");
  console.log("wrote " + out);
} else {
  console.log(json);
}
