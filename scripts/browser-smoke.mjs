#!/usr/bin/env node
import { chromium } from "playwright";
import { access } from "node:fs/promises";

const defaultAddr = process.env.CODEX_FAST_UI_ADDR ?? "127.0.0.1";
const defaultPort = process.env.CODEX_FAST_UI_TEST_PORT ?? "10110";
const url =
  process.env.CODEX_FAST_UI_URL ?? `http://${defaultAddr}:${defaultPort}/`;
const errors = [];
const responseFailures = [];
const browserCandidates = [
  process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE,
  "/usr/bin/chromium-browser",
  "/usr/bin/chromium",
  "/usr/bin/google-chrome",
  "/usr/bin/chrome",
  ...(process.env.DISPLAY
    ? [
        "/var/lib/flatpak/exports/bin/com.google.Chrome",
        "/var/lib/flatpak/exports/bin/org.chromium.Chromium",
      ]
    : []),
].filter(Boolean);

async function firstExisting(paths) {
  for (const path of paths) {
    try {
      await access(path);
      return path;
    } catch {
      // Try the next browser candidate.
    }
  }
  return undefined;
}

const executablePath = await firstExisting(browserCandidates);
let browser;
try {
  browser = await chromium.launch({
    ...(executablePath ? { executablePath } : {}),
    args: ["--no-sandbox"],
  });
} catch (error) {
  console.error(
    [
      "browser smoke unavailable: Chromium could not be launched.",
      executablePath
        ? `candidate executable failed: ${executablePath}`
        : "no system Chromium executable found; Playwright browser cache may be missing",
      "set PLAYWRIGHT_CHROMIUM_EXECUTABLE or run `npx playwright install chromium`.",
      error?.message ?? String(error),
    ].join("\n"),
  );
  process.exit(75);
}
const page = await browser.newPage();

await page.addInitScript(() => {
  const errors = [];
  const push = (kind, value) => {
    errors.push(`${kind}: ${value}`);
    globalThis.__codexClientErrors = errors;
  };

  globalThis.__codexClientErrors = errors;

  window.addEventListener("error", (event) => {
    push("window error", event.error?.stack ?? event.message ?? "unknown");
  });

  window.addEventListener("unhandledrejection", (event) => {
    const reason = event.reason;
    push(
      "unhandled rejection",
      reason?.stack ?? reason?.message ?? String(reason ?? "unknown"),
    );
  });

  const originalError = console.error.bind(console);
  console.error = (...args) => {
    push("console error", args.map((arg) => String(arg)).join(" "));
    originalError(...args);
  };
});

page.on("console", (message) => {
  if (message.type() === "error") {
    errors.push(`console error: ${message.text()}`);
  }
});

page.on("pageerror", (error) => {
  errors.push(`page error: ${error.stack ?? error.message}`);
});

page.on("requestfailed", (request) => {
  const failure = request.failure();
  responseFailures.push(
    `request failed: ${request.method()} ${request.url()}${failure ? ` (${failure.errorText})` : ""}`,
  );
});

page.on("response", async (response) => {
  if (response.status() >= 500) {
    let body = "";
    try {
      body = await response.text();
    } catch {
      // Ignore unreadable bodies; the status code is already enough signal.
    }
    responseFailures.push(
      `response ${response.status()}: ${response.url()}${body ? `\n${body.slice(0, 500)}` : ""}`,
    );
  }
});

try {
  await page.goto(url, { waitUntil: "domcontentloaded", timeout: 15_000 });
  await page.waitForTimeout(5_000);

  const bodyText = await page.evaluate(() => document.body?.innerText ?? "");
  const clientErrors = await page.evaluate(
    () => globalThis.__codexClientErrors ?? [],
  );
  if (
    /panicked at|AlreadyBorrowed|RuntimeError|unreachable executed|error running server function|WebSocket open failed|Connection refused/i.test(
      bodyText,
    )
  ) {
    errors.push(`panic text rendered in body: ${bodyText.slice(0, 500)}`);
  }
  for (const clientError of clientErrors) {
    errors.push(`client error: ${clientError}`);
  }

  const bodyLength = bodyText.trim().length;
  if (bodyLength === 0) {
    errors.push("body rendered no text after app load");
  }

  await smokeDropdownMenu("Model");
  await smokeDropdownMenu("Effort");

  const newChatButton = page.getByTestId("new-chat-button");
  if ((await newChatButton.count()) > 0) {
    await newChatButton.first().click();
    await page.waitForTimeout(250);
    if ((await page.getByLabel("Project").count()) > 0) {
      await smokeDropdownMenu("Project");
    }
  }

  const threadMenuTrigger = page.getByTestId("sidebar-thread-menu-trigger");
  if ((await threadMenuTrigger.count()) > 0) {
    const trigger = threadMenuTrigger.first();
    await trigger.focus();
    await page.keyboard.press("Enter");
    await expectVisible(
      '[data-testid="sidebar-thread-menu"]',
      "sidebar thread menu opens",
    );
    await page.keyboard.press("Escape");
    await expectHidden(
      '[data-testid="sidebar-thread-menu"]',
      "sidebar thread menu closes on Escape",
    );
  }
} catch (error) {
  errors.push(`navigation failed: ${error.stack ?? error.message}`);
} finally {
  const close = browser.close();
  const timeout = new Promise((_, reject) => {
    setTimeout(() => reject(new Error("browser close timed out")), 5_000);
  });
  await Promise.race([close, timeout]).catch((error) => {
    errors.push(`browser shutdown failed: ${error.message}`);
    browser.process()?.kill("SIGKILL");
  });
}

if (responseFailures.length > 0) {
  errors.push(...responseFailures);
}

if (errors.length > 0) {
  console.error(errors.join("\n\n"));
  process.exit(1);
}

console.log(`runtime smoke ok: ${url}`);

async function smokeDropdownMenu(label) {
  const trigger = page.getByLabel(label).first();
  if ((await trigger.count()) === 0) {
    errors.push(`${label} dropdown trigger was not rendered`);
    return;
  }

  await trigger.focus();
  const focusedLabel = await page.evaluate(
    () => document.activeElement?.getAttribute("aria-label") ?? "",
  );
  if (focusedLabel !== label) {
    errors.push(`${label} dropdown trigger did not receive focus`);
  }

  await page.keyboard.press("Enter");
  await expectVisible(
    '[data-testid="composer-popup-select"]',
    `${label} dropdown opens from keyboard`,
  );

  await page.keyboard.press("Escape");
  await expectHidden(
    '[data-testid="composer-popup-select"]',
    `${label} dropdown closes on Escape`,
  );

  await trigger.click();
  await expectVisible(
    '[data-testid="composer-popup-select"]',
    `${label} dropdown opens from click`,
  );
  await page.mouse.click(4, 4);
  await expectHidden(
    '[data-testid="composer-popup-select"]',
    `${label} dropdown closes on outside click`,
  );
}

async function expectVisible(selector, description) {
  try {
    await page
      .locator(selector)
      .first()
      .waitFor({ state: "visible", timeout: 2_000 });
  } catch (error) {
    errors.push(`${description}: ${error.message}`);
  }
}

async function expectHidden(selector, description) {
  try {
    await page
      .locator(selector)
      .first()
      .waitFor({ state: "hidden", timeout: 2_000 });
  } catch (error) {
    errors.push(`${description}: ${error.message}`);
  }
}
