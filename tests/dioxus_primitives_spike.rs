use dioxus::prelude::*;
use dioxus_primitives::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

#[allow(non_snake_case)]
fn PrimitiveProbe() -> Element {
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { "Open" }
            DropdownMenuContent {
                DropdownMenuItem {
                    index: 0usize,
                    value: "value".to_string(),
                    on_select: move |value: String| {
                        let _ = value;
                    },
                    "Choice"
                }
            }
        }
    }
}

#[test]
fn dioxus_primitives_can_render_in_repo_rsx() {
    let _ = PrimitiveProbe;
}
