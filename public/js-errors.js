// Captures browser-side failures so E2E can fail on them instead of leaving a broken UI.
(() => {
  if (window.__cfuJsErrors) return;

  const errors = [];
  const record = (kind, value) => {
    const message = value?.message || value;
    if (message) errors.push({ kind, message: String(message) });
  };

  window.__cfuJsErrors = errors;
  window.addEventListener('error', (event) => record('error', event.error || event.message), true);
  window.addEventListener('unhandledrejection', (event) => record('unhandledrejection', event.reason));
})();
