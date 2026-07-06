#!/usr/bin/env node
//DESCRIPTION: Report fast-ui conversation parity coverage against Codex TUI/app-server protocol and Desktop render markers.
//USAGE: node .agents/scripts/0093-conversation-parity-coverage.mjs [--upstream PATH] [--desktop-assets PATH] [--json PATH] [--md PATH] [--fail-on-critical]
import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import path from "node:path";
import os from "node:os";

const args = parseArgs(process.argv.slice(2));
const repo = process.cwd();
const upstream = path.resolve(args.upstream || process.env.CODEX_UPSTREAM_DIR || path.join(os.homedir(), "stuff/codex"));
const desktopAssets = path.resolve(args["desktop-assets"] || path.join(repo, "extracted/app-asar/webview/assets"));
const jsonOut = args.json || "";
const mdOut = args.md || "";

const CORE_NOTIFICATION_METHODS = new Set([
  "error",
  "thread/started",
  "thread/status/changed",
  "thread/archived",
  "thread/deleted",
  "thread/unarchived",
  "thread/closed",
  "thread/name/updated",
  "thread/goal/updated",
  "thread/goal/cleared",
  "thread/settings/updated",
  "thread/tokenUsage/updated",
  "turn/started",
  "hook/started",
  "turn/completed",
  "hook/completed",
  "turn/diff/updated",
  "turn/plan/updated",
  "item/started",
  "item/autoApprovalReview/started",
  "item/autoApprovalReview/completed",
  "item/completed",
  "rawResponseItem/completed",
  "item/agentMessage/delta",
  "item/plan/delta",
  "command/exec/outputDelta",
  "process/outputDelta",
  "process/exited",
  "item/commandExecution/outputDelta",
  "item/commandExecution/terminalInteraction",
  "item/fileChange/outputDelta",
  "item/fileChange/patchUpdated",
  "serverRequest/resolved",
  "item/mcpToolCall/progress",
  "thread/compacted",
  "model/rerouted",
  "model/verification",
  "turn/moderationMetadata",
  "model/safetyBuffering/updated",
  "warning",
  "guardianWarning",
  "deprecationNotice",
  "configWarning",
  "fuzzyFileSearch/sessionUpdated",
  "fuzzyFileSearch/sessionCompleted",
]);

const FLOW_CHECKS = [
  {
    key: "thread_list_sidebar",
    label: "List threads and hydrate sidebar",
    methods: ["thread/list"],
    source: ["list_threads_via_app_server", "thread_list_params"],
    tests: ["list_threads", "thread/list", "sidebar"],
    critical: true,
  },
  {
    key: "thread_read_switch",
    label: "Read/switch existing thread",
    methods: ["thread/read"],
    source: ["read_thread_via_app_server", "thread_read_params"],
    tests: ["read_thread", "thread/read", "switch"],
    critical: true,
  },
  {
    key: "new_chat_submit",
    label: "Create new chat and submit first prompt",
    methods: ["thread/start", "turn/start"],
    source: ["submit_prompt_via_app_server", "thread_start_params", "turn_start_params"],
    tests: ["thread/start", "turn/start", "new chat", "submit_prompt"],
    critical: true,
  },
  {
    key: "append_existing_thread",
    label: "Append prompt to existing thread",
    methods: ["thread/resume", "turn/start"],
    source: ["resume_thread", "thread_resume_params", "turn_start_params"],
    tests: ["thread/resume", "append", "existing thread"],
    critical: true,
  },
  {
    key: "live_agent_streaming",
    label: "Stream assistant deltas incrementally",
    methods: ["turn/started", "item/agentMessage/delta", "item/completed", "turn/completed"],
    source: ["apply_live_stream_frames_to_snapshot", "append_live_agent_delta"],
    tests: ["item/agentMessage/delta", "partial", "live_stream"],
    critical: true,
  },
  {
    key: "stream_refresh_reconnect",
    label: "Refresh/switch while stream is active",
    methods: ["thread/read", "turn/started", "item/agentMessage/delta"],
    source: ["refresh_for_live_turn", "live_stream_refresh_plan"],
    tests: ["refresh", "switch", "live_stream"],
    critical: true,
  },
  {
    key: "turn_steer",
    label: "Steer active turn",
    methods: ["turn/steer"],
    source: ["steer_turn", "turn_steer_params"],
    tests: ["turn/steer", "steer"],
    critical: true,
  },
  {
    key: "turn_interrupt",
    label: "Stop active turn",
    methods: ["turn/interrupt"],
    source: ["interrupt_turn", "turn_interrupt_params"],
    tests: ["turn/interrupt", "interrupt", "stop"],
    critical: true,
  },
  {
    key: "command_approval",
    label: "Command approval request and cleanup",
    methods: ["item/commandExecution/requestApproval", "serverRequest/resolved"],
    source: ["CommandApproval", "pending_request_from_frame", "pending_request_response_payload"],
    tests: ["item/commandExecution/requestApproval", "serverRequest/resolved", "ApprovalDecision"],
    critical: true,
  },
  {
    key: "file_change_approval",
    label: "File-change approval request and cleanup",
    methods: ["item/fileChange/requestApproval", "serverRequest/resolved"],
    source: ["FileChangeApproval", "pending_request_from_frame", "pending_request_response_payload"],
    tests: ["item/fileChange/requestApproval", "serverRequest/resolved", "FileChangeApproval"],
    critical: true,
  },
  {
    key: "user_input_request",
    label: "Request user input",
    methods: ["item/tool/requestUserInput", "serverRequest/resolved"],
    source: ["RequestUserInput", "pending_user_input_answer_map"],
    tests: ["item/tool/requestUserInput", "RequestUserInput", "serverRequest/resolved"],
    critical: true,
  },
  {
    key: "thread_status_notifications",
    label: "Thread status/name/list reconciliation",
    methods: ["thread/status/changed", "thread/name/updated", "thread/archived", "thread/deleted"],
    source: ["thread/status/changed", "thread/name/updated", "thread/archived", "thread/deleted"],
    tests: ["thread/status/changed", "thread/name/updated", "thread/archived"],
    critical: true,
  },
  {
    key: "command_output_stream",
    label: "Command/terminal output streaming",
    methods: ["item/commandExecution/outputDelta", "item/commandExecution/terminalInteraction"],
    source: ["CommandExecView", "terminalInteraction", "outputDelta"],
    tests: ["item/commandExecution/outputDelta", "terminalInteraction", "CommandExecView"],
    critical: false,
  },
  {
    key: "file_change_stream",
    label: "Patch/file-change streaming",
    methods: ["item/fileChange/outputDelta", "item/fileChange/patchUpdated"],
    source: ["FileChangeView", "item/fileChange/patchUpdated"],
    tests: ["item/fileChange/outputDelta", "item/fileChange/patchUpdated", "FileChangeView"],
    critical: false,
  },
  {
    key: "reasoning_and_plan_stream",
    label: "Reasoning and plan streaming",
    methods: ["item/reasoning/textDelta", "item/reasoning/summaryTextDelta", "item/plan/delta"],
    source: ["ReasoningView", "PlanView", "item/plan/delta"],
    tests: ["Reasoning", "Plan", "item/plan/delta"],
    critical: false,
  },
  {
    key: "mcp_dynamic_tool_progress",
    label: "MCP/dynamic tool progress",
    methods: ["item/mcpToolCall/progress", "item/tool/call"],
    source: ["McpToolCall", "DynamicToolCall", "item/mcpToolCall/progress"],
    tests: ["McpToolCall", "DynamicToolCall", "item/mcpToolCall/progress"],
    critical: false,
  },
  {
    key: "lifecycle_notices",
    label: "Model change, compact, warning lifecycle notices",
    methods: ["thread/compacted", "model/rerouted", "model/verification", "warning", "guardianWarning", "configWarning"],
    source: ["ContextCompaction", "LifecycleNotice", "model/rerouted", "warning"],
    tests: ["ContextCompaction", "LifecycleNotice", "model/rerouted", "warning"],
    critical: false,
  },
  {
    key: "archive_unarchive",
    label: "Archive and unarchive recovery",
    methods: ["thread/archive", "thread/unarchive", "thread/archived", "thread/unarchived"],
    source: ["archive_thread", "thread_archive_params", "thread/unarchive", "is archived"],
    tests: ["thread/archive", "thread/unarchive", "archived"],
    critical: false,
  },
];

const DESKTOP_MARKERS = [
  { key: "thinking_status", label: "Thinking status", desktop: ["Thinking"], source: ["Thinking"], tests: ["Thinking"] },
  { key: "worked_for_separator", label: "Worked for final separator", desktop: ["Worked for"], source: ["Worked for"], tests: ["Worked for"] },
  { key: "model_changed", label: "Model changed lifecycle notice", desktop: ["Model changed"], source: ["Model changed", "model"], tests: ["Model changed"] },
  { key: "auto_compact", label: "Auto compact / compacted context", desktop: ["compacted", "Compacted"], source: ["ContextCompaction", "compact"], tests: ["ContextCompaction"] },
  { key: "searching_code", label: "Searching code live status", desktop: ["Searching code"], source: ["Searching code"], tests: ["Searching code"] },
  { key: "steered_conversation", label: "Steered conversation notice", desktop: ["Steered conversation"], source: ["Steered conversation", "turn/steer"], tests: ["Steered conversation", "turn/steer"] },
  { key: "created_agent", label: "Created agent status", desktop: ["Created agent"], source: ["Created agent", "SubAgentActivity", "CollabAgent"], tests: ["Created agent", "SubAgentActivity", "CollabAgent"] },
  { key: "command_ran", label: "Ran command block", desktop: ["Ran "], source: ["Ran ", "CommandExecView"], tests: ["Ran ", "CommandExecView"] },
  { key: "file_change_stack", label: "File change resource/diff stack", desktop: ["thread-diff-virtualized", "Edited", "Created"], source: ["FileChangeView", "diff"], tests: ["FileChangeView", "FileChange"] },
  { key: "long_prompt_show_more", label: "Long prompt show more", desktop: ["Show more"], source: ["Show more"], tests: ["Show more"] },
  { key: "terminal_interaction", label: "Terminal-like command output", desktop: ["terminalInteraction", "CommandExecution"], source: ["terminalInteraction", "terminal_preview"], tests: ["terminalInteraction", "terminal_preview"] },
];

const UPSTREAM_PROTOCOL_REF =
  "https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server-protocol/src/protocol/common.rs";

const CLIENT_REQUEST_OUT_OF_SCOPE = new Map([
  ["thread/fork", scopeNote("thread-management control not exposed by the conversation surface", `${UPSTREAM_PROTOCOL_REF}#L488-L492`)],
  ["thread/increment_elicitation", scopeNote("external elicitation timeout accounting helper", `${UPSTREAM_PROTOCOL_REF}#L502-L515`)],
  ["thread/decrement_elicitation", scopeNote("external elicitation timeout accounting helper", `${UPSTREAM_PROTOCOL_REF}#L516-L522`)],
  ["thread/memoryMode/set", scopeNote("experimental memory-mode setting, not a conversation render/control path", `${UPSTREAM_PROTOCOL_REF}#L561-L565`)],
  ["thread/shellCommand", scopeNote("explicit shell-command control, not needed for rendered conversation parity", `${UPSTREAM_PROTOCOL_REF}#L582-L586`)],
  ["thread/approveGuardianDeniedAction", scopeNote("guardian escalation control outside the normal approval request path", `${UPSTREAM_PROTOCOL_REF}#L587-L591`)],
  ["thread/backgroundTerminals/clean", scopeNote("experimental background-terminal management surface", `${UPSTREAM_PROTOCOL_REF}#L592-L597`)],
  ["thread/backgroundTerminals/list", scopeNote("experimental background-terminal management surface", `${UPSTREAM_PROTOCOL_REF}#L598-L603`)],
  ["thread/backgroundTerminals/terminate", scopeNote("experimental background-terminal management surface", `${UPSTREAM_PROTOCOL_REF}#L604-L609`)],
  ["thread/rollback", scopeNote("checkpoint rollback control not exposed by the current conversation UI", `${UPSTREAM_PROTOCOL_REF}#L610-L614`)],
  ["thread/inject_items", scopeNote("history mutation/debug hook, not a user conversation control", `${UPSTREAM_PROTOCOL_REF}#L651-L656`)],
  ["thread/realtime/start", scopeNote("experimental realtime/audio surface", `${UPSTREAM_PROTOCOL_REF}#L816-L821`)],
  ["thread/realtime/appendAudio", scopeNote("experimental realtime/audio surface", `${UPSTREAM_PROTOCOL_REF}#L822-L827`)],
  ["thread/realtime/appendText", scopeNote("experimental realtime/audio surface", `${UPSTREAM_PROTOCOL_REF}#L828-L833`)],
  ["thread/realtime/appendSpeech", scopeNote("experimental realtime/audio surface", `${UPSTREAM_PROTOCOL_REF}#L834-L839`)],
  ["thread/realtime/stop", scopeNote("experimental realtime/audio surface", `${UPSTREAM_PROTOCOL_REF}#L840-L845`)],
  ["thread/realtime/listVoices", scopeNote("experimental realtime/audio surface", `${UPSTREAM_PROTOCOL_REF}#L846-L850`)],
]);

const SERVER_REQUEST_OUT_OF_SCOPE = new Map([
  ["account/chatgptAuthTokens/refresh", scopeNote("host-auth token refresh, not a conversation UI request", `${UPSTREAM_PROTOCOL_REF}#L1492-L1496`)],
  ["attestation/generate", scopeNote("host attestation service request, not a conversation UI request", `${UPSTREAM_PROTOCOL_REF}#L1498-L1502`)],
  ["currentTime/read", scopeNote("external client clock hook, not a conversation UI request", `${UPSTREAM_PROTOCOL_REF}#L1505-L1509`)],
]);

const upstreamCommon = readRequired(path.join(upstream, "codex-rs/app-server-protocol/src/protocol/common.rs"));
const upstreamItem = readRequired(path.join(upstream, "codex-rs/app-server-protocol/src/protocol/v2/item.rs"));
const fastTypes = readRequired(path.join(repo, "src/types.rs"));
const fastRender = readRequired(path.join(repo, "src/render/mod.rs"));
const fastMain = readRequired(path.join(repo, "src/main.rs"));
const fastReasoning = readOptional(path.join(repo, "src/render/reasoning.rs"));
const fastSourceFiles = listFiles(path.join(repo, "src"), (file) => file.endsWith(".rs") && !file.endsWith("_test.rs"));
const fastTestFiles = listFiles(path.join(repo, "src"), (file) => file.endsWith("_test.rs"));
const agentScriptFiles = listFiles(path.join(repo, ".agents/scripts"), (file) => file.endsWith(".sh") || file.endsWith(".py") || file.endsWith(".mjs"));
const fastSourceText = fastSourceFiles.map(readRequired).join("\n");
const fastRustTestText = fastTestFiles.map(readRequired).join("\n");
const fastTestText = [fastRustTestText, ...agentScriptFiles.map(readRequired)].join("\n");
const desktopText = readDesktopText(desktopAssets);

const upstreamClientRequests = extractWireMethods(extractMacroBlock(upstreamCommon, "client_request_definitions!"));
const upstreamServerRequests = extractWireMethods(extractMacroBlock(upstreamCommon, "server_request_definitions!"));
const upstreamNotifications = extractWireMethods(extractMacroBlock(upstreamCommon, "server_notification_definitions!"));
const upstreamItems = extractEnumVariants(upstreamItem, "ThreadItem");
const fastItems = extractEnumVariants(fastTypes, "ThreadItem");
const renderedItems = [...new Set([...fastRender.matchAll(/ThreadItem::([A-Za-z0-9_]+)/g)].map((m) => m[1]))].sort();

const localAppliesBody = extractFunctionBody(fastMain, "live_stream_frame_applies_locally");
const reducerBody = [
  extractFunctionBody(fastMain, "apply_live_stream_frames_to_snapshot"),
  extractFunctionBody(fastMain, "apply_live_stream_frame_to_snapshot"),
].join("\n");
const localAppliesMethods = extractQuotedMethods(localAppliesBody);
const reducerMethods = extractQuotedMethods(reducerBody);
const claimedLocalButNotApplied = localAppliesMethods
  .filter((method) => !reducerMethods.includes(method))
  .filter((method) => method !== "item/updated")
  .sort();

const protocolNotifications = upstreamNotifications
  .filter((entry) => CORE_NOTIFICATION_METHODS.has(entry.method))
  .map((entry) => {
    const implemented = hasAny(fastSourceText, [entry.method]);
    const tested = hasAny(fastTestText, [entry.method]);
    const claimedLocal = localAppliesMethods.includes(entry.method);
    const reducerApplied = reducerMethods.includes(entry.method);
    const critical = CORE_NOTIFICATION_METHODS.has(entry.method) && /^(error|thread\/status|thread\/name|thread\/archived|thread\/deleted|turn|item\/agentMessage|item\/completed|serverRequest)/.test(entry.method);
    return {
      variant: entry.variant,
      method: entry.method,
      implemented,
      tested,
      claimedLocal,
      reducerApplied,
      critical,
      status: coverageStatus({ implemented, tested, critical }),
    };
  });

const threadItems = [...new Set([...upstreamItems, ...fastItems])].sort().map((variant) => {
  const upstreamPresent = upstreamItems.includes(variant);
  const fastModel = fastItems.includes(variant);
  const rendered = renderedItems.includes(variant);
  const tested = hasAny(fastTestText, [`ThreadItem::${variant}`, `"${lowerFirst(variant)}"`, variant]);
  const stub = variant === "Reasoning" && isEmptyReasoningRenderer(extractFunctionBody(fastReasoning, "ReasoningView"));
  const localOnly = !upstreamPresent && fastModel;
  return {
    variant,
    upstreamPresent,
    fastModel,
    rendered,
    tested,
    stub,
    localOnly,
    status: localOnly
      ? "local-only"
      : !fastModel
        ? "missing-model"
        : !rendered
          ? "missing-render"
          : stub
            ? "stub-render"
            : tested
              ? "covered"
              : "implemented-untested",
  };
});

const flows = FLOW_CHECKS.map((flow) => {
  const methodHits = flow.methods.filter((method) => hasAny(fastSourceText, [method]));
  const sourceHits = flow.source.filter((needle) => hasAny(fastSourceText, [needle]));
  const testHits = flow.tests.filter((needle) => hasAny(fastTestText, [needle]));
  const requiredHits = [...new Set([...methodHits, ...sourceHits])];
  const implemented = flow.methods.every((method) => hasAny(fastSourceText, [method])) || sourceHits.length >= Math.max(1, Math.ceil(flow.source.length / 2));
  const tested = testHits.length > 0;
  return {
    key: flow.key,
    label: flow.label,
    critical: flow.critical,
    methods: flow.methods,
    implemented,
    tested,
    methodHits,
    sourceHits,
    testHits,
    missingMethods: flow.methods.filter((method) => !methodHits.includes(method)),
    status: coverageStatus({ implemented, tested, critical: flow.critical }),
    signal: requiredHits.length + testHits.length,
  };
});

const desktopMarkers = DESKTOP_MARKERS.map((marker) => {
  const desktopHit = hasAny(desktopText, marker.desktop);
  const sourceHit = hasAny(fastSourceText, marker.source);
  const testHit = hasAny(fastTestText, marker.tests);
  return {
    key: marker.key,
    label: marker.label,
    desktopHit,
    sourceHit,
    testHit,
    status: desktopHit
      ? sourceHit && testHit
        ? "covered"
        : sourceHit
          ? "implemented-untested"
          : "desktop-only"
      : sourceHit
        ? "fast-ui-only"
        : "not-found",
  };
});

const requestCoverage = upstreamClientRequests
  .filter((entry) => /^thread\/|^turn\//.test(entry.method))
  .map((entry) => {
    const probes = requestProbes(entry);
    const implemented = hasAny(fastSourceText, probes);
    const tested = hasAny(fastRustTestText, probes);
    const scope = CLIENT_REQUEST_OUT_OF_SCOPE.get(entry.method);
    return {
      variant: entry.variant,
      method: entry.method,
      implemented,
      tested,
      probes,
      scope: scope ? "out-of-scope" : "conversation",
      reason: scope?.reason || "",
      upstreamRef: scope?.upstreamRef || "",
      status: scope ? "out-of-scope" : coverageStatus({ implemented, tested, critical: true }),
    };
  });

const serverRequestCoverage = upstreamServerRequests.map((entry) => {
  const probes = requestProbes(entry);
  const implemented = hasAny(fastSourceText, probes);
  const tested = hasAny(fastRustTestText, probes);
  const scope = SERVER_REQUEST_OUT_OF_SCOPE.get(entry.method);
  return {
    variant: entry.variant,
    method: entry.method,
    implemented,
    tested,
    probes,
    scope: scope ? "out-of-scope" : "conversation",
    reason: scope?.reason || "",
    upstreamRef: scope?.upstreamRef || "",
    status: scope ? "out-of-scope" : coverageStatus({ implemented, tested, critical: true }),
  };
});

const gaps = [
  ...flows
    .filter((flow) => flow.status !== "covered")
    .map((flow) => ({ section: "flows", key: flow.key, status: flow.status, critical: flow.critical, label: flow.label })),
  ...protocolNotifications
    .filter((item) => item.critical && item.status !== "covered")
    .map((item) => ({ section: "notifications", key: item.method, status: item.status, critical: item.critical, label: item.variant })),
  ...threadItems
    .filter((item) => item.upstreamPresent && item.status !== "covered")
    .map((item) => ({ section: "threadItems", key: item.variant, status: item.status, critical: false, label: item.variant })),
  ...desktopMarkers
    .filter((item) => item.desktopHit && item.status !== "covered")
    .map((item) => ({ section: "desktopMarkers", key: item.key, status: item.status, critical: false, label: item.label })),
  ...claimedLocalButNotApplied.map((method) => ({
    section: "streamReducer",
    key: method,
    status: "claimed-local-but-not-reduced",
    critical: CORE_NOTIFICATION_METHODS.has(method),
    label: method,
  })),
  ...requestCoverage
    .filter((item) => item.scope === "conversation" && item.status !== "covered")
    .map((item) => ({ section: "clientRequests", key: item.method, status: item.status, critical: true, label: item.variant })),
  ...serverRequestCoverage
    .filter((item) => item.scope === "conversation" && item.status !== "covered")
    .map((item) => ({ section: "serverRequests", key: item.method, status: item.status, critical: true, label: item.variant })),
];

const report = {
  generatedAt: new Date().toISOString(),
  inputs: {
    repo,
    upstream,
    desktopAssets,
    fastSourceFiles: fastSourceFiles.length,
    fastTestFiles: fastTestFiles.length,
    agentScriptFiles: agentScriptFiles.length,
  },
  summary: {
    flows: summarize(flows),
    protocolNotifications: summarize(protocolNotifications),
    threadItems: summarize(threadItems.filter((item) => item.upstreamPresent)),
    desktopMarkers: summarize(desktopMarkers.filter((item) => item.desktopHit)),
    requestCoverage: summarize(requestCoverage.filter((item) => item.scope === "conversation")),
    serverRequestCoverage: summarize(serverRequestCoverage.filter((item) => item.scope === "conversation")),
    clientRequestsOutOfScope: requestCoverage.filter((item) => item.scope === "out-of-scope").length,
    serverRequestsOutOfScope: serverRequestCoverage.filter((item) => item.scope === "out-of-scope").length,
    claimedLocalButNotApplied: claimedLocalButNotApplied.length,
    criticalGaps: gaps.filter((gap) => gap.critical).length,
    gaps: gaps.length,
  },
  flows,
  protocolNotifications,
  requestCoverage,
  serverRequestCoverage,
  threadItems,
  desktopMarkers,
  streamReducerConsistency: {
    localAppliesMethods,
    reducerMethods,
    claimedLocalButNotApplied,
  },
  gaps,
};

if (jsonOut) {
  writeFileSync(jsonOut, JSON.stringify(report, null, 2) + "\n");
}
if (mdOut) {
  writeFileSync(mdOut, renderMarkdown(report));
}

printSummary(report);

if (args["fail-on-critical"] && report.summary.criticalGaps > 0) {
  process.exit(1);
}

function parseArgs(argv) {
  const parsed = {};
  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    if (!arg.startsWith("--")) continue;
    const key = arg.slice(2);
    const next = argv[i + 1];
    if (!next || next.startsWith("--")) {
      parsed[key] = true;
    } else {
      parsed[key] = next;
      i++;
    }
  }
  return parsed;
}

function readRequired(file) {
  return readFileSync(file, "utf8");
}

function readOptional(file) {
  return existsSync(file) ? readFileSync(file, "utf8") : "";
}

function listFiles(dir, predicate) {
  if (!existsSync(dir)) return [];
  const out = [];
  const stack = [dir];
  while (stack.length) {
    const current = stack.pop();
    for (const entry of readdirSync(current)) {
      if (entry === "target" || entry === ".git" || entry === "node_modules") continue;
      const full = path.join(current, entry);
      const st = statSync(full);
      if (st.isDirectory()) {
        stack.push(full);
      } else if (predicate(full)) {
        out.push(full);
      }
    }
  }
  return out.sort();
}

function extractMacroBlock(source, marker) {
  const start = source.indexOf(marker);
  if (start < 0) return "";
  const open = source.indexOf("{", start);
  if (open < 0) return "";
  let depth = 0;
  for (let i = open; i < source.length; i++) {
    const ch = source[i];
    if (ch === "{") depth++;
    if (ch === "}") {
      depth--;
      if (depth === 0) return source.slice(open + 1, i);
    }
  }
  return source.slice(open + 1);
}

function extractWireMethods(block) {
  const entries = [];
  for (const match of block.matchAll(/([A-Za-z][A-Za-z0-9_]*)\s*=>\s*"([^"]+)"/g)) {
    entries.push({ variant: match[1], method: match[2] });
  }
  return entries;
}

function extractEnumVariants(source, enumName) {
  const block = extractNamedBlock(source, `pub enum ${enumName}`);
  const variants = [];
  for (const match of block.matchAll(/^\s{4}([A-Z][A-Za-z0-9_]*)\s*(?:\{|,)/gm)) {
    variants.push(match[1]);
  }
  return [...new Set(variants)].sort();
}

function extractNamedBlock(source, marker) {
  const start = source.indexOf(marker);
  if (start < 0) return "";
  const open = source.indexOf("{", start);
  if (open < 0) return "";
  let depth = 0;
  for (let i = open; i < source.length; i++) {
    const ch = source[i];
    if (ch === "{") depth++;
    if (ch === "}") {
      depth--;
      if (depth === 0) return source.slice(open + 1, i);
    }
  }
  return source.slice(open + 1);
}

function extractFunctionBody(source, name) {
  const re = new RegExp(`fn\\s+${name}\\s*\\(`);
  const match = re.exec(source);
  if (!match) return "";
  const open = source.indexOf("{", match.index);
  if (open < 0) return "";
  let depth = 0;
  for (let i = open; i < source.length; i++) {
    const ch = source[i];
    if (ch === "{") depth++;
    if (ch === "}") {
      depth--;
      if (depth === 0) return source.slice(open + 1, i);
    }
  }
  return source.slice(open + 1);
}

function extractQuotedMethods(source) {
  return [...new Set([...source.matchAll(/"([A-Za-z0-9_./-]+\/[A-Za-z0-9_./-]+|error|warning|guardianWarning|deprecationNotice|configWarning)"/g)].map((m) => m[1]))].sort();
}

function requestProbes(entry) {
  const symbol = methodToSnake(entry.method);
  return [...new Set([
    entry.method,
    entry.variant,
    symbol,
    `${symbol}_params`,
    `${symbol}_via_app_server`,
    lowerFirst(entry.variant),
  ])];
}

function methodToSnake(method) {
  return method
    .replace(/([a-z0-9])([A-Z])/g, "$1_$2")
    .replace(/[^A-Za-z0-9]+/g, "_")
    .replace(/^_+|_+$/g, "")
    .toLowerCase();
}

function scopeNote(reason, upstreamRef) {
  return { reason, upstreamRef };
}

function isEmptyReasoningRenderer(body) {
  const trimmed = body.trim();
  if (!trimmed) return true;
  return /rsx!\s*{\s*}/.test(trimmed) && !/rsx!\s*{\s*[^}\s]/.test(trimmed);
}

function readDesktopText(dir) {
  if (!existsSync(dir)) return "";
  const files = listFiles(dir, (file) => {
    const base = path.basename(file);
    return file.endsWith(".js") && /(conversation|thread|remote-conversation|local-conversation|new-thread|onboarding|worktree-init|composer|pending-request|app-initial~app-main)/.test(base);
  });
  return files.map((file) => {
    try {
      return readFileSync(file, "utf8");
    } catch {
      return "";
    }
  }).join("\n");
}

function hasAny(text, needles) {
  return needles.some((needle) => text.includes(needle));
}

function coverageStatus({ implemented, tested, critical }) {
  if (implemented && tested) return "covered";
  if (implemented) return critical ? "implemented-untested" : "implemented-untested";
  return "missing";
}

function summarize(items) {
  const total = items.length;
  const covered = items.filter((item) => item.status === "covered" || (item.implemented && item.tested)).length;
  const implemented = items.filter((item) => item.implemented || item.fastModel || item.sourceHit || item.rendered).length;
  return {
    total,
    covered,
    implemented,
    percentCovered: total ? Math.round((covered / total) * 1000) / 10 : 100,
    percentImplemented: total ? Math.round((implemented / total) * 1000) / 10 : 100,
  };
}

function lowerFirst(value) {
  return value ? value[0].toLowerCase() + value.slice(1) : value;
}

function printSummary(report) {
  console.log("conversation parity coverage");
  console.log(`  flows: ${pct(report.summary.flows)} (${report.summary.flows.covered}/${report.summary.flows.total} covered)`);
  console.log(`  protocol notifications: ${pct(report.summary.protocolNotifications)} (${report.summary.protocolNotifications.covered}/${report.summary.protocolNotifications.total} covered)`);
  console.log(`  thread items: ${pct(report.summary.threadItems)} (${report.summary.threadItems.covered}/${report.summary.threadItems.total} covered)`);
  console.log(`  desktop markers: ${pct(report.summary.desktopMarkers)} (${report.summary.desktopMarkers.covered}/${report.summary.desktopMarkers.total} covered)`);
  console.log(`  client requests: ${pct(report.summary.requestCoverage)} (${report.summary.requestCoverage.covered}/${report.summary.requestCoverage.total} conversation-scoped covered, ${report.summary.clientRequestsOutOfScope} out of scope)`);
  console.log(`  server requests: ${pct(report.summary.serverRequestCoverage)} (${report.summary.serverRequestCoverage.covered}/${report.summary.serverRequestCoverage.total} conversation-scoped covered, ${report.summary.serverRequestsOutOfScope} out of scope)`);
  console.log(`  critical gaps: ${report.summary.criticalGaps}`);
  if (report.streamReducerConsistency.claimedLocalButNotApplied.length) {
    console.log("  claimed local stream frames not reduced:");
    for (const method of report.streamReducerConsistency.claimedLocalButNotApplied) {
      console.log(`    - ${method}`);
    }
  }
  if (jsonOut) console.log(`  wrote ${jsonOut}`);
  if (mdOut) console.log(`  wrote ${mdOut}`);
}

function pct(summary) {
  return `${summary.percentCovered}%`;
}

function renderMarkdown(report) {
  const lines = [];
  lines.push("# Conversation Parity Coverage");
  lines.push("");
  lines.push(`Generated: ${report.generatedAt}`);
  lines.push("");
  lines.push("## Summary");
  lines.push("");
  lines.push("| Section | Covered | Implemented | Total | Covered % |");
  lines.push("|---|---:|---:|---:|---:|");
  for (const [label, summary] of [
    ["Flows", report.summary.flows],
    ["Protocol notifications", report.summary.protocolNotifications],
    ["Thread items", report.summary.threadItems],
    ["Desktop markers", report.summary.desktopMarkers],
    ["Client requests (conversation scope)", report.summary.requestCoverage],
    ["Server requests (conversation scope)", report.summary.serverRequestCoverage],
  ]) {
    lines.push(`| ${label} | ${summary.covered} | ${summary.implemented} | ${summary.total} | ${summary.percentCovered}% |`);
  }
  lines.push("");
  lines.push(`Client requests out of scope: ${report.summary.clientRequestsOutOfScope}`);
  lines.push(`Server requests out of scope: ${report.summary.serverRequestsOutOfScope}`);
  lines.push("");
  lines.push(`Critical gaps: ${report.summary.criticalGaps}`);
  lines.push("");
  lines.push("## Critical Gaps");
  lines.push("");
  const critical = report.gaps.filter((gap) => gap.critical);
  if (critical.length === 0) {
    lines.push("None.");
  } else {
    for (const gap of critical) {
      lines.push(`- ${gap.section}: ${gap.key} (${gap.status}) - ${gap.label}`);
    }
  }
  lines.push("");
  lines.push("## Stream Reducer Consistency");
  lines.push("");
  if (report.streamReducerConsistency.claimedLocalButNotApplied.length === 0) {
    lines.push("No local-stream claims missing reducer support.");
  } else {
    for (const method of report.streamReducerConsistency.claimedLocalButNotApplied) {
      lines.push(`- ${method}`);
    }
  }
  lines.push("");
  lines.push("## Flow Matrix");
  lines.push("");
  lines.push("| Flow | Status | Implemented | Tested | Missing methods |");
  lines.push("|---|---|---:|---:|---|");
  for (const flow of report.flows) {
    lines.push(`| ${flow.label} | ${flow.status} | ${flow.implemented ? "yes" : "no"} | ${flow.tested ? "yes" : "no"} | ${flow.missingMethods.join(", ") || "-"} |`);
  }
  lines.push("");
  lines.push("## Thread Item Matrix");
  lines.push("");
  lines.push("| Item | Status | Model | Render | Test | Stub |");
  lines.push("|---|---|---:|---:|---:|---:|");
  for (const item of report.threadItems) {
    if (!item.upstreamPresent) continue;
    lines.push(`| ${item.variant} | ${item.status} | ${item.fastModel ? "yes" : "no"} | ${item.rendered ? "yes" : "no"} | ${item.tested ? "yes" : "no"} | ${item.stub ? "yes" : "no"} |`);
  }
  lines.push("");
  lines.push("## Client Request Matrix");
  lines.push("");
  lines.push("| Method | Status | Scope | Implemented | Tested | Reason |");
  lines.push("|---|---|---|---:|---:|---|");
  for (const item of report.requestCoverage) {
    lines.push(`| ${item.method} | ${item.status} | ${item.scope} | ${item.implemented ? "yes" : "no"} | ${item.tested ? "yes" : "no"} | ${item.reason || "-"} |`);
  }
  lines.push("");
  lines.push("## Server Request Matrix");
  lines.push("");
  lines.push("| Method | Status | Scope | Implemented | Tested | Reason |");
  lines.push("|---|---|---|---:|---:|---|");
  for (const item of report.serverRequestCoverage) {
    lines.push(`| ${item.method} | ${item.status} | ${item.scope} | ${item.implemented ? "yes" : "no"} | ${item.tested ? "yes" : "no"} | ${item.reason || "-"} |`);
  }
  lines.push("");
  lines.push("## Out-of-Scope Request References");
  lines.push("");
  const scopedOut = [...report.requestCoverage, ...report.serverRequestCoverage].filter((item) => item.scope === "out-of-scope");
  if (scopedOut.length === 0) {
    lines.push("None.");
  } else {
    for (const item of scopedOut) {
      lines.push(`- ${item.method}: ${item.reason} (${item.upstreamRef})`);
    }
  }
  lines.push("");
  return lines.join("\n") + "\n";
}
