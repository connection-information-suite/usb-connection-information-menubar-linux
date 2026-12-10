# Contributing to USB Connection Information

Thank you for your interest in contributing to USB Connection Information! This document provides guidelines and information for contributors.

## Getting Started

1. Fork the repository
2. Clone your fork locally
3. Create a feature branch: `git checkout -b feature/your-feature-name`
4. Make your changes
5. Test your changes thoroughly
6. Commit your changes with a descriptive commit message
7. Push to your fork and submit a pull request

## Development Setup

### Prerequisites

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

### Building and running

```bash
git clone https://github.com/connection-information-suite/usb-connection-information-menubar-linux.git
cd usb-connection-information-menubar-linux
cargo run                  # the tray app
cargo run -- --settings    # the settings window
cargo run -- --list        # print the connected devices
```

## Code Style

- Format with `cargo fmt`.
- Keep `cargo clippy --all-targets -- -D warnings` free of warnings.
- Use meaningful names, keep functions focused, and comment anything non-obvious.
- New settings go in `SECTIONS` in `src/settings.rs`, with a short explanation for the settings window.

## Testing

Before submitting a pull request, please:

1. Run the tests: `cargo test` (and `cargo test --no-default-features`, which skips the GTK settings window)
2. Test the application on different Linux distributions and desktops if possible
3. Plug in and remove USB devices and check the menu updates
4. Check the tray icon and menu, and the settings window
5. Ensure the application starts and quits cleanly

GitHub Actions runs formatting, Clippy and the tests on every pull request, and builds the `.deb` packages.

## Commit Messages

Use clear, descriptive commit messages:

- Use the present tense ("Add feature" not "Added feature")
- Use the imperative mood ("Move cursor to..." not "Moves cursor to...")
- Limit the first line to 72 characters or less
- Reference issues and pull requests after the first line

Example:
```
Add support for USB 3.2 devices

- Update device parsing to handle new USB 3.2 speed indicators
- Add fallback parsing for devices without speed information
- Fix issue with power consumption calculation

Closes #123
```

## Pull Request Guidelines

1. **Title**: Use a clear, descriptive title
2. **Description**: Explain what the PR does and why
3. **Testing**: Describe how you tested the changes
4. **Screenshots**: Include screenshots for UI changes
5. **Related Issues**: Link to any related issues

## Reporting Issues

When reporting issues, please include:

1. **Operating System**: Distribution and version
2. **App Version**: from the package, or `git rev-parse --short HEAD` if built from source
3. **Desktop Environment**: GNOME, KDE Plasma, etc., and Wayland or X11
4. **Device List**: the output of `usb-connection-information --list`, if relevant
5. **Steps to Reproduce**: Clear, step-by-step instructions
6. **Expected Behavior**: What you expected to happen
7. **Actual Behavior**: What actually happened
8. **Error Messages**: Any error messages or logs
9. **Screenshots**: If applicable

## Feature Requests

When requesting features, please:

1. Describe the feature in detail
2. Explain why it would be useful
3. Provide examples of how it would work
4. Consider implementation complexity

## Code of Conduct

This project is committed to providing a welcoming and inclusive environment for all contributors. Please be respectful and considerate in all interactions.

## License

By contributing to this project, you agree that your contributions will be licensed under the MIT License.

## Questions?

If you have questions about contributing, please:

1. Check the existing issues and discussions
2. Create a new discussion for general questions
3. Open an issue for specific problems
4. Contact the maintainer at dan@usbconnectioninformation.com

Thank you for contributing to USB Connection Information!
