use dioxus::prelude::*;

/// Knight Rider spinner component
/// Port of opencode's createColors + createKnightRiderTrail
/// Bidirectional scan with alpha falloff for glow effect
#[component]
pub fn KnightRiderSpinner(
    #[props(default = false)] active: bool,
    #[props(default = 8)] trail_steps: u8,
    #[props(default = "#ff5555")] color: &'static str,
    #[props(default = "#330000")] inactive_color: &'static str,
    #[props(default = 0.3)] inactive_alpha: f32,
) -> Element {
    let frame_index = use_signal(|| 0u32);
    let total_frames = use_signal(|| {
        (trail_steps as u32) * 2 + 30 // forward + backward + hold frames
    });
    
    // Animation loop
    use_effect(move || {
        if !active {
            return;
        }
        
        let window = match web_sys::window() {
            Some(w) => w,
            None => return,
        };
        
        let total = *total_frames.read();
        let frame_idx = frame_index.clone();
        
        let _ = window.set_interval_with_callback_and_timeout_and_arguments_0(
            Closure::<dyn Fn()>::new(move || {
                *frame_idx.write() = (*frame_idx.read() + 1) % total;
            }).as_ref().unchecked_ref(),
            50, // 20 FPS
        );
    });
    
    let dots = (0..trail_steps).map(|i| {
        let idx = i as u32;
        let current_frame = *frame_index.read();
        let total = *total_frames.read();
        let steps = trail_steps as u32;
        
        // Calculate scanner state (bidirectional)
        let forward_frames = steps;
        let hold_end_frames = 9u32;
        let backward_frames = steps - 1;
        
        let (active_position, is_moving_forward, progress) = if current_frame < forward_frames {
            // Moving forward
            (current_frame, true, current_frame as f32 / forward_frames as f32)
        } else if current_frame < forward_frames + hold_end_frames {
            // Holding at end
            (steps - 1, true, 1.0)
        } else if current_frame < forward_frames + hold_end_frames + backward_frames {
            // Moving backward
            let back_idx = current_frame - forward_frames - hold_end_frames;
            (steps - 2 - back_idx, false, back_idx as f32 / backward_frames as f32)
        } else {
            // Holding at start
            (0, false, 0.0)
        };
        
        // Calculate color based on distance from active position
        let distance = if idx > active_position {
            idx - active_position
        } else {
            active_position - idx
        };
        
        let (dot_color, opacity) = if distance == 0 {
            (color, 1.0)
        } else if distance < steps {
            // Trail colors: fade from active color to inactive
            let trail_ratio = distance as f32 / steps as f32;
            let fade = 1.0 - trail_ratio * 0.7; // Don't fade completely
            (color, fade)
        } else {
            (inactive_color, inactive_alpha)
        };
        
        rsx! {
            span {
                class: "inline-block w-1 h-1 rounded-full mx-0.5 transition-all duration-75",
                style: "background-color: {dot_color}; opacity: {opacity};",
            }
        }
    }).collect::<Vec<_>>();
    
    rsx! {
        span { class: "inline-flex items-center", {dots} }
    }
}
