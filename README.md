# ripidle
-------
ripidle is an idle daemon for linux (wayland).

![Rust](https://img.shields.io/badge/language-Rust-orange?logo=rust)
![License](https://img.shields.io/badge/license-MIT-blue)
[![Releases](https://img.shields.io/github/v/release/nikzernyshkin/ripidle)](https://github.com/nikzernyshkin/ripidle/releases)

## Installation

Go to [releases](https://github.com/nikzernyshkin/ripidle/releases) and download the latest version for your OS, or build from source:

```bash
git clone https://github.com/nikzernyshkin/ripidle.git && cd ripidle
makepkg -si
```

## Configuration

```toml
# ~/.config/ripidle/config.toml
[general]
before_sleep = "loginctl lock-session" # [Optional] launch before sleep
after_sleep = "notify-send 'ripidle' 'Welcome back'" # [Optional] launch after sleep
ignore_dbus_inhibit = false # ignore programs trying to inhibit sleep

[[rule]] # you can add multiple [[rule]] sections
name = "dim_screen" # [Optional] name for your rule
timeout = 150 # timeout for your rule
on_timeout = "brightnessctl -s set 10" # launch on timeout
on_resume = "brightnessctl -r" # [Optional] launch on resume 
```

If you don't create a configuration file, at first launch ripidle creates a default config at ~/.config/ripidle/config.toml

## Usage

```bash
ripidle # starts ripidle
ripidle & disown # starts ripidle and you can close your terminal
```

Example for niri:

```kdl
// Add in your ~/.config/niri/config.kdl
spawn-at-startup "ripidle"
```

## Requirements

* Wayland with idle-protocol
* systemd loginctl
* Rust (to compile from source)

## Roadmap

- [x] Basic idle & sleep handling (`before_sleep` / `after_sleep`)
- [x] Add `--help` flag
- [x] Add flag to load a custom config (`--config`)
- [x] Add IPC system (`ripidle msg`)
- [ ] Add built-in configuration TUI
- [ ] Smart inhibitors
- [ ] Gamepad Support
- [ ] Fullscreen windows support

## License 

MIT License
