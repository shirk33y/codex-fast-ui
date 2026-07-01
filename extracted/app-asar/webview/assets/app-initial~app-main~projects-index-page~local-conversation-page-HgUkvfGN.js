import {
  n as e,
  s as t
} from "./rolldown-runtime-Czos8NxU.js";
import {
  $s as n,
  D as r,
  E as i,
  Fi as a,
  Go as o,
  Ko as s,
  O as c,
  Vo as l,
  _c as u,
  c as d,
  cc as f,
  gc as p,
  lc as m,
  on as h,
  qo as g,
  sn as _,
  tr as v,
  u as y
} from "./app-initial~app-main~remote-conversation-page~hotkey-window-thread-page~automations-page~th~bnlvjk3w-ClqKjb2h.js";
import {
  Am as b,
  Fr as x,
  Ir as S,
  jm as ee
} from "./app-initial~app-main~worktree-init-v2-page~remote-conversation-page~new-thread-panel-page~o~kg2pu5rs-N3llppXI.js";
import {
  Ba as te,
  Dm as C,
  Kf as w,
  Lr as T,
  Om as ne,
  Si as E,
  Va as D,
  Vr as O,
  _o as k,
  da as A,
  do as j,
  ea as re,
  fa as ie,
  fo as M,
  gp as N,
  hh as P,
  mh as F,
  mp as I,
  pa as L,
  qf as R,
  ta as z,
  ua as B,
  vo as ae,
  wi as oe
} from "./app-initial~app-main~worktree-init-v2-page~remote-conversation-page~new-thread-panel-page~o~ko8xg8gw-DEdbMp8p.js";
import {
  $p as se,
  Fc as ce,
  Fy as le,
  Ic as ue,
  Iv as de,
  Iy as fe,
  Mc as pe,
  Qp as me,
  Rv as he,
  Vy as V,
  gy as ge,
  hy as _e,
  im as ve,
  n as ye,
  rm as be,
  t as xe,
  zy as Se
} from "./app-initial~app-main~remote-conversation-page~new-thread-panel-page~projects-index-page~app~iy8s9c2d-BUvvfhQQ.js";
import {
  Xd as Ce,
  Zd as we
} from "./app-initial~app-main~onboarding-page-CgNc-Bk2.js";
var H, Te, Ee = e((() => {
    t(u()), H = m(), Te = e => (0, H.jsxs)(`svg`, {
      width: 20,
      height: 20,
      viewBox: `0 0 20 20`,
      fill: `none`,
      xmlns: `http://www.w3.org/2000/svg`,
      ...e,
      children: [(0, H.jsx)(`path`, {
        d: `M16.585 10C16.585 6.3632 13.6368 3.41504 10 3.41504C6.3632 3.41504 3.41504 6.3632 3.41504 10C3.41504 13.6368 6.3632 16.585 10 16.585C13.6368 16.585 16.585 13.6368 16.585 10ZM17.915 10C17.915 14.3713 14.3713 17.915 10 17.915C5.62867 17.915 2.08496 14.3713 2.08496 10C2.08496 5.62867 5.62867 2.08496 10 2.08496C14.3713 2.08496 17.915 5.62867 17.915 10Z`,
        fill: `currentColor`
      }), (0, H.jsx)(`path`, {
        d: `M9.81735 11.5962C9.3582 11.5962 9.08812 11.2829 9.08812 10.84V10.7643C9.08812 10.1269 9.41762 9.7056 10.055 9.33288C10.7519 8.91695 10.9625 8.64686 10.9625 8.1499C10.9625 7.62053 10.552 7.25321 9.9578 7.25321C9.42843 7.25321 9.07191 7.51249 8.89906 7.99325C8.76401 8.33896 8.52093 8.49021 8.19142 8.49021C7.76469 8.49021 7.5 8.22552 7.5 7.81499C7.5 7.58271 7.55402 7.37745 7.66205 7.17218C8.00776 6.45915 8.87205 6 10.0334 6C11.5675 6 12.5993 6.84267 12.5993 8.10128C12.5993 8.91695 12.2049 9.47333 11.4433 9.92167C10.7248 10.3376 10.5628 10.5699 10.4926 11.0236C10.4115 11.3856 10.2009 11.5962 9.81735 11.5962ZM9.82816 14C9.342 14 8.94767 13.6273 8.94767 13.1519C8.94767 12.6766 9.342 12.3038 9.82816 12.3038C10.3197 12.3038 10.714 12.6766 10.714 13.1519C10.714 13.6273 10.3197 14 9.82816 14Z`,
        fill: `currentColor`
      })]
    })
  })),
  De, Oe = e((() => {
    _e(), De = ge(`remote-host-globe-color-by-host-id`, void 0)
  }));

function ke(e, {
  forbiddenHueRanges: t = []
} = {}) {
  let n = [...new Set(e)].sort((e, t) => e.localeCompare(t)),
    r = {},
    i = Ae(t),
    a = i.reduce((e, t) => e + (t.end - t.start), 0);
  return a === 0 || n.forEach((e, t) => {
    r[e] = je((t + .5) * a / n.length, i)
  }), r
}

function Ae(e) {
  let t = e.flatMap(e => {
    let t = (e.start % 360 + 360) % 360,
      n = (e.end % 360 + 360) % 360;
    return t <= n ? [{
      start: t,
      end: n
    }] : [{
      start: t,
      end: 360
    }, {
      start: 0,
      end: n
    }]
  }).sort((e, t) => e.start - t.start);
  if (t.length === 0) return [{
    start: 0,
    end: 360
  }];
  let n = [];
  t.forEach(e => {
    let t = n[n.length - 1];
    if (!t || e.start > t.end) {
      n.push(e);
      return
    }
    t.end = Math.max(t.end, e.end)
  });
  let r = [],
    i = 0;
  return n.forEach(e => {
    e.start > i && r.push({
      start: i,
      end: e.start
    }), i = e.end
  }), i < 360 && r.push({
    start: i,
    end: 360
  }), r
}

function je(e, t) {
  let n = e;
  for (let e of t) {
    let t = e.end - e.start;
    if (n <= t) return e.start + n;
    n -= t
  }
  return t[t.length - 1]?.end ?? 0
}
var Me = e((() => {}));

function Ne({
  chroma: e,
  hue: t
}) {
  let n = t * Math.PI / 180,
    r = e * Math.cos(n),
    i = e * Math.sin(n),
    a = U + .3963377774 * r + .2158037573 * i,
    o = U - .1055613458 * r - .0638541728 * i,
    s = U - .0894841775 * r - 1.291485548 * i,
    c = a ** 3,
    l = o ** 3,
    u = s ** 3;
  return `#${[4.0767416621*c-3.3077115913*l+.2309699292*u,-1.2684380046*c+2.6097574011*l-.3413193965*u,-.0041960863*c-.7034186147*l+1.707614701*u].map(Ie).join(``)}`
}

function Pe({
  hostCount: e,
  hostIndex: t
}) {
  return e <= 1 ? (W + Le) / 2 : W + (Le - W) / (e - 1) * t
}

function Fe(e, t) {
  let n = ke(e, {
      forbiddenHueRanges: Re
    }),
    r = Object.keys(n).sort((e, t) => e.localeCompare(t));
  return Object.fromEntries(r.map((e, i) => [e, t?.[e] ?? Ne({
    chroma: Pe({
      hostCount: r.length,
      hostIndex: i
    }),
    hue: n[e]
  })]))
}

function Ie(e) {
  let t = e <= .0031308 ? e * 12.92 : 1.055 * e ** (1 / 2.4) - .055;
  return Math.round(Math.min(1, Math.max(0, t)) * 255).toString(16).padStart(2, `0`)
}
var U, W, Le, Re, ze = e((() => {
  Me(), U = .74, W = .09, Le = .18, Re = [{
    start: 330,
    end: 45
  }, {
    start: 95,
    end: 165
  }]
}));

function Be(e) {
  let t = (0, Ve.c)(11),
    {
      className: n,
      hostId: r,
      hostIdsForColorAssignment: i
    } = e,
    a = g(De),
    o;
  t[0] !== r || t[1] !== i ? (o = i.includes(r) ? i : [r, ...i], t[0] = r, t[1] = i, t[2] = o) : o = t[2];
  let s = o,
    c;
  t[3] !== a || t[4] !== s ? (c = Fe(s, a), t[3] = a, t[4] = s, t[5] = c) : c = t[5];
  let l = c[r],
    u;
  t[6] === l ? u = t[7] : (u = {
    color: l
  }, t[6] = l, t[7] = u);
  let d;
  return t[8] !== n || t[9] !== u ? (d = (0, He.jsx)(j, {
    className: n,
    style: u
  }), t[8] = n, t[9] = u, t[10] = d) : d = t[10], d
}
var Ve, He, Ue = e((() => {
    Ve = p(), l(), M(), Oe(), ze(), He = m()
  })),
  G, We, Ge = e((() => {
    t(u()), G = m(), We = e => (0, G.jsx)(`svg`, {
      fill: `none`,
      height: 16,
      viewBox: `0 0 17 16`,
      width: 17,
      xmlns: `http://www.w3.org/2000/svg`,
      ...e,
      children: (0, G.jsxs)(`g`, {
        fill: `currentColor`,
        children: [(0, G.jsx)(`path`, {
          d: `m10.9915 1.83569c1.3944.00017 2.5244 1.13097 2.5244 2.52539v3.47461c0 .28985-.2346.52523-.5244.52539-.29 0-.5254-.23544-.5254-.52539v-3.47461c0-.81452-.6601-1.47444-1.4746-1.47461h-5.97365c-.81462 0-1.47461.65999-1.47461 1.47461v.44727h.12402c.28995 0 .52539.23544.52539.52539-.00026.28973-.2356.52539-.52539.52539h-.12402v1.61524h.12402c.28987 0 .52526.23555.52539.52539 0 .28995-.23544.52539-.52539.52539h-.12402v1.61625h.12402c.28995 0 .52539.2354.52539.5253 0 .29-.23544.5254-.52539.5254h-.12402v.4522c0 .8146.65999 1.4756 1.47461 1.4756h2.98632c.28991 0 .52532.2345.52539.5244 0 .2899-.23544.5254-.52539.5254h-2.98632c-1.39452 0-2.5254-1.1309-2.5254-2.5254v-.4522h-.1582c-.28995 0-.52539-.2354-.52539-.5254 0-.2899.23544-.5253.52539-.5253h.1582v-1.61625h-.1582c-.28995 0-.52539-.23544-.52539-.52539.00013-.28984.23552-.52539.52539-.52539h.1582v-1.61524h-.1582c-.28979 0-.52513-.23566-.52539-.52539 0-.28995.23544-.52539.52539-.52539h.1582v-.44727c.00001-1.39451 1.13088-2.52539 2.5254-2.52539z`
        }), (0, G.jsx)(`path`, {
          d: `m8.66824 8.14136c.28968.00031.52441.23563.52441.52539s-.23473.52508-.52441.52539h-2.667c-.28995 0-.52539-.23544-.52539-.52539s.23544-.52539.52539-.52539z`
        }), (0, G.jsx)(`path`, {
          d: `m10.0012 5.47437c.2898.00013.5253.23563.5254.52539 0 .28986-.2355.52525-.5254.52539h-3.99996c-.28995 0-.52539-.23544-.52539-.52539.00014-.28984.23553-.52539.52539-.52539z`
        }), (0, G.jsx)(`path`, {
          d: `m13.1729 9.75391c1.5943.0808 2.8623 1.39929 2.8623 3.01369-.0004 1.6661-1.3515 3.0174-3.0176 3.0176-1.6661-.0002-3.0173-1.3515-3.0176-3.0176 0-1.6664 1.3513-3.0174 3.0176-3.0176zm-.7823 3.46489c.0312.512.1136.9666.2285 1.3105.0737.2203.1558.384.2373.4873l.0157.0176.1455.1455.1455-.1455.0156-.0176c.0812-.1028.1643-.2659.2383-.4873.115-.3441.1966-.7987.2275-1.3105l.0137-.212h-1.2812zm-1.6914.0283c.1427.6913.5864 1.2721 1.1875 1.5996l.4356.2373-.1494-.4727c-.1224-.389-.2045-.8776-.2334-1.415l-.0108-.1895h-1.2783zm3.3965-.0508c-.029.5377-.1118 1.0267-.2344 1.416l-.1494.4717.4356-.2363c.6017-.3274 1.0457-.9088 1.1884-1.6006l.0489-.2403h-1.2784zm-2.209-2.5108c-.6112.3329-1.058.9282-1.1933 1.6338l-.0459.2383h1.2812l.0098-.1904c.0276-.5497.1097-1.0493.2344-1.4453l.1494-.4737zm.9746-.1738-.0009.002-.004.0039c-.0815.1032-.1636.267-.2373.4873-.1171.3505-.2007.816-.2304 1.3408l-.0127.2119h1.2832l-.0127-.2109c-.0294-.5248-.1123-.991-.2295-1.3418-.0555-.1659-.1166-.2989-.1777-.3985l-.0606-.0888-.0039-.0039-.001-.002-.1562-.1943zm1 .4102c.1248.3962.2078.8957.2354 1.4453l.0097.1904h1.2803l-.0459-.2383c-.1353-.7059-.5818-1.301-1.1933-1.6338l-.4356-.2363z`
        })]
      })
    })
  })),
  Ke, qe, Je = e((() => {
    t(u()), Ke = m(), qe = e => (0, Ke.jsx)(`svg`, {
      fill: `none`,
      height: 16,
      viewBox: `0 0 16 16`,
      width: 16,
      xmlns: `http://www.w3.org/2000/svg`,
      ...e,
      children: (0, Ke.jsx)(`path`, {
        clipRule: `evenodd`,
        d: `m8.69891 2.27345c.61298-.91267 1.85279-1.0459 2.67379-.40625l.1582.13867.003.00196 2.4433 2.41504.002.00195c.4266.42674.5579.99703.499 1.50586-.0582.50163-.3073 1.00104-.7187 1.31836l-.0069.00586-.0078.00586-2.415 1.7246c-.1659.11864-.2814.29628-.3223.4961l-.5293 2.59084-.0029.0166-.0039.0156c-.1932.7147-.70508 1.2981-1.36526 1.5254-.68313.2349-1.44732.0609-2.04883-.585l-1.69336-1.6679-2.99316 2.9941c-.20505.2047-.53727.2049-.74219 0-.2047-.2049-.20464-.5372 0-.7422l2.98731-2.9883-1.59571-1.57125c-.58829-.57126-.78753-1.34848-.59179-2.04199.19649-.69522.77365-1.25029 1.60644-1.41309l2.48047-.57226c.19499-.04518.367-.16098.48145-.3252zm2.02639.4209c-.371-.28905-.90826-.20853-1.15822.16894l-.00684.01075-1.70215 2.44238c-.26325.37786-.65778.64527-1.10644.74902l-2.48047.57227-.01074.00195-.01074.00293c-.46996.08744-.72571.36997-.81055.66992-.07571.26809-.02825.59512.20312.88379l.11133.1211.00293.0039 4.03809 3.9756.00976.0098.00977.0107c.34353.3766.68604.4105.95117.3193.29254-.101.57406-.3851.68848-.7959l.52539-2.57028c.09401-.45959.35861-.86689.74021-1.13965l2.4024-1.71679c.1553-.12183.2834-.34601.3134-.6045.0292-.25251-.0393-.48226-.1962-.64062l-2.4415-2.41211z`,
        fill: `currentColor`,
        fillRule: `evenodd`
      })
    })
  })),
  Ye, Xe, Ze = e((() => {
    t(u()), Ye = m(), Xe = e => (0, Ye.jsx)(`svg`, {
      fill: `none`,
      height: 16,
      viewBox: `0 0 16 16`,
      width: 16,
      xmlns: `http://www.w3.org/2000/svg`,
      ...e,
      children: (0, Ye.jsx)(`path`, {
        d: `m8.69891 2.27336c.61298-.91267 1.85279-1.04591 2.67379-.40625l.1582.13867.003.00195 2.4433 2.41504.002.00195c.4266.42675.5579.99704.499 1.50586-.0582.50163-.3073 1.00104-.7187 1.31836l-.0069.00586-.0078.00586-2.415 1.72461c-.1659.11864-.2814.29628-.3223.49609l-.5293 2.59084-.0029.0166-.0039.0156c-.1932.7147-.70508 1.2981-1.36526 1.5254-.68313.2349-1.44732.0609-2.04883-.585l-1.69336-1.6679-2.99316 2.9941c-.20505.2047-.53727.2049-.74219 0-.2047-.2049-.20464-.5372 0-.7422l2.98731-2.9883-1.59571-1.57125c-.58829-.57126-.78754-1.34847-.59179-2.04199.19649-.69522.77364-1.25029 1.60644-1.41308l2.48047-.57227c.19499-.04517.367-.16097.48145-.3252z`,
        fill: `currentColor`
      })
    })
  }));

function Qe(e) {
  let t = (0, $e.c)(10),
    {
      isPinned: n,
      ariaLabel: r,
      onPin: i,
      onUnpin: a
    } = e,
    o = n ? Xe : qe,
    s;
  t[0] !== n || t[1] !== i || t[2] !== a ? (s = e => {
    e.stopPropagation(), n ? a() : i()
  }, t[0] = n, t[1] = i, t[2] = a, t[3] = s) : s = t[3];
  let c;
  t[4] === o ? c = t[5] : (c = (0, et.jsx)(o, {
    className: `icon-2xs block shrink-0`
  }), t[4] = o, t[5] = c);
  let l;
  return t[6] !== r || t[7] !== s || t[8] !== c ? (l = (0, et.jsx)(`button`, {
    type: `button`,
    "aria-label": r,
    className: `flex h-5 w-5 items-center justify-center leading-none text-token-foreground/50 hover:text-token-foreground`,
    onClick: s,
    children: c
  }), t[6] = r, t[7] = s, t[8] = c, t[9] = l) : l = t[9], l
}
var $e, et, tt = e((() => {
  $e = p(), Je(), Ze(), et = m()
}));

function nt(e, t) {
  switch (t.code) {
    case `remote-codex-not-found`:
      return e.formatMessage({
        id: `appServer.error.remoteCodexNotFound`,
        defaultMessage: `Codex is not installed on this remote machine`,
        description: `Error shown when an SSH remote connection is reachable but the Codex CLI is missing`
      });
    case `login-required`:
      return e.formatMessage({
        id: `appServer.error.loginRequired`,
        defaultMessage: `You are currently logged out.`,
        description: `Error shown when a remote app-server connection requires the user to authenticate`
      });
    case `restart-required`:
      return t.currentVersion == null || t.installedVersion == null ? e.formatMessage({
        id: `appServer.error.genericRestartRequired`,
        defaultMessage: `Something went wrong connecting to Codex. Try restarting`,
        description: `Generic error shown when an app-server connection requires restarting but exact version details are unavailable`
      }) : e.formatMessage({
        id: `appServer.error.restartAvailable`,
        defaultMessage: `Restart now to update to {installedVersion}. Currently running {currentVersion}`,
        description: `Error shown when a remote Codex update has been installed and the remote app-server needs a restart`
      }, {
        currentVersion: t.currentVersion,
        installedVersion: t.installedVersion
      });
    case `update-required`:
      return e.formatMessage({
        id: `appServer.error.unsupportedVersion`,
        defaultMessage: `Codex on this environment is out of date. Update to {minVersion} or newer. Current version: {currentVersion}`,
        description: `Error shown when an app-server connection is rejected because the remote Codex version is too old`
      }, {
        minVersion: t.minRequiredVersion,
        currentVersion: t.currentVersion
      });
    case `connection-failed`:
      return t.message
  }
}
var rt = e((() => {}));

function it(e, {
  canLogin: t,
  error: n,
  hostKind: r,
  state: i,
  surface: a
}) {
  let o = e.formatMessage(at(i, n));
  if (i === `error` && n != null) {
    let i = nt(e, n);
    switch (n.code) {
      case `login-required`:
        if (t) return {
          action: {
            kind: `login`,
            label: e.formatMessage(K.login)
          },
          label: o,
          message: i
        };
        if (a === `connection-status-badge`) {
          let t = e.formatMessage(K.goToSettings);
          return {
            action: {
              kind: `settings`,
              label: t
            },
            label: o,
            message: `${i} ${t}`
          }
        }
        return {
          action: null, label: o, message: i
        };
      case `remote-codex-not-found`:
        return {
          action: {
            kind: `install-codex`,
            label: e.formatMessage(K.installCodex),
            loadingLabel: e.formatMessage(K.installingCodex)
          }, label: o, message: i
        };
      case `restart-required`:
        return {
          action: {
            kind: `restart`,
            label: e.formatMessage(K.restartNow),
            tooltipText: e.formatMessage(K.restartNowTooltip)
          }, label: o, message: i
        };
      case `update-required`:
        return r === `wsl` ? {
          action: null,
          label: o,
          message: e.formatMessage(K.updateWslCodexMessage, {
            currentVersion: n.currentVersion,
            minRequiredVersion: n.minRequiredVersion
          })
        } : a === `connections-row` ? {
          action: {
            kind: `install-codex`,
            label: e.formatMessage(K.updateCodex),
            loadingLabel: e.formatMessage(K.updatingCodex),
            tooltipText: e.formatMessage(K.restartNowTooltip)
          },
          label: o,
          message: i
        } : {
          action: {
            kind: `settings`,
            label: e.formatMessage(K.goToSettings)
          },
          label: o,
          message: i
        };
      case `connection-failed`:
        return {
          action: null, label: o, message: i
        }
    }
  }
  return {
    action: null,
    label: o,
    message: o
  }
}

function at(e, t) {
  if (e === `error` && t != null) switch (t.code) {
    case `login-required`:
      return K[`login-required`];
    case `remote-codex-not-found`:
      return K[`remote-codex-not-found`];
    case `update-required`:
      return K[`update-required`];
    case `restart-required`:
      return K[`restart-required`];
    case `connection-failed`:
      return K.error
  }
  return ot[e]
}
var K, ot, st = e((() => {
    c(), fe(), rt(), K = le({
      connecting: {
        id: `threadPage.remoteConnectionStatusBadge.connecting`,
        defaultMessage: `Connecting`,
        description: `Label shown when remote connection is in progress`
      },
      restarting: {
        id: `threadPage.remoteConnectionStatusBadge.restarting`,
        defaultMessage: `Restarting`,
        description: `Label shown when a remote connection is restarting after a user action`
      },
      "login-required": {
        id: `threadPage.remoteConnectionStatusBadge.unauthed`,
        defaultMessage: `Login required`,
        description: `Label shown when remote connection needs authentication`
      },
      "remote-codex-not-found": {
        id: `threadPage.remoteConnectionStatusBadge.remoteCodexNotFound`,
        defaultMessage: `Codex not installed`,
        description: `Label shown when the Codex CLI is missing from an SSH remote connection`
      },
      "update-required": {
        id: `threadPage.remoteConnectionStatusBadge.updateRequired`,
        defaultMessage: `Update required`,
        description: `Label shown when remote connection needs a newer Codex version`
      },
      "restart-required": {
        id: `threadPage.remoteConnectionStatusBadge.restartRequired`,
        defaultMessage: `Restart required`,
        description: `Label shown when remote connection needs a restart to use a newer Codex version`
      },
      restartNow: {
        id: `threadPage.remoteConnectionStatusBadge.restartNow`,
        defaultMessage: `Restart now`,
        description: `Action label shown when remote Codex has a newer installed version and can be restarted`
      },
      restartNowTooltip: {
        id: `threadPage.remoteConnectionStatusBadge.restartNowTooltip`,
        defaultMessage: `Restarting will kill the currently running Codex process and stop any ongoing chats on this remote host`,
        description: `Tooltip warning for a remote Codex restart action`
      },
      login: {
        id: `threadPage.remoteConnectionStatusBadge.login`,
        defaultMessage: `Log in to Codex`,
        description: `Action label shown when a remote connection needs login`
      },
      installCodex: {
        id: `threadPage.remoteConnectionStatusBadge.installCodex`,
        defaultMessage: `Install Codex`,
        description: `Action label shown when the Codex CLI is missing from an SSH remote connection`
      },
      installingCodex: {
        id: `threadPage.remoteConnectionStatusBadge.installingCodex`,
        defaultMessage: `Installing…`,
        description: `Action label shown while Codex is being installed on an SSH remote connection`
      },
      updateCodex: {
        id: `threadPage.remoteConnectionStatusBadge.updateCodex`,
        defaultMessage: `Update Codex`,
        description: `Action label shown when an SSH remote connection needs a newer Codex version`
      },
      updateWslCodexMessage: {
        id: `threadPage.remoteConnectionStatusBadge.updateWslCodexMessage`,
        defaultMessage: `Codex in WSL is out of date. Open your WSL distro and update Codex to {minRequiredVersion} or newer. Current version: {currentVersion}`,
        description: `Tooltip message shown when a WSL connection needs a newer Codex version`
      },
      updatingCodex: {
        id: `threadPage.remoteConnectionStatusBadge.updatingCodex`,
        defaultMessage: `Updating…`,
        description: `Action label shown while Codex is being updated on an SSH remote connection`
      },
      goToSettings: {
        id: `threadPage.remoteConnectionStatusBadge.goToSettings`,
        defaultMessage: `See Settings to connect`,
        description: `Label shown for a remote connection settings action`
      },
      connected: {
        id: `threadPage.remoteConnectionStatusBadge.connected`,
        defaultMessage: `Connected`,
        description: `Label shown when remote connection is established`
      },
      disconnected: {
        id: `threadPage.remoteConnectionStatusBadge.disconnected`,
        defaultMessage: `Disconnected`,
        description: `Label shown when remote connection is unavailable`
      },
      error: {
        id: `threadPage.remoteConnectionStatusBadge.error`,
        defaultMessage: `Error`,
        description: `Label shown when remote connection is in error`
      }
    }), ot = {
      connecting: K.connecting,
      restarting: K.restarting,
      connected: K.connected,
      disconnected: K.disconnected,
      error: K.error
    }
  })),
  q, ct, lt = e((() => {
    t(u()), q = m(), ct = e => (0, q.jsxs)(`svg`, {
      width: 16,
      height: 16,
      viewBox: `0 0 16 16`,
      fill: `none`,
      xmlns: `http://www.w3.org/2000/svg`,
      ...e,
      children: [(0, q.jsx)(`path`, {
        d: `M13.7334 8.52213C14.3227 8.52239 14.8008 9.00017 14.8008 9.58951C14.8006 9.97146 14.5986 10.3053 14.2969 10.4938V11.0036C14.2967 12.0295 13.4653 12.8616 12.4395 12.862H10.0625V13.4821C10.3859 13.6654 10.6044 14.0126 10.6045 14.4108C10.6045 15.0002 10.1265 15.478 9.53711 15.4782C8.94761 15.4782 8.46973 15.0003 8.46973 14.4108C8.46983 14.0124 8.68816 13.6654 9.01172 13.4821V10.5172C8.6884 10.3339 8.46989 9.9877 8.46973 9.58951C8.46973 9.00001 8.94761 8.52213 9.53711 8.52213C10.1265 8.52226 10.6045 9.00009 10.6045 9.58951C10.6043 9.98754 10.3856 10.3339 10.0625 10.5172V11.8112H12.4395C12.8854 11.8108 13.2469 11.4496 13.2471 11.0036V10.5387C12.9022 10.3619 12.6662 10.0037 12.666 9.58951C12.666 9.00001 13.1439 8.52213 13.7334 8.52213Z`,
        fill: `currentColor`
      }), (0, q.jsx)(`path`, {
        fillRule: `evenodd`,
        clipRule: `evenodd`,
        d: `M5.33301 2.14127C5.89499 2.14127 6.33856 2.23567 6.71387 2.38834C7.08397 2.53892 7.3668 2.73882 7.60059 2.90884C8.05797 3.24149 8.35199 3.47525 9 3.47525H12C13.3944 3.47525 14.5252 4.6053 14.5254 5.99966V6.41666C14.5254 6.67074 14.4028 6.88106 14.2666 7.01724C14.1305 7.15323 13.9207 7.27495 13.667 7.27505H2.52539V11.3336C2.52557 12.1481 3.18549 12.8083 4 12.8083H6.44043C6.73024 12.8084 6.96484 13.0438 6.96484 13.3336C6.96467 13.6234 6.73014 13.8579 6.44043 13.8581H4C2.60559 13.8581 1.47478 12.728 1.47461 11.3336V4.66666C1.47461 3.27214 2.60548 2.14127 4 2.14127H5.33301ZM4 3.19205C3.18538 3.19205 2.52539 3.85204 2.52539 4.66666V6.22525H13.4746V5.99966C13.4744 5.18519 12.8145 4.52506 12 4.52505H9C7.9814 4.52505 7.44162 4.09144 6.98242 3.75748C6.75814 3.59437 6.56156 3.46032 6.31738 3.36099C6.07817 3.26376 5.77074 3.19205 5.33301 3.19205H4Z`,
        fill: `currentColor`
      })]
    })
  })),
  ut, dt, ft = e((() => {
    t(u()), ut = m(), dt = e => (0, ut.jsx)(`svg`, {
      width: 16,
      height: 16,
      viewBox: `0 0 16 16`,
      fill: `none`,
      xmlns: `http://www.w3.org/2000/svg`,
      ...e,
      children: (0, ut.jsx)(`path`, {
        d: `M5.36914 2.1416C5.92368 2.14164 6.3602 2.23705 6.73242 2.38965C7.09745 2.53934 7.38155 2.73818 7.61816 2.9043C8.07599 3.22573 8.42077 3.47464 9.16602 3.47461H11.9473C13.3336 3.47484 14.4453 4.61217 14.4453 6V7.06543C14.4453 7.07196 14.4435 7.07845 14.4434 7.08496V11.3311C14.4432 12.7187 13.3316 13.8562 11.9453 13.8564H4.05371C2.66747 13.8562 1.55583 12.7187 1.55566 11.3311V7.35059C1.55545 7.34451 1.55377 7.33815 1.55371 7.33203C1.55371 7.32563 1.55539 7.31884 1.55566 7.3125V4.66699C1.55566 3.27918 2.66737 2.14185 4.05371 2.1416H5.36914ZM2.60547 7.85645V11.3311C2.60563 12.1519 3.26037 12.8054 4.05371 12.8057H11.9453C12.7387 12.8054 13.3934 12.1519 13.3936 11.3311V7.85645H2.60547ZM4.05371 3.19238C3.26027 3.19264 2.60547 3.84598 2.60547 4.66699V6.80664H13.3955V6C13.3955 5.17898 12.7407 4.52562 11.9473 4.52539H9.16699C8.07975 4.52558 7.50694 4.10863 7.01562 3.76367C6.77766 3.5966 6.57849 3.46159 6.33398 3.36133C6.09656 3.264 5.79646 3.19242 5.36914 3.19238H4.05371Z`,
        fill: `currentColor`
      })
    })
  }));

function pt(e, t = []) {
  let n = [],
    r = new Set,
    i = t => {
      let i = gt(t);
      i === `` || i === ht(e.label) || r.has(i) || (r.add(i), n.push(t))
    };
  if (e.projectKind === `remote` && i({
      hostId: e.hostId ?? null,
      kind: `host`,
      value: e.hostDisplayName ?? e.hostId ?? ``
    }), e.repositoryData != null) {
    let t = e.repositoryData.ownerRepo;
    i({
      kind: `repository`,
      value: t == null ? e.repositoryData.rootFolder : `${t.owner}/${t.repoName}`
    })
  }
  let a = t;
  a.length === 0 && e.path != null && (a = [e.path]);
  for (let e of a) i({
    allowBreak: !0,
    kind: `path`,
    value: e
  });
  return n
}

function mt(e) {
  return e.replace(/^\/Users\/[^/]+(?=\/|$)/u, `~`)
}

function ht(e) {
  return de(e).trim().toLocaleLowerCase()
}

function gt(e) {
  return e.kind === `path` ? e.value.trim().toLocaleLowerCase() : ht(e.value)
}
var _t = e((() => {
  he()
}));

function vt(e, t) {
  return e?.includes(t) === !0 ? e : [...e ?? [], t]
}

function yt(e, t, n) {
  if (e == null || !xt(t, n)) return e;
  let r = new Set(t),
    i = 0;
  return e.map(e => {
    if (!r.has(e)) return e;
    let t = n[i];
    return i += 1, t ?? e
  })
}
async function bt(e, t, n) {
  let r = pe(e.get, a.PINNED_PROJECT_IDS);
  await ue(e, a.PINNED_PROJECT_IDS, n ? vt(r, t) : r?.filter(e => e !== t))
}

function xt(e, t) {
  if (e.length !== t.length) return !1;
  let n = new Set(e);
  return t.every(e => n.has(e))
}
var St = e((() => {
  c(), ce()
}));

function Ct(e) {
  let t = (0, X.c)(44),
    {
      group: n,
      separateStatusRows: r
    } = e,
    c = r === void 0 ? !1 : r,
    l = s(i),
    u = V(),
    d = y(`open-file`),
    f = ve(),
    {
      data: p,
      isFetched: m,
      isLoadingError: g
    } = R(a.PROJECT_WRITABLE_ROOTS),
    {
      data: b
    } = R(a.PINNED_PROJECT_IDS),
    x;
  t[0] !== n.projectId || t[1] !== b ? (x = b?.includes(n.projectId), t[0] = n.projectId, t[1] = b, t[2] = x) : x = t[2];
  let S = !!x,
    te = f.map(Tt),
    C = o(oe, n.threadKeys),
    w = h({
      projectId: n.projectId,
      projectWritableRoots: _(p),
      legacyRoot: n.path ?? null
    }),
    T = m && !g && n.projectKind === `local` && (n.isLocalProject === !0 || n.path != null),
    ne = pt(n, w).map(e => {
      let t = e.kind === `path` && n.projectKind === `local`,
        r = e.kind === `path` ? mt(e.value) : e.value;
      return {
        actionLabel: t ? u.formatMessage({
          id: `sidebarElectron.projectHoverCard.openSource`,
          defaultMessage: `Open {source}`,
          description: `Accessible label for opening a project source from the project hover card`
        }, {
          source: r
        }) : void 0,
        allowBreak: e.allowBreak,
        hostId: e.kind === `host` ? e.hostId : null,
        icon: Nt(e, te),
        id: `${e.kind}:${e.value}`,
        kind: e.kind,
        onClick: t ? () => {
          ee({
            path: e.value,
            cwd: v(e.value),
            target: `fileManager`,
            openFile: d.mutate
          })
        } : void 0,
        value: r
      }
    }),
    E;
  t[3] === n.projectKind ? E = t[4] : (E = n.projectKind === `remote` ? (0, Q.jsx)(We, {
    className: `icon-xs shrink-0`
  }) : (0, Q.jsx)(ie, {
    className: `icon-xs shrink-0`
  }), t[3] = n.projectKind, t[4] = E);
  let D;
  t[5] !== n.label || t[6] !== n.projectId || t[7] !== E ? (D = (0, Q.jsx)(re, {
    projectId: n.projectId,
    projectName: n.label,
    buttonClassName: `!h-5 !w-4 !p-0 text-token-description-foreground`,
    disablePopoverPortal: !0,
    fallbackIcon: E,
    markerClassName: `h-4 w-4`
  }), t[5] = n.label, t[6] = n.projectId, t[7] = E, t[8] = D) : D = t[8];
  let O;
  t[9] === n ? O = t[10] : (O = (0, Q.jsx)(`span`, {
    className: `min-w-0 flex-1`,
    children: (0, Q.jsx)(kt, {
      group: n
    })
  }), t[9] = n, t[10] = O);
  let k;
  t[11] !== u || t[12] !== S ? (k = u.formatMessage(S ? $.unpinProject : $.pinProject), t[11] = u, t[12] = S, t[13] = k) : k = t[13];
  let A, j;
  t[14] !== n.projectId || t[15] !== l ? (A = () => {
    bt(l, n.projectId, !0)
  }, j = () => {
    bt(l, n.projectId, !1)
  }, t[14] = n.projectId, t[15] = l, t[16] = A, t[17] = j) : (A = t[16], j = t[17]);
  let M;
  t[18] !== S || t[19] !== k || t[20] !== A || t[21] !== j ? (M = (0, Q.jsx)(Qe, {
    ariaLabel: k,
    isPinned: S,
    onPin: A,
    onUnpin: j
  }), t[18] = S, t[19] = k, t[20] = A, t[21] = j, t[22] = M) : M = t[22];
  let N;
  t[23] !== M || t[24] !== O ? (N = (0, Q.jsxs)(`div`, {
    className: `flex min-w-0 items-center gap-2`,
    children: [O, M]
  }), t[23] = M, t[24] = O, t[25] = N) : N = t[25];
  let P;
  t[26] !== N || t[27] !== D ? (P = (0, Q.jsx)(Y, {
    align: `center`,
    icon: D,
    children: N
  }), t[26] = N, t[27] = D, t[28] = P) : P = t[28];
  let F;
  t[29] !== C || t[30] !== n.threadKeys.length || t[31] !== c ? (F = (0, Q.jsx)(Dt, {
    chatCount: n.threadKeys.length,
    separateStatusRows: c,
    attentionCounts: C
  }), t[29] = C, t[30] = n.threadKeys.length, t[31] = c, t[32] = F) : F = t[32];
  let I;
  t[33] !== P || t[34] !== F ? (I = (0, Q.jsxs)(`div`, {
    className: `flex min-w-0 flex-col gap-1`,
    children: [P, F]
  }), t[33] = P, t[34] = F, t[35] = I) : I = t[35];
  let L = ne.length > 0 ? (0, Q.jsx)(`div`, {
      className: `flex min-w-0 flex-col gap-1 border-t border-token-border pt-1.5`,
      children: ne.map(wt)
    }) : null,
    z;
  t[36] !== T || t[37] !== n || t[38] !== w ? (z = T ? (0, Q.jsx)(`div`, {
    className: `flex min-w-0 flex-col gap-1 border-t border-token-border pt-1.5`,
    children: (0, Q.jsx)(jt, {
      group: n,
      initialSources: w
    })
  }) : null, t[36] = T, t[37] = n, t[38] = w, t[39] = z) : z = t[39];
  let B;
  return t[40] !== I || t[41] !== L || t[42] !== z ? (B = (0, Q.jsxs)(`div`, {
    className: `flex w-[min(21rem,calc(100vw-16px))] min-w-72 flex-col gap-1.5 px-row-x py-2 text-token-foreground`,
    children: [I, L, z]
  }), t[40] = I, t[41] = L, t[42] = z, t[43] = B) : B = t[43], B
}

function wt(e) {
  return (0, Q.jsxs)(Z.Fragment, {
    children: [(0, Q.jsx)(Mt, {
      row: e
    }), e.kind === `host` && e.hostId != null ? (0, Q.jsx)(Et, {
      hostId: e.hostId
    }) : null]
  }, e.id)
}

function Tt(e) {
  return e.hostId
}

function Et(e) {
  let t = (0, X.c)(13),
    {
      hostId: n
    } = e,
    r = V(),
    {
      error: i,
      state: a
    } = ye(n),
    o = se(n),
    s = a ?? `disconnected`,
    c;
  t[0] !== s || t[1] !== i || t[2] !== o.kind || t[3] !== r ? (c = it(r, {
    canLogin: !1,
    error: i,
    hostKind: o.kind,
    state: s,
    surface: `connection-status-badge`
  }), t[0] = s, t[1] = i, t[2] = o.kind, t[3] = r, t[4] = c) : c = t[4];
  let {
    label: l,
    message: u
  } = c, d = s === `error` && (i?.code === `login-required` || i?.code === `remote-codex-not-found` || i?.code === `restart-required` || i?.code === `update-required`), f = s === `connected` ? `bg-green-500` : `bg-gray-400`, p;
  t[5] === f ? p = t[6] : (p = F(`block size-2 rounded-full`, f), t[5] = f, t[6] = p);
  let m;
  t[7] === p ? m = t[8] : (m = (0, Q.jsx)(`span`, {
    className: p
  }), t[7] = p, t[8] = m);
  let h = d ? u : l,
    g;
  return t[9] !== d || t[10] !== m || t[11] !== h ? (g = (0, Q.jsx)(J, {
    icon: m,
    allowWrap: d,
    label: h
  }), t[9] = d, t[10] = m, t[11] = h, t[12] = g) : g = t[12], g
}

function Dt(e) {
  let t = (0, X.c)(28),
    {
      attentionCounts: n,
      chatCount: r,
      separateStatusRows: i
    } = e,
    a = V(),
    o;
  if (t[0] !== n || t[1] !== r || t[2] !== a || t[3] !== i) {
    o = Symbol.for(`react.early_return_sentinel`);
    bb0: {
      let e = Pt({
        attentionCounts: n,
        chatCount: r,
        intl: a
      });
      if (!i) {
        let n;
        t[5] === Symbol.for(`react.memo_cache_sentinel`) ? (n = (0, Q.jsx)(x, {
          className: `icon-xs`
        }), t[5] = n) : n = t[5];
        let r = (0, Q.jsx)(`span`, {
            className: `flex min-w-0 flex-1 flex-wrap text-sm leading-5 text-token-foreground`,
            children: e.map(Ot)
          }),
          i;
        t[6] === r ? i = t[7] : (i = (0, Q.jsx)(Y, {
          icon: n,
          children: r
        }), t[6] = r, t[7] = i), o = i;
        break bb0
      }
    }
    t[0] = n, t[1] = r, t[2] = a, t[3] = i, t[4] = o
  } else o = t[4];
  if (o !== Symbol.for(`react.early_return_sentinel`)) return o;
  let s;
  t[8] === Symbol.for(`react.memo_cache_sentinel`) ? (s = (0, Q.jsx)(x, {
    className: `icon-xs`
  }), t[8] = s) : s = t[8];
  let c;
  t[9] !== r || t[10] !== a ? (c = a.formatMessage($.chatCount, {
    count: r
  }), t[9] = r, t[10] = a, t[11] = c) : c = t[11];
  let l;
  t[12] === c ? l = t[13] : (l = (0, Q.jsx)(J, {
    icon: s,
    label: c
  }), t[12] = c, t[13] = l);
  let u;
  t[14] !== n.waiting || t[15] !== a ? (u = n.waiting > 0 ? (0, Q.jsx)(J, {
    icon: (0, Q.jsx)(Te, {
      className: `icon-xs`
    }),
    label: a.formatMessage($.waitingCount, {
      count: n.waiting
    })
  }) : null, t[14] = n.waiting, t[15] = a, t[16] = u) : u = t[16];
  let d;
  t[17] !== n.unread || t[18] !== a ? (d = n.unread > 0 ? (0, Q.jsx)(J, {
    icon: (0, Q.jsx)(`span`, {
      className: `h-3 w-3 rounded-full bg-token-charts-blue`
    }),
    label: a.formatMessage($.unreadCount, {
      count: n.unread
    })
  }) : null, t[17] = n.unread, t[18] = a, t[19] = d) : d = t[19];
  let f;
  t[20] !== n.active || t[21] !== a ? (f = n.active > 0 ? (0, Q.jsx)(J, {
    icon: (0, Q.jsx)(C, {
      className: `icon-xs`
    }),
    label: a.formatMessage($.activeCount, {
      count: n.active
    })
  }) : null, t[20] = n.active, t[21] = a, t[22] = f) : f = t[22];
  let p;
  return t[23] !== l || t[24] !== u || t[25] !== d || t[26] !== f ? (p = (0, Q.jsxs)(`div`, {
    className: `flex min-w-0 flex-col gap-0.5`,
    children: [l, u, d, f]
  }), t[23] = l, t[24] = u, t[25] = d, t[26] = f, t[27] = p) : p = t[27], p
}

function Ot(e, t) {
  return (0, Q.jsxs)(`span`, {
    className: `whitespace-nowrap`,
    children: [t === 0 ? null : (0, Q.jsx)(`span`, {
      "aria-hidden": !0,
      className: `mx-1 text-token-description-foreground`,
      children: (0, Q.jsx)(Se, {
        ...$.statusSeparator
      })
    }), e]
  }, e)
}

function J(e) {
  let t = (0, X.c)(8),
    {
      allowWrap: n,
      icon: r,
      label: i
    } = e,
    a = n !== void 0 && n ? `break-words` : `truncate`,
    o;
  t[0] === a ? o = t[1] : (o = F(`min-w-0 text-sm leading-5 text-token-foreground`, a), t[0] = a, t[1] = o);
  let s;
  t[2] !== i || t[3] !== o ? (s = (0, Q.jsx)(`span`, {
    className: o,
    children: i
  }), t[2] = i, t[3] = o, t[4] = s) : s = t[4];
  let c;
  return t[5] !== r || t[6] !== s ? (c = (0, Q.jsx)(Y, {
    icon: r,
    children: s
  }), t[5] = r, t[6] = s, t[7] = c) : c = t[7], c
}

function kt(e) {
  let t = (0, X.c)(22),
    {
      group: n
    } = e,
    r = s(i),
    o = V(),
    c = f(),
    {
      data: l
    } = R(a.LOCAL_PROJECTS),
    {
      data: u
    } = R(a.REMOTE_PROJECTS),
    [d, p] = (0, Z.useState)(!1),
    [m, h] = (0, Z.useState)(n.label),
    g = n.projectKind === `remote` || n.isLocalProject === !0 || n.path != null,
    _;
  t[0] !== n || t[1] !== o || t[2] !== l || t[3] !== c || t[4] !== u || t[5] !== r ? (_ = e => {
    let t = e.trim();
    if (p(!1), t.length === 0 || t === n.label) {
      h(n.label);
      return
    }(async () => {
      try {
        if (n.projectKind === `remote`) {
          await ue(r, a.REMOTE_PROJECTS, (u ?? []).map(e => e.id === n.projectId ? {
            ...e,
            label: t
          } : e));
          return
        }
        await ae.rename({
          existingLocalProjects: l,
          name: t,
          now: Date.now(),
          project: n,
          setGlobalSetting: (e, t) => ue(r, e, t),
          updateWorkspaceRootLabel: (e, t) => {
            A({
              label: t,
              path: e,
              queryClient: c
            })
          }
        })
      } catch {
        r.get(N).danger(o.formatMessage($.renameError))
      }
    })()
  }, t[0] = n, t[1] = o, t[2] = l, t[3] = c, t[4] = u, t[5] = r, t[6] = _) : _ = t[6];
  let v = _;
  if (d) {
    let e;
    t[7] === v ? e = t[8] : (e = e => {
      e.currentTarget.dataset.cancelRename !== `true` && v(e.currentTarget.value)
    }, t[7] = v, t[8] = e);
    let r;
    t[9] === Symbol.for(`react.memo_cache_sentinel`) ? (r = e => {
      h(e.target.value)
    }, t[9] = r) : r = t[9];
    let i;
    t[10] === n.label ? i = t[11] : (i = e => {
      if (e.key === `Enter`) {
        e.preventDefault(), e.currentTarget.blur();
        return
      }
      e.key === `Escape` && (e.preventDefault(), e.currentTarget.dataset.cancelRename = `true`, h(n.label), p(!1))
    }, t[10] = n.label, t[11] = i);
    let a;
    t[12] === o ? a = t[13] : (a = o.formatMessage({
      id: `sidebarElectron.projectHoverCard.projectNameAriaLabel`,
      defaultMessage: `Project name`,
      description: `Accessible label for the inline project name editor in the project hover card`
    }), t[12] = o, t[13] = a);
    let s;
    return t[14] !== m || t[15] !== e || t[16] !== i || t[17] !== a ? (s = (0, Q.jsx)(`input`, {
      autoFocus: !0,
      className: `h-6 w-full min-w-0 rounded-md border border-token-focus-border bg-token-input-background px-1.5 text-base leading-6 font-medium text-token-input-foreground outline-none`,
      value: m,
      onBlur: e,
      onChange: r,
      onFocus: At,
      onKeyDown: i,
      "aria-label": a
    }), t[14] = m, t[15] = e, t[16] = i, t[17] = a, t[18] = s) : s = t[18], s
  }
  let y;
  return t[19] !== g || t[20] !== n.label ? (y = g ? (0, Q.jsx)(`button`, {
    type: `button`,
    className: `max-w-full min-w-0 cursor-interaction truncate rounded-md text-left text-base leading-6 font-medium text-token-foreground hover:bg-token-list-hover-background focus-visible:bg-token-list-hover-background focus-visible:outline-none`,
    onClick: () => {
      h(n.label), p(!0)
    },
    children: n.label
  }) : (0, Q.jsx)(`div`, {
    className: `truncate text-base leading-6 font-medium`,
    children: n.label
  }), t[19] = g, t[20] = n.label, t[21] = y) : y = t[21], y
}

function At(e) {
  e.currentTarget.select()
}

function jt(e) {
  let t = (0, X.c)(11),
    {
      group: n,
      initialSources: r
    } = e,
    a = s(i),
    o = V(),
    c;
  t[0] === o ? c = t[1] : (c = o.formatMessage({
    id: `sidebarElectron.projectHoverCard.editProjectActionLabel`,
    defaultMessage: `Edit project`,
    description: `Accessible label for opening the project edit modal from the project hover card`
  }), t[0] = o, t[1] = c);
  let l;
  t[2] === Symbol.for(`react.memo_cache_sentinel`) ? (l = (0, Q.jsx)(te, {
    className: `icon-xs`
  }), t[2] = l) : l = t[2];
  let u;
  t[3] !== n || t[4] !== r || t[5] !== a ? (u = () => {
    O(a, {
      initialName: n.label,
      initialSources: r,
      project: n,
      showDeleteAction: !0
    })
  }, t[3] = n, t[4] = r, t[5] = a, t[6] = u) : u = t[6];
  let d;
  t[7] === Symbol.for(`react.memo_cache_sentinel`) ? (d = (0, Q.jsx)(`span`, {
    className: `min-w-0 truncate text-sm leading-5 text-token-foreground`,
    children: (0, Q.jsx)(Se, {
      id: `sidebarElectron.projectHoverCard.editProject`,
      defaultMessage: `Edit project`,
      description: `Row label for opening the project edit modal from the project hover card`
    })
  }), t[7] = d) : d = t[7];
  let f;
  return t[8] !== c || t[9] !== u ? (f = (0, Q.jsx)(Y, {
    actionLabel: c,
    icon: l,
    showActionIndicator: !1,
    onClick: u,
    children: d
  }), t[8] = c, t[9] = u, t[10] = f) : f = t[10], f
}

function Mt(e) {
  let t = (0, X.c)(10),
    {
      row: n
    } = e,
    r = n.actionLabel,
    i = n.icon,
    a = n.onClick,
    o = n.allowBreak ? `break-all` : `truncate`,
    s;
  t[0] === o ? s = t[1] : (s = F(`min-w-0 flex-1 text-token-foreground`, o), t[0] = o, t[1] = s);
  let c;
  t[2] !== n.value || t[3] !== s ? (c = (0, Q.jsx)(`span`, {
    className: `flex min-w-0 items-baseline text-sm leading-5`,
    children: (0, Q.jsx)(`span`, {
      className: s,
      children: n.value
    })
  }), t[2] = n.value, t[3] = s, t[4] = c) : c = t[4];
  let l;
  return t[5] !== n.actionLabel || t[6] !== n.icon || t[7] !== n.onClick || t[8] !== c ? (l = (0, Q.jsx)(Y, {
    actionLabel: r,
    icon: i,
    onClick: a,
    children: c
  }), t[5] = n.actionLabel, t[6] = n.icon, t[7] = n.onClick, t[8] = c, t[9] = l) : l = t[9], l
}

function Y({
  actionLabel: e,
  align: t = `start`,
  children: n,
  className: r,
  icon: i,
  onClick: a,
  showActionIndicator: o = a != null
}) {
  let s = F(`group/project-hover-card-row grid min-w-0 gap-x-1.5 rounded-md`, t === `center` ? `items-center` : `items-start`, o ? `grid-cols-[1rem_minmax(0,1fr)_1.25rem]` : `grid-cols-[1rem_minmax(0,1fr)]`, a != null && `cursor-interaction hover:bg-token-list-hover-background focus-visible:bg-token-list-hover-background focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2`, r),
    c = (0, Q.jsxs)(Q.Fragment, {
      children: [(0, Q.jsx)(`span`, {
        className: `[&svg]:icon-xs flex h-5 w-4 shrink-0 items-center justify-center text-token-description-foreground`,
        children: i
      }), (0, Q.jsx)(`span`, {
        className: `min-w-0`,
        children: n
      }), o ? (0, Q.jsx)(`span`, {
        className: `flex h-5 w-5 items-center justify-center text-token-description-foreground opacity-0 group-hover/project-hover-card-row:opacity-100 group-focus-visible/project-hover-card-row:opacity-100`,
        children: (0, Q.jsx)(Ce, {
          className: `icon-2xs`,
          "aria-hidden": !0
        })
      }) : null]
    });
  return a == null ? (0, Q.jsx)(`div`, {
    className: s,
    children: c
  }) : (0, Q.jsx)(`button`, {
    type: `button`,
    className: F(s, `text-left`),
    "aria-label": e,
    onClick: a,
    children: c
  })
}

function Nt(e, t) {
  switch (e.kind) {
    case `host`:
      return e.hostId == null ? (0, Q.jsx)(j, {}) : (0, Q.jsx)(Be, {
        hostId: e.hostId,
        hostIdsForColorAssignment: t
      });
    case `path`:
      return (0, Q.jsx)(dt, {});
    case `repository`:
      return (0, Q.jsx)(ct, {})
  }
}

function Pt({
  attentionCounts: e,
  chatCount: t,
  intl: n
}) {
  return [n.formatMessage($.chatCount, {
    count: t
  }), e.waiting > 0 ? n.formatMessage($.waitingCount, {
    count: e.waiting
  }) : null, e.unread > 0 ? n.formatMessage($.unreadCount, {
    count: e.unread
  }) : null, e.active > 0 ? n.formatMessage($.activeCount, {
    count: e.active
  }) : null].flatMap(e => e == null ? [] : [e])
}
var X, Z, Q, $, Ft = e((() => {
  X = p(), n(), P(), l(), c(), Z = t(u(), 1), fe(), xe(), st(), Ue(), ne(), I(), b(), ce(), w(), we(), S(), M(), Ge(), L(), Ee(), D(), k(), B(), z(), T(), be(), r(), me(), lt(), ft(), tt(), _t(), St(), E(), d(), Q = m(), $ = le({
    activeCount: {
      id: `sidebarElectron.projectHoverCard.activeCount`,
      defaultMessage: `{count}\xA0active`,
      description: `Inline active chat count in the project hover card summary`
    },
    chatCount: {
      id: `sidebarElectron.projectHoverCard.chatCount`,
      defaultMessage: `{count, plural, one {#\xA0chat} other {#\xA0chats}}`,
      description: `Inline chat count in the project hover card summary`
    },
    renameError: {
      id: `sidebarElectron.projectHoverCard.renameError`,
      defaultMessage: `Failed to rename project`,
      description: `Toast shown when renaming a project from the hover card fails`
    },
    pinProject: {
      id: `sidebarElectron.projectHoverCard.pinProject`,
      defaultMessage: `Pin project`,
      description: `Accessible label for pinning a project from the project hover card`
    },
    statusSeparator: {
      id: `sidebarElectron.projectHoverCard.statusSeparator`,
      defaultMessage: `·`,
      description: `Middle dot separator between inline project hover card status labels`
    },
    unpinProject: {
      id: `sidebarElectron.projectHoverCard.unpinProject`,
      defaultMessage: `Unpin project`,
      description: `Accessible label for unpinning a project from the project hover card`
    },
    unreadCount: {
      id: `sidebarElectron.projectHoverCard.unreadCount`,
      defaultMessage: `{count}\xA0unread`,
      description: `Inline unread chat count in the project hover card summary`
    },
    waitingCount: {
      id: `sidebarElectron.projectHoverCard.waitingCount`,
      defaultMessage: `{count}\xA0waiting`,
      description: `Inline waiting chat count in the project hover card summary`
    }
  })
}));
export {
  De as C, Oe as S, Ee as T, Ge as _, bt as a, Fe as b, dt as c, st as d, nt as f, We as g, tt as h, St as i, ft as l, Qe as m, Ft as n, mt as o, rt as p, yt as r, _t as s, Ct as t, it as u, Be as v, Te as w, ze as x, Ue as y
};
//# sourceMappingURL=app-initial~app-main~projects-index-page~local-conversation-page-HgUkvfGN.js.map
