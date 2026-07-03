// Auto-scroll helper for codex-fast-ui thread view.
// Self-initializes; no Rust/eval coupling. Idempotent (re-bind guard).
(() => {
  if (window.__cfuAutoScrollBound) return;
  window.__cfuAutoScrollBound = true;

  const THRESHOLD = 80; // px from bottom considered "at bottom"
  window.__cfuUserScrolled = false;
  let pendingUserAnchor = false;
  let lastUserSignature = '';
  let lastThreadId = '';

  const getEl = () => document.getElementById('thread-scroll');
  const getBtn = () => document.getElementById('scroll-to-bottom');
  const getUserMessages = () => document.querySelectorAll('[data-role="user"]');

  function userSignature(messages) {
    const last = messages[messages.length - 1];
    if (!last) return '';
    return `${messages.length}:${last.textContent || ''}`;
  }

  function bindScrollableOutputs(root = document) {
    root.querySelectorAll('[data-autoscroll-output]').forEach((el) => {
      if (el.__cfuOutputBound) return;
      el.__cfuOutputBound = true;
      const stick = () => {
        if (el.dataset.fullOutput === 'true') return;
        el.scrollTop = el.scrollHeight;
      };
      new MutationObserver(stick).observe(el, { childList: true, subtree: true, characterData: true });
      stick();
    });
  }

  function bindMarkdownCode(root = document) {
    root.querySelectorAll('.markdown pre').forEach((pre) => {
      if (pre.__cfuCodeBound) return;
      pre.__cfuCodeBound = true;
      requestAnimationFrame(() => {
        const lineHeight = parseFloat(getComputedStyle(pre).lineHeight) || 20;
        const maxHeight = lineHeight * 12;
        if (pre.scrollHeight <= maxHeight + 4) return;

        const wrap = document.createElement('div');
        wrap.className = 'cfu-code-wrap';
        pre.parentNode.insertBefore(wrap, pre);
        wrap.appendChild(pre);
        pre.classList.add('cfu-code-collapsed');
        pre.style.maxHeight = `${maxHeight}px`;
        pre.scrollTop = pre.scrollHeight;

        const button = document.createElement('button');
        button.className = 'cfu-code-expand';
        button.type = 'button';
        button.setAttribute('aria-label', 'Expand code block');
        button.innerHTML =
          '<svg viewBox="0 0 20 20" fill="currentColor"><path d="M5.22 7.22a.75.75 0 0 1 1.06 0L10 10.94l3.72-3.72a.75.75 0 1 1 1.06 1.06l-4.25 4.25a.75.75 0 0 1-1.06 0L5.22 8.28a.75.75 0 0 1 0-1.06Z"/></svg>';
        button.addEventListener('click', () => {
          const expanded = pre.classList.toggle('cfu-code-full');
          pre.classList.toggle('cfu-code-collapsed', !expanded);
          pre.style.maxHeight = expanded ? 'none' : `${maxHeight}px`;
          button.classList.toggle('is-open', expanded);
          button.setAttribute('aria-label', expanded ? 'Collapse code block' : 'Expand code block');
          pre.scrollTop = expanded ? 0 : pre.scrollHeight;
        });
        wrap.appendChild(button);
      });
    });
  }

  function bindDynamicBlocks(root = document) {
    bindScrollableOutputs(root);
    bindMarkdownCode(root);
  }

  function hardScrollBottom(el = getEl()) {
    if (!el) return;
    const apply = () => {
      el.scrollTop = el.scrollHeight;
      window.__cfuUserScrolled = false;
      const btn = getBtn();
      if (btn) btn.style.display = 'none';
    };
    apply();
    requestAnimationFrame(() => {
      apply();
      requestAnimationFrame(apply);
    });
    setTimeout(apply, 80);
    setTimeout(apply, 220);
  }

  function anchorSubmittedUser() {
    if (document.querySelector('[data-testid="composer"][data-cfu-sending="true"]')) {
      pendingUserAnchor = true;
    }

    const messages = getUserMessages();
    const signature = userSignature(messages);
    if (pendingUserAnchor && signature && signature !== lastUserSignature) {
      const last = messages[messages.length - 1];
      requestAnimationFrame(() => {
        last.scrollIntoView({ block: 'start', behavior: 'smooth' });
        window.__cfuUserScrolled = false;
        const btn = getBtn();
        if (btn) btn.style.display = 'none';
      });
      pendingUserAnchor = false;
    }
    lastUserSignature = signature;
  }

  function update() {
    const el = getEl();
    const btn = getBtn();
    if (!el) return;
    const threadId = el.dataset.threadId || '';
    if (threadId !== lastThreadId) {
      lastThreadId = threadId;
      pendingUserAnchor = false;
      hardScrollBottom(el);
      return;
    }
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
      anchorSubmittedUser();
      if (!window.__cfuUserScrolled) hardScrollBottom(el);
      bindDynamicBlocks(el);
    });
    mo.observe(el, { childList: true, subtree: true, attributes: true, attributeFilter: ['data-thread-id'] });

    const btn = getBtn();
    if (btn) {
      btn.addEventListener('click', () => {
        hardScrollBottom(el);
      });
    }
    if (!window.__cfuUserScrolled) hardScrollBottom(el);
    update();
    anchorSubmittedUser();
    bindDynamicBlocks(el);
  }

  // Initial bind + re-check after Dioxus hydration.
  bind();
  document.addEventListener('DOMContentLoaded', bind);
  // Dioxus re-renders the tree; retry binding a few times early on.
  let tries = 0;
  const iv = setInterval(() => {
    bind();
    bindDynamicBlocks();
    anchorSubmittedUser();
    if (++tries > 10) clearInterval(iv);
  }, 300);
})();

// Public API callable from anywhere (e.g. after prompt send).
window.cfuScrollToBottom = () => {
  const el = document.getElementById('thread-scroll');
  if (!el) {
    window.__cfuUserScrolled = false;
    return;
  }
  const apply = () => {
    el.scrollTop = el.scrollHeight;
    window.__cfuUserScrolled = false;
    const btn = document.getElementById('scroll-to-bottom');
    if (btn) btn.style.display = 'none';
  };
  apply();
  requestAnimationFrame(() => {
    apply();
    requestAnimationFrame(apply);
  });
  setTimeout(apply, 80);
  setTimeout(apply, 220);
};

window.cfuScrollUserToTop = () => {
  const msgs = document.querySelectorAll('[data-role="user"]');
  const last = msgs[msgs.length - 1];
  if (last) last.scrollIntoView({ block: 'start', behavior: 'smooth' });
};
