#!/usr/bin/env node
import { readFileSync, writeFileSync } from "node:fs";
import { basename } from "node:path";

const [, , inputPath, outPrefix = "docs/codex-session-export"] = process.argv;

if (!inputPath) {
  console.error("Usage: node .agents/scripts/0004-export-codex-session.mjs <session.jsonl> [out-prefix]");
  process.exit(2);
}

const stripInstructionTags = (value) => String(value ?? "")
  .replace(/<permissions instructions>[\s\S]*?<\/permissions instructions>/gi, "")
  .replace(/<app-context>[\s\S]*?<\/app-context>/gi, "")
  .replace(/<skills_instructions>[\s\S]*?<\/skills_instructions>/gi, "")
  .replace(/<plugins_instructions>[\s\S]*?<\/plugins_instructions>/gi, "")
  .replace(/<collaboration_mode>[\s\S]*?<\/collaboration_mode>/gi, "")
  .replace(/<personality_spec>[\s\S]*?<\/personality_spec>/gi, "")
  .replace(/<environment_context>[\s\S]*?<\/environment_context>/gi, "")
  .replace(/<INSTRUCTIONS>[\s\S]*?<\/INSTRUCTIONS>/gi, "")
  .replace(/<\/?[a-z][a-z0-9_-]*(?:\s[^>]*)?>/gi, "")
  .trim();

const pretty = (value) => {
  if (value == null || value === "") return "";
  if (typeof value === "string") return value;
  try {
    return JSON.stringify(value, null, 2);
  } catch {
    return String(value);
  }
};

const contentText = (content) => {
  if (!Array.isArray(content)) return stripInstructionTags(typeof content === "string" ? content : pretty(content));
  return stripInstructionTags(content.map((part) => {
    if (!part) return "";
    if (typeof part === "string") return part;
    return part.text || part.content || part.summary || part.transcript || "";
  }).filter(Boolean).join("\n\n"));
};

const parseMaybeJson = (value) => {
  if (typeof value !== "string") return value;
  try {
    return JSON.parse(value);
  } catch {
    return value;
  }
};

const records = readFileSync(inputPath, "utf8")
  .split(/\n+/)
  .filter(Boolean)
  .map((line, index) => {
    try {
      return JSON.parse(line);
    } catch (error) {
      return { type: "parse_error", payload: { index, error: String(error), line } };
    }
  });

const stats = {
  source: inputPath,
  file: basename(inputPath),
  records: records.length,
  byRecordType: {},
  byPayloadType: {},
  visible: {
    userMessages: 0,
    assistantMessages: 0,
    reasoning: 0,
    toolCalls: 0,
    toolOutputs: 0,
    customToolRecords: 0,
    toolSearchRecords: 0,
  },
};

const lines = [`# Codex Session Export`, "", `Source: ${inputPath}`, ""];
let currentRole = "";

for (const record of records) {
  const payload = record.payload && typeof record.payload === "object" ? record.payload : {};
  stats.byRecordType[record.type || "unknown"] = (stats.byRecordType[record.type || "unknown"] || 0) + 1;
  const payloadType = payload.type || payload.role || record.type || "unknown";
  stats.byPayloadType[payloadType] = (stats.byPayloadType[payloadType] || 0) + 1;

  if (record.type === "event_msg" && payload.type === "user_message") {
    const text = stripInstructionTags(payload.message || payload.text || "");
    if (!text) continue;
    currentRole = "user";
    stats.visible.userMessages += 1;
    lines.push("## User", "", text, "");
    continue;
  }

  if (record.type === "event_msg" && payload.type === "agent_message") {
    const text = stripInstructionTags(payload.message || payload.text || "");
    if (!text) continue;
    currentRole = "assistant";
    stats.visible.assistantMessages += 1;
    lines.push("## Assistant", "", text, "");
    continue;
  }

  if (record.type !== "response_item") continue;

  if (payload.type === "message") continue;

  if (payload.type === "reasoning") {
    const text = stripInstructionTags(contentText(payload.summary) || contentText(payload.content));
    if (!text || text === "(reasoning content unavailable)") continue;
    currentRole = "reasoning";
    stats.visible.reasoning += 1;
    lines.push("### Thinking", "", text, "");
    continue;
  }

  if (payload.type === "function_call") {
    const args = parseMaybeJson(payload.arguments);
    stats.visible.toolCalls += 1;
    const title = payload.name === "exec_command" ? "Run command" : `Tool call: ${payload.name || payload.type}`;
    lines.push("### " + title, "");
    if (args?.cmd) {
      lines.push("```bash", args.cmd, "```", "");
    } else {
      lines.push("```json", pretty(args), "```", "");
    }
    continue;
  }

  if (payload.type === "function_call_output") {
    const output = parseMaybeJson(payload.output);
    stats.visible.toolOutputs += 1;
    lines.push("### Tool output", "", "```text", pretty(output).slice(0, 12000), "```", "");
    continue;
  }

  if (payload.type === "custom_tool_call" || payload.type === "custom_tool_call_output") {
    stats.visible.customToolRecords += 1;
    lines.push("### Custom tool", "", "```json", pretty(payload).slice(0, 12000), "```", "");
    continue;
  }

  if (payload.type === "tool_search_call" || payload.type === "tool_search_output") {
    stats.visible.toolSearchRecords += 1;
    lines.push("### Tool search", "", "```json", pretty(payload).slice(0, 12000), "```", "");
    continue;
  }

}

writeFileSync(`${outPrefix}.md`, lines.join("\n"));
writeFileSync(`${outPrefix}.stats.json`, JSON.stringify(stats, null, 2));
writeFileSync(`${outPrefix}.records.json`, JSON.stringify({ records }, null, 2));

console.log(JSON.stringify({
  markdown: `${outPrefix}.md`,
  stats: `${outPrefix}.stats.json`,
  records: `${outPrefix}.records.json`,
  visible: stats.visible,
  records: stats.records,
}, null, 2));
