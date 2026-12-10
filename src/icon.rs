//! The tray icon. Two styles:
//! - colored: the icon theme's own `drive-removable-media-usb`;
//! - monochrome: our symbolic USB mark, drawn to sit with the other top-bar
//!   icons. Its name ends in `-symbolic`, so the desktop recolors it to match
//!   the panel (light or dark).
//!
//! The SVG is built into the binary and written to a private icon folder on
//! first use, whose path the tray hands to the desktop (`IconThemePath`) only
//! while the monochrome icon is in use: GNOME's AppIndicator extension then
//! searches *only* that folder, so advertising it would hide the colored
//! icon, which lives in the system theme. The SVG sits at the folder's top
//! level, where an icon theme lookup always finds unthemed icons, and again
//! in a minimal hicolor theme for hosts that only search themes.

use std::fs;
use std::path::PathBuf;

pub const COLORED: &str = "drive-removable-media-usb";
pub const MONOCHROME: &str = "usb-connection-information-symbolic";

const SVG: &str = include_str!("../assets/usb-connection-information-symbolic.svg");

/// Writes the symbolic icon (if missing or outdated) and returns the theme
/// folder to advertise, or None if it couldn't be written.
pub fn install() -> Option<PathBuf> {
    let base = match std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from(std::env::var_os("HOME")?).join(".local/share"),
    };
    let root = base.join("usb-connection-information/icons");
    let name = format!("{MONOCHROME}.svg");
    let theme = root.join("hicolor");
    write_if_changed(&root.join(&name), SVG)?;
    write_if_changed(&theme.join("scalable/status").join(&name), SVG)?;
    write_if_changed(&theme.join("index.theme"), INDEX_THEME)?;
    Some(root)
}

const INDEX_THEME: &str = "[Icon Theme]\nName=Hicolor\nDirectories=scalable/status\n\n\
[scalable/status]\nSize=16\nMinSize=8\nMaxSize=512\nType=Scalable\nContext=Status\n";

fn write_if_changed(path: &std::path::Path, contents: &str) -> Option<()> {
    if fs::read_to_string(path).ok().as_deref() != Some(contents) {
        fs::create_dir_all(path.parent()?).ok()?;
        fs::write(path, contents).ok()?;
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installs_into_a_theme_folder() {
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("XDG_DATA_HOME", dir.path());
        let root = install().unwrap();
        for svg in [
            "usb-connection-information-symbolic.svg",
            "hicolor/scalable/status/usb-connection-information-symbolic.svg",
        ] {
            assert_eq!(fs::read_to_string(root.join(svg)).unwrap(), SVG);
        }
        assert!(root.join("hicolor/index.theme").exists());
        assert!(
            SVG.contains("<svg") && !SVG.contains("stroke"),
            "symbolic icons must be fill-only"
        );
    }
}
