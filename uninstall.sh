#!/usr/bin/env bash
set -e
systemctl --user stop mailnotice 2>/dev/null || true
systemctl --user disable mailnotice 2>/dev/null || true
rm -f "$HOME/.config/systemd/user/mailnotice.service" \
      "$HOME/.local/bin/mailnotice" \
      "$HOME/.local/bin/mailnotice-config" \
      "$HOME/.local/bin/mailnotice-help"
systemctl --user daemon-reload 2>/dev/null || true
echo "[INFO] MailNotice has been uninstalled (config.json kept)."
