# Soplos Panel 3.0

![Version](https://img.shields.io/badge/version-3.0.0--4-blue)
![License](https://img.shields.io/badge/license-GPL--3.0--or--later-green)
![Platform](https://img.shields.io/badge/platform-Linux-lightgrey)
![Tauri](https://img.shields.io/badge/Tauri-2-orange)
![Rust](https://img.shields.io/badge/Rust-1.80+-orange)
![Svelte](https://img.shields.io/badge/Svelte-4-red)

The catalog of the applications of Soplos Linux: what each one looks like, what it is for, and a button to install it. For Tyron (Xfce), Tyson (Plasma) and Boro (GNOME).

## Screenshots

| | |
|---|---|
| ![Catalog](src-tauri/resources/screenshots/screenshot01.png) **Catalog**: every application of Soplos | ![Application sheet](src-tauri/resources/screenshots/screenshot02.png) **Application sheet**: screenshots and what it is for |
| ![System](src-tauri/resources/screenshots/screenshot03.png) **System**: tools to manage and maintain the system | ![Customize](src-tauri/resources/screenshots/screenshot04.png) **Customize**: the tools of each desktop |
| ![Boot](src-tauri/resources/screenshots/screenshot05.png) **Boot**: the editors of GRUB, Limine and systemd-boot | ![Developers](src-tauri/resources/screenshots/screenshot06.png) **Developers**: ISO and repository tools |
| ![Live ISO](src-tauri/resources/screenshots/screenshot07.png) **Live ISO**: the installer and the live welcome | |

## The applications

| Category | Applications | Where they can be installed |
|---|---|---|
| System | Store, Welcome, Kernel Installer, Repo Selector, System Service, Sys Cleaner, AppImage Manager, WebApp Manager, Gaming Panel, Terminal | Everywhere |
| Customize | Plymouth Manager | Everywhere |
| Customize | Theme Manager / Look Manager / Layout Switcher | Xfce / Plasma / GNOME |
| Customize | Sway Ricing, Sway Settings | Sway |
| Boot | GRUB Editor / Limine Editor / systemd-boot Editor | The boot loader in use |
| Developers | ISO Builder, Repo Manager | Everywhere |
| Live ISO | Linux Installer, Welcome Live | A live session |

## Features

- **Catalog**: cards of the same size for every application, by category and with a search box.
- **Sheet**: screenshots with thumbnails and arrows, and the full description.
- **Install, open, update and uninstall** from the same window. Install is disabled, with the reason, where the application does not fit or no repository has it.
- **Update list**: runs `apt-get update`.

## Installation

```bash
sudo apt install soplos-panel
```

## Safety

The window never runs as root. A Polkit-gated helper (`src-tauri/src/commands/privileged.rs`) accepts only three operations (install, remove, update the list) and only for the applications of the catalog. Installing never removes anything, and removing an application is refused if apt would take anything else with it.

## The data

`src/lib/catalog.json` holds the name, texts in 8 languages, package, desktop, boot loader and screenshot captions of each application, taken from the AppStream metainfo of each project. Icons are in `public/assets/apps/` and screenshots in `public/assets/shots/`. It is a copy: after a project changes its metainfo or screenshots, run `python3 -I tools/catalog.py` and package again.

## Keyboard shortcuts

| Shortcut | Action |
|---|---|
| F1 | Open About dialog |
| Ctrl+Q | Quit application |
| Ctrl+Tab / Ctrl+Shift+Tab | Next / previous category |
| Escape | Close the application sheet |
| Left / Right | Previous / next screenshot |

## Documentation

```bash
man soplos-panel
```

## Languages

English, Español, Deutsch, Français, Italiano, Português, Română and Русский. It starts in the system language and falls back to English.

## Building

```bash
npm install
npm run tauri dev      # development
./package.sh           # builds the .deb and moves it to ~/Descargas/SoplosApps
```

## License

Copyright © 2026 Sergi Perich <info@soploslinux.com>. Published under the GPL-3.0-or-later license. See `LICENSE`.
