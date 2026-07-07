use dioxus::prelude::*;

// Closely adapted from DioxusLabs/components outside-dismiss behavior:
// https://github.com/DioxusLabs/components/blob/ff5198207a3a822d344401cfcb704f180591d2e3/primitives/src/lib.rs#L187-L206
#[cfg(target_arch = "wasm32")]
pub(crate) fn use_outside_dismiss(
    root_id: String,
    open: Signal<bool>,
    on_dismiss: impl FnMut() + Clone + 'static,
) {
    use_effect_with_cleanup(move || {
        if !open() {
            return Box::new(|| {}) as Box<dyn FnOnce()>;
        }
        let mut eval = dioxus::document::eval(
            "const id = await dioxus.recv();
            const f = e => {
                const root = document.getElementById(id);
                if (root && !root.contains(e.target)) dioxus.send(true);
            };
            document.addEventListener('pointerdown', f, true);
            document.addEventListener('focusin', f, true);
            await dioxus.recv();
            document.removeEventListener('pointerdown', f, true);
            document.removeEventListener('focusin', f, true);",
        );
        let _ = eval.send(root_id.clone());
        let mut on_dismiss = on_dismiss.clone();
        spawn(async move {
            while let Ok(true) = eval.recv().await {
                on_dismiss();
            }
        });
        Box::new(move || {
            let _ = eval.send(true);
        })
    });
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn use_outside_dismiss(
    _root_id: String,
    _open: Signal<bool>,
    _on_dismiss: impl FnMut() + Clone + 'static,
) {
}

#[cfg(target_arch = "wasm32")]
fn use_effect_with_cleanup<F: FnMut() -> C + 'static, C: FnOnce() + 'static>(mut effect: F) {
    let mut cleanup = use_hook(|| CopyValue::new(None as Option<C>));
    use_effect(move || {
        if let Some(cleanup) = cleanup.take() {
            cleanup();
        }
        cleanup.set(Some(effect()));
    });
    use_drop(move || {
        if let Some(cleanup) = cleanup.take() {
            cleanup();
        }
    });
}
