<p align="center"><b>English</b> · <a href="README.de.md">Deutsch</a></p>

<p align="center"><img src="assets/icon/tast2controller.svg" width="112" alt="Tast2Controller logo"></p>

<h1 align="center">Tast2ControllerRust</h1>

<p align="center">
  <a href="https://github.com/Niklas970/Tast2ControllerRust/releases/latest"><img src="https://img.shields.io/github/v/release/Niklas970/Tast2ControllerRust?label=Download" alt="Latest version"></a>
  <a href="https://github.com/Niklas970/Tast2ControllerRust/actions/workflows/ci.yml"><img src="https://github.com/Niklas970/Tast2ControllerRust/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue" alt="AGPL-3.0 license"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078d4" alt="Windows 10 | 11">
  <img src="https://img.shields.io/badge/status-alpha-e2793f" alt="Alpha">
  <a href="https://github.com/Niklas970/Tast2ControllerRust/stargazers"><img src="https://img.shields.io/github/stars/Niklas970/Tast2ControllerRust?style=flat" alt="Stars"></a>
  <img src="https://img.shields.io/badge/Rust-stable-dea584?logo=rust&logoColor=white" alt="Rust">
</p>

<p align="center">
  Mouse and keyboard as a DualSense for the PS5, straight over Remote Play on your own network.<br>
  Input only, no video and no sound: you play on the TV, the PC is just the controller.
</p>

<p align="center"><b><a href="https://github.com/Niklas970/Tast2ControllerRust/releases/latest">⬇ Download for Windows</a></b> · <a href="https://niklas970.github.io/Tast2ControllerRust/">Website</a> · <a href="#installation">Installation</a> · <a href="#getting-started">Getting started</a></p>

<p align="center"><img src="assets/screenshots/start.png" width="760" alt="The Tast2Controller window: paired, ready to connect"></p>

No controller, but a mouse and keyboard on the desk? If Tast2Controller is useful to you, a ⭐ helps others find it.

> **Alpha.** It builds and the tests pass, but it has hardly been tried on a real PS5 yet. Please report problems as an [issue](https://github.com/Niklas970/Tast2ControllerRust/issues).

> **Story and offline games only.** Mouse and keyboard can break the rules of online games. Follow the rules of each game.

## Why Tast2Controller

| | Tast2Controller | PS Remote Play (Sony) | USB mouse adapters |
|---|---|---|---|
| Mouse and keyboard act as a controller | yes | no | yes |
| Extra hardware | none, just a PC | none | adapter needed |
| Picture | on your TV | on the PC | on your TV |
| Open source | AGPL-3.0 | no | mostly no |
| Price | free | free | paid |

As of December 2026.

## What Tast2Controller does

- **Setup or a single EXE.** Install for your user, or just start `tast2controller.exe`. Without arguments it opens the window, with arguments it is a command line tool.
- **Pairing without an IP.** It finds the PS5 on the network and finds it again after its IP changes. You sign in to Sony yourself in your browser; the program never sees your password.
- **Play in the window.** After "Connect", mouse and keyboard control the PS5 and the cursor stays inside the window. F8 releases them or takes them back, F12 disconnects.
- **Mouse as a stick, done well.** Curve, radial anti-deadzone, acceleration, smoothing and an ADS factor while aiming (L2), set per profile with sliders, next to a curve that shows what the stick does.
- **Profiles and templates.** Ready-made layouts for shooters, GTA (on foot and driving) and menus. Switch profiles with a key.
- **Bind with one click.** A drawn keyboard and mouse show what sits where: click a key, pick the PS5 function, and choose toggle or turbo.
- **Cheat sheet.** The whole layout, large, as a page or in its own window on a second screen. A small overlay can show the active profile.
- **Live view.** A drawn controller shows what is being sent to the PS5.
- **Mouse assistant.** A few questions about how the camera behaves adjust the mouse settings.
- **Profiles to share.** Create, copy, rename, export and import profiles as files.
- **German or English, light or dark,** with a choice of accent colours.
- **Turn the PS5 on and off.** Wake it from rest mode, send it to rest mode and see its state, right in the window.
- **Tray.** Minimizing puts the window in the notification area. Right-click to connect, disconnect or quit; the tooltip shows the connection state. It can start in the tray and connect right away.
- **In-app updates.** The window reports new versions, downloads the EXE from GitHub, checks its SHA-256 and restarts.

## Window

<table>
  <tr>
    <td width="50%" valign="top"><img src="assets/screenshots/setup.png" alt="Pairing in three steps"><br><b>Pairing</b><br>Three steps, one after the other.</td>
    <td width="50%" valign="top"><img src="assets/screenshots/keys.png" alt="Drawn keyboard with PS5 functions"><br><b>Keys</b><br>Click a key, pick the PS5 function.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="assets/screenshots/mouse.png" alt="Sliders and response curve"><br><b>Mouse</b><br>Sliders and a live curve.</td>
    <td width="50%" valign="top"><img src="assets/screenshots/settings.png" alt="Settings"><br><b>Settings</b><br>Language, colours, start options, updates.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="assets/screenshots/sheet.png" alt="Cheat sheet"><br><b>Cheat sheet</b><br>The layout to read off while playing.</td>
    <td width="50%" valign="top"><img src="assets/screenshots/live.png" alt="Live controller view"><br><b>Live</b><br>What is sent to the PS5 right now.</td>
  </tr>
</table>

The screenshots show the German window; switch to English under "Einstellungen" (Settings).

## Installation

1. From [Releases](https://github.com/Niklas970/Tast2ControllerRust/releases/latest), download the setup `Tast2ControllerRust_*_x64-setup.exe` (from version 0.3.0; no administrator rights needed), or `tast2controller.exe` and put it in a folder of its own.
2. Neither is signed, so Windows SmartScreen warns: "More info" → "Run anyway". The SHA-256 is in `tast2controller.exe.sha256`.
3. Start it. From then on it fetches new versions itself.

Requirements: Windows 10 or 11, the PS5 on the same network with Settings › System › Remote Play › "Enable Remote Play" on. To wake it from rest mode, also turn on "Enable Turning On PS5 from Network" under Power Saving.

## Getting started

1. **Pair** ("Start" page): "Open Sony sign-in", sign in in your browser, paste the address of the "redirect" page and press "Next". Pick the PS5 that was found, read the code on the PS5 under Settings › System › Remote Play › Link Device, enter it and press "Pair".
2. **Connect:** press "Connect". If the PS5 is in rest mode, the program wakes it. Once connected, mouse and keyboard control the console.
3. **Release:** F8 gives mouse and keyboard back to Windows, F8 or "Take control" takes them again. F12 disconnects.
4. **Adjust:** pick a template or click keys on the "Keys" page, set sensitivity and curve under "Mouse". Changes are saved and apply from the next connection.

### Something does not work

- **The PS5 is not found:** "Enable Remote Play" must be on and both must be in the same network. Otherwise enter the IP address of the PS5 by hand.
- **It does not wake from rest mode:** turn on "Enable Turning On PS5 from Network" under Power Saving.
- **Nothing moves in the game:** check that the window shows that you are in control, F8 takes mouse and keyboard again.
- Still stuck? Open an [issue](https://github.com/Niklas970/Tast2ControllerRust/issues) with the version from the "Settings" page.

### Default layout (shooter)

| Key | PS5 | Key | PS5 |
|---|---|---|---|
| W A S D | left stick | Mouse | right stick |
| Left click | R2 (fire) | Right click | L2 (aim) |
| Space | Cross | C | Circle |
| R / F | Square | 1 / wheel | Triangle |
| Q | L1 | E / G | R1 |
| Shift | L3 | V / wheel click | R3 |
| Ctrl | walk slowly | Arrow keys | D-pad |
| Tab | Touchpad | Esc | Options |
| Backspace | Create | Home | PS button |
| F2 | profile "menu" | F8 / F12 | release / disconnect |

### Command line

```
tast2controller register        pair with the PS5
tast2controller run             connect without the settings window
tast2controller discover        search the network for a PS5
tast2controller wake | sleep    wake the PS5 or send it to rest mode
tast2controller status          on or in rest mode?
tast2controller keys            key names for the config
tast2controller update [--check]
```

The config is `tast2controller.toml` next to the EXE or in `%APPDATA%\tast2controller`. A commented example is in [`crates/app/config.example.toml`](crates/app/config.example.toml).

## Privacy

No account, no telemetry, no ads. Network traffic happens only when you start it:

- The Sony sign-in runs in your browser. Afterwards the program only exchanges the code from the address for your account ID.
- Pairing, connecting, waking and searching talk directly to the PS5 on your local network.
- The update check asks GitHub for the latest version and downloads the EXE only when you update.

The keys from pairing are stored only in your local config. Don't share them. More under [Security](SECURITY.md).

## Limits

- Input only. Video and sound still go from the PS5 to the TV. The console sends a video stream anyway; the program asks for the smallest one and discards it.
- The mouse is turned into stick movement. That feels better than keys alone, but not like a real mouse on a PC.
- Gyro aiming as a mouse target is experimental.
- One PS5 and one connection at a time.

## Development

Rust for protocol, input and interface ([Rune](https://github.com/anomalyco/rune), with its own Rust version in `gui/`).

| Path | Contents |
|---|---|
| `crates/core` | Remote Play protocol, pairing, controller state (platform independent, tested on Linux) |
| `crates/input` | Mouse engine: curve, radial anti-deadzone, ADS, smoothing |
| `crates/app` | Config, key mapping, templates, PSN sign-in, Windows input (Raw Input), tray, updater, command line |
| `gui` | The `tast2controller` program: Rune window, its own workspace |

```sh
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
cd gui && cargo build --release
```

Before a commit: `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`. New dependencies need a license that fits AGPL-3.0.

The website is in `site`. The "Pages" workflow publishes it when `site` or the screenshots change on `main`.

Screenshots for the README (works on Linux too, with demo data; scenes `start`, `setup`, `keys`, `mouse`, `sheet`, `live`, `settings`):

```sh
cd gui && cargo run --release -- --scene start --snap ../assets/screenshots/start.png --theme dark
```

### Versions

Raise the version in `Cargo.toml` and `gui/Cargo.toml`, rewrite `.github/release-notes.md`, then start the "Release" workflow with the matching tag (e.g. `v0.3.0`). It stops if tag and version don't match.

The logo is in `assets/icon/` (SVG as the source, ICO for the EXE, PNG for the window and docs).

## License and origin

[AGPL-3.0-only](LICENSE). The protocol core comes from [chiaki-controller](https://github.com/Acidream/chiaki-controller) and is based on chiaki-ng, see [`NOTICE`](NOTICE). Not affiliated with Sony. PlayStation, PS5 and DualSense are trademarks of Sony Interactive Entertainment.
