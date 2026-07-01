# Phase 2-3: Terminal, Diff, and Scroll Behavior

## Phase 2 - Terminal & Diff

### Completed
- ✅ `strip_ansi`: Char-wise ANSI escape code stripping (pocket-codex)
- ✅ `collapse_tool_output`: Max 10 lines / 2000 chars truncation (opencode)
- ✅ Knight Rider spinner (CSS-only, web.dev pattern)

### TODO
- [ ] Streaming colored diff
  - Use `similar` crate for line-by-line diff
  - Render with green/red text classes
  - Terminal-like output (strip ANSI first)

### Implementation Plan for Streaming Diff
```rust
// Add to Cargo.toml
similar = "2.5"

// src/hooks/diff.rs
pub fn render_colored_diff(old: &str, new: &str) -> String {
    use similar::{ChangeTag, TextDiff};
    
    let diff = TextDiff::from_lines(old, new);
    let mut result = String::new();
    
    for change in diff.iter_all_changes() {
        let (sign, class) = match change.tag() {
            ChangeTag::Delete => ("-", "text-red-400"),
            ChangeTag::Insert => ("+", "text-green-400"),
            ChangeTag::Equal => (" ", "text-muted-foreground"),
        };
        
        result.push_str(&format!(
            r#"<span class="{}">{}</span>{}"#,
            class, sign, change.value()
        ));
    }
    
    result
}
```

## Phase 3 - Scroll Behavior

### Completed
- ✅ `use_auto_scroll`: User scroll detection, 1.5s auto-resume (opencode)

### TODO
- [ ] Scroll anchor restoration (when prepending history)
  - Capture scroll position before prepend
  - Restore via ResizeObserver after DOM update
  - Reference: opencode `restoreHistoryAnchor`
- [ ] "Scroll to bottom" button
  - Show when `mode == UserPaused`
  - Position above prompt box (floating, bottom-right)
  - Click → `mode = Enabled`, scroll to bottom
- [ ] Prompt send scroll behavior
  - After sending prompt: scroll so user bubble is on top
  - Ensures room for generated content

### Scroll Anchor Implementation
```rust
// src/hooks/scroll_anchor.rs
pub fn use_scroll_anchor(container_ref: NodeRef) -> Callback<()> {
    let restore = Callback::new(move |_| {
        if let Some(el) = container_ref.get() {
            // Capture first message position
            let first = el.first_element_child();
            
            // After prepend, scroll to maintain position
            // Use ResizeObserver to detect when DOM settles
        }
    });
    
    restore
}
```

### Scroll To Bottom Button Component
```rust
// src/components/scroll_to_bottom.rs
#[component]
pub fn ScrollToBottomButton(
    auto_scroll: AutoScrollState,
    container_ref: NodeRef,
) -> Element {
    let visible = use_memo(move |_| {
        matches!(*auto_scroll.mode.read(), AutoScrollMode::UserPaused)
    });
    
    rsx! {
        if **visible.read() {
            button {
                class: "fixed bottom-20 right-4 p-2 rounded-full bg-primary text-primary-foreground shadow-lg hover:scale-110 transition-transform",
                onclick: move |_| {
                    auto_scroll.scroll_to_bottom.call(());
                    *auto_scroll.mode.write() = AutoScrollMode::Enabled;
                },
                "↓"
            }
        }
    }
}
```

## Integration Points

### In Main Thread View
```rust
let auto_scroll = use_auto_scroll(agent_running);
let container_ref = use_node_ref();

// Hook up auto-scroll to thread container
div { 
    ref: container_ref,
    class: "thread-container overflow-y-auto",
    // Render messages...
}

// Add scroll to bottom button
ScrollToBottomButton {
    auto_scroll: auto_scroll.clone(),
    container_ref: container_ref.clone(),
}
```

### In Prompt Send
```rust
let on_send = move |_| {
    // ... send prompt logic ...
    
    // Scroll so user prompt is on top
    if let Some(el) = container_ref.get() {
        let last_user = el.query_selector(".user-message:last-of-type");
        if let Some(msg) = last_user {
            msg.scroll_into_view_with_scroll_into_view_options(
                web_sys::ScrollIntoViewOptions::new()
                    .block(web_sys::ScrollLogicalPosition::Start)
                    .behavior(web_sys::ScrollBehavior::Smooth)
            );
        }
    }
};
```

## References

- Scroll anchor: `~/stuff/opencode/packages/app/src/pages/session.tsx` (restoreHistoryAnchor)
- Auto scroll: `~/stuff/opencode/packages/ui/src/hooks/create-auto-scroll.tsx`
- Scroll button UI: ChatGPT reference (floating button bottom-right)
