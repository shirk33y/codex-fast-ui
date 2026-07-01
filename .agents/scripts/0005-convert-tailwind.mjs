#!/usr/bin/env node
// Convert an HTML file with embedded CSS using kt474/tailwind-converter.
// Usage:
//   node .agents/scripts/0005-convert-tailwind.mjs INPUT_HTML OUTPUT_PREFIX [exact|tokens]

import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { resolve } from "node:path";

const [inputHtml, outputPrefix, mode = "exact"] = process.argv.slice(2);
if (!inputHtml || !outputPrefix) {
  console.error("usage: node .agents/scripts/0005-convert-tailwind.mjs INPUT_HTML OUTPUT_PREFIX [exact|tokens]");
  process.exit(2);
}

const converterDir = "/var/home/shirk3y/stuff/tailwind-converter";
const script = `${converterDir}/.tmp/20260701-021500-convert-html.ts`;
if (!existsSync(script)) {
  console.error(`missing converter script: ${script}`);
  process.exit(1);
}

const result = spawnSync(
  "npx",
  ["tsx", script, resolve(inputHtml), resolve(outputPrefix), mode],
  { cwd: converterDir, encoding: "utf8", stdio: "pipe" },
);

if (result.stdout) process.stdout.write(result.stdout);
if (result.stderr) process.stderr.write(result.stderr);
process.exit(result.status ?? 1);
