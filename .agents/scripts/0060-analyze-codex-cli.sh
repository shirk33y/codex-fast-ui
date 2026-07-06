#!/usr/bin/env bash
#DESCRIPTION: Analyze codex-cli Rust source: map conversation rendering architecture.
#  Identifies data model → HistoryCell → Renderable pipeline, tool call rendering,
#  plan rendering, status line, and streaming infrastructure.
#  Output: structured summary for building an alternative web-based conversation renderer.
#USAGE: ./0060-analyze-codex-cli.sh [codex-root]

set -euo pipefail

CODEX_DIR="${1:-$HOME/stuff/codex}"
cd "$CODEX_DIR" || { echo "codex dir not found at $CODEX_DIR"; exit 1; }

echo "=== Codex CLI Conversation Rendering Architecture ==="
echo "Root: $CODEX_DIR"
echo ""

###############################################################################
# 1. Protocol Data Model
###############################################################################
echo "=== 1. Protocol Data Model (app-server-protocol) ==="
find codex-rs/app-server-protocol -name '*.rs' | sort | while read -r f; do
    # Show ThreadItem variants
    if grep -q 'pub enum ThreadItem' "$f" 2>/dev/null; then
        echo "  $f"
        grep -A50 'pub enum ThreadItem' "$f" | grep -E '^\s+' | head -20
    fi
done
echo ""

###############################################################################
# 2. HistoryCell trait + implementations
###############################################################################
echo "=== 2. HistoryCell Trait & Implementations ==="
find codex-rs/tui/src/history_cell -name '*.rs' | sort | while read -r f; do
    name=$(basename "$f" .rs)
    echo "  $name" 
    # Extract struct names
    grep -E 'pub struct |impl HistoryCell |pub(crate) struct ' "$f" 2>/dev/null | head -8 || true
done
echo ""

###############################################################################
# 3. ChatWidget structure
###############################################################################
echo "=== 3. ChatWidget (Main Orchestrator) ==="
find codex-rs/tui/src -maxdepth 2 -name 'chatwidget*' -o -name 'chat_widget*' | sort | while read -r f; do
    echo "  $f"
done
echo "  --- chatwidget submodules ---"
find codex-rs/tui/src/chatwidget -name '*.rs' 2>/dev/null | sort | while read -r f; do
    n=$(basename "$f" .rs)
    grep -m1 -E '//!|//\s' "$f" 2>/dev/null || echo "  $n"
done
echo ""

###############################################################################
# 4. Plan rendering
###############################################################################
echo "=== 4. Plan Rendering ==="
find codex-rs/tui/src -name '*plan*' -o -name '*plan*' 2>/dev/null | grep -v target | head -10 || true
grep -l -r 'ProposedPlanCell\|PlanUpdateCell\|ProposedPlanStream' codex-rs/tui/src --include='*.rs' | head -10 || true
echo ""

###############################################################################
# 5. Status line
###############################################################################
echo "=== 5. Status Line & Indicators ==="
find codex-rs/tui/src -name '*status*' -not -path '*/target/*' | sort | while read -r f; do
    n=$(basename "$f" .rs)
    grep -m1 -E '//!|//\s' "$f" 2>/dev/null || echo "  $n"
done
echo ""

###############################################################################
# 6. Streaming
###############################################################################
echo "=== 6. Streaming ==="
find codex-rs/tui/src -name '*stream*' -not -path '*/target/*' | sort
echo ""

###############################################################################
# 7. Tool call lifecycle
###############################################################################
echo "=== 7. Tool Call Lifecycle ==="
for f in tool_lifecycle exec_command tool_requests; do
    found=$(find codex-rs/tui/src -name "${f}.rs" -not -path '*/target/*')
    [ -n "$found" ] && echo "  $found"
done
echo ""

###############################################################################
# 8. Exec cell (command rendering)
###############################################################################
echo "=== 8. Exec Cell (Command Execution Rendering) ==="
find codex-rs/tui/src/exec_cell -name '*.rs' 2>/dev/null | sort | while read -r f; do
    echo "  $f"
    grep -E 'pub struct |pub enum ' "$f" 2>/dev/null | head -10 || true
done
echo ""

###############################################################################
# 9. Markdown rendering
###############################################################################
echo "=== 9. Markdown Rendering ==="
find codex-rs/tui/src -name 'markdown*' -not -path '*/target/*' | sort
echo ""

###############################################################################
# Summary
###############################################################################
echo "=== Summary ==="
echo "  Data model:   ThreadItem enum (~15 variants) in app-server-protocol"
echo "  View layer:   HistoryCell trait (~20 implementations) in tui/src/history_cell/"
echo "  Orchestrator: ChatWidget in tui/src/chatwidget/ (~12 submodules)"
echo "  Layout:       FlexRenderable (vertical flexbox)"
echo "  Rendering:    ratatui Lines/Buffer (terminal-oriented)"
echo ""
echo "Key insight: the data model is cleanly separated from rendering."
echo "HistoryCell trait is the seam — port it to HTML/Tailwind by"
echo "implementing the trait methods as JSX component renderers."
