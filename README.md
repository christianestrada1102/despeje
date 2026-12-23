<div align="center">
  <h1>Despeje</h1>
  <p><strong>Native panel to see which apps take up space on your Linux system, which ones you may not be using, and remove them safely</strong></p>

  <p>
    <img src="https://img.shields.io/badge/Rust-000000?style=flat&logo=rust&logoColor=white" />
    <img src="https://img.shields.io/badge/GTK4-4A86CF?style=flat&logo=gtk&logoColor=white" />
    <img src="https://img.shields.io/badge/Arch_/_CachyOS-1793D1?style=flat&logo=archlinux&logoColor=white" />
    <img src="https://img.shields.io/badge/license-MIT-green?style=flat" />
  </p>

  <p>
    <a href="#installation">📦 Install</a> ·
    <a href="https://github.com/christianestrada1102/despeje/issues">🐛 Report Bug</a>
  </p>
</div>

---

## About

A native app that brings system packages, manually installed apps and web shortcuts into a single list. It estimates which ones have gone unused, protects what your system needs, and shows the full plan before removing anything. Nothing keeps running in the background.

> Built and maintained by **[Christian Estrada](https://github.com/christianestrada1102)** (@CodeByNas)
> Chihuahua, Mexico

Available in English and Spanish. It follows your system language, and you can switch with the **ES / EN** buttons in the panel.

---

## Key Features

| Feature | Description |
|---|---|
| 🧹 Suggestions | Apps with no activity for more than 21 days that your configuration never mentions |
| 🔒 Protected apps | System components, dependencies of other apps and your own projects cannot be removed from here |
| 📋 Plan before removal | Exact list of packages, libraries and files that will go, with sizes |
| 🗑️ Trash | Manually installed apps and data go to the trash, never deleted directly |
| 💾 Data kept separate | Sessions, settings and cache are only removed if you tick the box |
| 🌍 ES / EN | Interface, commands and installer in both languages |
| ⌨️ Terminal | Same data and actions from the command line, with JSON output |
| 🤖 Claude notes | Claude Code can review your apps and leave recommendations visible in the panel |

---

## Preview

![App list with details](docs/panel.png)

![Full plan before confirming](docs/plan.png)

---

## Tech Stack

```
Rust                     → Inventory, safety rules and commands
GTK4 + libadwaita        → Native interface
serde / serde_json       → JSON output and saved inventory
pacman                   → Package database, dry runs and removal
polkit (pkexec)          → System password prompt
Radix Icons              → SVG icons (MIT)
```

---

## Project Structure

```
despeje/
├── src/
│   ├── main.rs               # Terminal commands and panel startup
│   ├── idioma.rs             # Spanish / English selection
│   ├── motor.rs              # Inventory, sizes, usage signals and classification
│   ├── quitar.rs             # Removal plan, safety checks and uninstall
│   └── ui.rs                 # GTK4 window
├── data/
│   ├── estilo.css            # Colors and spacing
│   ├── icons/                # Radix Icons and their license
│   └── dev.codebynas.*       # App icon and launcher entry
├── docs/                     # Screenshots
├── instalar.sh               # Builds and installs for your user
└── README.md
```

---

## How It Decides

Linux does not record when you last opened an app. Usage is an **estimate** based on these signals:

| Signal | Source |
|---|---|
| Activity | Most recent date in the app's config, cache and data folders |
| Terminal | fish history |
| Open now | Running processes |
| Configuration | Mentions in Hyprland, Waybar, user services and `~/.local/bin` |
| Default app | File types and links in `mimeapps.list` |

If it finds no trace of use, it does not suggest the app: its data could be stored under another name.

## How It Removes

1. Reads the system again and stops if the app is open or protected.
2. Simulates the removal with `pacman -Rs --print` and shows everything that would go.
3. Asks for your password and removes the packages.
4. Moves the files of manually installed apps to the trash, plus their data if you asked for it.

Every operation is logged in `~/.local/state/despeje/historial.jsonl`.

> **Read the full list before confirming.** One of your scripts may use a library without pacman knowing. If you don't recognize something, leave it.

---

## Installation

### Prerequisites

- CachyOS, Arch or another `pacman`-based derivative
- A polkit agent for the password prompt (Omarchy, GNOME and Plasma already include one)

### Setup

```bash
# Clone
git clone https://github.com/christianestrada1102/despeje.git
cd despeje

# Build and install (no sudo; installs Rust and GTK4 if missing)
./instalar.sh
```

The first build takes about two minutes. Then look for **Despeje** in your launcher.

To update: `git pull && ./instalar.sh`

### Uninstall

```bash
rm ~/.local/bin/despeje \
   ~/.local/share/applications/dev.codebynas.Despeje.desktop \
   ~/.local/share/icons/hicolor/scalable/apps/dev.codebynas.Despeje.svg
```

---

## Commands

| Command | Description |
|---|---|
| `despeje` | Opens the panel |
| `despeje list [--suggested] [--json]` | Lists apps with size and classification |
| `despeje show ID` | Shows the details of an app |
| `despeje recommend ID "reason"` | Leaves a note visible in the panel |
| `despeje remove ID... [--with-data]` | Shows the removal plan without touching anything |
| `despeje remove ID... --confirm` | Runs the plan |
| `despeje language es\|en` | Changes the language |

The Spanish names (`lista`, `ver`, `recomendar`, `quitar`) work too. In the panel, `Ctrl+F` searches and `Ctrl+R` scans again.

---

## License

```
MIT License
Copyright (c) 2026 CodeByNas
```

See the full [LICENSE](LICENSE) file for details.

---

## Author

**Christian Estrada**
Chihuahua, Mexico

[![LinkedIn](https://img.shields.io/badge/LinkedIn-000000?style=for-the-badge&logo=linkedin&logoColor=white)](https://www.linkedin.com/in/christian-estrada-a59130386/)
[![GitHub](https://img.shields.io/badge/GitHub-100000?style=for-the-badge&logo=github&logoColor=white)](https://github.com/christianestrada1102)
[![X](https://img.shields.io/badge/X-000000?style=for-the-badge&logo=x&logoColor=white)](https://x.com/CodeByNas)

---

<div align="center">
  <p><sub>© 2026 CodeByNas · MIT License</sub></p>
</div>
