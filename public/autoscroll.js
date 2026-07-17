// Auto-scroll helper for codex-fast-ui thread view.
// Self-initializes; no Rust/eval coupling. Idempotent (re-bind guard).
(() => {
  if (window.__cfuAutoScrollBound) return;
  window.__cfuAutoScrollBound = true;

  const THRESHOLD = 80; // px from bottom considered "at bottom"
  const MAX_USER_NAV_TURNS = 80;
  const MAX_COLLAPSIBLE_CODE_BLOCKS = 80;
  const MAX_SCROLLABLE_OUTPUTS = 80;
  window.__cfuUserScrolled = false;
  let pendingUserAnchor = false;
  let lastUserSignature = '';
  let lastThreadId = '';
  let pendingMutationFrame = 0;
  let scrollRequest = 0;
  let boundScrollEl = null;
  let boundScrollButton = null;
  let boundContentEl = null;
  let contentResizeObserver = null;
  const scrollPositions = new Map();

  const getEl = () => document.getElementById('thread-scroll');
  const getBtn = () => document.getElementById('scroll-to-bottom');
  const getUserMessages = () => document.querySelectorAll('[data-role="user"]');
  const getUserTurns = (el = getEl()) =>
    el ? [...el.querySelectorAll('[data-user-turn="true"][data-content-search-unit-key]')] : [];
  const getRail = () => document.getElementById('thread-user-navigation-rail');

  function setScrollButtonVisible(button, visible) {
    if (button) button.style.display = visible ? "flex" : "none";
  }

  function userSignature(messages) {
    const last = messages[messages.length - 1];
    if (!last) return '';
    return `${messages.length}:${last.textContent || ''}`;
  }

  function bindScrollableOutputs(root = document) {
    const outputs = root.querySelectorAll('[data-autoscroll-output]');
    [...outputs].slice(-MAX_SCROLLABLE_OUTPUTS).forEach((el) => {
      if (el.__cfuOutputBound) return;
      el.__cfuOutputBound = true;
      const stick = () => {
        if (el.dataset.fullOutput === 'true') return;
        el.scrollTop = el.scrollHeight;
      };
      new MutationObserver(stick).observe(el, { childList: true, subtree: true, characterData: true });
      new ResizeObserver(stick).observe(el);
      stick();
    });
  }

  function bindMarkdownCode(root = document) {
    const blocks = root.querySelectorAll('.markdown pre');
    [...blocks].slice(-MAX_COLLAPSIBLE_CODE_BLOCKS).forEach((pre) => {
      if (pre.__cfuCodeBound) {
        updateMarkdownCodeSize(pre);
        return;
      }
      pre.__cfuCodeBound = true;
      requestAnimationFrame(() => {
        const language = pre.getAttribute('lang') || pre.querySelector('code')?.className?.match(/language-([^\s]+)/)?.[1] || '';
        const wrap = document.createElement('div');
        wrap.className = 'cfu-code-wrap';
        pre.parentNode.insertBefore(wrap, pre);
        wrap.appendChild(pre);

        if (language) {
          const label = document.createElement('div');
          label.className = 'cfu-code-language';
          label.textContent = language;
          wrap.appendChild(label);
        }

        const copyButton = document.createElement('button');
        copyButton.className = 'cfu-code-copy';
        copyButton.type = 'button';
        copyButton.setAttribute('aria-label', 'Copy code block');
        copyButton.setAttribute('title', 'Copy');
        copyButton.innerHTML =
          '<svg class="cfu-copy-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="9" width="13" height="13" rx="2" ry="2"></rect><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"></path></svg><svg class="cfu-copy-check" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"></path></svg>';
        let copiedTimer = null;
        copyButton.addEventListener('click', async () => {
          try {
            await navigator.clipboard.writeText(pre.textContent || '');
            copyButton.classList.add('is-copied');
            copyButton.setAttribute('aria-label', 'Copied');
            copyButton.setAttribute('title', 'Copied');
            if (copiedTimer) clearTimeout(copiedTimer);
            copiedTimer = setTimeout(() => {
              copyButton.classList.remove('is-copied');
              copyButton.setAttribute('aria-label', 'Copy code block');
              copyButton.setAttribute('title', 'Copy');
              copiedTimer = null;
            }, 2000);
          } catch {
            copyButton.classList.remove('is-copied');
            copyButton.setAttribute('aria-label', 'Copy code block');
            copyButton.setAttribute('title', 'Copy');
          }
        });
        wrap.appendChild(copyButton);
        updateMarkdownCodeSize(pre);
      });
    });
  }

  function updateMarkdownCodeSize(pre) {
    const lineHeight = parseFloat(getComputedStyle(pre).lineHeight) || 20;
    const headerHeight = parseFloat(getComputedStyle(pre).paddingTop) || 0;
    const maxHeight = headerHeight + lineHeight * 6;
    const expandedHeight = headerHeight + lineHeight * 16;
    const isActive = pre.closest('[data-live-turn="true"]') !== null;
    if (!isActive && pre.__cfuCodeWasActive) {
      pre.classList.remove('cfu-code-full');
      pre.classList.add('cfu-code-collapsed');
    }
    pre.__cfuCodeWasActive = isActive;
    pre.__cfuCodeMaxHeight = maxHeight;
    pre.__cfuCodeExpandedHeight = expandedHeight;
    if (pre.scrollHeight <= maxHeight + 4) return;

    pre.classList.add('cfu-code-collapsed');
    if (!pre.classList.contains('cfu-code-full')) {
      pre.style.maxHeight = `${maxHeight}px`;
    }
    if (isActive) pre.scrollTop = pre.scrollHeight;
    if (pre.__cfuCodeExpandButton) return;

    const button = document.createElement('button');
    button.className = 'cfu-code-expand';
    button.type = 'button';
    button.setAttribute('aria-label', 'Expand code block');
    button.innerHTML =
      '<svg viewBox="0 0 20 20" fill="currentColor"><path d="M5.22 7.22a.75.75 0 0 1 1.06 0L10 10.94l3.72-3.72a.75.75 0 1 1 1.06 1.06l-4.25 4.25a.75.75 0 0 1-1.06 0L5.22 8.28a.75.75 0 0 1 0-1.06Z"/></svg>';
    button.addEventListener('click', () => {
      const expanded = pre.classList.toggle('cfu-code-full');
      pre.classList.toggle('cfu-code-collapsed', !expanded);
      pre.style.maxHeight = expanded ? `${pre.__cfuCodeExpandedHeight}px` : `${pre.__cfuCodeMaxHeight}px`;
      button.classList.toggle('is-open', expanded);
      button.setAttribute('aria-label', expanded ? 'Collapse code block' : 'Expand code block');
      pre.scrollTop = pre.scrollHeight;
    });
    pre.parentElement.appendChild(button);
    pre.__cfuCodeExpandButton = button;
  }

  function bindDynamicBlocks(root = document) {
    bindScrollableOutputs(root);
    bindMarkdownCode(root);
  }

  function bindContentResizeObserver(el) {
    const content = el.querySelector('[data-testid="conversation-content"]');
    if (!content || content === boundContentEl) return;
    contentResizeObserver?.disconnect();
    boundContentEl = content;
    contentResizeObserver = new ResizeObserver(() => scheduleMutationWork(el));
    contentResizeObserver.observe(content);
  }

  function scheduleMutationWork(el) {
    if (el !== getEl()) return;
    if (pendingMutationFrame) return;
    pendingMutationFrame = requestAnimationFrame(() => {
      pendingMutationFrame = 0;
      bindDynamicBlocks(el);
      anchorSubmittedUser();
      if (!window.__cfuUserScrolled) hardScrollBottom(el);
      updateUserNavigationRail();
    });
  }

  function userTurnLabel(turn, index) {
    const text = turn.querySelector('[data-testid="user-message-bubble"]')?.textContent?.trim() || '';
    return text ? `Jump to user message ${index + 1}: ${text.slice(0, 80)}` : `Jump to user message ${index + 1}`;
  }

  function ensureUserNavigationRail(el = getEl()) {
    if (!el) return null;
    let rail = getRail();
    const parent = el.parentElement;
    if (!parent) return null;
    if (!rail) {
      rail = document.createElement('nav');
      rail.id = 'thread-user-navigation-rail';
      rail.className = 'cfu-user-nav-rail';
      rail.setAttribute('aria-label', 'User messages');
      parent.appendChild(rail);
    } else if (rail.parentElement !== parent) {
      parent.appendChild(rail);
    }
    return rail;
  }

  function activeUserTurnKey(el, turns) {
    if (!turns.length) return '';
    const rootTop = el.getBoundingClientRect().top;
    let active = turns[0];
    for (const turn of turns) {
      if (turn.getBoundingClientRect().top - rootTop <= 96) active = turn;
    }
    return active.dataset.contentSearchUnitKey || '';
  }

  function scrollToUserTurn(key, behavior = 'smooth') {
    const el = getEl();
    if (!el || !key) return;
    const target = getUserTurns(el).find((turn) => turn.dataset.contentSearchUnitKey === key);
    if (!target) return;
    window.__cfuUserScrolled = true;
    target.scrollIntoView({ block: 'start', behavior });
    requestAnimationFrame(update);
  }

  function updateUserNavigationRail() {
    const el = getEl();
    const rail = ensureUserNavigationRail(el);
    if (!el || !rail) return;
    const turns = getUserTurns(el).filter((turn) => turn.dataset.contentSearchUnitKey);
    if (turns.length < 2 || turns.length > MAX_USER_NAV_TURNS) {
      rail.hidden = true;
      rail.replaceChildren();
      rail.dataset.signature = '';
      return;
    }

    const activeKey = activeUserTurnKey(el, turns);
    const signature = turns.map((turn) => turn.dataset.contentSearchUnitKey).join('\0');
    if (rail.dataset.signature !== signature) {
      rail.replaceChildren();
      for (const [index, turn] of turns.entries()) {
        const key = turn.dataset.contentSearchUnitKey;
        const button = document.createElement('button');
        button.className = 'cfu-user-nav-row';
        button.type = 'button';
        button.dataset.userTurnKey = key;
        button.setAttribute('aria-label', userTurnLabel(turn, index));
        button.innerHTML = '<span class="cfu-user-nav-marker"></span>';
        button.addEventListener('click', () => scrollToUserTurn(key));
        rail.appendChild(button);
      }
      rail.dataset.signature = signature;
    }

    for (const button of rail.querySelectorAll('[data-user-turn-key]')) {
      const active = button.dataset.userTurnKey === activeKey;
      button.toggleAttribute('aria-current', active);
    }
    rail.hidden = false;
  }

  function restoreThreadScroll(el, threadId) {
    const cached = scrollPositions.get(threadId);
    if (cached == null) {
      hardScrollBottom(el);
      return;
    }
    el.scrollTop = Math.min(cached, Math.max(0, el.scrollHeight - el.clientHeight));
    window.__cfuUserScrolled = el.scrollHeight - el.scrollTop - el.clientHeight >= THRESHOLD;
    updateUserNavigationRail();
  }

  function hardScrollBottom(el = getEl()) {
    if (!el) return;
    const request = ++scrollRequest;
    const apply = () => {
      if (request !== scrollRequest || el !== getEl()) return;
      el.scrollTop = el.scrollHeight;
      window.__cfuUserScrolled = false;
      setScrollButtonVisible(getBtn(), false);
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
        last.scrollIntoView({ block: 'start', behavior: 'auto' });
        window.__cfuUserScrolled = false;
        setScrollButtonVisible(getBtn(), false);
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
      scrollRequest += 1;
      if (lastThreadId) scrollPositions.set(lastThreadId, el.scrollTop);
      lastThreadId = threadId;
      pendingUserAnchor = false;
      restoreThreadScroll(el, threadId);
      return;
    }
    const atBottom = el.scrollHeight - el.scrollTop - el.clientHeight < THRESHOLD;
    window.__cfuUserScrolled = !atBottom;
    if (!atBottom) scrollRequest += 1;
    if (threadId) scrollPositions.set(threadId, el.scrollTop);
    setScrollButtonVisible(btn, !atBottom);
    updateUserNavigationRail();
  }

  function bindScrollButton(el) {
    const btn = getBtn();
    if (!btn) return;
    if (btn.__cfuBound) {
      boundScrollButton = btn;
      return;
    }
    btn.__cfuBound = true;
    boundScrollButton = btn;
    btn.addEventListener('click', () => hardScrollBottom(el));
  }

  function bind() {
    const el = getEl();
    if (!el) return;
    const firstBind = !el.__cfuBound;
    if (firstBind) {
      el.__cfuBound = true;
      boundScrollEl = el;
      el.addEventListener('scroll', update, { passive: true });

      // Stick to bottom on content changes unless user scrolled up.
      const mo = new MutationObserver((mutations) => {
        const threadChanged = mutations.some(
          (mutation) => mutation.type === 'attributes' && mutation.attributeName === 'data-thread-id'
        );
        if (threadChanged) update();
        bindContentResizeObserver(el);
        scheduleMutationWork(el);
      });
      mo.observe(el, {
        childList: true,
        subtree: true,
        attributes: true,
        attributeFilter: ['data-thread-id', 'data-live-turn', 'data-full-output'],
      });
    }
    bindScrollButton(el);
    bindContentResizeObserver(el);
    if (firstBind && !window.__cfuUserScrolled) hardScrollBottom(el);
    update();
    anchorSubmittedUser();
    bindDynamicBlocks(el);
    updateUserNavigationRail();
  }

  // Initial bind + re-check after Dioxus hydration.
  bind();
  document.addEventListener('DOMContentLoaded', bind);
  // Dioxus can replace either the scroll container or the composer after hydration.
  // Keep the bindings attached to the current nodes instead of relying on a short retry window.
  new MutationObserver(() => {
    const el = getEl();
    const btn = getBtn();
    if (el !== boundScrollEl || (btn && btn !== boundScrollButton)) bind();
  }).observe(document.documentElement, { childList: true, subtree: true });

  // Public API called from Rust/WASM. Keep it inside this closure so it cannot
  // lose access to the scrolling helpers during a later render.
  window.cfuScrollToBottom = () => hardScrollBottom();
  window.cfuScrollUserToTop = () => {
    const messages = getUserMessages();
    const last = messages[messages.length - 1];
    if (last) last.scrollIntoView({ block: 'start', behavior: 'auto' });
  };
})();
