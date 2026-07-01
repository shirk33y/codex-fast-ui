#!/usr/bin/env node
// Browserless rendering audit — compares our render spec against real Codex HTML.
// Usage: node .agents/scripts/0009-audit-rendering.mjs [--fix]
//
// Pass --fix to auto-generate agnostic rendering-spec.json from the scroll dump.

import { readFileSync, writeFileSync, existsSync } from "node:fs";

const SCROLL_DUMP = ".agents/artifacts/0012-codex-conversation-scroll-dump.html";
const SPEC_FILE = ".agents/plans/rendering-spec.json";
const REPORT_FILE = ".tmp/rendering-audit-report.json";

// ── 1. Extract reference patterns from real Codex scroll dump ──────────

function extractSpec(html) {
  const spec = {
    // Component counts in the real rendering
    counts: {},
    // Known structural patterns for each component type
    components: {},
    // CSS custom properties used
    cssVars: [],
    theme: {},
  };

  // Count occurrences
  const count = (name, re) => {
    const matches = html.match(re);
    spec.counts[name] = matches ? matches.length : 0;
  };

  count("user_messages", /data-user-message-bubble/g);
  count("assistant_messages", /_markdownContent_lzkx4_60/g);
  count("code_blocks", /_codeBlock_lzkx4_364/g);
  count("tool_blocks", /bg-token-dropdown-background\/50/g);
  count("diffs", /thread-diff-virtualized/g);
  count("inline_mentions", /inline-mention-brand-aware/g);
  count("file_references", /data-file-reference/g);
  count("composer_surfaces", /composer-surface-chrome/g);
  count("worked_for_labels", /Worked for/g);
  count("turn_gaps", /--conversation-tool-assistant-gap/g);
  count("final_assistant", /data-local-conversation-final-assistant/g);
  count("copy_buttons", /Copy message/g);
  count("timestamps", /text-token-text-tertiary.*\d:\d\d/g);

  // Extract CSS custom properties
  const vars = html.match(/--[\w-]+:\s*[^;{]+/g);
  if (vars) {
    const seen = new Set();
    for (const v of vars) {
      const [name, val] = v.split(":\s*");
      if (name && val && !seen.has(name.trim())) {
        seen.add(name.trim());
        // Only keep interesting ones
        if (name.includes("token") || name.includes("thread") || name.includes("turn") || name.includes("inline") || name.includes("conversation")) {
          spec.cssVars.push(v.trim());
        }
      }
    }
  }

  // Extract key structural HTML patterns
  const extractPattern = (name, re) => {
    const m = html.match(re);
    if (m) spec.components[name] = m[0].substring(0, 800);
  };

  extractPattern("user_message", /<div[^>]*data-user-message-bubble="true"[^>]*>[\s\S]{0,800}?<\/div>\s*<\/div>\s*<\/div>/);
  extractPattern("code_block", /<div[^>]*data-markdown-copy="code-block"[^>]*>[\s\S]{0,800}?<\/div>\s*<\/div>/);
  extractPattern("inline_mention", /<span[^>]*data-file-reference="true"[^>]*>[\s\S]{0,500}?<\/span>/);
  extractPattern("worked_for", /<button[^>]*>[\s\S]{0,300}?Worked for[\s\S]{0,100}?<\/button>/);
  extractPattern("composer", /<div[^>]*class="composer-surface-chrome[^"]*"[^>]*>[\s\S]{0,1000}?<\/div>\s*<\/div>/);
  extractPattern("diff_row", /<div[^>]*class="thread-diff-virtualized[^"]*"[^>]*>[\s\S]{0,800}?<\/div>/);

  return spec;
}

// ── 2. Audit rules — check our renderer's compliance ─────────────────

function audit(spec, pass) {
  const issues = [];

  // Rule 1: No yellow/green dots on completed commands
  if (pass?.command_dots) {
    if (/(function_call|function_call_output).*completed.*bg-(warn|good)/.test(JSON.stringify(pass))) {
      issues.push({ severity: "error", rule: "command_dot_completed", message: "Completed commands should not show status dots (yellow/green)" });
    }
  }

  // Rule 2: "Ran:" font color same as "Thinking" (#8b8b8b / text-muted)
  // Rule 3: Tables need inside borders
  // Rule 4: apply_patch + empty output blocks should be hidden

  // Check counts against expectations
  const expected = {
    user_messages: "many",
    assistant_messages: "many", 
    code_blocks: "some",
    tool_blocks: "some",
    diffs: "some",
    inline_mentions: "some",
    composer_surfaces: "one per chunk",
    worked_for_labels: "matches tool blocks",
  };

  // Check CSS class patterns that must be present
  const requiredClasses = [
    { pattern: /data-user-message-bubble/, name: "data-user-message-bubble" },
    { pattern: /_markdownContent_lzkx4_60/, name: "markdown content" },
    { pattern: /_codeBlock_lzkx4_364/, name: "code block wrapper" },
    { pattern: /thread-diff-virtualized/, name: "diff renderer" },
    { pattern: /inline-mention-brand-aware/, name: "inline file mentions" },
    { pattern: /composer-surface-chrome/, name: "composer surface" },
    { pattern: /border-token-border-light/, name: "tool separator" },
    { pattern: /--conversation-block-gap/, name: "conversation block gap var" },
  ];

  // Generate report
  return {
    timestamp: new Date().toISOString(),
    spec,
    issues,
    ruleResults: requiredClasses.map(r => ({
      pattern: r.name,
      found: r.pattern.test(pass || spec?.components?.user_message || ""),
    })),
  };
}

// ── Main ──────────────────────────────────────────────────────────────

const args = process.argv.slice(2);
const isFix = args.includes("--fix");
const isCompare = args.includes("--compare");

if (!existsSync(SCROLL_DUMP)) {
  console.error("ERROR: Scroll dump not found at", SCROLL_DUMP);
  process.exit(1);
}

const html = readFileSync(SCROLL_DUMP, "utf-8");
const spec = extractSpec(html);

// Load our own spec if available
const ourSpec = existsSync(SPEC_FILE) ? JSON.parse(readFileSync(SPEC_FILE, "utf-8")) : null;

// Generate rendering spec
if (isFix) {
  writeFileSync(SPEC_FILE, JSON.stringify(spec, null, 2));
  console.log(`✅ Spec written to ${SPEC_FILE}`);
  console.log(`   Components tracked: ${Object.keys(spec.components).length}`);
  console.log(`   CSS vars: ${spec.cssVars.length}`);
  console.log(`   Counts:`, JSON.stringify(spec.counts, null, 2));
} else {
  // Audit mode
  const report = audit(spec, ourSpec);
  writeFileSync(REPORT_FILE, JSON.stringify(report, null, 2));
  console.log("=== Rendering Audit Report ===");
  console.log(`Issues: ${report.issues.length}`);
  for (const issue of report.issues) {
    console.log(`  [${issue.severity}] ${issue.rule}: ${issue.message}`);
  }
  console.log("\nPattern checks:");
  for (const r of report.ruleResults) {
    console.log(`  ${r.found ? "✅" : "❌"} ${r.pattern}`);
  }
  console.log(`\nFull report: ${REPORT_FILE}`);
}

// Print component count summary
console.log("\n=== Component Counts (scaffold) ===");
for (const [key, val] of Object.entries(spec.counts)) {
  console.log(`${key}: ${val}`);
}
