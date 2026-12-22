
#!/usr/bin/env bash
set -Eeuo pipefail

# ==========================================
# SSH Watch Installer
# ==========================================

APP_NAME="ssh-watch-rs"
APP_USER="ssh-watch"
INSTALL_DIR="/opt/${APP_NAME}"
SERVICE_FILE="/etc/systemd/system/${APP_NAME}.service"

# GANTI dengan username dan repository GitHub kamu
GITHUB_REPO="aisatriani/ssh-watch-rs"

ASSET_NAME="ssh-watch-rs-linux-x86_64.tar.gz"

# ==========================================
# Helper
# ==========================================

log() {
    echo
    echo "==> $1"
}

error() {
    echo "ERROR: $1" >&2
    exit 1
}

# ==========================================
# Check requirements
# ==========================================

if [[ $EUID -ne 0 ]]; then
    error "Jalankan menggunakan sudo."
fi

if [[ "$(uname -m)" != "x86_64" ]]; then
    error "Architecture tidak didukung. Installer ini hanya untuk x86_64."
fi

for cmd in curl tar sha256sum; do
    command -v "$cmd" >/dev/null 2>&1 ||
        error "Command $cmd belum tersedia. Silakan install terlebih dahulu."
done

# ==========================================
# Download latest release
# ==========================================

TMP_DIR=$(mktemp -d)

cleanup() {
    rm -rf "$TMP_DIR"
}

trap cleanup EXIT

BASE_URL="https://github.com/${GITHUB_REPO}/releases/latest/download"

log "Downloading latest release..."

curl -fL --retry 3 \
    "${BASE_URL}/${ASSET_NAME}" \
    -o "${TMP_DIR}/${ASSET_NAME}"

curl -fL --retry 3 \
    "${BASE_URL}/${ASSET_NAME}.sha256" \
    -o "${TMP_DIR}/${ASSET_NAME}.sha256"

# ==========================================
# Verify checksum
# ==========================================

log "Verifying SHA256..."

cd "$TMP_DIR"

sha256sum -c "${ASSET_NAME}.sha256" ||
    error "Checksum verification failed!"

# ==========================================
# Extract release
# ==========================================

log "Extracting release..."

tar -xzf "${ASSET_NAME}" -C "$TMP_DIR"

BINARY="${TMP_DIR}/${APP_NAME}/${APP_NAME}"
EXAMPLE_CONFIG="${TMP_DIR}/${APP_NAME}/config.example.toml"

[[ -x "$BINARY" ]] ||
    error "Binary tidak ditemukan dalam release package."

[[ -f "$EXAMPLE_CONFIG" ]] ||
    error "config.example.toml tidak ditemukan dalam release package."

# ==========================================
# Create service user
# ==========================================

log "Creating service user..."

if ! id "$APP_USER" >/dev/null 2>&1; then
    useradd --system \
        --no-create-home \
        --shell /usr/sbin/nologin \
        "$APP_USER"
fi

if getent group systemd-journal >/dev/null; then
    usermod -aG systemd-journal "$APP_USER"
else
    error "Group systemd-journal tidak ditemukan."
fi

# ==========================================
# Install application
# ==========================================

log "Installing binary..."

install -d -o root -g root -m 0755 \
    "${INSTALL_DIR}/bin"

install -o root -g root -m 0755 \
    "$BINARY" \
    "${INSTALL_DIR}/bin/${APP_NAME}"

# Create config only if it doesn't exist.
if [[ ! -f "${INSTALL_DIR}/config.toml" ]]; then
    log "Creating initial configuration..."

    install -o root -g "$APP_USER" -m 0640 \
        "$EXAMPLE_CONFIG" \
        "${INSTALL_DIR}/config.toml"

    CONFIG_CREATED=true
else
    log "Existing configuration preserved."
    CONFIG_CREATED=false
fi

# ==========================================
# Create systemd service
# ==========================================

log "Creating systemd service..."

cat > "$SERVICE_FILE" <<EOF
[Unit]
Description=SSH Watch - SSH Login Monitoring Bot
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
User=${APP_USER}
SupplementaryGroups=systemd-journal
WorkingDirectory=${INSTALL_DIR}
ExecStart=${INSTALL_DIR}/bin/${APP_NAME}

Restart=on-failure
RestartSec=5

NoNewPrivileges=true
ProtectSystem=strict
ProtectHome=true
PrivateTmp=true

Environment=RUST_LOG=info

[Install]
WantedBy=multi-user.target
EOF

chmod 0644 "$SERVICE_FILE"

# ==========================================
# Enable systemd service
# ==========================================

log "Enabling systemd service..."

systemctl daemon-reload
systemctl enable "${APP_NAME}.service"

if [[ "$CONFIG_CREATED" == "true" ]]; then
    echo
    echo "Configuration created:"
    echo "${INSTALL_DIR}/config.toml"
    echo
    echo "Please edit your Telegram credentials before starting:"
    echo "  sudo nano ${INSTALL_DIR}/config.toml"
    echo
    echo "Then start the service:"
    echo "  sudo systemctl start ${APP_NAME}"
else
    systemctl restart "${APP_NAME}.service" ||
        systemctl start "${APP_NAME}.service"
fi

# ==========================================
# Done
# ==========================================

echo
echo "=========================================="
echo " SSH Watch installation completed!"
echo "=========================================="
echo
echo "Install directory : ${INSTALL_DIR}"
echo "Binary            : ${INSTALL_DIR}/bin/${APP_NAME}"
echo "Config            : ${INSTALL_DIR}/config.toml"
echo "Service           : ${APP_NAME}.service"
echo

systemctl status "${APP_NAME}.service" --no-pager || true
