# Mail Notice

Real-time email popup notifier for Linux. Watches IMAP inbox and shows desktop notifications on new mail.

## Features
- Real-time email popup (libnotify)
- Runs as a user systemd service
- Low CPU and RAM (~20-30MB)

### Preview
<img width="594" height="314" alt="image" src="https://github.com/user-attachments/assets/553063d3-578f-4e5b-adf8-2e31dc49d083.png" />

## Install

```bash
git clone https://github.com/nhathuynguyen19/mailnotice.git
cd mailnotice/
chmod +x ./*.sh
./install.sh
```

`install.sh` auto-detects and installs system deps (`libcairo2-dev`, `python3-gi`, `python3-cairo`, …), creates venv with `--system-site-packages`, then installs `imapclient` via pip (pure Python, fast).

## Commands

| Command | Purpose |
|---|---|
| `mailnotice-config` | Set IMAP host / username / app password |
| `mailnotice-help` | Show status, config guide, restart, uninstall |

## Config

```bash
mailnotice-config
```

Prompts for:
- **IMAP Host**: e.g. `imap.gmail.com`
- **Username**: your email
- **App password**: from https://myaccount.google.com/apppasswords (Gmail)

Saved to `config.json`.

## Help

```bash
mailnotice-help
```

Shows service status command, config guide, restart and uninstall.

## Usage

```bash
# Check service
systemctl --user status mailnotice

# View logs
journalctl --user -u mailnotice -f

# Restart
systemctl --user restart mailnotice
```

## Uninstall

```bash
./uninstall.sh
```

Removes service, venv, `mailnotice-config`, `mailnotice-help`.

## Requirements

- Linux (Debian/Ubuntu/Mint/Xubuntu)
- Python 3.12+
- X11 session (for libnotify popup)
