# USB Connection Information

A small system tray app that lists the USB devices connected to your computer, with the details that matter: how fast each one is actually connected, which USB version it supports, how much power it draws, and which hub and port it's plugged into.

Built to bring the [USB Connection Information](https://apps.apple.com/app/id6747853674) Mac app to Linux.

## Features

- **Live device list**: devices appear and disappear as you plug them in and out.
- **Per-device details**: vendor, link speed, USB version, power draw, vendor and product ID, serial number, mounted drives, and the hub and port it uses.
- **Spot slow connections**: see when a USB 3 drive is stuck at 480 Mbps, and the fastest speed any port on this computer supports.
- **Click to copy**: click any detail to copy it, or copy all of a device's details at once.
- **Settings window**: choose what the menu shows, each option explained.
- **Monochrome icon**: optionally match the other icons in the top bar.
- **Start at login** from the settings window.
- **Lightweight**: one native binary that reads device information straight from the kernel (`/sys`); no `usbutils` or Python needed.

## Installation

### From a Debian package (.deb)

Download the latest `.deb` for your machine (`amd64` for most PCs, `arm64` for ARM) from the [releases page](https://github.com/connection-information-suite/usb-connection-information-menubar-linux/releases), then install it:

```bash
sudo apt install ./usb-connection-information_*.deb
```

The packages are built on Ubuntu 24.04 and work on Ubuntu 24.04 or newer and Debian 13 or newer.

### From source

Install Rust from [rustup.rs](https://rustup.rs), then the GTK 4 and libadwaita development files used by the settings window:

**Ubuntu/Debian:**
```bash
sudo apt install build-essential pkg-config libgtk-4-dev libadwaita-1-dev
```

**Arch Linux:**
```bash
sudo pacman -S base-devel gtk4 libadwaita
```

**Fedora:**
```bash
sudo dnf install gcc pkgconf-pkg-config gtk4-devel libadwaita-devel
```

Then build and run:

```bash
git clone https://github.com/connection-information-suite/usb-connection-information-menubar-linux.git
cd usb-connection-information-menubar-linux
cargo build --release
./target/release/usb-connection-information
```

To build your own `.deb` instead:

```bash
sudo apt install debhelper
dpkg-buildpackage -b -us -uc
```

## Usage

Run `usb-connection-information`, or open **USB Connection Information** from your applications menu. The USB icon appears in the top bar or system tray; click it to see your devices, then hover a device for its details.

Choose **Settings…** in the menu to pick which details are shown, combine identical devices, turn on click-to-copy, switch to the monochrome icon, or start the app at login.

Command-line options:

| Option | What it does |
| --- | --- |
| `--settings` | Opens the settings window. |
| `--list` | Prints the connected devices to the terminal and exits. |

### Common issues

**The icon doesn't appear in the top bar (GNOME)**
GNOME needs the AppIndicator extension to show tray icons. Ubuntu includes it; on other distributions install it:
```bash
sudo apt install gnome-shell-extension-appindicator   # Debian
sudo dnf install gnome-shell-extension-appindicator   # Fedora
```
Then log out and back in. KDE Plasma and most other desktops show tray icons without extra setup.

**Clicking a detail doesn't copy it**
Copying uses `wl-copy` on Wayland, or `xclip` or `xsel` on X11:
```bash
sudo apt install wl-clipboard xclip
```

**A device's name shows as numbers**
Names for devices that don't report their own come from the `usb.ids` database. Install it with `sudo apt install usb.ids` on Debian and Ubuntu, or `hwdata` on Fedora and Arch.

To check what the app sees, run `usb-connection-information --list`.

## Development

```bash
cargo test                          # all tests
cargo test --no-default-features    # without the GTK settings window (builds anywhere, macOS included)
cargo fmt
cargo clippy --all-targets -- -D warnings
```

The source is in `src/`: `usb/` reads devices from sysfs, `tray.rs` builds the menu, `settings_window.rs` is the GTK 4 settings window, and `settings.rs` holds the options and their explanations. GitHub Actions runs these checks on every push and builds `.deb` packages; pushing a `v*` tag publishes them as a release.

See [CONTRIBUTING.md](CONTRIBUTING.md) for how to contribute.

## License

This project is licensed under the MIT License; see the [LICENSE](LICENSE) file for details.

## Support

- **Issues**: report bugs and request features on [GitHub Issues](https://github.com/connection-information-suite/usb-connection-information-menubar-linux/issues)
- **Discussions**: join discussions on [GitHub Discussions](https://github.com/connection-information-suite/usb-connection-information-menubar-linux/discussions)
- **Email**: contact the maintainer at support@usbconnectioninformation.com

## Acknowledgments

- Built with Rust, [ksni](https://crates.io/crates/ksni) for the tray icon, and GTK 4 with libadwaita for the settings window
- Device names from the [Linux USB ID Repository](http://www.linux-usb.org/usb-ids.html)
