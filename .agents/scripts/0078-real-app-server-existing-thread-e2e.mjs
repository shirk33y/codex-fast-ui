#!/usr/bin/env node
// DESCRIPTION: Playwright implementation for real app-server existing-thread append smoke.
// USAGE: node .agents/scripts/0078-real-app-server-existing-thread-e2e.mjs <thread-id> [ui-url]

import { chromium } from "playwright";
import { existsSync } from "node:fs";
import { mkdir, writeFile } from "node:fs/promises";
import path from "node:path";

const threadId = process.argv[2];
const uiUrl =
  process.argv[3] ?? process.env.CODEX_FAST_UI_REAL_E2E_URL ?? "http://127.0.0.1:10110/";

if (!threadId) {
  console.error("thread id required");
  process.exit(2);
}

const artifactDir = ".agents/artifacts/0077-real-app-server-existing-thread-e2e";
const marker = `REAL_APP_SERVER_APPEND_E2E_${new Date()
  .toISOString()
  .replaceAll(/[-:.TZ]/g, "")
  .slice(0, 14)}`;
const prompt = `Odpowiedz dokladnie tym tekstem i niczym wiecej: ${marker}`;

await mkdir(artifactDir, { recursive: true });

let browser;
let page;

async function pageState() {
  if (!page) {
    return { marker, error: "page not initialized" };
  }
  return page.evaluate((markerText) => {
    const bodyText = document.body?.innerText ?? "";
    return {
      url: location.href,
      selectedThread: document
        .querySelector('[data-testid="conversation-scroll"]')
        ?.getAttribute("data-thread-id"),
      notice: document.querySelector('[data-testid="app-notice"]')?.innerText ?? null,
      composerSending:
        document
          .querySelector('[data-testid="composer"]')
          ?.getAttribute("data-cfu-sending") ?? null,
      promptValues: [...document.querySelectorAll('[data-testid="composer-prompt"]')].map(
        (element) => element.value,
      ),
      sendDisabled: [...document.querySelectorAll('[data-testid="composer-send-button"]')].map(
        (element) => element.hasAttribute("disabled"),
      ),
      marker: markerText,
      markerCount: bodyText.match(new RegExp(markerText, "g"))?.length ?? 0,
      bodyHead: bodyText.slice(0, 1000),
    };
  }, marker);
}

async function writeArtifacts(prefix = "final") {
  const state = await pageState();
  await writeFile(
    path.join(artifactDir, `${prefix}-state.json`),
    `${JSON.stringify(state, null, 2)}\n`,
  );
  await writeFile(path.join(artifactDir, `${prefix}-body.txt`), `${state.bodyHead ?? ""}\n`);
  if (page) {
    await page.screenshot({ path: path.join(artifactDir, `${prefix}.png`), fullPage: true });
  }
  return state;
}

async function fail(message) {
  const state = await writeArtifacts("failure");
  console.error(`${message}; marker=${marker}; selected=${state.selectedThread}; url=${state.url}`);
  process.exit(1);
}

async function waitFor(label, predicate, timeoutMs = 180_000, arg = null) {
  try {
    await page.waitForFunction(predicate, arg, { timeout: timeoutMs, polling: 500 });
  } catch {
    await fail(`timed out waiting for ${label}`);
  }
}

try {
  const chromiumCandidates = [
    `${process.env.HOME}/.cache/ms-playwright/chromium-1208/chrome-linux64/chrome`,
    `${process.env.HOME}/.cache/puppeteer/chrome/linux-148.0.7778.167/chrome-linux64/chrome`,
    `${process.env.HOME}/.cache/puppeteer/chrome-headless-shell/linux-148.0.7778.167/chrome-headless-shell-linux64/chrome-headless-shell`,
  ];
  const executablePath = chromiumCandidates.find((candidate) => existsSync(candidate));
  browser = await chromium.launch({
    headless: true,
    executablePath,
  });
  page = await browser.newPage();
  page.on("console", (message) => {
    const text = message.text();
    if (/submit prompt|app-server|thread|error|warn/i.test(text)) {
      console.error(`browser console ${message.type()}: ${text}`);
    }
  });

  const target = new URL(uiUrl);
  target.searchParams.set("thread", threadId);
  await page.goto(target.toString(), { waitUntil: "domcontentloaded" });

  await waitFor(
    "selected thread",
    (expectedThreadId) =>
      document
        .querySelector('[data-testid="conversation-scroll"]')
        ?.getAttribute("data-thread-id") === expectedThreadId,
    30_000,
    threadId,
  );
  await waitFor(
    "composer prompt",
    () => Boolean(document.querySelector('[data-testid="composer-prompt"]')),
    30_000,
  );

  const promptInput = page.locator('[data-testid="composer-prompt"]').last();
  const sendButton = page.locator('[data-testid="composer-send-button"]').last();
  const inputReadyAt = Date.now() + 30_000;
  while (Date.now() < inputReadyAt) {
    await promptInput.fill(prompt);
    await page.waitForTimeout(300);
    const ready = await page.evaluate((expectedPrompt) => {
      const prompts = [...document.querySelectorAll('[data-testid="composer-prompt"]')];
      const buttons = [...document.querySelectorAll('[data-testid="composer-send-button"]')];
      return prompts.at(-1)?.value === expectedPrompt && !buttons.at(-1)?.hasAttribute("disabled");
    }, prompt);
    if (ready) {
      break;
    }
    await page.waitForTimeout(700);
  }
  if (await sendButton.isDisabled()) {
    await fail("timed out waiting for send button enabled");
  }
  await sendButton.click();

  await waitFor(
    "prompt marker rendered twice",
    (markerText) =>
      ((document.body?.innerText ?? "").match(new RegExp(markerText, "g")) ?? []).length >= 2,
    180_000,
    marker,
  );
  await waitFor(
    "composer stopped sending",
    () =>
      document
        .querySelector('[data-testid="composer"]')
        ?.getAttribute("data-cfu-sending") !== "true",
  );
  await waitFor(
    "no thread-not-found banner",
    () =>
      !(document.querySelector('[data-testid="app-notice"]')?.innerText ?? "")
        .toLowerCase()
        .includes("thread not found"),
  );
  await waitFor(
    "no system error banner",
    () =>
      !(document.querySelector('[data-testid="app-notice"]')?.innerText ?? "")
        .toLowerCase()
        .includes("system error"),
  );

  await writeArtifacts("final");
  console.log(`real app-server append e2e passed marker=${marker}`);
} finally {
  await browser?.close();
}
