# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [2.0.0] - 2026-12-09

### Changed
- Rewritten in Rust as a single native binary; Python, PyGObject, GTK 3 and AppIndicator are no longer needed
- Device information is read directly from the kernel (`/sys`) instead of the `usb-devices` command, so `usbutils` is no longer needed
- The tray icon uses the StatusNotifierItem D-Bus protocol directly

### Added
- Settings window (GTK 4 and libadwaita) with an explanation for every option
- Optional details: vendor and product ID, mounted drives, connected hub and port
- Combine identical devices into one line, show USB speed names, and show the fastest port on the computer
- Click any detail to copy it, or copy all of a device's details
- Optional monochrome icon that matches the other top-bar icons
- Start at login
- `--list` prints the connected devices; `--settings` opens the settings window
- GitHub Actions builds `.deb` packages for amd64 and arm64 and publishes them on tagged releases

### Removed
- The Python implementation and its tooling (uv, pytest, ruff, black, pre-commit)

## [1.1.0] - 2025-09-17

### Changed
- Modernized build system to use `pyproject.toml` instead of `setup.py`
- Switched to `uv` for faster, more reliable Python package management
- Replaced manual test verification script with automated pre-commit hooks

### Added
- Pre-commit hooks for automated code quality checks
- Ruff linter for enhanced Python code analysis
- Black code formatter for consistent code style
- Automated code quality checks in CI pipeline

## [1.0.0] - 2025-08-06

### Added
- Initial release of USB Device Monitor
- System tray application for monitoring USB devices
- Real-time device detection and information display
- Support for both AyatanaAppIndicator3 and AppIndicator3
- Cross-platform compatibility for Linux systems
- GUI wrapper for the `usb-devices` command
- Detailed device information including manufacturer, product name, serial number, USB version, speed, and power consumption
- Debian package support
- Comprehensive documentation and installation instructions

### Technical Details
- Built with Python 3.8+ and GTK3
- Uses PyGObject for GTK bindings
- AppIndicator3/AyatanaAppIndicator3 for system tray integration
- `usbutils` package integration for device information parsing
