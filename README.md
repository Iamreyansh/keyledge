<p align="center"><img src="docs/logo.svg" width="112" alt=""></p>
<h1 align="center">Keyledge</h1>
<p align="center">A notch, a deck of keys and a sticky board for your Windows desktop.</p>

![The open notch](docs/notch.png)

## What it does

- **Notch:** now playing, volume, timers, Pomodoro, next meeting with a Join button, recent files, and a shelf you can drop files on.
- **Deck:** on-screen keys for your apps, shortcuts, websites, saved text and multi-step actions. Portrait or landscape, with a visual editor.
- **Board:** stays on top of your windows and keeps what you copy. Drag text, pictures, links and files in or out.

![The deck](docs/deck.png)
![The board](docs/board.png)

## Status

Early. It runs on Windows 11, and as an experiment on Macs with an Apple chip. It has been tested on one PC and on GitHub's Macs so far. A second monitor, high refresh rates and long running times still need testing.

## Install

### Mac (experimental)

For Apple chips (M1 or newer) with macOS 13 or later. Paste this into Terminal, and again whenever you want to update:

```
curl -fsSL https://raw.githubusercontent.com/Iamreyansh/keyledge/main/install.sh | sh
```

[The script](install.sh) downloads the newest release and puts Keyledge in Applications. The app has no paid Apple certificate. If you download the .dmg yourself instead, macOS blocks the first start: open it once, then choose **Open Anyway** in System Settings, Privacy & Security.

macOS asks before the deck may press keys (Accessibility) and before the notch may control Spotify or Music. After an update you may have to allow the keys again. Music from browsers does not show in the notch on a Mac.

### Windows

Download the setup file from [Releases](https://github.com/Iamreyansh/keyledge/releases) and run it. It installs for your user only and needs no administrator rights.

The setup file is not signed, so Windows may show "Windows protected your PC". If you downloaded it from this page and want to go ahead, choose **More info**, then **Run anyway**. Each release lists a SHA-256 code you can check the file against:

```
Get-FileHash .\Keyledge_0.1.1_x64-setup.exe
```

Uninstall it like any other app, from Windows Settings.

## Build it

You need [Rust](https://rustup.rs) and the Visual Studio C++ Build Tools with a Windows SDK. The interface has no build step.

```
cd app/src-tauri
cargo build --release
target\release\keyledge.exe
```

Quit a running copy from the tray icon before you build again. `tools\release.ps1` makes the setup file and needs Node.

## Shortcuts

| Keys | Action |
|---|---|
| Ctrl+Alt+D | Show or hide the deck |
| Ctrl+Alt+N | Open the notch |
| Ctrl+Alt+B | Show or hide the board |
| Ctrl+Alt+V | Add the clipboard to the board |

## Privacy

There is no account, tracking or server. The app goes online only to fetch a calendar link you add, or a web picture you drop on the board.

The board saves what you copy to an **unencrypted** file on your PC. It skips anything an app marks as private, which many password managers do. You can pause it on the board or turn it off in Settings.

## Where things are

- `app/src-tauri/src`: the Windows side, in Rust
- `app/ui`: the interface, in plain HTML, CSS and JavaScript

Bug reports and pull requests are welcome.

## Licence

[GPL-3.0](LICENSE). Third-party parts are listed in [THIRD-PARTY.md](THIRD-PARTY.md).
