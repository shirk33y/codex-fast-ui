#!/usr/bin/env node

const wsUrl = process.argv[2] ?? "ws://127.0.0.1:4500";
const readyzUrl = wsUrl.replace(/^ws:/, "http:").replace(/^wss:/, "https:") + "/readyz";

try {
  const response = await fetch(readyzUrl);
  if (!response.ok) {
    throw new Error(`readyz returned HTTP ${response.status}`);
  }
  console.log(`app-server healthy: ${readyzUrl}`);
} catch (error) {
  console.error(error instanceof Error ? error.message : String(error));
  process.exitCode = 1;
}
