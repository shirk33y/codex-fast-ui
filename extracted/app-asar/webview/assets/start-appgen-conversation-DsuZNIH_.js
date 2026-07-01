import {
  n as e,
  s as t
} from "./rolldown-runtime-Czos8NxU.js";
import {
  D as n,
  E as r,
  Jt as i,
  Ko as a,
  O as o,
  Vo as s,
  _ as c,
  _c as l,
  gc as u,
  lc as d,
  ta as f,
  v as p
} from "./app-initial~app-main~remote-conversation-page~hotkey-window-thread-page~automations-page~th~bnlvjk3w-ClqKjb2h.js";
import {
  Kp as m,
  Mm as h,
  Ou as g,
  Pm as _,
  ku as v,
  qp as y
} from "./app-initial~app-main~worktree-init-v2-page~remote-conversation-page~new-thread-panel-page~o~kg2pu5rs-N3llppXI.js";
import {
  Ba as ee,
  Da as te,
  Em as b,
  Iu as x,
  Ta as S,
  Tm as C,
  Va as w,
  eo as ne,
  hh as T,
  mh as E,
  no as D,
  oo as O,
  xp as k,
  yp as A,
  zu as j
} from "./app-initial~app-main~worktree-init-v2-page~remote-conversation-page~new-thread-panel-page~o~ko8xg8gw-DEdbMp8p.js";
import {
  Fa as re,
  Iy as M,
  Qo as N,
  Ur as P,
  Vy as ie,
  Wr as F,
  Yo as I,
  ry as ae,
  ty as L,
  xa as R,
  zy as z
} from "./app-initial~app-main~remote-conversation-page~new-thread-panel-page~projects-index-page~app~iy8s9c2d-BUvvfhQQ.js";
import {
  Ho as B,
  Ko as V,
  X as oe,
  Xu as se,
  Z as H,
  Zu as U
} from "./app-initial~app-main~onboarding-page-CgNc-Bk2.js";
import {
  Dt as W,
  kt as ce
} from "./app-initial~app-main~remote-conversation-page~new-thread-panel-page~appgen-library-page~hot~djo67r4n-CrVrqCBe.js";
import {
  c as le,
  o as ue,
  s as G
} from "./app-initial~app-main~appgen-settings-page~appgen-page~appgen-library-page-hS325QiU.js";
import {
  n as de,
  t as fe
} from "./app-initial~app-main~worktree-init-v2-page~appgen-page~remote-conversation-page~pull-reques~nkffpfmw-D-g_ABJu.js";
import {
  n as pe,
  t as me
} from "./use-element-in-view-BYpNnWHn.js";
import {
  n as he,
  t as ge
} from "./trending-topics-DmBxGZ7Z.js";
import {
  n as _e,
  t as ve
} from "./appgen-share-dialog-BQA5qyJU.js";

function ye() {
  let e = (0, be.c)(5),
    [t, n] = (0, K.useState)(null),
    [r, i] = (0, K.useState)(null),
    a;
  e[0] !== t || e[1] !== r ? (a = {
    container: t,
    target: r
  }, e[0] = t, e[1] = r, e[2] = a) : a = e[2];
  let o = !pe(a),
    s;
  return e[3] === o ? s = e[4] : (s = {
    scrollContainerRef: n,
    showTitleInToolbar: o,
    titleRef: i
  }, e[3] = o, e[4] = s), s
}
var be, K, xe = e((() => {
  be = u(), K = t(l(), 1), me()
}));

function Se(e) {
  let t = (0, q.c)(10),
    n, r, i;
  t[0] === e ? (n = t[1], r = t[2], i = t[3]) : ({
    className: n,
    viewMode: i,
    ...r
  } = e, t[0] = e, t[1] = n, t[2] = r, t[3] = i);
  let a = i === `list` ? `col-span-full grid-cols-subgrid p-3` : `grid-rows-[auto_auto] border border-token-border-light bg-token-bg-fog`,
    o;
  t[4] !== n || t[5] !== a ? (o = E(`relative grid min-w-0 items-center overflow-hidden rounded-xl hover:bg-token-list-hover-background/50`, a, n), t[4] = n, t[5] = a, t[6] = o) : o = t[6];
  let s;
  return t[7] !== r || t[8] !== o ? (s = (0, J.jsx)(`div`, {
    className: o,
    ...r
  }), t[7] = r, t[8] = o, t[9] = s) : s = t[9], s
}

function Ce(e) {
  let t = (0, q.c)(12),
    n, r, i, a;
  t[0] === e ? (n = t[1], r = t[2], i = t[3], a = t[4]) : ({
    children: n,
    className: r,
    viewMode: a,
    ...i
  } = e, t[0] = e, t[1] = n, t[2] = r, t[3] = i, t[4] = a);
  let o = a === `list` ? `h-[50px] w-20` : `aspect-square w-full`,
    s;
  t[5] !== r || t[6] !== o ? (s = E(`relative shrink-0 overflow-hidden`, o, r), t[5] = r, t[6] = o, t[7] = s) : s = t[7];
  let c;
  return t[8] !== n || t[9] !== i || t[10] !== s ? (c = (0, J.jsx)(`div`, {
    className: s,
    ...i,
    children: n
  }), t[8] = n, t[9] = i, t[10] = s, t[11] = c) : c = t[11], c
}

function we(e) {
  let t = (0, q.c)(10),
    n, r, i;
  t[0] === e ? (n = t[1], r = t[2], i = t[3]) : ({
    className: n,
    viewMode: i,
    ...r
  } = e, t[0] = e, t[1] = n, t[2] = r, t[3] = i);
  let a = i === `list` ? `text-sm leading-5` : `text-xs leading-[18px]`,
    o;
  t[4] !== n || t[5] !== a ? (o = E(`truncate font-medium text-token-foreground`, a, n), t[4] = n, t[5] = a, t[6] = o) : o = t[6];
  let s;
  return t[7] !== r || t[8] !== o ? (s = (0, J.jsx)(`div`, {
    className: o,
    ...r
  }), t[7] = r, t[8] = o, t[9] = s) : s = t[9], s
}

function Te(e) {
  let t = (0, q.c)(8),
    n, r;
  t[0] === e ? (n = t[1], r = t[2]) : ({
    className: n,
    ...r
  } = e, t[0] = e, t[1] = n, t[2] = r);
  let i;
  t[3] === n ? i = t[4] : (i = E(`text-xs leading-[18px] text-token-text-secondary`, n), t[3] = n, t[4] = i);
  let a;
  return t[5] !== r || t[6] !== i ? (a = (0, J.jsx)(`div`, {
    className: i,
    ...r
  }), t[5] = r, t[6] = i, t[7] = a) : a = t[7], a
}

function Ee(e) {
  let t = (0, q.c)(5),
    {
      actions: n,
      children: r
    } = e,
    i;
  t[0] === n ? i = t[1] : (i = (0, J.jsx)(`div`, {
    className: `pointer-events-auto relative z-10 flex items-center gap-1 pr-2`,
    children: n
  }), t[0] = n, t[1] = i);
  let a;
  return t[2] !== r || t[3] !== i ? (a = (0, J.jsxs)(`div`, {
    className: `pointer-events-none relative z-10 grid min-w-0 grid-cols-[minmax(0,1fr)_auto] items-center border-t border-token-border-light`,
    children: [r, i]
  }), t[2] = r, t[3] = i, t[4] = a) : a = t[4], a
}

function De(e) {
  let t = (0, q.c)(11),
    {
      disabled: n,
      itemName: r,
      onContinue: i,
      viewMode: a
    } = e,
    o = n === void 0 ? !1 : n,
    s = ie(),
    c;
  t[0] === Symbol.for(`react.memo_cache_sentinel`) ? (c = (0, J.jsx)(z, {
    id: `appgenPage.libraryItem.continueChat.tooltip`,
    defaultMessage: `Continue chat`,
    description: `Tooltip for continuing work on a Library item in chat`
  }), t[0] = c) : c = t[0];
  let l;
  t[1] !== s || t[2] !== r ? (l = s.formatMessage({
    id: `appgenPage.libraryItem.continueChat`,
    defaultMessage: `Continue chat for {itemName}`,
    description: `Accessible label for continuing work on a Library item in chat`
  }, {
    itemName: r
  }), t[1] = s, t[2] = r, t[3] = l) : l = t[3];
  let u = a === `grid` ? `ghost` : `ghostTertiary`,
    d = a === `grid` ? `toolbar` : `composer`,
    f;
  t[4] === Symbol.for(`react.memo_cache_sentinel`) ? (f = (0, J.jsx)(m, {
    "aria-hidden": !0,
    className: `icon-xs`
  }), t[4] = f) : f = t[4];
  let p;
  return t[5] !== o || t[6] !== i || t[7] !== l || t[8] !== u || t[9] !== d ? (p = (0, J.jsx)(A, {
    tooltipContent: c,
    children: (0, J.jsx)(C, {
      "aria-label": l,
      color: u,
      disabled: o,
      size: d,
      uniform: !0,
      onClick: i,
      children: f
    })
  }), t[5] = o, t[6] = i, t[7] = l, t[8] = u, t[9] = d, t[10] = p) : p = t[10], p
}

function Oe(e) {
  let t = (0, q.c)(10),
    n, r, i;
  t[0] === e ? (n = t[1], r = t[2], i = t[3]) : ({
    className: n,
    hideWhenCompact: i,
    ...r
  } = e, t[0] = e, t[1] = n, t[2] = r, t[3] = i);
  let a = (i === void 0 ? !1 : i) && `[@container_(max-width:620px)]:hidden`,
    o;
  t[4] !== n || t[5] !== a ? (o = E(`pl-4 text-xs leading-[18px] text-token-text-secondary`, a, n), t[4] = n, t[5] = a, t[6] = o) : o = t[6];
  let s;
  return t[7] !== r || t[8] !== o ? (s = (0, J.jsx)(`div`, {
    className: o,
    ...r
  }), t[7] = r, t[8] = o, t[9] = s) : s = t[9], s
}

function ke(e) {
  let t = (0, q.c)(8),
    n, r;
  t[0] === e ? (n = t[1], r = t[2]) : ({
    className: n,
    ...r
  } = e, t[0] = e, t[1] = n, t[2] = r);
  let i;
  t[3] === n ? i = t[4] : (i = E(`pointer-events-auto relative z-10 flex items-center gap-2 pl-4 [@container_(max-width:420px)]:gap-1 [@container_(max-width:420px)]:pl-2`, n), t[3] = n, t[4] = i);
  let a;
  return t[5] !== r || t[6] !== i ? (a = (0, J.jsx)(`div`, {
    className: i,
    ...r
  }), t[5] = r, t[6] = i, t[7] = a) : a = t[7], a
}
var q, J, Ae, je = e((() => {
  q = u(), T(), M(), b(), k(), y(), J = d(), Ae = `absolute inset-0 cursor-interaction rounded-xl bg-transparent focus-visible:ring-1 focus-visible:ring-token-focus-border focus-visible:outline-none focus-visible:ring-inset`
}));

function Me(e) {
  let t = (0, Ne.c)(55),
    {
      onEdit: n,
      projectId: i,
      projectTitle: o,
      surface: s,
      viewMode: c
    } = e,
    l = ie(),
    u = re(),
    d = a(r),
    f = ae(`262557526`),
    p;
  t[0] === Symbol.for(`react.memo_cache_sentinel`) ? (p = (0, Y.jsx)(z, {
    id: `appgenPage.edit.tooltip`,
    defaultMessage: `Edit`,
    description: `Tooltip for starting a new conversation to edit a site`
  }), t[0] = p) : p = t[0];
  let m;
  t[1] !== l || t[2] !== o ? (m = l.formatMessage({
    id: `appgenPage.edit`,
    defaultMessage: `Edit {siteTitle}`,
    description: `Accessible label for starting a new conversation to edit a site from the sites list`
  }, {
    siteTitle: o
  }), t[1] = l, t[2] = o, t[3] = m) : m = t[3];
  let h = c === `grid` ? `ghost` : `ghostTertiary`,
    g = c === `grid` ? `toolbar` : `composer`,
    _;
  t[4] === Symbol.for(`react.memo_cache_sentinel`) ? (_ = (0, Y.jsx)(fe, {
    "aria-hidden": !0,
    className: `icon-xs`
  }), t[4] = _) : _ = t[4];
  let v;
  t[5] !== n || t[6] !== m || t[7] !== h || t[8] !== g ? (v = (0, Y.jsx)(A, {
    tooltipContent: p,
    children: (0, Y.jsx)(C, {
      "aria-label": m,
      color: h,
      size: g,
      uniform: !0,
      onClick: n,
      children: _
    })
  }), t[5] = n, t[6] = m, t[7] = h, t[8] = g, t[9] = v) : v = t[9];
  let y = v,
    b;
  t[10] === Symbol.for(`react.memo_cache_sentinel`) ? (b = (0, Y.jsx)(z, {
    id: `appgenPage.settings.tooltip`,
    defaultMessage: `Settings`,
    description: `Tooltip for opening site settings from the sites list`
  }), t[10] = b) : b = t[10];
  let x;
  t[11] !== l || t[12] !== o ? (x = l.formatMessage({
    id: `appgenPage.openSettings`,
    defaultMessage: `Open settings for {siteTitle}`,
    description: `Accessible label for opening site settings from the sites list`
  }, {
    siteTitle: o
  }), t[11] = l, t[12] = o, t[13] = x) : x = t[13];
  let S = c === `grid` ? `ghost` : `ghostTertiary`,
    w = c === `grid` ? `toolbar` : `composer`,
    T;
  t[14] !== u || t[15] !== i ? (T = () => {
    u(G(i))
  }, t[14] = u, t[15] = i, t[16] = T) : T = t[16];
  let E;
  t[17] === Symbol.for(`react.memo_cache_sentinel`) ? (E = (0, Y.jsx)(ee, {
    "aria-hidden": !0,
    className: `icon-xs`
  }), t[17] = E) : E = t[17];
  let O;
  t[18] !== w || t[19] !== T || t[20] !== x || t[21] !== S ? (O = (0, Y.jsx)(A, {
    tooltipContent: b,
    children: (0, Y.jsx)(C, {
      "aria-label": x,
      color: S,
      size: w,
      uniform: !0,
      onClick: T,
      children: E
    })
  }), t[18] = w, t[19] = T, t[20] = x, t[21] = S, t[22] = O) : O = t[22];
  let k = O,
    j;
  t[23] === Symbol.for(`react.memo_cache_sentinel`) ? (j = (0, Y.jsx)(z, {
    id: `appgenPage.share.tooltip`,
    defaultMessage: `Share`,
    description: `Tooltip for opening site sharing settings`
  }), t[23] = j) : j = t[23];
  let M = c === `list` ? `[@container_(max-width:420px)]:aspect-square [@container_(max-width:420px)]:!px-0` : void 0,
    N;
  t[24] !== l || t[25] !== o ? (N = l.formatMessage({
    id: `appgenPage.share`,
    defaultMessage: `Share {siteTitle}`,
    description: `Accessible label for opening site sharing settings from the sites list`
  }, {
    siteTitle: o
  }), t[24] = l, t[25] = o, t[26] = N) : N = t[26];
  let P = c === `grid` ? `ghost` : `outline`,
    F = c === `grid`,
    I;
  t[27] !== i || t[28] !== d ? (I = () => te(d, ve, {
    projectId: i
  }), t[27] = i, t[28] = d, t[29] = I) : I = t[29];
  let L;
  t[30] === Symbol.for(`react.memo_cache_sentinel`) ? (L = (0, Y.jsx)(oe, {
    "aria-hidden": !0,
    className: `icon-xs`
  }), t[30] = L) : L = t[30];
  let R;
  t[31] === c ? R = t[32] : (R = c === `list` ? (0, Y.jsx)(`span`, {
    className: `[@container_(max-width:420px)]:hidden`,
    children: (0, Y.jsx)(z, {
      id: `appgenPage.share.label`,
      defaultMessage: `Share`,
      description: `Button label for opening site sharing settings`
    })
  }) : null, t[31] = c, t[32] = R);
  let B;
  t[33] !== M || t[34] !== N || t[35] !== P || t[36] !== F || t[37] !== I || t[38] !== R ? (B = (0, Y.jsx)(A, {
    tooltipContent: j,
    children: (0, Y.jsxs)(C, {
      className: M,
      "aria-label": N,
      color: P,
      size: `toolbar`,
      uniform: F,
      onClick: I,
      children: [L, R]
    })
  }), t[33] = M, t[34] = N, t[35] = P, t[36] = F, t[37] = I, t[38] = R, t[39] = B) : B = t[39];
  let V;
  t[40] !== f || t[41] !== y || t[42] !== l || t[43] !== u || t[44] !== n || t[45] !== i || t[46] !== o || t[47] !== k || t[48] !== s ? (V = f ? (0, Y.jsxs)(ne, {
    align: `end`,
    contentWidth: `menu`,
    triggerButton: (0, Y.jsx)(se, {
      label: l.formatMessage({
        id: `appgenPage.actions.more`,
        defaultMessage: `More actions for {siteTitle}`,
        description: `Accessible label for opening the actions menu for a site`
      }, {
        siteTitle: o
      })
    }),
    children: [(0, Y.jsx)(D.Item, {
      LeftIcon: fe,
      onSelect: n,
      children: (0, Y.jsx)(z, {
        id: `appgenPage.edit.label`,
        defaultMessage: `Edit`,
        description: `Menu item for starting a new conversation to edit a site`
      })
    }), (0, Y.jsx)(D.Item, {
      LeftIcon: ge,
      onSelect: () => {
        u(ue(i))
      },
      children: (0, Y.jsx)(z, {
        id: `appgenPage.analytics.label`,
        defaultMessage: `Analytics`,
        description: `Menu item for opening site analytics`
      })
    }), (0, Y.jsx)(D.Item, {
      LeftIcon: ee,
      onSelect: () => {
        u(G(i))
      },
      children: (0, Y.jsx)(z, {
        id: `appgenPage.settings.label`,
        defaultMessage: `Settings`,
        description: `Menu item for opening site settings`
      })
    })]
  }) : (0, Y.jsxs)(Y.Fragment, {
    children: [s === `sites` ? y : k, s === `sites` ? k : y]
  }), t[40] = f, t[41] = y, t[42] = l, t[43] = u, t[44] = n, t[45] = i, t[46] = o, t[47] = k, t[48] = s, t[49] = V) : V = t[49];
  let H;
  t[50] !== B || t[51] !== V ? (H = (0, Y.jsxs)(Y.Fragment, {
    children: [B, V]
  }), t[50] = B, t[51] = V, t[52] = H) : H = t[52];
  let U = H;
  if (c === `grid`) return U;
  let W;
  return t[53] === U ? W = t[54] : (W = (0, Y.jsx)(ke, {
    children: U
  }), t[53] = U, t[54] = W), W
}
var Ne, Y, Pe = e((() => {
    Ne = u(), s(), M(), R(), b(), O(), S(), U(), k(), de(), he(), w(), H(), n(), L(), je(), le(), _e(), Y = d()
  })),
  X, Fe, Ie = e((() => {
    t(l()), X = d(), Fe = e => (0, X.jsxs)(`svg`, {
      width: 80,
      height: 50,
      viewBox: `0 0 80 50`,
      fill: `none`,
      xmlns: `http://www.w3.org/2000/svg`,
      ...e,
      children: [(0, X.jsx)(`rect`, {
        width: 80,
        height: 50,
        fill: `var(--color-token-main-surface-primary)`
      }), (0, X.jsx)(`path`, {
        d: `M46.6667 30.8485C46.6667 31.8526 45.8526 32.6667 44.8485 32.6667H41.8182C40.814 32.6667 40 31.8526 40 30.8485V26H44.8485C45.8526 26 46.6667 26.814 46.6667 27.8182V30.8485Z`,
        fill: `var(--color-token-primary)`
      }), (0, X.jsx)(`path`, {
        d: `M45.3333 19.3359C46.0697 19.3359 46.6667 19.9329 46.6667 20.6693V22.6693C46.6667 23.4057 46.0697 24.0026 45.3333 24.0026H43.3333C42.597 24.0026 42 23.4057 42 22.6693V20.6693C42 19.9329 42.597 19.3359 43.3333 19.3359H45.3333Z`,
        fill: `var(--color-token-primary)`,
        fillOpacity: .78
      }), (0, X.jsx)(`path`, {
        d: `M36.6667 28C37.4031 28 38 28.597 38 29.3333V31.3333C38 32.0697 37.4031 32.6667 36.6667 32.6667H34.6667C33.9303 32.6667 33.3334 32.0697 33.3334 31.3333V29.3333C33.3334 28.597 33.9303 28 34.6667 28H36.6667Z`,
        fill: `var(--color-token-primary)`,
        fillOpacity: .78
      }), (0, X.jsx)(`path`, {
        d: `M40 26.0026H35.1516C34.1474 26.0026 33.3334 25.1886 33.3334 24.1844V21.1541C33.3334 20.15 34.1474 19.3359 35.1516 19.3359H38.1819C39.186 19.3359 40 20.15 40 21.1541V26.0026Z`,
        fill: `var(--color-token-primary)`
      }), (0, X.jsx)(`path`, {
        d: `M57.5 7H60.5`,
        stroke: `var(--color-token-border)`,
        strokeLinecap: `round`
      }), (0, X.jsx)(`rect`, {
        x: 64,
        y: 7,
        width: 2,
        height: 2,
        rx: .5,
        fill: `var(--color-token-border)`
      }), (0, X.jsx)(`path`, {
        d: `M67.5 5C67.7761 5 68 5.22386 68 5.5V7.5C68 7.77614 67.7761 8 67.5 8H67V6H65V5.5C65 5.22386 65.2239 5 65.5 5H67.5Z`,
        fill: `var(--color-token-border)`
      }), (0, X.jsx)(`path`, {
        d: `M74.1464 5.14645C74.3417 4.95118 74.6582 4.95118 74.8535 5.14645C75.0487 5.34171 75.0487 5.65822 74.8535 5.85348L73.707 6.99996L74.8535 8.14645C75.0487 8.34171 75.0487 8.65822 74.8535 8.85348C74.6582 9.04874 74.3417 9.04874 74.1464 8.85348L73 7.70699L71.8535 8.85348C71.6582 9.04874 71.3417 9.04874 71.1464 8.85348C70.9512 8.65822 70.9512 8.34171 71.1464 8.14645L72.2929 6.99996L71.1464 5.85348C70.9512 5.65822 70.9512 5.34171 71.1464 5.14645C71.3417 4.95118 71.6582 4.95118 71.8535 5.14645L73 6.29293L74.1464 5.14645Z`,
        fill: `var(--color-token-border)`
      })]
    })
  })),
  Z, Le, Re = e((() => {
    t(l()), Z = d(), Le = e => (0, Z.jsxs)(`svg`, {
      width: 80,
      height: 50,
      viewBox: `0 0 80 50`,
      fill: `none`,
      xmlns: `http://www.w3.org/2000/svg`,
      ...e,
      children: [(0, Z.jsx)(`rect`, {
        width: 80,
        height: 50,
        fill: `var(--color-token-main-surface-primary)`
      }), (0, Z.jsx)(`rect`, {
        opacity: .7,
        x: 5,
        y: 5,
        width: 4,
        height: 4,
        rx: 2,
        fill: `#FF5F57`
      }), (0, Z.jsx)(`rect`, {
        opacity: .7,
        x: 11,
        y: 5,
        width: 4,
        height: 4,
        rx: 2,
        fill: `#FEBC2E`
      }), (0, Z.jsx)(`rect`, {
        opacity: .7,
        x: 17,
        y: 5,
        width: 4,
        height: 4,
        rx: 2,
        fill: `#28C840`
      }), (0, Z.jsx)(`path`, {
        d: `M46.6667 30.8485C46.6667 31.8526 45.8526 32.6667 44.8485 32.6667H41.8182C40.814 32.6667 40 31.8526 40 30.8485V26H44.8485C45.8526 26 46.6667 26.814 46.6667 27.8182V30.8485Z`,
        fill: `var(--color-token-primary)`
      }), (0, Z.jsx)(`path`, {
        d: `M45.3333 19.3359C46.0697 19.3359 46.6667 19.9329 46.6667 20.6693V22.6693C46.6667 23.4057 46.0697 24.0026 45.3333 24.0026H43.3333C42.597 24.0026 42 23.4057 42 22.6693V20.6693C42 19.9329 42.597 19.3359 43.3333 19.3359H45.3333Z`,
        fill: `var(--color-token-primary)`,
        fillOpacity: .78
      }), (0, Z.jsx)(`path`, {
        d: `M36.6667 28C37.4031 28 38 28.597 38 29.3333V31.3333C38 32.0697 37.4031 32.6667 36.6667 32.6667H34.6667C33.9303 32.6667 33.3334 32.0697 33.3334 31.3333V29.3333C33.3334 28.597 33.9303 28 34.6667 28H36.6667Z`,
        fill: `var(--color-token-primary)`,
        fillOpacity: .78
      }), (0, Z.jsx)(`path`, {
        d: `M40 26.0026H35.1516C34.1474 26.0026 33.3334 25.1886 33.3334 24.1844V21.1541C33.3334 20.15 34.1474 19.3359 35.1516 19.3359H38.1819C39.186 19.3359 40 20.15 40 21.1541V26.0026Z`,
        fill: `var(--color-token-primary)`
      })]
    })
  }));

function ze({
  accessFilter: e,
  cloudFiles: t,
  cloudUploadingFiles: n,
  contentType: r,
  fileFilter: i,
  files: a,
  images: o,
  projects: s,
  searchQuery: c
}) {
  let l = c.trim().toLowerCase(),
    u = [];
  if ((r === `sites` || r === `all`) && (r === `sites` || i === `all`) && s != null)
    for (let t of s) $(t, l) && (r !== `sites` || Ke(t, e)) && u.push({
      id: t.id,
      kind: `site`,
      modifiedAt: t.updated_at,
      project: t
    });
  if ((r === `files` || r === `all`) && a != null) {
    let e = new Set;
    for (let t of a) {
      if (e.has(t.path)) continue;
      e.add(t.path);
      let n = Ve(t.path);
      n != null && (i === `all` || n === i) && Ue(t, l) && u.push({
        file: t,
        fileType: n,
        id: t.path,
        kind: `file`,
        modifiedAt: t.modifiedAt
      })
    }
  }
  if ((r === `images` || r === `all` && i === `all`) && o != null)
    for (let e of o) We(e, l) && u.push({
      id: e.path,
      image: e,
      kind: `image`,
      modifiedAt: e.modifiedAt
    });
  if (n != null)
    for (let e of n) {
      let t = Q(e);
      Be({
        contentType: r,
        file: e,
        fileFilter: i,
        searchQuery: c
      }) && u.push({
        file: e,
        fileType: t,
        id: `cloud-upload:${e.id}`,
        kind: `cloud-upload`,
        modifiedAt: e.modifiedAt
      })
    }
  if (t != null)
    for (let e of t) {
      let t = Q(e);
      He(e, t, r, i) && u.push({
        cloudFile: e,
        fileType: t,
        id: `cloud:${e.id}`,
        kind: `cloud-file`,
        modifiedAt: e.modifiedAt
      })
    }
  return u.sort((e, t) => Date.parse(t.modifiedAt) - Date.parse(e.modifiedAt) || e.id.localeCompare(t.id))
}

function Be({
  contentType: e,
  file: t,
  fileFilter: n,
  searchQuery: r
}) {
  return Ge(t, r.trim().toLowerCase()) && He(t, Q(t), e, n)
}

function Ve(e) {
  switch (h(e)) {
    case `docx`:
      return `document`;
    case `pdf`:
      return `pdf`;
    case `pptx`:
      return `presentation`;
    case `csv`:
    case `tsv`:
    case `xlsx`:
      return `spreadsheet`;
    case `ipynb`:
    case `tex`:
    case null:
      return null
  }
}

function Q(e) {
  let t = Ve(e.name);
  if (t != null) return t;
  switch (e.category) {
    case `audio`:
      return `audio`;
    case `image`:
      return `image`;
    case `other`:
      return `other`;
    case `pdf`:
      return `pdf`;
    case `text`:
      return `text`;
    case `video`:
      return `video`
  }
}

function He(e, t, n, r) {
  return n === `sites` ? !1 : n === `images` ? e.category === `image` : r === `all` ? n === `files` ? e.category !== `image` : !0 : t === r
}

function $(e, t) {
  return e.title.toLowerCase().includes(t) || e.slug.toLowerCase().includes(t) || e.description?.toLowerCase().includes(t) === !0
}

function Ue(e, t) {
  return e.name.toLowerCase().includes(t) || e.relativePath.toLowerCase().includes(t)
}

function We(e, t) {
  return e.name.toLowerCase().includes(t) || e.relativePath.toLowerCase().includes(t)
}

function Ge(e, t) {
  return t.length === 0 || e.name.toLowerCase().includes(t)
}

function Ke(e, t) {
  if (t === `all`) return !0;
  let {
    accessMode: n,
    groupCount: r,
    userCount: i
  } = B(e.access_policy), a = (n === `admins_only` || n === `custom`) && r === 0 && i === 0;
  return t === `private` ? a : !a
}
var qe = e((() => {
  _(), V()
}));

function Je(e, t, n, r, a) {
  if (a == null) return;
  let o = e.get(v).formatMessage({
    id: `appgenConversation.editFilePrompt`,
    defaultMessage: `{fileMention} make these changes…`,
    description: `Prompt for continuing work on a Library file in its original chat`
  }, {
    fileMention: F(n, r)
  });
  t(i(f(a)), {
    state: {
      prefillPrompt: `${o} `
    }
  })
}

function Ye(e, t, n) {
  let r = e.get(v),
    i;
  switch (n.type) {
    case `create-asset`:
      switch (n.assetType) {
        case `document`:
          i = r.formatMessage({
            id: `appgenPage.createMenu.documentPrompt`,
            defaultMessage: `Create a document that …`,
            description: `Prefill prompt for creating a document from the Library`
          });
          break;
        case `spreadsheet`:
          i = r.formatMessage({
            id: `appgenPage.createMenu.spreadsheetPrompt`,
            defaultMessage: `Create a spreadsheet that …`,
            description: `Prefill prompt for creating a spreadsheet from the Library`
          });
          break;
        case `presentation`:
          i = r.formatMessage({
            id: `appgenPage.createMenu.presentationPrompt`,
            defaultMessage: `Create a presentation that …`,
            description: `Prefill prompt for creating a presentation from the Library`
          });
          break;
        case `pdf`:
          i = r.formatMessage({
            id: `appgenPage.createMenu.pdfPrompt`,
            defaultMessage: `Create a PDF that …`,
            description: `Prefill prompt for creating a PDF from the Library`
          });
          break;
        case `image`:
          i = r.formatMessage({
            id: `appgenPage.createMenu.imagePrompt`,
            defaultMessage: `Create an image of …`,
            description: `Prefill prompt for creating an image from the Library`
          });
          break
      }
      break;
    case `create`:
      i = r.formatMessage({
        id: `appgenConversation.createPrompt`,
        defaultMessage: `Create a website that …`,
        description: `Prompt for starting a new site from the Sites page`
      });
      break;
    case `edit`:
      i = r.formatMessage({
        id: `appgenConversation.editPrompt`,
        defaultMessage: `{siteMention} make these changes…`,
        description: `Prompt for continuing work on an existing site from the Sites page`
      }, {
        siteMention: x({
          projectId: n.projectId,
          title: n.projectTitle
        })
      });
      break
  }
  let a;
  switch (n.type) {
    case `create`:
      a = W({
        defaultPrompt: i,
        pluginDisplayName: `Sites`,
        pluginId: I
      });
      break;
    case `edit`:
      a = `${i} `;
      break;
    case `create-asset`:
      a = i;
      break
  }
  t({
    activeProject: null,
    prefillPrompt: a,
    startInSidebar: !0
  }), n.type === `edit` && n.liveUrl != null && p.dispatchMessage(`open-in-browser`, {
    initiator: `sites_library`,
    openTarget: `in-app-browser`,
    source: `manual`,
    url: n.liveUrl
  })
}
var Xe = e((() => {
  o(), j(), P(), g(), c(), N(), ce()
}));
export {
  je as C, Oe as S, ye as T, Te as _, qe as a, we as b, Le as c, Ie as d, Me as f, Ee as g, De as h, ze as i, Re as l, Ae as m, Xe as n, Be as o, Pe as p, Ye as r, $ as s, Je as t, Fe as u, Ce as v, xe as w, ke as x, Se as y
};
//# sourceMappingURL=start-appgen-conversation-DsuZNIH_.js.map
