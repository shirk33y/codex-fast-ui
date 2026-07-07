# Plan: uruchomienie codex-fast-ui jako VS Code extension

Data: 2026-07-06

## Cel

Dać `codex-fast-ui` tryb uruchamiany z VS Code jako panel webview, bez utraty obecnej ścieżki web/dev i bez obchodzenia istniejącego protokołu Codex app-server. Pierwszy milestone powinien pokazać prawdziwy panel w VS Code, listę wątków i live submit przez ten sam JSON-RPC/app-server flow, który dziś obsługuje Dioxus web.

## Wnioski z researchu

- VS Code webview nie może ładować zwykłych plików lokalnych bezpośrednio. Assety extension trzeba przepuścić przez `webview.asWebviewUri`, a dostęp do nich ograniczyć przez `localResourceRoots`.
- Webview powinien mieć ścisły CSP. Oficjalny wzorzec używa `default-src 'none'`, `script-src ${webview.cspSource}` i `style-src ${webview.cspSource}`; inline script/style są przez to problemem.
- Komunikacja webview <-> extension host idzie przez `webview.postMessage()` oraz `acquireVsCodeApi().postMessage(...)`. Dane muszą być JSON-serializable.
- `acquireVsCodeApi()` wolno wywołać raz na sesję webview; instancję trzeba zachować i nie wyciekać jej globalnie.
- `retainContextWhenHidden` działa, ale ma wysoki koszt pamięci. Domyślnie lepsze są `getState`/`setState` plus odtworzenie panelu serializerem.
- Extension host może działać lokalnie, zdalnie albo jako web worker. Ponieważ ten projekt musi uruchamiać `codex app-server`, czytać workspace i potencjalnie spawnować procesy, MVP powinien być Node extension, nie web-only extension.
- Przy Remote/SSH/Codespaces wybór `extensionKind` jest decyzją produktową: `workspace` daje dostęp do workspace i procesów po stronie zdalnej, `ui` daje niską latencję UI, ale nie rozwiązuje uruchamiania sidecarów w workspace. Dla Codex bardziej naturalny jest `["workspace", "ui"]`.
- Obecny root `package.json` jest używany tylko do Tailwind. Nie należy go w ciemno zamieniać w manifest extension; bezpieczniej dodać osobny pakiet `vscode-extension/`.

Źródła:

- VS Code Webview API: https://code.visualstudio.com/api/extension-guides/webview
- VS Code Extension Host: https://code.visualstudio.com/api/advanced-topics/extension-host
- VS Code API `ExtensionContext`: https://code.visualstudio.com/api/references/vscode-api#ExtensionContext
- VS Code bundling: https://code.visualstudio.com/api/working-with-extensions/bundling-extension

## Stan projektu

- UI startuje przez `src/main.rs` i `dioxus::launch(app)` dla web; tryb native używa `dioxus-native`.
- `Dioxus.toml` ma `default_platform = "desktop"`, `out_dir = "dist"` i assety w `public`.
- Dev web path to `scripts/dev.sh`: buduje Tailwind, odpala `codex app-server --listen ws://127.0.0.1:4500`, potem `dx serve --web --fullstack true` z interaktywnym targetem Dioxusa pod `target/dx-dev`. Test/capture scripts używają osobnych targetów pod `target/dx-test`.
- Warstwa Codex jest w `src/app_server.rs`. Publiczne funkcje UI są dziś Dioxus `#[server]`: `list_threads`, `read_thread`, `submit_prompt`, `stream_turn_events`, `archive_thread`, `interrupt_turn`, `steer_turn`, `search_threads`.
- Właściwy protokół do Codex app-server to JSON-RPC po WebSocket; domyślny URL jest brany z `CODEX_APP_SERVER_WS` albo `ws://127.0.0.1:4500`.
- To oznacza, że statyczne assety Dioxus w VS Code webview nie wystarczą. Obecny wasm klient oczekuje Dioxus fullstack server functions. Extension musi albo uruchomić pełny Dioxus server i ładować go jako lokalny web app, albo zastąpić server functions mostem webview -> extension host -> Codex app-server.

## Rekomendowana architektura

Wybrać bridge przez extension host, nie iframe/localhost jako docelową architekturę.

```
VS Code command
  -> Extension host TypeScript
  -> WebviewPanel z Dioxus web assets
  -> wasm UI transport przez postMessage
  -> Extension host RPC router
  -> codex app-server sidecar
  -> Codex JSON-RPC/WebSocket
```

Powód: localhost server jest szybszy jako spike, ale źle pasuje do CSP, Remote/SSH, port management i packagingu. Bridge utrzymuje webview jako zamknięty kontener VS Code, a extension host bierze odpowiedzialność za procesy, workspace, storage i logi.

## Fazy

### 0. Spike techniczny assetów i CSP

- Dodać jednorazowy build eksperymentalny, który generuje web assety Dioxus do katalogu konsumowanego przez extension, np. `vscode-extension/media/app/`.
- Sprawdzić, czy produkcyjny Dioxus web output ma inline bootstrap/hydration script. Jeśli tak, wybrać jedną z dróg:
  - wygenerować CSP z nonce dla minimalnego inline bootstrapu, albo
  - przenieść bootstrap do zewnętrznego pliku, jeśli Dioxus build na to pozwala.
- Zrobić minimalny WebviewPanel z `enableScripts: true`, `localResourceRoots` tylko na `media/`, `asWebviewUri` dla `.js`, `.wasm`, `.css` i assetów.
- Kryterium zakończenia: panel VS Code pokazuje statyczny shell UI z fixture, bez requestów do Dioxus server functions.

### 1. Wydzielenie transportu po stronie UI

- Wprowadzić cienki interfejs transportowy dla operacji używanych przez UI:
  - `list_threads(search_term)`
  - `read_thread(thread_id)`
  - `list_models()`
  - `submit_prompt(request)`
  - `stream_turn_events(thread_id)`
  - `archive_thread(thread_id)`
  - `interrupt_turn(thread_id, turn_id)`
  - `steer_turn(request)`
  - `search_threads(search_term)`
- Zachować obecne `#[server]` jako implementację dla trybu web/fullstack.
- Dodać implementację `vscode` kompilowaną dla wasm, która serializuje żądania do JS przez `wasm-bindgen` i dostaje odpowiedź jako Promise.
- Nie rozlewać warunków `cfg` po komponentach. `AppContent` powinien nadal wołać jedną warstwę API.
- Kryterium zakończenia: istniejące testy logiki UI przechodzą, a web/fullstack nadal używa obecnego app-server path.

### 2. Extension host jako RPC router

- Dodać `vscode-extension/` z własnym `package.json`, `tsconfig.json`, `src/extension.ts`, `src/webview.ts`, `src/codexAppServer.ts`, `src/rpc.ts`.
- Manifest:
  - `activationEvents`: command otwierający panel.
  - `contributes.commands`: `codexFastUi.open`.
  - `main`: zbundlowany `dist/extension.js`.
  - `extensionKind`: `["workspace", "ui"]`.
- Router ma obsługiwać request/response ID, cancellation/dispose, timeouts i błędy jako stabilny JSON:
  - webview -> `{ id, method, params }`
  - extension -> `{ id, result }` albo `{ id, error }`
  - stream -> `{ method: "event", params: { subscriptionId, payload } }`
- Extension host powinien bezpośrednio rozmawiać z `codex app-server` przez WebSocket. Nie implementować protokołu Codex od zera w TypeScript; tylko przenieść istniejące metody JSON-RPC.
- Kryterium zakończenia: panel potrafi pobrać listę wątków przez extension host.

### 3. Zarządzanie Codex app-server sidecarem

- Przenieść logikę ze `scripts/app-server.sh` do TypeScript albo dodać mały Rust/Node helper, ale zachować te same semantyki:
  - health przez `/readyz`;
  - port domyślny `4500`, ale z fallbackiem na wolny port;
  - env override przez ustawienie VS Code, np. `codexFastUi.appServerWs`;
  - reuse istniejącego zdrowego app-servera;
  - clean shutdown na dispose extension/panelu tylko jeśli proces został uruchomiony przez extension.
- Logi pisać do `context.logUri`, a stan procesu do `context.globalStorageUri` albo workspace storage, nie do repo `.tmp`.
- Nie odpalać testów ani app-servera przeciw live user DB w automatyce bez jawnego wyboru użytkownika; w testach używać fake app-serverów z `.agents/scripts`.
- Kryterium zakończenia: extension uruchamia albo wykrywa app-server i pokazuje czytelny status w panelu.

### 4. Live streaming i pending requests

- Zmapować obecne `stream_turn_events` na subskrypcję extension hosta.
- Extension host utrzymuje jeden WebSocket do Codex app-servera na panel lub workspace i rozsyła eventy do webview.
- Webview bridge musi obsłużyć:
  - `turn/started`, item notifications, pending-request requests, `turn/completed`;
  - submit prompt w nowym i istniejącym wątku;
  - interrupt/steer/respond-to-pending-request.
- Regresję oprzeć o istniejące fake app-server scripts, rozszerzone o webview transport.
- Kryterium zakończenia: przypadek "prompt submitted but response appears only after refresh" przechodzi w Extension Development Host.

### 5. Integracja z VS Code UX

- Panel:
  - `WebviewPanelSerializer` dla restore po restarcie.
  - `getState`/`setState` dla selected thread, draft, scroll status.
  - `retainContextWhenHidden` tylko jako świadoma opcja po pomiarze.
- Workspace:
  - domyślny `cwd` z aktywnego workspace folder.
  - command palette: open panel, new chat from selection, explain current file/range.
  - status bar item pokazujący app-server health i aktywny model.
- Theme:
  - użyć klas VS Code body theme albo CSS variables `--vscode-*` jako adapter theme, bez psucia obecnego Tailwind outputu.
- Kryterium zakończenia: podstawowy przepływ jest naturalny dla VS Code, nie tylko "strona w ramce".

### 6. Packaging i CI

- Dodać build pipeline:
  - `scripts/build-tailwind.sh`
  - `dx build --web --release` albo odpowiednik potwierdzony w spike
  - kopiowanie/normalizacja assetów do `vscode-extension/media/app/`
  - `npm run compile` w `vscode-extension/`
  - `vsce package` jako osobny target.
- Bundling extension hosta przez esbuild, zgodnie z oficjalnym zaleceniem VS Code.
- `.vscodeignore` musi włączać zbundlowany extension JS i media app, a wycinać źródła, cache, target i node_modules niepotrzebne runtime.
- Release per platform dopiero gdy sidecar wymaga pakowania binarek. Jeśli wymagamy zainstalowanego `codex` z PATH, MVP może być platform-neutral.
- Kryterium zakończenia: `.vsix` instaluje się lokalnie i otwiera działający panel.

## Testy

- Unit:
  - Rust tests dla nowego transport API bez zmiany semantyki `PromptSubmitRequest` i stream frame mappingu.
  - TypeScript tests dla RPC routera: request/response, timeout, dispose, stream unsubscribe, error mapping.
- Integration:
  - Extension host test z fake app-serverem, bez live user DB.
  - Webview smoke w Extension Development Host: open panel, load fixture, list threads, submit prompt, stream update visible.
- Parity:
  - Zachować obecne desktop/rendering parity scripts dla Dioxus DOM.
  - Dodać snapshot/diff dla webview DOM, ale porównywać render output, nie VS Code chrome.

## Ryzyka i decyzje do podjęcia

- Największe ryzyko: Dioxus fullstack `#[server]` jest dziś częścią publicznego API UI. Trzeba wydzielić transport bez dużej przebudowy komponentów.
- CSP może wymusić modyfikację sposobu emitowania Dioxus assetów, szczególnie jeśli build zostawia inline bootstrap.
- Remote VS Code może uruchomić extension host gdzie indziej niż UI. Dlatego bridge powinien zakładać, że app-server żyje przy workspace, nie przy lokalnym Electron UI.
- Jeśli `codex app-server` nie jest dostępny w PATH extension hosta, trzeba dodać konfigurację ścieżki binarki i czytelny onboarding error.
- Port `4500` nie może być twardym założeniem w extension. Reuse jest OK, ale collision musi mieć fallback i jasny status.
- Packaging sidecar binaries zwiększy zakres release. MVP powinien preferować istniejący `codex` z PATH.

## Proponowany pierwszy PR

Zakres ma być mały i odwracalny:

1. Dodać `vscode-extension/` z minimalnym WebviewPanel i commandem `codexFastUi.open`.
2. Dodać build script kopiujący aktualny Dioxus web output do `vscode-extension/media/app/`.
3. Załadować statyczny UI/fixture w webview z poprawnym `asWebviewUri`, `localResourceRoots` i CSP.
4. Dodać dokumentowany "known gap": brak live app-server transportu w pierwszym PR.
5. Dodać smoke test albo ręczny `.agents/scripts/0127-*` runner dla Extension Development Host dopiero gdy pierwszy panel startuje.

Drugi PR powinien już wydzielać transport i podłączać `list_threads` przez extension host. Nie mieszać scaffoldingu VS Code z refaktorem `app_server.rs` w jednym dużym diffie.
