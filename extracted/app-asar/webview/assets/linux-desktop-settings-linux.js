import {
  s as __toESM
} from "./rolldown-runtime-Czos8NxU.js";
import {
  _c as __reactFactory,
  lc as __jsxFactory
} from "./app-initial~app-main~remote-conversation-page~hotkey-window-thread-page~automations-page~th~bnlvjk3w-ClqKjb2h.js";
import {
  i as __post
} from "./app-initial~app-main~remote-conversation-page~hotkey-window-thread-page~automations-page~th~bnlvjk3w-ClqKjb2h.js";
import {
  n as SettingsRow
} from "./linux-settings-row-linux.js";
import {
  n as SettingsSection
} from "./linux-settings-section-linux.js";
import {
  n as SettingsGroup
} from "./linux-settings-group-linux.js";
import {
  t as SettingsPage
} from "./linux-settings-page-linux.js";
import {
  kn as Toggle
} from "./app-initial~app-main~worktree-init-v2-page~remote-conversation-page~new-thread-panel-page~o~ko8xg8gw-DEdbMp8p.js";
var React = __toESM(__reactFactory(), 1),
  $ = __jsxFactory(),
  KEYS = {
    promptWindow: "codex-linux-prompt-window-enabled",
    systemTray: "codex-linux-system-tray-enabled",
    warmStart: "codex-linux-warm-start-enabled",
    autoUpdateOnExit: "codex-linux-auto-update-on-exit"
  };

function useLinuxSetting(key, defaultValue) {
  let [value, setValue] = React.useState(defaultValue), [isLoading, setIsLoading] = React.useState(!0), [error, setError] = React.useState(null);
  React.useEffect(() => {
    let alive = !0;
    setIsLoading(!0);
    __post("get-global-state", {
      params: {
        key
      }
    }).then(result => {
      alive && (setValue(result?.value ?? defaultValue), setError(null))
    }).catch(err => {
      alive && setError(err instanceof Error ? err.message : String(err))
    }).finally(() => {
      alive && setIsLoading(!1)
    });
    return () => {
      alive = !1
    }
  }, [key, defaultValue]);
  let update = React.useCallback(next => {
    let previous = value;
    setValue(next);
    setError(null);
    __post("set-global-state", {
      params: {
        key,
        value: next
      }
    }).catch(err => {
      setValue(previous);
      setError(err instanceof Error ? err.message : String(err))
    })
  }, [key, value]);
  return {
    value,
    isLoading,
    error,
    update
  }
}

function LinuxToggle({
  settingKey,
  label,
  description,
  defaultValue = !0
}) {
  let {
    value,
    isLoading,
    error,
    update
  } = useLinuxSetting(settingKey, defaultValue), details = error ? $.jsxs("div", {
    className: "flex flex-col gap-1",
    children: [$.jsx("span", {
      children: description
    }), $.jsx("span", {
      className: "text-token-error-foreground",
      children: error
    })]
  }) : description;
  return $.jsx(SettingsRow, {
    label,
    description: details,
    control: $.jsx(Toggle, {
      checked: value,
      disabled: isLoading,
      onChange: update,
      ariaLabel: label
    })
  })
}

function codexLinuxBuildInfoValue(value, fallback = "unknown") {
  return typeof value == "string" && value.trim().length > 0 ? value : Array.isArray(value) && value.length > 0 ? value.join(", ") : value == null ? fallback : String(value)
}

function codexLinuxBuildInfoRows(payload) {
  let info = payload?.info;
  if (!info) return [
    ["Metadata file", codexLinuxBuildInfoValue(payload?.path, "not found")]
  ];
  let target = info.linuxTarget ?? {},
    distro = target.distro ?? {},
    dmg = info.upstreamDmg ?? {},
    source = info.source ?? {},
    features = info.linuxFeatures?.enabled ?? [],
    profile = info.packageProfile ?? {},
    commit = source.commit || source.shortCommit || "",
    commitValue = commit ? source.dirty ? commit + " (dirty)" : commit : "unknown",
    distroValue = distro.prettyName || [distro.id, distro.versionId].filter(Boolean).join(" ") || "unknown";
  return [
    ["Metadata file", codexLinuxBuildInfoValue(payload?.path)],
    ["Linux package profile", codexLinuxBuildInfoValue(profile.label)],
    ["Linux source commit", commitValue, payload?.commitUrl],
    ["Source branch", codexLinuxBuildInfoValue(source.branch)],
    ["Generated", codexLinuxBuildInfoValue(info.generatedAt)],
    ["Distro", distroValue],
    ["Package manager", codexLinuxBuildInfoValue(target.packageManager ?? profile.packageManager)],
    ["Package format", codexLinuxBuildInfoValue(target.packageFormat ?? profile.format)],
    ["Enabled features", features.length > 0 ? features.join(", ") : "none"],
    ["Upstream app version", codexLinuxBuildInfoValue(dmg.appVersion)],
    ["Electron", codexLinuxBuildInfoValue(info.electronVersion)],
    ["Upstream DMG SHA256", codexLinuxBuildInfoValue(dmg.sha256)]
  ].filter(row => row[1] != null)
}

function LinuxBuildInfoPanel() {
  let [data, setData] = React.useState(null), [isLoading, setIsLoading] = React.useState(!0), [error, setError] = React.useState(null), [copied, setCopied] = React.useState(!1), load = React.useCallback(() => {
    setIsLoading(!0), setError(null), __post("codex-linux-get-build-info", {}).then(result => setData(result)).catch(err => setError(err instanceof Error ? err.message : String(err))).finally(() => setIsLoading(!1))
  }, []);
  React.useEffect(() => {
    load()
  }, [load]);
  let info = data?.info,
    commit = info?.source?.commit || "",
    commitUrl = data?.commitUrl || "",
    copyCommit = () => {
      if (!commit) return;
      let fail = err => setError(err instanceof Error ? err.message : String(err));
      navigator.clipboard?.writeText ? navigator.clipboard.writeText(commit).then(() => {
        setCopied(!0), setTimeout(() => setCopied(!1), 1500)
      }).catch(fail) : fail("Clipboard API is unavailable")
    },
    openCommit = () => {
      commitUrl && __post("codex-linux-open-build-info-commit", {}).catch(err => setError(err instanceof Error ? err.message : String(err)))
    },
    showDetails = () => __post("codex-linux-show-build-info", {}).catch(err => setError(err instanceof Error ? err.message : String(err))),
    buttonClass = "h-8 cursor-pointer rounded-md border border-token-border-default px-3 text-sm text-token-text-primary hover:bg-token-surface-secondary disabled:cursor-not-allowed disabled:opacity-60",
    rows = codexLinuxBuildInfoRows(data),
    actionsByLabel = {
      "Metadata file": [{
        key: "details",
        label: "Details",
        disabled: !1,
        onClick: showDetails
      }],
      "Linux source commit": [{
        key: "copyCommit",
        label: "Copy commit",
        disabled: !commit,
        onClick: copyCommit
      }, {
        key: "openCommit",
        label: "Open on GitHub",
        disabled: !commitUrl,
        onClick: openCommit
      }],
      "Generated": [{
        key: "refresh",
        label: "Refresh",
        disabled: isLoading,
        onClick: load
      }]
    },
    description = isLoading ? $.jsx("span", {
      children: "Loading build metadata..."
    }) : $.jsxs("div", {
      className: "flex flex-col gap-2 text-sm",
      children: [$.jsx("dl", {
        className: "grid gap-x-4 gap-y-3 rounded-md border border-token-border-default bg-token-bg-secondary p-3 sm:grid-cols-[150px_minmax(0,1fr)]",
        children: rows.map(([label, value, url]) => {
          let valueNode = url ? $.jsx("a", {
              href: url,
              title: url,
              onClick: event => {
                event.preventDefault(), openCommit()
              },
              className: "select-text break-all rounded bg-token-bg-primary px-1.5 py-0.5 font-mono text-xs text-token-text-primary underline decoration-token-text-tertiary underline-offset-2 hover:decoration-token-text-primary",
              children: value
            }) : $.jsx("code", {
              className: "select-text break-all rounded bg-token-bg-primary px-1.5 py-0.5 font-mono text-xs text-token-text-primary",
              children: value
            }),
            actions = actionsByLabel[label] ?? [],
            rowContent = actions.length > 0 ? $.jsxs("div", {
              className: "flex min-w-0 flex-col items-start gap-2",
              children: [valueNode, $.jsx("div", {
                className: "flex flex-wrap items-center gap-2",
                children: actions.map(action => $.jsx("button", {
                  type: "button",
                  className: buttonClass,
                  disabled: action.disabled,
                  onClick: action.onClick,
                  children: action.label
                }, action.key))
              })]
            }) : valueNode;
          return $.jsxs(React.Fragment, {
            children: [$.jsx("dt", {
              className: "text-token-text-tertiary",
              children: label
            }), $.jsx("dd", {
              className: "min-w-0",
              children: rowContent
            })]
          }, label)
        })
      }), error ? $.jsx("span", {
        className: "text-token-error-foreground",
        children: error
      }) : null, copied ? $.jsx("span", {
        className: "text-token-text-secondary",
        children: "Commit copied"
      }) : null]
    });
  return $.jsx(SettingsRow, {
    label: "Build information",
    description,
    control: null
  })
}

function LinuxDesktopSettings() {
  return $.jsx(SettingsPage, {
    title: "Linux desktop",
    subtitle: "Launcher, tray, prompt window, and update behavior.",
    children: $.jsxs("div", {
      className: "flex flex-col gap-6",
      children: [$.jsxs(SettingsSection, {
        className: "gap-2",
        children: [$.jsx(SettingsSection.Header, {
          title: "Global shortcuts"
        }), $.jsx(SettingsSection.Content, {
          children: $.jsx(SettingsGroup, {
            children: $.jsx(LinuxToggle, {
              settingKey: KEYS.promptWindow,
              label: "Compact prompt window",
              description: "Allow --prompt-chat and --hotkey-window to open the compact prompt window and keep it prewarmed."
            })
          })
        })]
      }), $.jsxs(SettingsSection, {
        className: "gap-2",
        children: [$.jsx(SettingsSection.Header, {
          title: "Desktop integration"
        }), $.jsx(SettingsSection.Content, {
          children: $.jsxs(SettingsGroup, {
            children: [$.jsx(LinuxToggle, {
              settingKey: KEYS.systemTray,
              label: "System tray",
              description: "Show the Codex system tray icon and keep the app available from the tray."
            }), $.jsx(LinuxToggle, {
              settingKey: KEYS.warmStart,
              label: "Warm start",
              description: "Use the running app for launch actions instead of starting a fresh Electron instance."
            })]
          })
        })]
      }), $.jsxs(SettingsSection, {
        className: "gap-2",
        children: [$.jsx(SettingsSection.Header, {
          title: "Updates"
        }), $.jsx(SettingsSection.Content, {
          children: $.jsx(SettingsGroup, {
            children: $.jsx(LinuxToggle, {
              settingKey: KEYS.autoUpdateOnExit,
              label: "Install updates when you close Codex",
              description: "When on, a ready update waits for Codex to close and then installs. When off, updates wait until you click Update."
            })
          })
        })]
      }), $.jsxs(SettingsSection, {
        className: "gap-2",
        children: [$.jsx(SettingsSection.Header, {
          title: "Build"
        }), $.jsx(SettingsSection.Content, {
          children: $.jsx(SettingsGroup, {
            children: $.jsx(LinuxBuildInfoPanel, {})
          })
        })]
      })]
    })
  })
}
export {
  LinuxDesktopSettings,
  LinuxDesktopSettings as
  default
};
//# sourceMappingURL=linux-desktop-settings-linux.js.map
