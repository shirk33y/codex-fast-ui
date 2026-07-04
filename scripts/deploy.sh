#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$repo_root"

deploy_host="${CODEX_FAST_UI_DEPLOY_HOST:-root@cloudlab1}"
remote_user="${CODEX_FAST_UI_REMOTE_USER:-codex}"
remote_dir="${CODEX_FAST_UI_REMOTE_DIR:-/opt/codex-fast-ui}"
service_name="${CODEX_FAST_UI_SERVICE_NAME:-codex-fast-ui}"
web_port="${CODEX_FAST_UI_PORT:-8080}"
app_server_port="${CODEX_APP_SERVER_PORT:-4500}"
bundle_dir=".tmp/dx-server-bundle/web"
remote_bundle_dir="${remote_dir}/web"
remote_bin_dir="${remote_dir}/bin"
unit_path="/etc/systemd/system/${service_name}.service"
wrapper_path="/usr/local/libexec/${service_name}-run.sh"
codex_bin="$(command -v codex || true)"

require_command() {
  if ! command -v "$1" >/dev/null 2>&1; then
    printf 'error: %s is required\n' "$1" >&2
    exit 1
  fi
}

collect_authorized_keys() {
  if command -v ssh-add >/dev/null 2>&1 && ssh-add -L >/dev/null 2>&1; then
    ssh-add -L
    return 0
  fi

  for key_file in \
    "${CODEX_FAST_UI_SSH_PUBKEY_FILE:-}" \
    "$HOME/.ssh/id_ed25519.pub" \
    "$HOME/.ssh/id_rsa.pub"; do
    if [[ -n "${key_file:-}" && -f "$key_file" ]]; then
      cat "$key_file"
      return 0
    fi
  done

  printf 'error: no ssh public key found; load ssh-agent or set CODEX_FAST_UI_SSH_PUBKEY_FILE\n' >&2
  exit 1
}

require_command ssh
require_command rsync
require_command install
require_command dx

if [[ -z "$codex_bin" ]]; then
  printf 'error: codex executable is required locally\n' >&2
  exit 1
fi

dx bundle --platform server --release --fullstack true --force-sequential true --out-dir .tmp/dx-server-bundle

if [[ ! -x "$bundle_dir/server" ]]; then
  printf 'error: server bundle missing: %s\n' "$bundle_dir/server" >&2
  exit 1
fi

ssh "$deploy_host" "install -d -m 0755 '$remote_dir' '$remote_bundle_dir' '$remote_bin_dir' /usr/local/libexec"

rsync -a --delete "$bundle_dir/" "$deploy_host:$remote_bundle_dir/"
rsync -aL "$codex_bin" "$deploy_host:$remote_bin_dir/codex"

ssh "$deploy_host" bash -s -- \
  "$remote_user" \
  "$remote_dir" \
  "$remote_bundle_dir" \
  "$remote_bin_dir" \
  "$service_name" \
  "$unit_path" \
  "$wrapper_path" \
  "$web_port" \
  "$app_server_port" <<'EOF'
set -euo pipefail

remote_user="$1"
remote_dir="$2"
remote_bundle_dir="$3"
remote_bin_dir="$4"
service_name="$5"
unit_path="$6"
wrapper_path="$7"
web_port="$8"
app_server_port="$9"

if ! id "$remote_user" >/dev/null 2>&1; then
  useradd --create-home --shell /bin/bash --user-group "$remote_user"
else
  usermod --shell /bin/bash "$remote_user"
fi

install -d -m 0755 -o "$remote_user" -g "$remote_user" "$remote_dir" "$remote_bundle_dir" "$remote_bin_dir"
chown -R "$remote_user:$remote_user" "$remote_dir"

cat >"$wrapper_path" <<WRAP
#!/usr/bin/env bash
set -euo pipefail

bundle_dir="$remote_bundle_dir"
codex_bin="$remote_bin_dir/codex"
app_server_port="$app_server_port"
web_port="$web_port"
tailnet_ip="\$(ip -4 -o addr show dev tailscale0 | awk '{print \$4}' | cut -d/ -f1 | head -n1)"

if [[ -z "\${tailnet_ip}" ]]; then
  printf 'tailscale0 address not found\n' >&2
  exit 1
fi

export IP="\${tailnet_ip}"
export PORT="\${web_port}"
export DIOXUS_PUBLIC_PATH="\${bundle_dir}/public"

"\${codex_bin}" app-server --listen "ws://127.0.0.1:\${app_server_port}" &
app_server_pid="\$!"

cleanup() {
  if kill -0 "\$app_server_pid" 2>/dev/null; then
    kill "\$app_server_pid" 2>/dev/null || true
    wait "\$app_server_pid" 2>/dev/null || true
  fi
}

trap cleanup EXIT INT TERM

for _ in {1..30}; do
  if curl -fsS "http://127.0.0.1:\${app_server_port}/readyz" >/dev/null 2>&1; then
    break
  fi
  sleep 1
done

if ! curl -fsS "http://127.0.0.1:\${app_server_port}/readyz" >/dev/null 2>&1; then
  printf 'app-server failed to become ready\n' >&2
  exit 1
fi

exec "\${bundle_dir}/server"
WRAP
chmod 0755 "$wrapper_path"

cat >"$unit_path" <<UNIT
[Unit]
Description=Codex Fast UI
Wants=network-online.target tailscaled.service
After=network-online.target tailscaled.service

[Service]
Type=simple
User=$remote_user
Group=$remote_user
WorkingDirectory=$remote_bundle_dir
Restart=always
RestartSec=5
KillSignal=SIGINT
TimeoutStopSec=30
ExecStartPre=/usr/bin/test -x $remote_bin_dir/codex
ExecStartPre=/usr/bin/test -x $remote_bundle_dir/server
ExecStart=$wrapper_path

[Install]
WantedBy=multi-user.target
UNIT

systemctl daemon-reload
systemctl enable --now "$service_name"
EOF

collect_authorized_keys | ssh "$deploy_host" "install -d -m 0700 -o $remote_user -g $remote_user /home/$remote_user/.ssh && cat >/home/$remote_user/.ssh/authorized_keys && chown $remote_user:$remote_user /home/$remote_user/.ssh/authorized_keys && chmod 600 /home/$remote_user/.ssh/authorized_keys"

ssh "$deploy_host" "systemctl restart '$service_name'"

printf 'deployed service: %s on %s\n' "$service_name" "$deploy_host"
