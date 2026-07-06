use dioxus::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)]
pub enum AutoScrollMode {
    Enabled,
    UserPaused,
}

#[derive(Clone, Copy, PartialEq)]
#[allow(dead_code)]
pub struct AutoScrollState {
    pub mode: Signal<AutoScrollMode>,
}

/// Target-agnostic auto-scroll controller.
///
/// All browser wiring lives in `public/autoscroll.js`, which self-binds to
/// the `#thread-scroll` container and `#scroll-to-bottom` button. This hook
/// only owns the Rust-side mode signal, so it compiles on both server
/// (fullstack SSR) and client (wasm) targets without any browser imports.
#[allow(dead_code)]
pub fn use_auto_scroll(_agent_running: Signal<bool>) -> AutoScrollState {
    let mode = use_signal(|| AutoScrollMode::Enabled);
    AutoScrollState { mode }
}
