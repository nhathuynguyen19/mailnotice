#!/usr/bin/env bash
set -e
APP_DIR="$(cd "$(dirname "$0")" && pwd)"
BIN_DIR="$HOME/.local/bin"
SERVICE_FILE="$HOME/.config/systemd/user/mailnotice.service"
command -v cargo >/dev/null || { echo "[ERROR] Rust/cargo required: https://rustup.rs"; exit 1; }
command -v notify-send >/dev/null || echo "[WARN] notify-send (libnotify-bin) not found; popups will not show."
echo "[INFO] Building MailNotice (Rust, release)..."
(cd "$APP_DIR" && cargo build --release)
mkdir -p "$BIN_DIR" "$(dirname "$SERVICE_FILE")"
install -m755 "$APP_DIR/target/release/mailnotice" "$BIN_DIR/mailnotice"
printf '#!/usr/bin/env bash\nexec "%s/mailnotice" config --config "%s/config.json"\n' "$BIN_DIR" "$APP_DIR" > "$BIN_DIR/mailnotice-config"
printf '#!/usr/bin/env bash\nexec "%s/mailnotice" help\n' "$BIN_DIR" > "$BIN_DIR/mailnotice-help"
chmod +x "$BIN_DIR/mailnotice-config" "$BIN_DIR/mailnotice-help"
cat > "$SERVICE_FILE" <<SERVICE
[Unit]
Description=MailNotice App (User)
After=graphical-session.target

[Service]
Type=simple
ExecStart=$BIN_DIR/mailnotice --config $APP_DIR/config.json
WorkingDirectory=$APP_DIR
Restart=always
RestartSec=5
Environment=DISPLAY=:0
Environment=DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/$(id -u)/bus

[Install]
WantedBy=default.target
SERVICE
systemctl --user daemon-reload
systemctl --user enable mailnotice
systemctl --user restart mailnotice
echo "[INFO] Installation complete. Run: mailnotice-config"
