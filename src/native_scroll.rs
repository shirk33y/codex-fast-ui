use dioxus::prelude::{EventHandler, MountedEvent};
use dioxus_native_dom::NodeHandle;
use std::cell::RefCell;

const BOTTOM_THRESHOLD: f64 = 80.0;
const MAX_SCROLL_DELTA: f64 = 1_000_000_000.0;

thread_local! {
    static SCROLL: RefCell<NativeScrollState> = RefCell::new(NativeScrollState::default());
}

#[derive(Default)]
struct NativeScrollState {
    handle: Option<NodeHandle>,
    thread_id: Option<String>,
    user_scrolled: bool,
    on_visibility_change: Option<EventHandler<bool>>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollMetrics {
    pub offset: f64,
    pub maximum: f64,
}

impl ScrollMetrics {
    pub fn at_bottom(self) -> bool {
        self.maximum - self.offset < BOTTOM_THRESHOLD
    }
}

pub fn handle_from_event(event: &MountedEvent) -> Option<NodeHandle> {
    event.data().downcast::<NodeHandle>().cloned()
}

pub fn mount(event: MountedEvent, on_visibility_change: EventHandler<bool>) {
    let Some(handle) = handle_from_event(&event) else {
        tracing::warn!("native conversation scroll node unavailable");
        return;
    };
    SCROLL.with(|state| {
        let mut state = state.borrow_mut();
        state.handle = Some(handle);
        state.on_visibility_change = Some(on_visibility_change);
    });
    on_visibility_change.call(false);
}

pub fn record_user_scroll() {
    let handle = SCROLL.with(|state| {
        let state = state.borrow();
        state.handle.clone()
    });
    let Some(handle) = handle else {
        return;
    };
    let visible = metrics(&handle).is_some_and(|metrics| !metrics.at_bottom());
    let handler = SCROLL.with(|state| {
        let mut state = state.borrow_mut();
        visibility_change(state.user_scrolled, visible)?;
        state.user_scrolled = visible;
        state.on_visibility_change
    });
    if let Some(handler) = handler {
        handler.call(visible);
    }
}

fn visibility_change(previous: bool, current: bool) -> Option<bool> {
    (previous != current).then_some(current)
}

pub fn content_changed(thread_id: String) {
    let should_follow = SCROLL.with(|state| {
        let mut state = state.borrow_mut();
        let thread_changed = state.thread_id.as_deref() != Some(thread_id.as_str());
        state.thread_id = Some(thread_id);
        if thread_changed {
            state.user_scrolled = false;
        }
        thread_changed || !state.user_scrolled
    });
    if should_follow {
        scroll_to_bottom();
    }
}

pub fn scroll_to_bottom() {
    let handler = SCROLL.with(|state| {
        let mut state = state.borrow_mut();
        let Some(handle) = state.handle.clone() else {
            return None;
        };
        scroll_handle_to_bottom(&handle);
        state.user_scrolled = false;
        state.on_visibility_change
    });
    if let Some(handler) = handler {
        handler.call(false);
    }
}

pub fn metrics(handle: &NodeHandle) -> Option<ScrollMetrics> {
    let document = handle.try_doc()?;
    let node = document.get_node(handle.node_id())?;
    Some(ScrollMetrics {
        offset: node.scroll_offset.y,
        maximum: node.final_layout.scroll_height() as f64,
    })
}

pub fn scroll_handle_to_bottom(handle: &NodeHandle) -> bool {
    scroll_handle_by(handle, 0.0, -MAX_SCROLL_DELTA)
}

pub fn scroll_handle_by(handle: &NodeHandle, x: f64, y: f64) -> bool {
    let node_id = handle.node_id();
    let (changed, shell_provider) = {
        let mut document = handle.doc_mut();
        let changed = document.scroll_node_by_has_changed(node_id, x, y, |_| {});
        (changed, document.shell_provider.clone())
    };
    if changed {
        shell_provider.request_redraw();
    }
    changed
}

#[cfg(test)]
#[path = "native_scroll_test.rs"]
mod native_scroll_test;
