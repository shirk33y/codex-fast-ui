use dioxus_native::prelude::*;

/// Knight Rider spinner component (CSS-only)
/// Uses animated gradient background clip for moving glow effect
/// Port of web.dev's speedy CSS animated gradient text
#[component]
pub fn KnightRiderSpinner(
    #[props(default = false)] active: bool,
    #[props(default = 8)] trail_steps: u8,
    #[props(default = "#ff5555")] color: &'static str,
) -> Element {
    rsx! {
        span {
            class: if active {
                "knight-rider-active"
            } else {
                "knight-rider-inactive"
            },
            style: "--knight-color: {color};",
            "Loading..."
        }
    }
}
