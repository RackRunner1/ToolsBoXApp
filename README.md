# ToolsBoXApp
A project by the ToolsBoXCompany.

---

<img width="1490" height="888" alt="image" src="https://github.com/user-attachments/assets/1d64c11e-c446-4454-87cf-04abb632b2b9" />

---

ToolsBoXApp brings **ToolsBoXMachine** to your desktop as a real app.
It runs **locally on your computer**, so once it is installed you can use
all your tools **without an internet connection**.

The content is **refreshed every day** from ToolsBoXMachine, so you always
have the latest version of every tool. Just run `tbxa update` and you are
up to date.

## Compatibility

- ✅ Debian, Ubuntu and derivatives (`.deb` package)
- ✅ Fedora, Red Hat and derivatives (`.rpm` package)
- ✅ Arch Linux and derivatives (`.pkg.tar.zst` package & AUR `toolsboxapp-bin`)
- ✅ Any other Linux distribution (`.AppImage`, portable, no installation needed)
- ✅ Windows (`-setup.exe` installer)

## Installation

### Option 1: Automatic (recommended)

Open a terminal and run:

```sh
curl -fsSL https://get.tbxm.org | bash
```

The script detects your distribution and installs the right package for you.

### Option 2: Arch Linux (AUR)

```sh
yay -S toolsboxapp-bin
# or
paru -S toolsboxapp-bin
```

### Option 3: Windows

1. Download the `-setup.exe` installer from the
   [latest release](https://github.com/RackRunner1/ToolsBoXApp/releases/latest).
2. Run it and follow the instructions.

### Option 4: Manual

1. Download the package for your system from the
   [latest release](https://github.com/RackRunner1/ToolsBoXApp/releases/latest):
   the `.deb` file for Debian/Ubuntu, the `.rpm` file for Fedora/Red Hat,
   the `.pkg.tar.zst` file for Arch Linux, the `.AppImage` file for any other
   Linux distribution, or the `-setup.exe` file for Windows.
2. Install it:
   - Debian/Ubuntu: `sudo apt install ./<file>.deb`
   - Fedora/Red Hat: `sudo dnf install ./<file>.rpm`
   - Arch Linux: `sudo pacman -U ./<file>.pkg.tar.zst`
   - Other Linux: `chmod +x ./<file>.AppImage`, then run `./<file>.AppImage`
   - Windows: run the `-setup.exe` installer

## Update & uninstall

`tbxa` and `tbxm` are the same command (alias):

- Update: `tbxa update` (or `tbxm update`)
- Uninstall: `tbxa uninstall` (or `tbxm uninstall`)

## Getting Help and Contributing

| Topic | Where |
| --- | --- |
| Ideas | [GitHub Discussions](https://github.com/RackRunner1/ToolsBoXMachine/discussions) on `RackRunner1/ToolsBoXMachine` |
| Help and other questions | [GitHub Discussions](https://github.com/RackRunner1/ToolsBoXMachine/discussions) on `RackRunner1/ToolsBoXMachine` |
| Bugs | [Issues](https://github.com/RackRunner1/ToolsBoXApp/issues) on `RackRunner1/ToolsBoXApp` |
| Fixes and features | [Pull requests](https://github.com/RackRunner1/ToolsBoXApp/pulls) on `RackRunner1/ToolsBoXApp` |
| Security reports | Email [security@tbxm.org](mailto:security@tbxm.org) or use the [Security tab](https://github.com/RackRunner1/ToolsBoXApp/security) of `RackRunner1/ToolsBoXApp` |

## Contributing

Please read [CONTRIBUTING.md](CONTRIBUTING.md) for development setup, required
checks, and pull request guidelines. By participating in this project, you agree
to follow the [Code of Conduct](CODE_OF_CONDUCT.md).

