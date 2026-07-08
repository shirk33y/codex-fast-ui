(() => {
  if (window.__cfuFileDragOverlayInstalled) return;
  window.__cfuFileDragOverlayInstalled = true;
  window.__cfuFileDropCanceled = false;

  let depth = 0;
  let canceled = false;

  const overlay = () =>
    document.querySelector('[data-testid="composer-drag-overlay"]');

  const hasFiles = (event) => {
    const transfer = event.dataTransfer;
    if (!transfer) return false;
    if (Array.from(transfer.types || []).includes("Files")) return true;
    if (Array.from(transfer.items || []).some((item) => item.kind === "file")) {
      return true;
    }
    return Boolean(transfer.files?.length);
  };

  const setCanceled = (value) => {
    canceled = value;
    window.__cfuFileDropCanceled = value;
  };

  const showOverlay = () => {
    overlay()?.classList.remove("hidden");
  };

  const hideOverlay = () => {
    overlay()?.classList.add("hidden");
  };

  const setDropEffect = (event, effect) => {
    if (event.dataTransfer) event.dataTransfer.dropEffect = effect;
  };

  const silence = (event) => {
    if (!hasFiles(event)) return false;
    event.preventDefault();
    setDropEffect(event, "none");
    hideOverlay();
    return true;
  };

  const show = (event) => {
    if (!hasFiles(event)) return;
    if (canceled) {
      silence(event);
      return;
    }
    event.preventDefault();
    setDropEffect(event, "copy");
    depth += 1;
    showOverlay();
  };

  const keep = (event) => {
    if (!hasFiles(event)) return;
    if (canceled) {
      silence(event);
      return;
    }
    event.preventDefault();
    setDropEffect(event, "copy");
    showOverlay();
  };

  const hide = (event) => {
    if (hasFiles(event)) event.preventDefault();
    depth = Math.max(0, depth - 1);
    if (
      depth === 0 ||
      event.clientX <= 0 ||
      event.clientY <= 0 ||
      event.clientX >= window.innerWidth ||
      event.clientY >= window.innerHeight
    ) {
      depth = 0;
      setCanceled(false);
      hideOverlay();
    }
  };

  const reset = (event) => {
    if (hasFiles(event)) {
      event.preventDefault();
      if (canceled) {
        event.stopPropagation();
        event.stopImmediatePropagation?.();
      }
    }
    depth = 0;
    setCanceled(false);
    hideOverlay();
  };

  const cancel = (event) => {
    if (event.key !== "Escape") return;
    depth = 0;
    setCanceled(true);
    hideOverlay();
  };

  const blur = () => {
    depth = 0;
    hideOverlay();
  };

  const visibility = () => {
    if (!document.hidden) return;
    depth = 0;
    hideOverlay();
  };

  document.addEventListener("dragenter", show, true);
  document.addEventListener("dragover", keep, true);
  document.addEventListener("dragleave", hide, true);
  document.addEventListener("drop", reset, true);
  document.addEventListener("keydown", cancel, true);
  window.addEventListener("blur", blur, true);
  document.addEventListener("visibilitychange", visibility, true);
})();
