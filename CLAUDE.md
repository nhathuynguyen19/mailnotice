# Mail Notice

Real-time email popup notifier for Linux. Watches IMAP inbox and shows desktop notifications on new mail.

## Stack
- Python 3 + `imapclient` (IMAP IDLE), `PyGObject`/`gi.repository.Notify` (libnotify popup), `pycairo`
- Runs as a systemd user service (`~/.config/systemd/user/mailnotice.service`)
- Config stored in `config.json` (host, username, app password)

## Files
- `app.py` — entry point: loads config, connects IMAP, calls `mailnotice()`
- `utils.py` — `wait_for_config`, `load_config`, `decode_mime_words`, `get_message`, `get_body_message`, `clean_content`, `system_popup`, `mailnotice` (IDLE loop)
- `install.sh` — creates venv, installs deps, writes systemd service + `mailnotice-config` bin, adds `~/.local/bin` to PATH
- `uninstall.sh` — stops service, removes venv, config command, service file
- `requirements.txt` / `pakage_requirements.txt` — Python / system deps

## Run
```bash
# First time: install, then configure
./install.sh
mailnotice-config   # prompts for IMAP host / username / app password

# Manual test
source venv/bin/activate
python app.py
```

## Notes
- `mailnotice` uses IMAP IDLE (`server.idle()`) — no polling, low CPU/RAM (~20-30MB)
- `system_popup` also plays `paplay message.oga` sound
- Gmail requires an [App Password](https://myaccount.google.com/apppasswords)
- Config command is installed to `~/.local/bin/mailnotice-config`
