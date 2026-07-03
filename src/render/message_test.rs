use super::render_markdown;

#[test]
fn fenced_code_is_syntax_highlighted() {
    let html = render_markdown("```rust\nfn main() {}\n```");

    assert!(html.contains("lang=\"rust\""));
    assert!(html.contains("<span style=\"color:"));
}
