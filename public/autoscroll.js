// Auto-scroll helper for codex-fast-ui thread view.
// Self-initializes; no Rust/eval coupling. Idempotent (re-bind guard).
(() => {
  if (window.__cfuAutoScrollBound) return;
  window.__cfuAutoScrollBound = true;

  const THRESHOLD = 80; // px from bottom considered "at bottom"
  window.__cfuUserScrolled = false;

  const getEl = () => document.getElementById('thread-scroll');
  const getBtn = () => document.getElementById('scroll-to-bottom');

  function update() {
    const el = getEl();
    const btn = getBtn();
    if (!el) return;
    const atBottom = el.scrollHeight - el.scrollTop - el.clientHeight < THRESHOLD;
    window.__cfuUserScrolled = !atBottom;
    if (btn) btn.style.display = atBottom ? 'none' : 'flex';
  }

  function bind() {
    const el = getEl();
    if (!el || el.__cfuBound) return;
    el.__cfuBound = true;
    el.addEventListener('scroll', update, { passive: true });

    // Stick to bottom on content changes unless user scrolled up.
    const mo = new MutationObserver(() => {
      if (!window.__cfuUserScrolled) el.scrollTop = el.scrollHeight;
    });
    mo.observe(el, { childList: true, subtree: true });

    const btn = getBtn();
    if (btn) {
      btn.addEventListener('click', () => {
        el.scrollTop = el.scrollHeight;
        window.__cfuUserScrolled = false;
        btn.style.display = 'none';
      });
    }
    update();
  }

  // Initial bind + re-check after Dioxus hydration.
  bind();
  document.addEventListener('DOMContentLoaded', bind);
  // Dioxus re-renders the tree; retry binding a few times early on.
  let tries = 0;
  const iv = setInterval(() => {
    bind();
    if (++tries > 10) clearInterval(iv);
  }, 300);
})();

// Public API callable from anywhere (e.g. after prompt send).
window.cfuScrollToBottom = () => {
  const el = document.getElementById('thread-scroll');
  if (el) el.scrollTop = el.scrollHeight;
  window.__cfuUserScrolled = false;
};

window.cfuScrollUserToTop = () => {
  const msgs = document.querySelectorAll('[data-role="user"]');
  const last = msgs[msgs.length - 1];
  if (last) last.scrollIntoView({ block: 'start', behavior: 'smooth' });
};
