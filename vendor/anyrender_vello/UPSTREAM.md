# Upstream source

This crate is copied from `anyrender_vello` 0.12.0 at commit
`e46512735a3fbd1665830932be482baf80617dfc` and carries one local change:
debug native windows use `PresentMode::AutoNoVsync` so dev rendering is not
throttled by the compositor's FIFO queue. Release builds retain upstream's
`PresentMode::AutoVsync`.

- [`src/image_renderer.rs`](https://github.com/DioxusLabs/anyrender/blob/e46512735a3fbd1665830932be482baf80617dfc/crates/anyrender_vello/src/image_renderer.rs#L1-L108)
- [`src/lib.rs`](https://github.com/DioxusLabs/anyrender/blob/e46512735a3fbd1665830932be482baf80617dfc/crates/anyrender_vello/src/lib.rs#L1-L21)
- [`src/scene.rs`](https://github.com/DioxusLabs/anyrender/blob/e46512735a3fbd1665830932be482baf80617dfc/crates/anyrender_vello/src/scene.rs#L1-L186)
- [`src/window_renderer.rs`](https://github.com/DioxusLabs/anyrender/blob/e46512735a3fbd1665830932be482baf80617dfc/crates/anyrender_vello/src/window_renderer.rs#L1-L357)
