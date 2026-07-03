# Obszary (moduły) aplikacji webview Codex

Na podstawie analizy 416 plików JS (29.8MB) w `extracted/app-asar/webview/assets/`.

Klasyfikacja: nazwa pliku → content heuristics (rolldown-runtime + scopeName/patterns/editor.background).

## Główne obszary (>0.5MB)

### shared:worktree — 6.33MB (12 plików)
Współdzielone kawałki Vite dla funkcji worktree/remote. Kod inicjalizacji worktree, paneli zdalnych, widoków sesji środowiskowych. Największy obszar, bo Vite agreguje w duże chunki wiele stron.

### workbook — 4.32MB (9 plików)
`.codex/workbook` — odpowiednik scratchpada/playground. Import/export CSV i Markdown.

### shared:remote-conversation — 3.67MB (26 plików)
Współdzielone UI konwersacji zdalnej — lista wątków, panel nowego wątku, przełączanie projektów. Duży bo Vite łączy wiele stron w jeden chunk.

### shared:onboarding — 3.15MB (6 plików)
Wizard pierwszego uruchomienia, tutoriale, konfiguracja początkowa.

### page-shell — 1.56MB (2 pliki)
Główny layout aplikacji: sidebar, header, routing, przełączanie widoków (`<Page>`).

### popcorn-ui — 1.38MB (5 plików)
Panele Electron: `PopcornElectronDocumentPanel`, `WorkbookPanel`, `PresentationPanel`. Osobne okna dla dokumentów/workbooków.

### settings — 1.16MB (28 plików)
~28 ekranów ustawień: ogólne, git, MCP, hooks, cloud, wygląd, personalizacja, subskrypcja, komputer-use, przeglądarka, lokalne środowiska, worktree, pluginy, experimental-features, code-review, agenci.

### shared:automation — 0.94MB (1 plik)
Strona `/automations` — zarządzanie automatycznymi akcjami.

### conversation-ui — 0.92MB (14 plików)
Renderowanie wątków konwersacji, starter cards, kolejkowanie wiadomości, nawigacja. Główny interfejs czatu. (Szczegółowy podział poniżej.)

### remote-worktree — 0.89MB (6 plików)
Konfiguracja połączeń zdalnych, wybór workspace'a, worktree init.

### content-rendering — 0.67MB (78 plików)
Głównie małe diagramy (`treeView-*`, `gitGraph-*`, `treemap-*`, `architecture-*`, `diagram-*`). Renderowane w markdown.

### vendor-deps — 0.51MB (38 plików)
Skompilowane artefakty NPM (`dist-`, `esm-`, `src-`, `pkg-`, `core-`). Nie app code.

### plugins — 0.39MB (6 plików)
Marketplace, strona szczegółów, odinstalowanie.

### code-editor — 0.33MB (2 pliki)
Highlight kodu, diff view.

### ui-components — 0.30MB (13 plików)
Współdzielone komponenty: toolbar, header, tabs, toggle, selectable list, search input, settings-empty-state. Własne komponenty aplikacji.

### pets-avatar — 0.27MB (11 plików)
System awatara Codex: overlay, stany (mówiący, słuchający, natywny/web).

### devtools — 0.27MB (2 pliki)
Debug modal — podgląd stanu aplikacji.

### onboarding — 0.22MB (3 pliki)
Strona i logika onboardingu (wizard z krokami, sugestie pluginów).

### pending-requests — 0.20MB (1 plik)
Panel oczekujących requestów (pending-request-item-panel).

### appgen — 0.18MB (5 plików)
Generator aplikacji AI: tworzenie, publikacja, udostępnianie, biblioteka.

### pull-requests — 0.18MB (2 pliki)
Przeglądarka PR-ów.

### mobile — 0.17MB (3 pliki)
Konfiguracja Codex Mobile (parowanie przez QR/dialog).

### home-dashboard — 0.16MB (8 plików)
Strona główna: ambient suggestions, announcements, tutorial cards, use-cases.

### shared:settings — 0.15MB (7 plików)
Współdzielone kawałki Vite dla stron ustawień.

### automation — 0.14MB (2 pliki)
Główna strona automatyzacji (osobno od shared chunka).

### profile — 0.13MB (1 plik)
Profil użytkownika.

### animations — 0.13MB (8 plików)
Animacje Lottie: searching, browsing, analyze_image, list_files, run_command, edit_files, to_do, local_context.

## Pozostałe obszary (<0.1MB)

| Obszar | Opis |
|---|---|
| lib-utils | Helpery: `use-*` hooki, `clone`, `array`, `filter`, `path`, `query-string` itp. |
| artifacts | Karty podglądu artifactów (preview, status, ikony). |
| cloud-env | Cloud environments settings page. |
| auth-onboarding | Login, first-run. |
| infra-middleware | Routing middleware, RPC, channel. |
| ui-assets | Ikony: star, plus-sm, play-outline, dock, connector-logo. |
| composer | Footer kompozytora, branch switcher. |
| input-accessibility | Skróty klawiszowe, import settings, global-dictation. |
| app-bootstrap | Main entry point, app-initial, app-main, prefetch. |
| projects | Lista projektów, open-source licences. |
| hotkey-ui | Okna skrótów (detail layout, home, new-thread, thread). |
| document-table | Widok dokumentów i tabel. |
| notebook | Podgląd notebooka (Jupyter? .ipynb?). |
| shared:appgen | Vite shared chunks dla appgen. |
| skills | Strona skills. |
| review-mode | Tryb przeglądu. |
| ai-features | Custom avatars, apps availability, recommended skills, feature catalog. |
| integrations | Legacy video plugins, analytics. |
| shared:other | Vite shared chunks nierozpoznane (page, pet-install-modal). |
| social-share | Share dialog, trending topics. |
| search-knowledge | Web search, internal knowledge icons. |
| branding | Codex avatar assets. |
| plans-billing | Dialogs upgrade plan, pricing. |
| mcp | MCP capability view. |
| new-thread | Panel nowego wątku. |
| setup-wizard | Kreator konfiguracji. |

---

## conversation-ui — szczegółowy podział

Moduł `conversation-ui` (0.92MB, 14 plików) zawiera UI konwersacji. Można go podzielić na 6 podobszarów:

### 1. Thread core — ~0.49MB
- `local-conversation-thread` (0.45MB) — główny komponent renderowania wątku: lista wiadomości, stan, API
- `thread-app-shell-chrome` (0.04MB) — otoczka/zakładki threada

### 2. Page containers — ~0.14MB
- `local-conversation-page` (0.05MB) — strona konwersacji lokalnej
- `remote-conversation-page` (0.09MB) — strona konwersacji zdalnej (integruje thread z routingiem)

### 3. Message navigation — ~0.06MB
- `thread-user-message-navigation-rail` (0.03MB) — nawigacja między wiadomościami użytkownika
- `thread-overflow-menu` (0.02MB) — menu ... dla wiadomości/wątku
- `queued-message-list` (0.02MB) — lista zakolejkowanych wiadomości

### 4. Scroll & virtualization — ~0.03MB
- `thread-scroll-layout` (0.01MB) — układ scrolla
- `thread-scroll-controller-context-value` — context provider dla scroll position
- `thread-virtualizer` — wirtualizacja listy (wydajność dla długich wątków)

### 5. Content rendering — ~0.02MB
- `conversation-markdown` (0.02MB) — renderowanie markdown w konwersacji
- `local-conversation-stream-role-product-event` — eventy strumienia konwersacji

### 6. Onboarding chat — ~0.17MB
- `conversation-starter-card` (0.17MB) — karty sugerujące początek konwersacji

### Proponowany głębszy podział

```
conversation-ui/
├── thread-core/           # główny komponent wątku, chrome
│   ├── thread-app-shell   # otoczka, zakładki
│   └── local-conversation-thread  # rdzeń
├── pages/                 # strony konwersacji
│   ├── local-page
│   └── remote-page
├── message-nav/           # nawigacja między wiadomościami
│   ├── navigation-rail
│   ├── overflow-menu
│   └── queued-list
├── scroll/                # scroll + virtualizacja
│   ├── layout
│   ├── controller-context
│   └── virtualizer
├── markdown/              # renderowanie treści
│   ├── conversation-markdown
│   └── stream-events
└── starters/              # onboarding chat
    └── starter-cards
```
