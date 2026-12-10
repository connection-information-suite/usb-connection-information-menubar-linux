//! User preferences, stored as JSON in
//! `$XDG_CONFIG_HOME/usb-connection-information/settings.json`.
//! Missing or unknown keys fall back to the defaults below.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

const APP_DIR: &str = "usb-connection-information";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// A plain top-bar icon matching the desktop's own, instead of the colored one.
    pub monochrome_icon: bool,

    // Details shown for each device.
    pub show_speed: bool,
    pub show_power: bool,
    pub show_version: bool,
    pub show_serial: bool,
    pub show_drives: bool,
    pub show_vendor: bool,
    /// "ID: 0781:5583"
    pub show_ids: bool,
    /// The hub a device is plugged into.
    pub show_parent_hub: bool,
    pub show_port: bool,

    /// List hubs as devices of their own.
    pub show_hubs: bool,
    /// One row with a count for identical devices.
    pub group_identical: bool,
    /// "480 Mbps (High Speed)" instead of "480 Mbps".
    pub long_speed_names: bool,
    /// The fastest port speed this computer offers, at the top of the menu.
    pub show_fastest_port: bool,

    pub copy_on_click: bool,
    /// Copy "Speed: 5 Gbps" rather than just "5 Gbps".
    pub copy_with_label: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            monochrome_icon: false,
            show_speed: true,
            show_power: true,
            show_version: true,
            show_serial: true,
            show_drives: true,
            show_vendor: true,
            show_ids: true,
            show_parent_hub: false,
            show_port: false,
            show_hubs: false,
            group_identical: true,
            long_speed_names: false,
            show_fastest_port: false,
            copy_on_click: true,
            copy_with_label: false,
        }
    }
}

pub fn config_dir() -> Option<PathBuf> {
    match std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
        Some(dir) => Some(PathBuf::from(dir)),
        None => std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")),
    }
}

fn settings_path() -> Option<PathBuf> {
    Some(config_dir()?.join(APP_DIR).join("settings.json"))
}

#[cfg_attr(feature = "window", allow(dead_code))]
pub fn path_for_display() -> String {
    settings_path()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "settings.json".into())
}

/// When the settings file last changed, so the tray can pick up edits made
/// in the settings window (a separate process).
pub fn modified() -> Option<std::time::SystemTime> {
    fs::metadata(settings_path()?).ok()?.modified().ok()
}

/// One switch in the settings window.
pub struct SettingOption {
    pub title: &'static str,
    pub help: &'static str,
    pub field: fn(&mut Settings) -> &mut bool,
}

pub struct Section {
    pub title: &'static str,
    pub description: &'static str,
    pub options: &'static [SettingOption],
}

/// Every setting, grouped and explained, in the order the window shows them.
pub const SECTIONS: &[Section] = &[
    Section {
        title: "Appearance",
        description: "",
        options: &[SettingOption {
            title: "Monochrome Icon",
            help: "Use a plain USB symbol that matches the other icons in the top bar, \
                   instead of the colored drive icon. It follows the light or dark panel.",
            field: |s| &mut s.monochrome_icon,
        }],
    },
    Section {
        title: "Device Details",
        description: "What's listed when you open a device in the menu.",
        options: &[
            SettingOption {
                title: "Vendor",
                help: "The company that made the device, as the device itself reports it.",
                field: |s| &mut s.show_vendor,
            },
            SettingOption {
                title: "Speed",
                help: "The speed the device is connected at right now. A USB 3 drive showing 480 Mbps \
                       is running at USB 2 speed, usually because of the cable, a hub or the port.",
                field: |s| &mut s.show_speed,
            },
            SettingOption {
                title: "USB Version",
                help: "The USB version the device says it supports. This is what it's capable of, \
                       not the speed it's running at.",
                field: |s| &mut s.show_version,
            },
            SettingOption {
                title: "Power",
                help: "The most power the device asks the port for. Devices with their own power \
                       supply often ask for little or none.",
                field: |s| &mut s.show_power,
            },
            SettingOption {
                title: "Vendor and Product ID",
                help: "The hex code (vendor:product) that identifies the exact model. Handy for \
                       looking up drivers or writing udev rules.",
                field: |s| &mut s.show_ids,
            },
            SettingOption {
                title: "Serial Number",
                help: "The device's own serial number, when it has one. Useful for telling identical \
                       devices apart.",
                field: |s| &mut s.show_serial,
            },
            SettingOption {
                title: "Drives",
                help: "Where a storage device's partitions are mounted.",
                field: |s| &mut s.show_drives,
            },
            SettingOption {
                title: "Connected Hub",
                help: "The hub, dock or monitor the device is plugged into. Not shown when it's \
                       plugged straight into the computer.",
                field: |s| &mut s.show_parent_hub,
            },
            SettingOption {
                title: "Port",
                help: "The port number on the computer or hub. USB-C and built-in ports are marked \
                       when the computer reports them.",
                field: |s| &mut s.show_port,
            },
        ],
    },
    Section {
        title: "Device List",
        description: "Which devices appear in the menu, and how.",
        options: &[
            SettingOption {
                title: "List Hubs",
                help: "Show USB hubs as devices of their own, including the hubs built into docks, \
                       monitors and keyboards.",
                field: |s| &mut s.show_hubs,
            },
            SettingOption {
                title: "Combine Identical Devices",
                help: "Show identical devices on one line with a count, like \u{201C}Flash Drive (\u{00D7}2)\u{201D}. \
                       Devices running at different speeds are always listed separately.",
                field: |s| &mut s.group_identical,
            },
            SettingOption {
                title: "Speed Names",
                help: "Add USB's name for each speed: Full and High Speed for USB 1 and 2, \
                       SuperSpeed for USB 3.",
                field: |s| &mut s.long_speed_names,
            },
            SettingOption {
                title: "Fastest Port",
                help: "Show the fastest speed any USB port on this computer supports, at the top of \
                       the menu.",
                field: |s| &mut s.show_fastest_port,
            },
        ],
    },
    Section {
        title: "Copying",
        description: "",
        options: &[
            SettingOption {
                title: "Click to Copy",
                help: "Click a detail in the menu to copy it. Needs wl-clipboard (Wayland) or xclip \
                       (X11) to be installed.",
                field: |s| &mut s.copy_on_click,
            },
            SettingOption {
                title: "Include Label",
                help: "Copy \u{201C}Speed: 5 Gbps\u{201D} instead of just \u{201C}5 Gbps\u{201D}.",
                field: |s| &mut s.copy_with_label,
            },
        ],
    },
];

impl Settings {
    pub fn load() -> Self {
        settings_path()
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(path) = settings_path() else { return };
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        match serde_json::to_string_pretty(self) {
            Ok(json) => {
                // Write-then-rename so a crash mid-write can't leave a torn file.
                let tmp = path.with_extension("json.tmp");
                if fs::write(&tmp, json).is_ok() {
                    let _ = fs::rename(&tmp, &path);
                }
            }
            Err(e) => eprintln!("Could not save settings: {e}"),
        }
    }
}

/// "Launch at Login" via an XDG autostart entry, honoured by GNOME, KDE,
/// XFCE, Cinnamon, MATE and most other desktops.
pub mod autostart {
    use super::*;

    fn entry_path() -> Option<PathBuf> {
        Some(
            config_dir()?
                .join("autostart")
                .join(format!("{APP_DIR}.desktop")),
        )
    }

    pub fn is_enabled() -> bool {
        entry_path().is_some_and(|p| p.exists())
    }

    /// Returns the resulting state.
    pub fn set_enabled(enabled: bool) -> bool {
        let Some(path) = entry_path() else {
            return false;
        };
        if enabled {
            let exec = std::env::current_exe()
                .ok()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_else(|| APP_DIR.to_string());
            let entry = format!(
                "[Desktop Entry]\nType=Application\nName=USB Connection Information\n\
                 Comment=Show connected USB devices in the system tray\n\
                 Exec=\"{exec}\"\nIcon=drive-removable-media-usb\nTerminal=false\n\
                 X-GNOME-Autostart-enabled=true\n"
            );
            if let Some(dir) = path.parent() {
                let _ = fs::create_dir_all(dir);
            }
            if let Err(e) = fs::write(&path, entry) {
                eprintln!("Could not create {}: {e}", path.display());
            }
        } else {
            let _ = fs::remove_file(&path);
        }
        is_enabled()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_keys_use_defaults() {
        let s: Settings = serde_json::from_str(r#"{"show_hubs": true, "unknown": 1}"#).unwrap();
        assert!(s.show_hubs);
        assert!(s.show_speed);
        assert!(!s.show_port);
        assert!(s.group_identical);
    }

    #[test]
    fn every_setting_has_exactly_one_switch() {
        let fields = serde_json::to_value(Settings::default())
            .unwrap()
            .as_object()
            .unwrap()
            .len();
        let options: Vec<&SettingOption> = SECTIONS.iter().flat_map(|s| s.options).collect();
        assert_eq!(options.len(), fields);
        let mut flipped = std::collections::HashSet::new();
        for o in &options {
            let mut s = Settings::default();
            let v = (o.field)(&mut s);
            *v = !*v;
            assert!(
                flipped.insert(serde_json::to_string(&s).unwrap()),
                "{} reuses a field",
                o.title
            );
        }
    }
}
