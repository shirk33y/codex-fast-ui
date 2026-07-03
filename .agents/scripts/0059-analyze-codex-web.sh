#!/usr/bin/env bash
#DESCRIPTION: Analyze codex-web (extracted webview) JS bundle: categorize by type and feature area.
#  Two-level categorization:
#    Level 1: file type (app, locale, grammar, theme, third-party, etc.)
#    Level 2: feature area within app code (worktree, workbook, settings, etc.)
#  Uses naming rules + content heuristics:
#    - Grammars: has "patterns" + "repository" or "scopeName" (TextMate/Shiki)
#    - Themes: has "editor.background" without grammar keys (VS Code/Codex themes)
#    - Locale, chunk stubs, workers, third-party, animation, runtime infra
#USAGE: ./0059-analyze-codex-web.sh [assets-dir]

DIR="${1:-extracted/app-asar/webview/assets}"
cd "$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$DIR" || { echo "Directory not found: $DIR"; exit 1; }

echo "=== Webview Assets Size Breakdown ==="
echo ""

# Use python for robust associative arrays and content-based classification
python3 << 'PYEOF'
import os, sys, re
from collections import defaultdict

def classify(f, sz):
    # ---- name-based classifiers (fast path) ----
    # locale: translations (no logic)
    if re.match(r'^[a-z]{2}(-[A-Z]{2})?-', f):
        return 'locale'
    if f.startswith('runtime.worker'):
        return 'runtime-worker'
    if f.startswith('chunk-'):
        return 'chunk-stub'

    # grammars by prefix
    grammar_pat = r'^(abap-|actionscript-|ada-|angular-|apache-|apex-|apl-|applescript-|ara-|asm-|astro-|awk-|bat-|beancount-|bicep-|blade-|browser-|bsl-|c-|cadence-|cairo-|clarity-|clojure-|cmake-|cobol-|codeql-|coffee-|common-lisp-|coq-|cpp-|crystal-|css-|cue-|cypher-|d-|dart-|dax-|diff-|docker-|dream-maker-|elixir-|elm-|emacs-|erlang-|fish-|fortran-|fsharp-|gdresource-|gdscript-|gdshader-|gherkin-|glimmer-js-|glimmer-ts-|gnuplot-|go-|graphql-|groovy-|hack-|haml-|handlebars-|haskell-|haxe-|hcl-|hello-|hjson-|hlsl-|html-|imba-|java-|javascript-|jinja-|jison-|jsx-|julia-|kotlin-|kusto-|latex-|lean-|less-|liquid-|llvm-|lua-|luau-|make-|marko-|matlab-|mdc-|mdx-|move-|nginx-|nim-|nix-|nushell-|objective-c-|objective-cpp-|ocaml-|perl-|php-|pkl-|plsql-|postcss-|powerquery-|powershell-|prisma-|prolog-|proto-|pug-|puppet-|purescript-|python-|qml-|qss-|r-|racket-|raku-|razor-|regexp-|riscv-|rst-|ruby-|rust-|sas-|sass-|scala-|scheme-|scss-|shaderlab-|shell-|shellscript-|smalltalk-|solidity-|soy-|sql-|stylus-|svelte-|swift-|system-verilog-|systemd-|talonscript-|templ-|terraform-|tex-|toml-|ts-tags-|tsx-|twig-|typescript-|typespec-|typst-|v-|vb-|verilog-|vhdl-|viml-|vue-|vue-html-|vyper-|wasm-|wgsl-|wit-|wolfram-|xml-|yaml-|zig-)'
    if re.match(grammar_pat, f):
        return 'grammar-editor'
    if f.startswith('worker-'):
        return 'grammar-editor'

    # third-party viz
    if f.startswith(('lodash-','dagre-','3Dmol-','rough.esm-','stylis-','katex-','graphlib-')):
        return 'thirdparty-viz'
    if f.startswith(('cytoscape.','cytoscape-','cose-bilkent-')):
        return 'thirdparty-viz'
    if re.match(r'^(mermaid|mermaid\.core|mermaid-parser|mermaid-diagram)', f):
        return 'thirdparty-viz'
    if re.match(r'^(c4|flow|er|gitGraph|gantt|info|pie|quadrant|xychart|requirement|sequence|class|state|journey|timeline|mindmap|kanban|sankey|block|architecture|ishikawa|venn|wardley)Diagram', f):
        return 'thirdparty-viz'
    if f.startswith(('pdf-','pdf-preview-','docx-preview-')):
        return 'thirdparty-viz'

    # third-party libs
    if f.startswith(('dotnet.','presentation-','spreadsheet-')):
        return 'thirdparty-lib'

    # runtime infra (bundler helpers)
    if f.startswith(('rolldown-runtime-','__vite-','isEmpty-','_baseFor-','merge-','register-app-actions-','reduce-')):
        return 'runtime-infra'

    # ---- content-based check for uncategorised files ----
    c = 'app'
    if sz >= 50:
        try:
            with open(f, 'rb') as fh:
                head = fh.read(min(sz, 20000)).decode('latin-1', errors='replace')

            # Re-export stubs: tiny files that just import + re-export from another local file
            if sz < 300 and 'import {' in head[:100] and 'from "./' in head and 'export {' in head:
                # inline all content; if it only has import/export/var lines, it's a stub
                flat = re.sub(r'\s+', ' ', head.strip())
                if re.match(r'^import\s*\{[^}]+\}\s*from\s*"\./[^"]+"\s*;?\s*(?:\w+\(\)\s*;?\s*)?export\s*\{[^}]+\}\s*;?\s*(?://#.*)?$', flat):
                    return 'chunk-stub'

            # Shiki/rolldown-runtime module pattern
            is_shiki = 'import ' in head[:300] and 'rolldown-runtime' in head[:500]
            if is_shiki:
                has_patterns = '"patterns"' in head
                has_repository = '"repository"' in head
                has_editor = 'editor.background' in head
                has_scope = 'scopeName' in head
                has_lottie = any(k in head for k in ['"ddd"', "'ddd'", 'ddd:'])

                if has_patterns and has_repository:
                    c = 'grammar-editor'
                elif has_scope:
                    c = 'grammar-editor'
                elif has_editor and not (has_patterns or has_repository):
                    c = 'themes'
                elif has_lottie:
                    c = 'animation'
        except:
            pass
    return c


cats = defaultdict(lambda: {"bytes": 0, "files": []})
total = 0
all_files = sorted(os.listdir('.'), key=lambda f: os.path.getsize(f) if os.path.isfile(f) else 0, reverse=True)

for f in all_files:
    if not f.endswith('.js') or not os.path.isfile(f):
        continue
    size = os.path.getsize(f)
    c = classify(f, size)
    cats[c]["bytes"] += size
    cats[c]["files"].append((size, f))
    total += size

cat_order = ['app','locale','runtime-worker','chunk-stub','grammar-editor','themes','thirdparty-viz','thirdparty-lib','animation','runtime-infra']
for c in cat_order:
    d = cats.get(c)
    if d and d["bytes"] > 0:
        pct = d["bytes"] / total * 100
        print(f"  {c:20s} {d['bytes']/1024/1024:>8.1f}M  {pct:>5.1f}%  ({len(d['files']):>4d} files)")

other = total - sum(cats[c]["bytes"] for c in cat_order if c in cats)
if other > 0:
    print(f"  {'other':20s} {other/1024/1024:>8.1f}M  {'?':>5s}")
print(f"  {'TOTAL':20s} {total/1024/1024:>8.1f}M  100.0%")

print()

# ---- App area breakdown ----
def feature_area(fname):
    m = re.match(r'app-initial~app-main~(.+)', fname)
    if m:
        features = m.group(1)
        parts = features.split('~')
        for p in parts:
            for known in ['worktree', 'remote-conversation', 'new-thread', 'onboarding',
                          'settings', 'automation', 'pets', 'appgen', 'project',
                          'profile', 'pull-requests', 'plugin', 'skills',
                          'worktree-init', 'hotkey-window', 'local-conversation',
                          'select-workspace', 'personalization', 'appearance',
                          'general-settings', 'debug', 'first-run', 'home',
                          'pending-request', 'keyboard-shortcuts', 'thread-app-shell',
                          'appgen-publication', 'appgen-settings', 'appgen-library',
                          'open-source-licenses', 'register-app']:
                if known in p:
                    return 'shared:' + known
        return 'shared:other'

    if fname.startswith(('workbook',)): return 'workbook'
    if fname.startswith(('page-',)): return 'page-shell'
    if fname.startswith(('main-','app-initial','app-main','app-prefetch',)): return 'app-bootstrap'
    if fname.startswith(('onboarding',)): return 'onboarding'
    if fname.startswith(('settings-page','general-settings','appearance-settings','personalization-settings','usage-settings','subscription','upgrade-plan','plan-pricing','pricing-plan','cloud-preferences','mcp-settings','hooks-settings','git-settings','code-review-settings','computer-use-settings','browser-use','local-environments','worktrees-settings','settings-external','linux-settings','experimental-feature','appshots-settings','agent-settings',)): return 'settings'
    if fname.startswith(('automation',)): return 'automation'
    if fname.startswith(('pets','pet-install','avatar-overlay','avatar-mascot',)): return 'pets-avatar'
    if fname.startswith(('appgen',)): return 'appgen'
    # conversation-ui sub-areas
    if fname.startswith(('local-conversation-thread','thread-app-shell-chrome','thread-side-panel',)): return 'conv/thread-core'
    if fname.startswith(('remote-conversation-page','local-conversation-page',)): return 'conv/pages'
    if fname.startswith(('thread-user-message-navigation','thread-overflow-menu','queued-message',)): return 'conv/message-nav'
    if fname.startswith(('thread-scroll','thread-virtualizer',)): return 'conv/scroll'
    if fname.startswith(('conversation-markdown','local-conversation-stream',)): return 'conv/markdown'
    if fname.startswith(('conversation-starter',)): return 'conv/starters'
    if fname.startswith(('plugin',)): return 'plugins'
    if fname.startswith(('skill',)): return 'skills'
    if fname.startswith(('pull-request',)): return 'pull-requests'
    if fname.startswith(('login','first-run',)): return 'auth-onboarding'
    if fname.startswith(('debug',)): return 'devtools'
    if fname.startswith(('hotkey-window','hotkey',)): return 'hotkey-ui'
    if fname.startswith(('keyboard','import-settings','global-dictation',)): return 'input-accessibility'
    if fname.startswith(('remote-connection','remote-text-edit','select-workspace','worktree-init',)): return 'remote-worktree'
    if fname.startswith(('project','open-source',)): return 'projects'
    if fname.startswith(('home',)): return 'home-dashboard'
    if fname.startswith(('profile',)): return 'profile'
    if fname.startswith(('composer','above-composer',)): return 'composer'
    if fname.startswith(('highlight-code','editor-diff',)): return 'code-editor'
    if fname.startswith(('review-mode',)): return 'review-mode'
    if fname.startswith(('pending-request',)): return 'pending-requests'
    if fname.startswith(('middleware','routing-middleware','rpc','remote-middleware',)): return 'infra-middleware'
    if fname.startswith(('codex-mobile',)): return 'mobile'
    if fname.startswith(('toolbar','header','searchable-page','sectioned-page','infinite-scroll','tabs','control-group','segmented-toggle','selectable-list','settings-empty-state','settings-host-dropdown','local-remote-dropdown',)): return 'ui-components'
    if fname.startswith(('searching','browsing','analyze_image','list_files','run_command','edit_files','to_do','local_context',)): return 'animations'
    if fname.startswith(('loader','preview','logo','animated-icon','star-','plus-sm','play-outline','dock-','connector-logo',)): return 'ui-assets'
    if fname.startswith(('new-thread',)): return 'new-thread'
    if fname.startswith(('artifact',)): return 'artifacts'
    if fname.startswith(('plan-summary',)): return 'plans-billing'
    if fname.startswith(('cloud-environment',)): return 'cloud-env'
    if fname.startswith(('web-search','internal-knowledge',)): return 'search-knowledge'
    if fname.startswith(('share','trending-topic',)): return 'social-share'
    if fname.startswith(('PopcornElectron','popcorn-electron',)): return 'popcorn-ui'
    if fname.startswith(('notebook',)): return 'notebook'
    if fname.startswith(('custom-avata','apps-avail','recommended-skill','ambient-suggest','feature-catalog',)): return 'ai-features'
    if fname.startswith(('mcp-capability',)): return 'mcp'
    if fname.startswith(('document-',)): return 'document-table'
    if fname.startswith(('setup-codex','start-appgen',)): return 'setup-wizard'
    if fname.startswith(('legacy-video','ajs-destination',)): return 'integrations'
    if fname.startswith(('codex-avatar','codex-',)): return 'branding'
    if fname.startswith(('data-controls',)): return 'ui-components'
    if fname.startswith(('avatarOverlay',)): return 'pets-avatar'
    if fname.startswith(('linux-desktop',)): return 'settings'
    if fname.startswith(('worktree-environment',)): return 'remote-worktree'
    if fname.startswith(('team-',)): return 'ui-assets'
    if fname.startswith(('PopcornPage',)): return 'popcorn-ui'
    if fname.startswith(('app-BwRV',)): return 'app-bootstrap'
    if fname.startswith(('code-searching',)): return 'ui-components'

    # Vendor deps — bundled third-party NPM artifacts
    if fname.startswith(('esm-','src-','dist-','pkg-','core-','init-','index.','index-','_baseUniq-','ordinal-','query-string','path-','array-','clone-','filter-','schema-filter','modulepreload-polyfill','gracefulDecodeURIComponent','defaultLocale','metric-helpers','auto-track','load-script','permission-request','app-connect','address-utils',)): return 'vendor-deps'

    # Content rendering / diagram stubs
    if fname.startswith(('markdown-','math-','diagram-','treeView-','treemap-','radar-','packet-','gitGraph-','info-','pie-','wardley-','architecture-','timeline-definition','mindmap-definition','kanban-definition',)): return 'content-rendering'
    if fname.startswith(('channel-',)): return 'infra-middleware'

    # Hooks / utilities
    if fname.startswith(('use-','git-branch','git-submodule','open-in-target','page-search',)): return 'lib-utils'

    return 'other'

print("=== App area breakdown ===")
app_files = cats.get("app", {}).get("files", [])
areas = defaultdict(lambda: {"bytes": 0, "files": 0})
for sz, f in app_files:
    area = feature_area(f)
    areas[area]["bytes"] += sz
    areas[area]["files"] += 1

total_app = sum(d["bytes"] for d in areas.values())
for area, d in sorted(areas.items(), key=lambda x: -x[1]["bytes"]):
    pct = d["bytes"] / total_app * 100
    print(f"  {area:30s} {d['bytes']/1024/1024:>6.2f}M  {pct:>5.1f}%  ({d['files']:>3d} files)")

# ---- validation: levels sum up ----
l1_cats = sum(cats[c]["bytes"] for c in cat_order if c in cats)
app_bytes = cats.get("app", {}).get("bytes", 0)
other_bytes = total - l1_cats
area_sum = sum(d["bytes"] for d in areas.values())
app_file_count = len(app_files)
area_file_count = sum(d["files"] for d in areas.values())

issues = []
if other_bytes > 0:
    issues.append(f"  Level 1: {other_bytes/1024/1024:.2f}M in 'other' category ({other_bytes} bytes)")
if abs(app_bytes - area_sum) > 100:
    issues.append(f"  Level 2: app category {app_bytes/1024/1024:.2f}M != areas sum {area_sum/1024/1024:.2f}M (diff {app_bytes - area_sum} bytes)")
if app_file_count != area_file_count:
    issues.append(f"  Level 2: {app_file_count} app files != {area_file_count} area files")

if issues:
    print()
    print("=== Validation issues ===")
    for i in issues:
        print(i)
else:
    print()
    print("OK — all levels sum correctly")

print()
print("=== App files sorted by size ===")
for size, fname in sorted(app_files, key=lambda x: -x[0]):
    area = feature_area(fname)
    print(f"  {size/1024/1024:>8.2f}M  [{area:30s}] {fname}")

PYEOF
