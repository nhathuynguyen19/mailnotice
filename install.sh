#!/usr/bin/env bash
set -e

APP_DIR="$(cd "$(dirname "$0")" && pwd)"
SERVICE_NAME="mailnotice"
BIN_DIR="$HOME/.local/bin"
SERVICE_FILE="$HOME/.config/systemd/user/${SERVICE_NAME}.service"

echo "[INFO] Checking system dependencies..."
MISSING_DEPS=0

if ! pkg-config --exists cairo 2>/dev/null; then
    echo "[INFO] libcairo2-dev missing."
    MISSING_DEPS=1
fi

if ! python3 -m venv --help >/dev/null 2>&1; then
    echo "[INFO] python3-venv missing."
    MISSING_DEPS=1
fi

if [ "$MISSING_DEPS" = "1" ]; then
    echo "[INFO] Installing missing system dependencies..."
    sudo apt update
    sudo apt install -y libcairo2-dev libgirepository-2.0-dev \
        libdbus-1-dev python3-gi gobject-introspection pkg-config \
        python3-dev python3.12-venv
else
    echo "[INFO] System dependencies OK."
fi

echo "[INFO] Setting up Python venv..."
VENV_VALID=0
if [ -d "$APP_DIR/venv" ] && [ -f "$APP_DIR/venv/bin/activate" ]; then
    if "$APP_DIR/venv/bin/python" --version >/dev/null 2>&1; then
        if grep -q 'include-system-site-packages = true' "$APP_DIR/venv/pyvenv.cfg" 2>/dev/null; then
            VENV_VALID=1
        fi
    fi
fi

if [ "$VENV_VALID" = "1" ]; then
    echo "[INFO] Reusing existing venv..."
else
    echo "[INFO] Creating fresh venv (system-site-packages)..."
    rm -rf "$APP_DIR/venv"
    python3 -m venv "$APP_DIR/venv" --system-site-packages
fi
source "$APP_DIR/venv/bin/activate"
echo "[INFO] Installing requirements..."
pip install -r "$APP_DIR/requirements.txt"

echo "[INFO] Installing systemd service..."

mkdir -p "$(dirname "$SERVICE_FILE")"

cat > "$SERVICE_FILE" <<EOF
[Unit]
Description=MailNotice App (User)
After=graphical-session.target

[Service]
Type=simple
ExecStart=$APP_DIR/venv/bin/python $APP_DIR/app.py
WorkingDirectory=$APP_DIR
Restart=always
Environment=DISPLAY=:0
Environment=DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/$(id -u)/bus
Environment=PYTHONUNBUFFERED=1

[Install]
WantedBy=default.target
EOF

systemctl --user daemon-reload
systemctl --user enable $SERVICE_NAME
systemctl --user start $SERVICE_NAME

# -------------------------------
# Tạo lệnh mailnotice-config
# -------------------------------
mkdir -p "$BIN_DIR"

cat > "$BIN_DIR/mailnotice-config" <<EOF
#!/usr/bin/env bash
APP_DIR="$APP_DIR"

read -p "IMAP Host: " host
read -p "Username: " username
read -s -p "App password: " password
echo ""

CONFIG_FILE="\$APP_DIR/config.json"

cat > "\$CONFIG_FILE" <<JSON
{
    "host": "\$host",
    "username": "\$username",
    "password": "\$password"
}
JSON

echo "[INFO] Saved configuration to \$CONFIG_FILE"
EOF

chmod +x "$BIN_DIR/mailnotice-config"

# -------------------------------
# Tạo lệnh mailnotice-help
# -------------------------------
cat > "$BIN_DIR/mailnotice-help" <<'HELP'
#!/usr/bin/env bash
echo "=== MailNotice Help ==="
echo ""
echo "Status:"
echo "  systemctl --user status mailnotice"
echo "  journalctl --user -u mailnotice -f"
echo ""
echo "Config:"
echo "  mailnotice-config"
echo "    - IMAP Host: e.g. imap.gmail.com"
echo "    - Username: your email"
echo "    - App password: from https://myaccount.google.com/apppasswords"
echo ""
echo "Restart:"
echo "  systemctl --user restart mailnotice"
echo ""
echo "Uninstall:"
echo "  ./uninstall.sh"
HELP
chmod +x "$BIN_DIR/mailnotice-help"

if ! grep -q 'export PATH="$HOME/.local/bin:$PATH"' ~/.bashrc; then
    echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.bashrc
    echo "[INFO] Added ~/.local/bin to PATH. Please restart terminal or run:"
    echo "    source ~/.bashrc"
fi

echo "[INFO] Installation complete."
echo "[TIP] Run: mailnotice-config  → to set IMAP host/username/password."
