# Mail Notice

Real-time email popup notifier for Linux. Watches IMAP inbox and shows desktop notifications on new mail.

## Features
- Real-time email popup (libnotify)
- Runs as a user systemd service
- Low CPU and RAM; reconnects with backoff on transient failures
- Cleans signatures, footers, quoted history and whitespace; popup length limited

### Preview
<img width="594" height="314" alt="image" src="https://github.com/user-attachments/assets/553063d3-578f-4e5b-adf8-2e31dc49d083" />

## Install

```bash
git clone https://github.com/nhathuynguyen19/mailnotice.git
cd mailnotice/
chmod +x ./*.sh
./install.sh
```

`install.sh` builds the Rust binary with Cargo (release), installs it to `~/.local/bin/mailnotice`, and writes the user systemd service. Transient IMAP/network failures reconnect with exponential backoff instead of stopping the service.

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
- Rust/Cargo (build only) and `notify-send` (libnotify-bin)
- X11 session (for libnotify popup)
