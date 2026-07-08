#!/usr/bin/env node
//DESCRIPTION: Estimate manifest-backed conversation parity progress and recommend the next path.
//USAGE: node .agents/scripts/0149-conversation-parity-semantic-score.mjs [--manifest PATH] [--fixture PATH] [--phase phase_1] [--json PATH] [--md PATH] [--fail-on-missing] [--fail-on-approval-gates] [--self-test]
import { readFileSync, writeFileSync } from "node:fs";
import path from "node:path";

const args = parseArgs(process.argv.slice(2));
const repo = process.cwd();
const manifestPath = path.resolve(
  args.manifest || ".agents/plans/0147-conversation-parity-semantic-manifest.json",
);
const fixturePath = path.resolve(
  args.fixture || ".agents/plans/0148-conversation-parity-semantic-fixture.json",
);
const manifest = readJson(manifestPath);
const fixture = readJson(fixturePath);
const phase = args.phase || manifest.defaultPhase || "phase_1";

if (args["self-test"]) {
  runSelfTests({ manifest, fixture, phase, manifestPath, fixturePath });
  process.exit(0);
}

const report = scoreManifest({ manifest, fixture, phase, manifestPath, fixturePath });
const markdown = renderMarkdown(report);

if (args.json) {
  writeFileSync(path.resolve(args.json), `${JSON.stringify(report, null, 2)}\n`);
}
if (args.md) {
  writeFileSync(path.resolve(args.md), markdown);
}

console.log(markdown);
if (args["fail-on-missing"] && report.summary.missing > 0) {
  process.exitCode = 1;
}
if (args["fail-on-approval-gates"] && report.approval_gates.length > 0) {
  process.exitCode = 1;
}

function scoreManifest({ manifest, fixture, phase, manifestPath, fixturePath }) {
  validateManifest(manifest);
  const expected = blocksByRule(fixture.expected || []);
  const actual = blocksByRule(fixture.actual || []);
  const normalizationHits = {};
  const rows = [];
  const mismatches = [];

  for (const rule of manifest.rules) {
    const row = {
      id: rule.id,
      group: rule.group,
      status: rule.status,
      phase: rule.phase,
      weight: rule.weight,
      source: rule.source,
      note: rule.note || "",
      next_scope: rule.next_scope || "",
      ignore_reason: rule.ignore_reason || null,
      requires_approval: Boolean(rule.requires_approval),
      required_evidence: rule.required_evidence || "",
      approval_reason: rule.approval_reason || "",
      result: "ignored",
      score: 0,
    };

    if (rule.phase !== phase || rule.status !== "in_scope") {
      rows.push(row);
      continue;
    }

    const expectedBlock = expected.get(rule.id);
    const actualBlock = actual.get(rule.id);
    const comparison = compareBlocks(expectedBlock, actualBlock, rule, normalizationHits);
    row.result = comparison.result;
    row.score = comparison.score;
    rows.push(row);
    if (comparison.result !== "matched") {
      mismatches.push({
        rule_id: rule.id,
        result: comparison.result,
        reason: comparison.reason,
        expected: snippet(expectedBlock),
        actual: snippet(actualBlock),
      });
    }
  }

  const inScopeRows = rows.filter((row) => row.phase === phase && row.status === "in_scope");
  const ignoredRows = rows.filter((row) => row.phase !== phase || row.status !== "in_scope");
  const inScopeWeight = sum(inScopeRows.map((row) => row.weight));
  const matchedWeight = sum(inScopeRows.filter((row) => row.result === "matched").map((row) => row.weight));
  const partialWeight = sum(inScopeRows.filter((row) => row.result === "partial").map((row) => row.weight * 0.5));
  const missingWeight = sum(inScopeRows.filter((row) => row.result === "missing").map((row) => row.weight));
  const ignoredWeight = sum(ignoredRows.map((row) => row.weight));
  const matched = inScopeRows.filter((row) => row.result === "matched").length;
  const partial = inScopeRows.filter((row) => row.result === "partial").length;
  const missing = inScopeRows.filter((row) => row.result === "missing").length;

  const progress = progressMetrics({
    matchedWeight,
    partialWeight,
    missingWeight,
    ignoredWeight,
    inScopeWeight,
    inScopeRows,
    ignoredRows,
  });
  const evidence = evidenceStats({ inScopeRows, actual, ignoredWeight });

  return {
    inputs: {
      manifest: relative(repo, manifestPath),
      fixture: relative(repo, fixturePath),
      manifest_version: manifest.manifestVersion,
      fixture_version: fixture.fixtureVersion,
      fixture_name: fixture.name,
      fixture_sources: fixture.sources || [],
    },
    scope: {
      active_phase: phase,
      ignored: ignoredRows.map((row) => ({
        id: row.id,
        status: row.status,
        weight: row.weight,
        ignore_reason: row.ignore_reason,
        next_scope: row.next_scope,
        requires_approval: row.requires_approval,
        required_evidence: row.required_evidence,
        approval_reason: row.approval_reason,
      })),
    },
    summary: {
      matched,
      partial,
      missing,
      ignored: ignoredRows.length,
      in_scope: inScopeRows.length,
      in_scope_weight: inScopeWeight,
      matched_weight: matchedWeight,
      partial_weight: partialWeight,
      missing_weight: missingWeight,
      ignored_weight: ignoredWeight,
      weighted_coverage: ratio(matchedWeight, inScopeWeight),
      unweighted_coverage: ratio(matched, inScopeRows.length),
    },
    progress,
    evidence,
    route_guidance: routeGuidance({ inScopeRows, ignoredRows, mismatches, progress }),
    approval_gates: approvalGates(rows),
    rule_matrix: rows,
    ignored_debt: ignoredRows
      .slice()
      .sort((left, right) => right.weight - left.weight || left.id.localeCompare(right.id)),
    normalization_log: Object.fromEntries(
      Object.entries(normalizationHits).sort(([left], [right]) => left.localeCompare(right)),
    ),
    mismatches,
    next_scopes: ignoredRows
      .slice()
      .sort((left, right) => right.weight - left.weight || left.id.localeCompare(right.id))
      .map((row) => ({
        id: row.id,
        weight: row.weight,
        next_scope: row.next_scope,
        requires_approval: row.requires_approval,
        required_evidence: row.required_evidence,
      })),
  };
}

function evidenceStats({ inScopeRows, actual, ignoredWeight }) {
  const actualBlockEntries = inScopeRows
    .map((row) => ({ row, block: actual.get(row.id) }))
    .filter((entry) => entry.block);
  const actualBlocks = actualBlockEntries.map((entry) => entry.block);
  const generatedActualBlocks = actualBlocks.filter((block) => block.generated_by).length;
  const evidenceMetadataEntries = actualBlockEntries.filter((entry) => entry.block.generated_by || entry.block.evidence);
  const evidenceMetadataActualBlocks = evidenceMetadataEntries.length;
  const handMaintainedActualBlocks = actualBlocks.length - generatedActualBlocks;
  const inScopeWeight = sum(inScopeRows.map((row) => row.weight));
  const mappedWeight = inScopeWeight + ignoredWeight;
  const evidenceMetadataWeight = sum(evidenceMetadataEntries.map((entry) => entry.row.weight));
  const evidenceMetadataEarnedWeight = sum(evidenceMetadataEntries.map((entry) => earnedWeight(entry.row)));
  const missingEvidenceRules = inScopeRows
    .filter((row) => {
      const block = actual.get(row.id);
      return !block || (!block.generated_by && !block.evidence);
    })
    .map((row) => row.id);
  const caveats = [];

  if (handMaintainedActualBlocks > 0) {
    caveats.push({
      level: "info",
      topic: "manual_actual_fixture",
      message: `${handMaintainedActualBlocks}/${actualBlocks.length} in-scope actual blocks are hand-maintained semantic fixtures, not generated DOM captures.`,
    });
  }
  if (generatedActualBlocks === 0 && actualBlocks.length > 0) {
    caveats.push({
      level: "warning",
      topic: "not_render_proof",
      message: "Treat mapped parity as a Rust-backed semantic progress estimate until actual blocks are generated from render helpers, DOM captures, or Desktop dumps.",
    });
  }
  if (missingEvidenceRules.length > 0) {
    caveats.push({
      level: "warning",
      topic: "missing_evidence",
      message: `Add evidence metadata for in-scope rules: ${missingEvidenceRules.join(", ")}.`,
    });
  }

  return {
    actual_blocks: actualBlocks.length,
    generated_actual_blocks: generatedActualBlocks,
    evidence_metadata_actual_blocks: evidenceMetadataActualBlocks,
    hand_maintained_actual_blocks: handMaintainedActualBlocks,
    evidence_metadata_weight: evidenceMetadataWeight,
    evidence_metadata_earned_weight: evidenceMetadataEarnedWeight,
    evidence_metadata_in_scope_progress: ratio(evidenceMetadataEarnedWeight, inScopeWeight),
    evidence_metadata_mapped_parity_progress: ratio(evidenceMetadataEarnedWeight, mappedWeight),
    evidence_metadata_weight_ratio: ratio(evidenceMetadataWeight, inScopeWeight),
    missing_evidence_rules: missingEvidenceRules,
    caveats,
  };
}

function earnedWeight(row) {
  if (row.result === "matched") {
    return row.weight;
  }
  if (row.result === "partial") {
    return row.weight * 0.5;
  }
  return 0;
}

function progressMetrics({
  matchedWeight,
  partialWeight,
  missingWeight,
  ignoredWeight,
  inScopeWeight,
  inScopeRows,
  ignoredRows,
}) {
  const earnedInScopeWeight = matchedWeight + partialWeight;
  const mappedWeight = inScopeWeight + ignoredWeight;
  return {
    in_scope_progress: ratio(earnedInScopeWeight, inScopeWeight),
    strict_in_scope_progress: ratio(matchedWeight, inScopeWeight),
    mapped_parity_progress: ratio(earnedInScopeWeight, mappedWeight),
    ignored_debt_ratio: ratio(ignoredWeight, mappedWeight),
    in_scope_rule_count: inScopeRows.length,
    ignored_rule_count: ignoredRows.length,
    mapped_weight: mappedWeight,
    earned_in_scope_weight: earnedInScopeWeight,
    missing_weight: missingWeight,
    ignored_weight: ignoredWeight,
  };
}

function routeGuidance({ inScopeRows, ignoredRows, mismatches, progress }) {
  const messages = [];
  const missingRules = inScopeRows.filter((row) => row.result === "missing");
  const partialRules = inScopeRows.filter((row) => row.result === "partial");
  const largestDebt = ignoredRows
    .slice()
    .sort((left, right) => right.weight - left.weight || left.id.localeCompare(right.id))[0];

  if (missingRules.length > 0) {
    messages.push({
      level: "blocker",
      topic: "in_scope_missing",
      message: `Fix missing in-scope semantic rules first: ${missingRules.map((rule) => rule.id).join(", ")}.`,
    });
  }
  if (partialRules.length > 0) {
    messages.push({
      level: "next",
      topic: "in_scope_partial",
      message: `Tighten partial semantic matches before widening scope: ${partialRules.map((rule) => rule.id).join(", ")}.`,
    });
  }
  if (missingRules.length === 0 && partialRules.length === 0 && largestDebt) {
    const gateDetail = largestDebt.required_evidence || "external capture";
    const message = largestDebt.requires_approval
      ? `Current in-scope rules are green; next highest-weight debt ${largestDebt.id} requires approval for ${gateDetail}: ${largestDebt.next_scope}.`
      : `Current in-scope rules are green; next highest-weight debt is ${largestDebt.id}: ${largestDebt.next_scope}.`;
    messages.push({
      level: largestDebt.requires_approval ? "approval" : "next",
      topic: largestDebt.requires_approval ? "approval_gated_debt" : "largest_debt",
      message,
    });
  }
  if (progress.ignored_debt_ratio >= 0.4) {
    messages.push({
      level: "warning",
      topic: "debt_ratio",
      message: `Ignored debt is ${pct(progress.ignored_debt_ratio)} of mapped weight; do not treat in-scope coverage as full parity.`,
    });
  }
  if (mismatches.length > 0) {
    messages.push({
      level: "debug",
      topic: "mismatch_count",
      message: `${mismatches.length} mismatch record(s) include snippets for the shortest repro path.`,
    });
  }
  return messages;
}

function approvalGates(rows) {
  return rows
    .filter((row) => row.requires_approval)
    .sort((left, right) => right.weight - left.weight || left.id.localeCompare(right.id))
    .map((row) => ({
      id: row.id,
      weight: row.weight,
      required_evidence: row.required_evidence,
      approval_reason: row.approval_reason,
      next_scope: row.next_scope,
    }));
}

function validateManifest(manifest) {
  if (!Array.isArray(manifest.rules)) {
    throw new Error("manifest.rules must be an array");
  }
  const ids = new Set();
  for (const rule of manifest.rules) {
    for (const field of ["id", "group", "status", "phase", "include", "normalize", "weight", "source"]) {
      if (rule[field] === undefined) {
        throw new Error(`rule ${rule.id || "<missing>"} is missing ${field}`);
      }
    }
    if (ids.has(rule.id)) {
      throw new Error(`duplicate rule id: ${rule.id}`);
    }
    ids.add(rule.id);
    if (!["in_scope", "ignored", "next_scope"].includes(rule.status)) {
      throw new Error(`rule ${rule.id} has invalid status: ${rule.status}`);
    }
    if (!Number.isFinite(rule.weight) || rule.weight <= 0) {
      throw new Error(`rule ${rule.id} weight must be positive`);
    }
    if (rule.status === "ignored" || rule.status === "next_scope") {
      if (!rule.ignore_reason || !rule.next_scope) {
        throw new Error(`rule ${rule.id} must set ignore_reason and next_scope`);
      }
    }
    if (rule.requires_approval) {
      if (!rule.required_evidence || !rule.approval_reason) {
        throw new Error(`rule ${rule.id} requires required_evidence and approval_reason`);
      }
    }
  }
}

function runSelfTests({ manifest, fixture, phase, manifestPath, fixturePath }) {
  const tests = [
    {
      name: "nested metadata key order is stable",
      run() {
        const reordered = cloneJson(fixture);
        const block = requiredActualBlock(reordered, "file_change_summary_stack");
        block.diff_stats = { deletions: 1, additions: 1, files: 1 };
        const report = scoreManifest({ manifest, fixture: reordered, phase, manifestPath, fixturePath });
        assertEqual(report.summary.missing, 0, "reordered diff_stats should not create a missing rule");
      },
    },
    {
      name: "nested metadata value changes still fail",
      run() {
        const changed = cloneJson(fixture);
        const block = requiredActualBlock(changed, "file_change_summary_stack");
        block.diff_stats = { deletions: 1, additions: 2, files: 1 };
        const report = scoreManifest({ manifest, fixture: changed, phase, manifestPath, fixturePath });
        assert(
          report.mismatches.some((mismatch) => mismatch.rule_id === "file_change_summary_stack"),
          "changed diff_stats should create a file_change_summary_stack mismatch",
        );
      },
    },
    {
      name: "approval gates are detected outside ignored rows",
      run() {
        const gatedManifest = cloneJson(manifest);
        const ignoredGate = gatedManifest.rules.find((rule) => rule.id === "file_change_diff");
        if (ignoredGate) {
          ignoredGate.requires_approval = false;
        }
        const inScopeGate = requiredRule(gatedManifest, "user_message");
        inScopeGate.requires_approval = true;
        inScopeGate.required_evidence = "manual approval";
        inScopeGate.approval_reason = "self-test approval gate";
        const report = scoreManifest({ manifest: gatedManifest, fixture, phase, manifestPath, fixturePath });
        assert(
          report.approval_gates.some((gate) => gate.id === "user_message"),
          "in-scope approval gate should be reported",
        );
      },
    },
  ];

  for (const test of tests) {
    test.run();
    console.log(`ok - ${test.name}`);
  }
  console.log(`${tests.length} self-test(s) passed`);
}

function compareBlocks(expectedBlock, actualBlock, rule, normalizationHits) {
  if (!expectedBlock || !actualBlock) {
    return {
      result: "missing",
      score: 0,
      reason: !expectedBlock ? "expected block is missing" : "actual block is missing",
    };
  }

  const expectedFingerprint = fingerprint(expectedBlock, rule.normalize, normalizationHits);
  const actualFingerprint = fingerprint(actualBlock, rule.normalize, normalizationHits);
  if (stableJson(expectedFingerprint) === stableJson(actualFingerprint)) {
    return { result: "matched", score: 1, reason: "" };
  }

  const expectedStructure = structureFingerprint(expectedFingerprint);
  const actualStructure = structureFingerprint(actualFingerprint);
  if (stableJson(expectedStructure) === stableJson(actualStructure)) {
    return { result: "partial", score: 0.5, reason: "structure matched but text or metadata differed" };
  }

  return { result: "missing", score: 0, reason: "structure differed" };
}

function fingerprint(block, transforms, normalizationHits) {
  return {
    role: normalizeMaybe(block.role, transforms, normalizationHits),
    kind: normalizeMaybe(block.kind, transforms, normalizationHits),
    title: normalizeMaybe(block.title, transforms, normalizationHits),
    state: normalizeMaybe(block.state, transforms, normalizationHits),
    body: normalizeMaybe(block.body, transforms, normalizationHits),
    bounded: Boolean(block.bounded),
    collapsible: Boolean(block.collapsible),
    copyable: Boolean(block.copyable),
    diff_stats: block.diff_stats ?? null,
  };
}

function structureFingerprint(block) {
  return {
    role: block.role,
    kind: block.kind,
    state: block.state,
    bounded: block.bounded,
    collapsible: block.collapsible,
    copyable: block.copyable,
    diff_stats: block.diff_stats,
  };
}

function normalizeMaybe(value, transforms, normalizationHits) {
  if (typeof value !== "string") {
    return value ?? null;
  }
  let result = value;
  for (const transform of transforms || []) {
    const before = result;
    result = applyTransform(transform, result);
    if (before !== result) {
      normalizationHits[transform] = (normalizationHits[transform] || 0) + 1;
    }
  }
  return result;
}

function applyTransform(transform, value) {
  switch (transform) {
    case "collapse_whitespace":
      return value.replace(/\s+/g, " ").trim();
    case "strip_volatile_ids":
      return value
        .replace(/\b(turn|thread|item|call|msg|agent|user)-[a-zA-Z0-9_-]+\b/g, "$1-<id>")
        .replace(/\b[0-9a-f]{8}-[0-9a-f-]{27,}\b/gi, "<uuid>");
    case "redact_home_paths":
      return value.replace(/\/var\/home\/[^/\s]+/g, "<home>");
    case "normalize_duration":
      return value.replace(/\b\d+(?:\.\d+)?\s*(?:ms|milliseconds)\b/gi, "1s");
    case "trim_trailing_whitespace":
      return value.replace(/[ \t]+$/gm, "").trimEnd();
    default:
      throw new Error(`unknown normalization transform: ${transform}`);
  }
}

function renderMarkdown(report) {
  const lines = [];
  lines.push("# Conversation Semantic Parity Score");
  lines.push("");
  lines.push("## Inputs");
  lines.push(`- manifest: ${report.inputs.manifest} v${report.inputs.manifest_version}`);
  lines.push(`- fixture: ${report.inputs.fixture} v${report.inputs.fixture_version} (${report.inputs.fixture_name})`);
  lines.push(`- active phase: ${report.scope.active_phase}`);
  for (const source of report.inputs.fixture_sources) {
    lines.push(`- source: ${source}`);
  }
  lines.push("");
  lines.push("## Summary");
  lines.push(`- matched: ${report.summary.matched}`);
  lines.push(`- partial: ${report.summary.partial}`);
  lines.push(`- missing: ${report.summary.missing}`);
  lines.push(`- ignored: ${report.summary.ignored}`);
  lines.push(`- weighted coverage: ${pct(report.summary.weighted_coverage)}`);
  lines.push(`- unweighted coverage: ${pct(report.summary.unweighted_coverage)}`);
  lines.push(`- weights: matched ${report.summary.matched_weight}, partial ${report.summary.partial_weight}, missing ${report.summary.missing_weight}, ignored ${report.summary.ignored_weight}`);
  lines.push("");
  lines.push("## Progress Metrics");
  lines.push(`- in-scope progress: ${pct(report.progress.in_scope_progress)} (matched plus partial credit)`);
  lines.push(`- strict in-scope progress: ${pct(report.progress.strict_in_scope_progress)} (matched only)`);
  lines.push(`- mapped parity progress: ${pct(report.progress.mapped_parity_progress)} (in-scope earned weight over in-scope plus ignored debt)`);
  lines.push(`- ignored debt ratio: ${pct(report.progress.ignored_debt_ratio)}`);
  lines.push(`- mapped weight: ${report.progress.mapped_weight}`);
  lines.push(`- earned in-scope weight: ${report.progress.earned_in_scope_weight}`);
  lines.push(`- missing weight: ${report.progress.missing_weight}`);
  lines.push(`- ignored weight: ${report.progress.ignored_weight}`);
  lines.push("");
  lines.push("## Route Guidance");
  if (report.route_guidance.length === 0) {
    lines.push("- no guidance");
  } else {
    for (const item of report.route_guidance) {
      lines.push(`- ${item.level}/${item.topic}: ${item.message}`);
    }
  }
  lines.push("");
  lines.push("## Approval Gates");
  if (report.approval_gates.length === 0) {
    lines.push("- none");
  } else {
    for (const gate of report.approval_gates) {
      lines.push(`- ${gate.id} (${gate.weight}): requires ${gate.required_evidence}; ${gate.approval_reason}; next: ${gate.next_scope}`);
    }
  }
  lines.push("");
  lines.push("## Evidence Caveats");
  lines.push(`- actual blocks: ${report.evidence.actual_blocks}`);
  lines.push(`- generated actual blocks: ${report.evidence.generated_actual_blocks}`);
  lines.push(`- actual blocks with evidence metadata: ${report.evidence.evidence_metadata_actual_blocks}`);
  lines.push(`- hand-maintained actual blocks: ${report.evidence.hand_maintained_actual_blocks}`);
  lines.push(`- evidence-metadata weight: ${report.evidence.evidence_metadata_weight}`);
  lines.push(`- evidence-metadata earned weight: ${report.evidence.evidence_metadata_earned_weight}`);
  lines.push(`- evidence-metadata in-scope progress: ${pct(report.evidence.evidence_metadata_in_scope_progress)}`);
  lines.push(`- evidence-metadata mapped parity progress: ${pct(report.evidence.evidence_metadata_mapped_parity_progress)}`);
  lines.push(`- evidence-metadata weight ratio: ${pct(report.evidence.evidence_metadata_weight_ratio)}`);
  if (report.evidence.missing_evidence_rules.length > 0) {
    lines.push(`- missing evidence rules: ${report.evidence.missing_evidence_rules.join(", ")}`);
  } else {
    lines.push("- missing evidence rules: none");
  }
  if (report.evidence.caveats.length === 0) {
    lines.push("- none");
  } else {
    for (const caveat of report.evidence.caveats) {
      lines.push(`- ${caveat.level}/${caveat.topic}: ${caveat.message}`);
    }
  }
  lines.push("");
  lines.push("## Scope");
  for (const row of report.scope.ignored) {
    lines.push(`- ${row.id}: ${row.status}, weight ${row.weight}, ${row.ignore_reason || "outside active phase"}; next: ${row.next_scope}`);
  }
  lines.push("");
  lines.push("## Rule Matrix");
  lines.push("| rule | status | result | weight | source | note |");
  lines.push("| --- | --- | --- | ---: | --- | --- |");
  for (const row of report.rule_matrix) {
    lines.push(`| ${row.id} | ${row.status} | ${row.result} | ${row.weight} | ${escapeCell(row.source)} | ${escapeCell(row.note)} |`);
  }
  lines.push("");
  lines.push("## Ignored Debt");
  for (const row of report.ignored_debt) {
    lines.push(`- ${row.id} (${row.weight}): ${row.next_scope}`);
  }
  lines.push("");
  lines.push("## Normalization Log");
  const normalizationEntries = Object.entries(report.normalization_log);
  if (normalizationEntries.length === 0) {
    lines.push("- none");
  } else {
    for (const [name, count] of normalizationEntries) {
      lines.push(`- ${name}: ${count}`);
    }
  }
  lines.push("");
  lines.push("## Mismatches");
  if (report.mismatches.length === 0) {
    lines.push("- none");
  } else {
    for (const mismatch of report.mismatches) {
      lines.push(`- ${mismatch.rule_id}: ${mismatch.result}; ${mismatch.reason}; expected=${mismatch.expected}; actual=${mismatch.actual}`);
    }
  }
  lines.push("");
  lines.push("## Next Scopes");
  for (const scope of report.next_scopes) {
    const gate = scope.requires_approval ? `; requires ${scope.required_evidence}` : "";
    lines.push(`- ${scope.id} (${scope.weight}): ${scope.next_scope}${gate}`);
  }
  lines.push("");
  return `${lines.join("\n")}\n`;
}

function blocksByRule(blocks) {
  const map = new Map();
  for (const block of blocks) {
    if (!block.rule_id) {
      throw new Error("fixture block is missing rule_id");
    }
    if (map.has(block.rule_id)) {
      throw new Error(`fixture has duplicate block for rule ${block.rule_id}`);
    }
    map.set(block.rule_id, block);
  }
  return map;
}

function parseArgs(argv) {
  const parsed = {};
  for (let index = 0; index < argv.length; index += 1) {
    const arg = argv[index];
    if (!arg.startsWith("--")) {
      throw new Error(`unexpected argument: ${arg}`);
    }
    const key = arg.slice(2);
    if (key === "fail-on-missing" || key === "fail-on-approval-gates" || key === "self-test") {
      parsed[key] = true;
      continue;
    }
    const value = argv[index + 1];
    if (!value || value.startsWith("--")) {
      throw new Error(`missing value for ${arg}`);
    }
    parsed[key] = value;
    index += 1;
  }
  return parsed;
}

function readJson(filePath) {
  return JSON.parse(readFileSync(filePath, "utf8"));
}

function cloneJson(value) {
  return JSON.parse(JSON.stringify(value));
}

function requiredRule(manifest, id) {
  const rule = manifest.rules.find((candidate) => candidate.id === id);
  if (!rule) {
    throw new Error(`self-test missing manifest rule: ${id}`);
  }
  return rule;
}

function requiredActualBlock(fixture, ruleId) {
  const block = (fixture.actual || []).find((candidate) => candidate.rule_id === ruleId);
  if (!block) {
    throw new Error(`self-test missing actual fixture block: ${ruleId}`);
  }
  return block;
}

function assert(condition, message) {
  if (!condition) {
    throw new Error(`self-test failed: ${message}`);
  }
}

function assertEqual(actual, expected, message) {
  if (actual !== expected) {
    throw new Error(`self-test failed: ${message}; expected ${expected}, got ${actual}`);
  }
}

function sum(values) {
  return values.reduce((total, value) => total + value, 0);
}

function ratio(numerator, denominator) {
  return denominator === 0 ? 0 : numerator / denominator;
}

function pct(value) {
  return `${(value * 100).toFixed(1)}%`;
}

function stableJson(value) {
  return JSON.stringify(sortKeys(value));
}

function sortKeys(value) {
  if (Array.isArray(value)) {
    return value.map(sortKeys);
  }
  if (!value || typeof value !== "object") {
    return value;
  }
  return Object.fromEntries(
    Object.keys(value)
      .sort()
      .map((key) => [key, sortKeys(value[key])]),
  );
}

function relative(from, target) {
  return path.relative(from, target) || ".";
}

function snippet(block) {
  if (!block) {
    return "<missing>";
  }
  return JSON.stringify({
    role: block.role,
    kind: block.kind,
    state: block.state,
    body: String(block.body || "").slice(0, 120),
  });
}

function escapeCell(value) {
  return String(value || "").replace(/\|/g, "\\|").replace(/\n/g, " ");
}
