#!/usr/bin/env node
// Export a CDP page as standalone-ish HTML with collected styles.
// Usage:
//   node .agents/scripts/0001-cdp-export-page.mjs --list
//   node .agents/scripts/0001-cdp-export-page.mjs --match "Codex" --out docs/cdp-export.html

import { writeFile } from "node:fs/promises";

const args = process.argv.slice(2);
const getArg = (name, fallback = "") => {
  const index = args.indexOf(name);
  return index >= 0 ? args[index + 1] || fallback : fallback;
};
const hasArg = (name) => args.includes(name);

const cdpUrlArg = getArg("--cdp", process.env.CODEX_CDP_URL || "");
const outPath = getArg("--out", ".agents/artifacts/0016-codex-cdp-export.html");
const match = getArg("--match", "");
const listOnly = hasArg("--list");

const ports = [
  9222, 9223, 9224, 9229, 9230, 9333, 9339,
  ...Array.from({ length: 80 }, (_, index) => 45000 + index),
  ...Array.from({ length: 80 }, (_, index) => 46000 + index),
];

async function canConnect(baseUrl) {
  try {
    const response = await fetch(`${baseUrl.replace(/\/$/, "")}/json/version`, { signal: AbortSignal.timeout(500) });
    if (!response.ok) return false;
    const data = await response.json();
    return Boolean(data.webSocketDebuggerUrl || data.Browser);
  } catch {
    return false;
  }
}

async function discoverCdpUrl() {
  if (cdpUrlArg) return cdpUrlArg;
  for (const port of ports) {
    const candidate = `http://127.0.0.1:${port}`;
    if (await canConnect(candidate)) return candidate;
  }
  throw new Error("No CDP endpoint found. Pass --cdp http://127.0.0.1:PORT or set CODEX_CDP_URL.");
}

async function collectPageCss(page) {
  return await page.evaluate(async () => {
    const css = [];
    for (const sheet of Array.from(document.styleSheets)) {
      try {
        const rules = Array.from(sheet.cssRules || []).map((rule) => rule.cssText).join("\n");
        if (rules) css.push(`/* ${sheet.href || "inline stylesheet"} */\n${rules}`);
      } catch {
        if (sheet.href) {
          try {
            const response = await fetch(sheet.href);
            if (response.ok) css.push(`/* ${sheet.href} */\n${await response.text()}`);
          } catch {}
        }
      }
    }
    for (const style of Array.from(document.querySelectorAll("style"))) {
      if (style.textContent?.trim()) css.push(`/* inline style element */\n${style.textContent}`);
    }
    return Array.from(new Set(css));
  });
}

async function collectPageHtml(page) {
  return await page.evaluate(() => {
    const clone = document.documentElement.cloneNode(true);
    clone.querySelectorAll("script").forEach((script) => script.remove());
    clone.querySelectorAll("link[rel='stylesheet'], style").forEach((node) => node.remove());
    return `<!doctype html>\n${clone.outerHTML}`;
  });
}

function injectStyles(html, styles) {
  const style = `<style data-codex-cdp-export>\n${styles.join("\n\n")}\n</style>`;
  if (html.includes("</head>")) return html.replace("</head>", `${style}\n</head>`);
  return html.replace("<html", `<html><head>${style}</head>`).replace("<html><head>", "<html><head>");
}

const { chromium } = await import("playwright");
const cdpUrl = await discoverCdpUrl();
const browser = await chromium.connectOverCDP(cdpUrl);
const pages = browser.contexts().flatMap((context) => context.pages());
const targets = await Promise.all(pages.map(async (page, index) => ({
  index,
  title: await page.title().catch(() => ""),
  url: page.url(),
})));

if (listOnly) {
  console.log(JSON.stringify({ cdpUrl, targets }, null, 2));
  await browser.close();
  process.exit(0);
}

let target = pages[0];
if (match) {
  const found = targets.find((item) => `${item.title}\n${item.url}`.toLowerCase().includes(match.toLowerCase()));
  if (found) target = pages[found.index];
}
if (!target) throw new Error("CDP endpoint has no pages.");

await target.waitForLoadState("domcontentloaded").catch(() => {});
const [html, styles] = await Promise.all([collectPageHtml(target), collectPageCss(target)]);
const output = injectStyles(html, styles);
await writeFile(outPath, output, "utf8");

console.log(JSON.stringify({
  cdpUrl,
  outPath,
  title: await target.title().catch(() => ""),
  url: target.url(),
  styleBlocks: styles.length,
  bytes: Buffer.byteLength(output),
}, null, 2));

await browser.close();
