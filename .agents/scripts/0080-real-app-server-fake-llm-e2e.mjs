#!/usr/bin/env node
// DESCRIPTION: Browser phases for real app-server plus fake Responses API smoke.
// USAGE: node .agents/scripts/0080-real-app-server-fake-llm-e2e.mjs <create|append|fail> <ui-url> [thread-id]

import { chromium } from "playwright";
import { existsSync } from "node:fs";
import { mkdir, writeFile } from "node:fs/promises";
import path from "node:path";

const phase = process.argv[2];
const uiUrl = process.argv[3];
const threadId = process.argv[4] ?? "";

if (!["create", "append", "fail"].includes(phase) || !uiUrl) {
  console.error("usage: real-app-server-fake-llm-e2e.mjs <create|append|fail> <ui-url> [thread-id]");
  process.exit(2);
}
if (phase === "append" && !threadId) {
  console.error("append phase requires thread id");
  process.exit(2);
}

const artifactDir = ".agents/artifacts/0081-real-app-server-fake-llm-e2e";
const marker = `REAL_APP_SERVER_FAKE_LLM_${phase.toUpperCase()}_${new Date()
  .toISOString()
  .replaceAll(/[-:.TZ]/g, "")
  .slice(0, 14)}`;
const prompt = `Odpowiedz dokladnie tym tekstem i niczym wiecej: ${marker}`;
const expectedFailure = "simulated failure";

await mkdir(artifactDir, { recursive: true });

let browser;
let page;

async function state() {
  if (!page) {
    return { phase, marker, error: "page not initialized" };
  }
  return page.evaluate((markerText) => {
    const bodyText = document.body?.innerText ?? "";
    return {
      url: location.href,
      selectedThread: document
        .querySelector('[data-testid="conversation-scroll"]')
        ?.getAttribute("data-thread-id"),
      notice: document.querySelector('[data-testid="app-notice"]')?.innerText ?? null,
      promptValues: [...document.querySelectorAll('[data-testid="composer-prompt"]')].map(
        (element) => element.value,
      ),
      sendDisabled: [...document.querySelectorAll('[data-testid="composer-send-button"]')].map(
        (element) => element.hasAttribute("disabled"),
      ),
      marker: markerText,
      markerCount: bodyText.match(new RegExp(markerText, "g"))?.length ?? 0,
      streamingVisible: bodyText.includes("Streaming response..."),
      sidebarThreadIds: [...document.querySelectorAll('[data-testid="sidebar-thread-row"]')].map(
        (row) => row.getAttribute("data-thread-id"),
      ),
      bodyHead: bodyText.slice(0, 1200),
    };
  }, marker);
}

async function writeArtifacts(prefix) {
  const snapshot = await state();
  await writeFile(
    path.join(artifactDir, `${prefix}-${phase}-state.json`),
    `${JSON.stringify(snapshot, null, 2)}\n`,
  );
  if (page) {
    await page.screenshot({
      path: path.join(artifactDir, `${prefix}-${phase}.png`),
      fullPage: true,
    });
  }
  return snapshot;
}

async function fail(message) {
  const snapshot = await writeArtifacts("failure");
  console.error(
    `${message}; phase=${phase}; marker=${marker}; selected=${snapshot.selectedThread}; url=${snapshot.url}`,
  );
  process.exit(1);
}

async function waitFor(label, predicate, timeoutMs = 120_000, arg = null) {
  try {
    await page.waitForFunction(predicate, arg, { timeout: timeoutMs, polling: 500 });
  } catch {
    await fail(`timed out waiting for ${label}`);
  }
}

async function gotoWithRetry(url, attempts = 10) {
  let lastError;
  for (let index = 0; index < attempts; index += 1) {
    try {
      await page.goto(url, { waitUntil: "domcontentloaded" });
      return;
    } catch (error) {
      lastError = error;
      await page.waitForTimeout(1000);
    }
  }
  throw lastError;
}

try {
  const chromiumCandidates = [
    `${process.env.HOME}/.cache/ms-playwright/chromium-1208/chrome-linux64/chrome`,
    `${process.env.HOME}/.cache/puppeteer/chrome/linux-148.0.7778.167/chrome-linux64/chrome`,
    `${process.env.HOME}/.cache/puppeteer/chrome-headless-shell/linux-148.0.7778.167/chrome-headless-shell-linux64/chrome-headless-shell`,
  ];
  const executablePath = chromiumCandidates.find((candidate) => existsSync(candidate));
  browser = await chromium.launch({ headless: true, executablePath });
  page = await browser.newPage();
  page.on("console", (message) => {
    const text = message.text();
    if (/submit prompt|app-server|thread|error|warn/i.test(text)) {
      console.error(`browser console ${message.type()}: ${text}`);
    }
  });

  const target = new URL(uiUrl);
  if (phase === "append") {
    target.searchParams.set("thread", threadId);
  }
  await gotoWithRetry(target.toString());
  await waitFor(
    "composer prompt",
    () => Boolean(document.querySelector('[data-testid="composer-prompt"]')),
    45_000,
  );

  if (phase === "create" || phase === "fail") {
    if (phase === "fail") {
      await waitFor(
        "existing sidebar thread before new chat",
        () => document.querySelectorAll('[data-testid="sidebar-thread-row"]').length > 0,
        45_000,
      );
    }
    await page.locator('[data-testid="new-chat-button"]').click();
    await waitFor(
      "new chat selected before submit",
      () =>
        document
          .querySelector('[data-testid="conversation-scroll"]')
          ?.getAttribute("data-thread-id") === "new-chat",
      45_000,
    );
    await page.waitForTimeout(1000);
    const newChatStillSelected = await page.evaluate(
      () =>
        document
          .querySelector('[data-testid="conversation-scroll"]')
          ?.getAttribute("data-thread-id") === "new-chat" &&
        !location.search.includes("thread="),
    );
    if (!newChatStillSelected) {
      await fail("new chat selection did not persist before submit");
    }
  } else {
    await waitFor(
      "selected existing thread",
      (expectedThreadId) =>
        document
          .querySelector('[data-testid="conversation-scroll"]')
          ?.getAttribute("data-thread-id") === expectedThreadId,
      45_000,
      threadId,
    );
  }

  const promptInput = page.locator('[data-testid="composer-prompt"]').last();
  const sendButton = page.locator('[data-testid="composer-send-button"]').last();
  const inputReadyAt = Date.now() + 30_000;
  while (Date.now() < inputReadyAt) {
    await promptInput.fill(prompt);
    await page.waitForTimeout(250);
    let ready = await page.evaluate((expectedPrompt) => {
      const prompts = [...document.querySelectorAll('[data-testid="composer-prompt"]')];
      const buttons = [...document.querySelectorAll('[data-testid="composer-send-button"]')];
      return prompts.at(-1)?.value === expectedPrompt && !buttons.at(-1)?.hasAttribute("disabled");
    }, prompt);
    if (ready) {
      break;
    }
    await page.evaluate((expectedPrompt) => {
      const promptElement = [...document.querySelectorAll('[data-testid="composer-prompt"]')].at(-1);
      if (!promptElement) {
        return;
      }
      promptElement.value = expectedPrompt;
      promptElement.dispatchEvent(new Event("input", { bubbles: true }));
      promptElement.dispatchEvent(new Event("change", { bubbles: true }));
    }, prompt);
    await page.waitForTimeout(500);
    ready = await page.evaluate((expectedPrompt) => {
      const prompts = [...document.querySelectorAll('[data-testid="composer-prompt"]')];
      const buttons = [...document.querySelectorAll('[data-testid="composer-send-button"]')];
      return prompts.at(-1)?.value === expectedPrompt && !buttons.at(-1)?.hasAttribute("disabled");
    }, prompt);
    if (ready) {
      break;
    }
  }
  if (await sendButton.isDisabled()) {
    await fail("timed out waiting for send button enabled");
  }
  if (phase === "create" || phase === "fail") {
    const selectedBeforeSubmit = await page.evaluate(
      () =>
        document
          .querySelector('[data-testid="conversation-scroll"]')
          ?.getAttribute("data-thread-id") ?? null,
    );
    if (selectedBeforeSubmit !== "new-chat") {
      await fail(`new chat selection changed before submit: ${selectedBeforeSubmit}`);
    }
  }
  await sendButton.click();

  if (phase === "fail") {
    await waitFor(
      "stream error detail",
      (expected) =>
        (document.querySelector('[data-testid="app-notice"]')?.innerText ?? "").includes(
          expected,
        ),
      120_000,
      expectedFailure,
    );
    await waitFor(
      "streaming status cleared after error",
      () => !(document.body?.innerText ?? "").includes("Streaming response..."),
      45_000,
    );
    const finalState = await writeArtifacts("final");
    console.log(JSON.stringify({ phase, marker, notice: finalState.notice }));
  } else {
    await waitFor(
      "assistant marker rendered",
      (markerText) =>
        ((document.body?.innerText ?? "").match(new RegExp(markerText, "g")) ?? []).length >= 2,
      120_000,
      marker,
    );
    await waitFor(
      "streaming status cleared",
      () => !(document.body?.innerText ?? "").includes("Streaming response..."),
      45_000,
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

    const finalState = await writeArtifacts("final");
    if (!finalState.selectedThread || finalState.selectedThread === "new-chat") {
      await fail("selected thread did not resolve to a persisted thread");
    }
    await waitFor(
      "selected thread visible in sidebar",
      (selectedThread) =>
        Boolean(
          document.querySelector(
            `[data-testid="sidebar-thread-row"][data-thread-id="${selectedThread}"]`,
          ),
        ),
      45_000,
      finalState.selectedThread,
    );
    console.log(JSON.stringify({ phase, marker, threadId: finalState.selectedThread }));
  }
} finally {
  await browser?.close();
}
