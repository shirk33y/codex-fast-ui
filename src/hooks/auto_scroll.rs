use dioxus::prelude::*;
use std::time::Duration;
use wasm_bindgen::{closure::Closure, JsCast};
use web_sys::{js_sys::Function, window, MutationObserver, MutationObserverInit, ResizeObserver};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AutoScrollMode {
    Disabled,
    Enabled,
    UserPaused,
}

#[derive(Clone, PartialEq)]
pub struct AutoScrollState {
    pub mode: Signal<AutoScrollMode>,
    pub scroll_to_bottom: Callback<()>,
}

/// Port of opencode's createAutoScroll hook
/// - Detects when user manually scrolls (pause auto-scroll)
/// - Auto-resumes after 1.5s of inactivity when agent is running
/// - Supports nested scrollable containers
pub fn use_auto_scroll(agent_running: Signal<bool>) -> AutoScrollState {
    let mode = use_signal(|| AutoScrollMode::Enabled);
    let last_auto_scroll = use_signal(|| 0u64);
    let container_ref = use_node_ref();
    
    // Check if nested scrollable
    let is_nested = use_memo(move |_| {
        container_ref.get().and_then(|el| {
            let parent = el.parent_element()?;
            let parent_overflow = window()
                .and_then(|w| w.get_computed_style(&parent).ok())
                .and_then(|s| s.get_property_value("overflow").ok())
                .unwrap_or_default();
            
            Some(
                parent_overflow.contains("scroll") || 
                parent_overflow.contains("auto")
            )
        }).unwrap_or(false)
    });
    
    let scroll_to_bottom = Callback::new(move |_| {
        if let Some(el) = container_ref.get() {
            let _ = el.scroll_into_view_with_scroll_into_view_options(
                web_sys::ScrollIntoViewOptions::new()
                    .block(web_sys::ScrollLogicalPosition::End)
                    .behavior(web_sys::ScrollBehavior::Smooth)
            );
            *last_auto_scroll.write() = get_timestamp_ms();
        }
    });
    
    // Detect user scroll
    use_effect(move || {
        let el = match container_ref.get() {
            Some(e) => e,
            None => return,
        };
        
        let mode_clone = mode.clone();
        let agent_running_clone = agent_running.clone();
        let last_auto_scroll_clone = last_auto_scroll.clone();
        let is_nested_clone = is_nested.read();
        
        let on_scroll = Closure::<dyn Fn()>::new(move || {
            let now = get_timestamp_ms();
            let time_since_auto = now - *last_auto_scroll_clone.read();
            
            // User scrolled manually (more than 100ms after last auto-scroll)
            if time_since_auto > 100 && *mode_clone.read() != AutoScrollMode::Disabled {
                *mode_clone.write() = AutoScrollMode::UserPaused;
            }
        });
        
        let _ = el.add_event_listener_with_callback("scroll", on_scroll.as_ref().unchecked_ref());
        
        // Auto-resume after 1.5s if agent is running
        let window = match window() {
            Some(w) => w,
            None => return,
        };
        
        let mode_resume = mode.clone();
        let agent_resume = agent_running.clone();
        
        let _ = window.set_interval_with_callback_and_timeout_and_arguments_0(
            Closure::<dyn Fn()>::new(move || {
                if *mode_resume.read() == AutoScrollMode::UserPaused && *agent_resume.read() {
                    *mode_resume.write() = AutoScrollMode::Enabled;
                }
            }).as_ref().unchecked_ref(),
            1500,
        );
        
        on_scroll.forget();
    });
    
    // Watch for DOM changes to auto-scroll when enabled
    use_effect(move || {
        let el = match container_ref.get() {
            Some(e) => e,
            None => return,
        };
        
        if *mode.read() != AutoScrollMode::Enabled {
            return;
        }
        
        let mode_clone = mode.clone();
        let scroll_cb = scroll_to_bottom.clone();
        
        let mut opts = MutationObserverInit::new();
        opts.set_child_list(true);
        opts.set_subtree(true);
        
        let callback = Closure::<dyn FnMut(js_sys::Array)>::new(move |_mutations| {
            if *mode_clone.read() == AutoScrollMode::Enabled {
                scroll_cb.call(());
            }
        });
        
        match MutationObserver::new(callback.as_ref().unchecked_ref()) {
            Ok(observer) => {
                let _ = observer.observe_with_options(&el, &opts);
                callback.forget();
            }
            Err(_) => {}
        }
    });
    
    // Watch for resize
    use_effect(move || {
        let el = match container_ref.get() {
            Some(e) => e,
            None => return,
        };
        
        let mode_clone = mode.clone();
        let scroll_cb = scroll_to_bottom.clone();
        
        let callback = Closure::<dyn FnMut(js_sys::Array, ResizeObserver)>::new(move |_entries, _observer| {
            if *mode_clone.read() == AutoScrollMode::Enabled {
                scroll_cb.call(());
            }
        });
        
        match ResizeObserver::new(callback.as_ref().unchecked_ref()) {
            Ok(observer) => {
                let _ = observer.observe(&el);
                callback.forget();
            }
            Err(_) => {}
        }
    });
    
    AutoScrollState {
        mode,
        scroll_to_bottom,
    }
}

fn get_timestamp_ms() -> u64 {
    window()
        .and_then(|w| w.performance())
        .map(|p| p.now() as u64)
        .unwrap_or_else(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64
        })
}
