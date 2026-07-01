import {
  lc as __jsxFactory
} from "./app-initial~app-main~remote-conversation-page~hotkey-window-thread-page~automations-page~th~bnlvjk3w-ClqKjb2h.js";
var $ = __jsxFactory();

function t({
  title,
  subtitle,
  children
}) {
  return $.jsx("div", {
    className: "h-full min-h-0 w-full overflow-y-auto",
    children: $.jsxs("div", {
      className: "mx-auto flex w-full max-w-4xl flex-col gap-6 px-4 py-6",
      children: [$.jsxs("div", {
        className: "flex flex-col gap-1",
        children: [$.jsx("h2", {
          className: "text-xl font-semibold text-token-text-primary",
          children: title
        }), subtitle ? $.jsx("p", {
          className: "text-sm text-token-text-secondary",
          children: subtitle
        }) : null]
      }), children]
    })
  })
}
export {
  t
};
