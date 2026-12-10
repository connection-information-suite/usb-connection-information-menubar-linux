//! The tray icon and its menu, over the StatusNotifierItem D-Bus protocol
//! (what AppIndicator speaks; shown natively by KDE, XFCE, Cinnamon and
//! Budgie, and by GNOME with the AppIndicator extension Ubuntu ships).
//!
//! Layout, as in the original Python app: one entry per device, opening a
//! submenu of its details. Clicking a detail copies it.

use crate::clipboard;
use crate::group::{self, Row};
use crate::icon;
use crate::settings::Settings;
use crate::usb::{device, Device};
use ksni::menu::{StandardItem, SubMenu};
use ksni::{MenuItem, ToolTip};

pub struct UsbTray {
    pub devices: Vec<Device>,
    /// Fastest root-hub link, in Mbps.
    pub fastest_port_mbps: Option<f64>,
    pub settings: Settings,
    /// Folder holding our symbolic icon, for the desktop to search.
    pub icon_theme_path: String,
}

impl UsbTray {
    pub fn new(devices: Vec<Device>, fastest_port_mbps: Option<f64>) -> Self {
        UsbTray {
            devices,
            fastest_port_mbps,
            settings: Settings::load(),
            icon_theme_path: icon::install()
                .map(|p| p.display().to_string())
                .unwrap_or_default(),
        }
    }

    fn rows(&self) -> Vec<Row> {
        group::rows(
            &self.devices,
            self.settings.show_hubs,
            self.settings.group_identical,
        )
    }

    /// (label, value) pairs for one row, in menu order, per the settings.
    fn details(&self, row: &Row) -> Vec<(&'static str, String)> {
        let s = &self.settings;
        let d = &row.device;
        let mut out = Vec::new();
        if s.show_vendor {
            if let Some(v) = &d.vendor {
                out.push(("Vendor", v.clone()));
            }
        }
        if s.show_speed {
            if let Some(speed) = d.speed_label(s.long_speed_names) {
                out.push(("Speed", speed));
            }
        }
        if s.show_version {
            if let Some(v) = &d.usb_version {
                out.push(("Version", v.clone()));
            }
        }
        if s.show_power {
            if let Some(p) = d.power_label() {
                out.push(("Power", p));
            }
        }
        if s.show_ids {
            out.push(("ID", d.vid_pid()));
        }
        if s.show_serial && !row.serials.is_empty() {
            let label = if row.serials.len() > 1 {
                "Serials"
            } else {
                "Serial"
            };
            out.push((label, row.serials.join(", ")));
        }
        if s.show_drives {
            for m in &d.mounts {
                out.push(("Drive", m.clone()));
            }
        }
        if s.show_parent_hub {
            if let Some(h) = &d.parent_hub {
                out.push(("Hub", h.clone()));
            }
        }
        if s.show_port {
            if let Some(p) = &d.port {
                out.push(("Port", p.clone()));
            }
        }
        out
    }

    fn device_entry(&self, row: &Row) -> MenuItem<Self> {
        let title = if row.count > 1 {
            format!("{} (\u{00D7}{})", row.device.name, row.count)
        } else {
            row.device.name.clone()
        };
        let details = self.details(row);
        let mut submenu: Vec<MenuItem<Self>> = details
            .iter()
            .map(|(label, value)| {
                let copied = if self.settings.copy_with_label {
                    format!("{label}: {value}")
                } else {
                    value.clone()
                };
                self.copy_item(&format!("{label}: {value}"), copied)
            })
            .collect();
        if self.settings.copy_on_click && !details.is_empty() {
            let all = std::iter::once(row.device.name.clone())
                .chain(details.iter().map(|(l, v)| format!("{l}: {v}")))
                .collect::<Vec<_>>()
                .join("\n");
            submenu.push(MenuItem::Separator);
            submenu.push(self.copy_item("Copy All Details", all));
        }
        if submenu.is_empty() {
            return readable(&title);
        }
        SubMenu {
            label: escape(&title),
            submenu,
            ..Default::default()
        }
        .into()
    }

    /// A row that copies `text` when clicked, or does nothing if copying is
    /// off. Either way it stays enabled, so it isn't greyed out.
    fn copy_item(&self, label: &str, text: String) -> MenuItem<Self> {
        if !self.settings.copy_on_click {
            return readable(label);
        }
        StandardItem {
            label: escape(label),
            activate: Box::new(move |_: &mut Self| clipboard::copy(&text)),
            ..Default::default()
        }
        .into()
    }
}

/// Opens the settings window: this same binary with `--settings`, in its
/// own process (see `settings_window`).
fn open_settings() {
    let exe = std::env::current_exe().unwrap_or_else(|_| "usb-connection-information".into());
    match std::process::Command::new(exe).arg("--settings").spawn() {
        // Reap it when it closes so it doesn't linger as a zombie.
        Ok(mut child) => {
            std::thread::spawn(move || child.wait());
        }
        Err(e) => eprintln!("Could not open settings: {e}"),
    }
}

/// dbusmenu treats `_` as an access-key marker, so a literal underscore in a
/// device name must be doubled.
fn escape(label: &str) -> String {
    label.replace('_', "__")
}

/// A row that does nothing when clicked. It's left enabled, because menus
/// grey out disabled rows and device details should be easy to read.
fn readable(label: &str) -> MenuItem<UsbTray> {
    StandardItem {
        label: escape(label),
        ..Default::default()
    }
    .into()
}

/// A greyed-out status row, such as "No USB devices connected".
fn disabled(label: &str) -> MenuItem<UsbTray> {
    StandardItem {
        label: escape(label),
        enabled: false,
        ..Default::default()
    }
    .into()
}

impl ksni::Tray for UsbTray {
    // Left click opens the menu as well as right click.
    const MENU_ON_ACTIVATE: bool = true;

    fn id(&self) -> String {
        "usb-connection-information".into()
    }

    fn title(&self) -> String {
        "USB Connection Information".into()
    }

    fn icon_name(&self) -> String {
        // Without the installed file the symbolic name would show nothing.
        if self.settings.monochrome_icon && !self.icon_theme_path.is_empty() {
            icon::MONOCHROME.into()
        } else {
            icon::COLORED.into()
        }
    }

    fn icon_theme_path(&self) -> String {
        // Only while our own icon is in use: hosts search this path *instead
        // of* the system theme, which would lose the colored icon.
        if self.icon_name() == icon::MONOCHROME {
            self.icon_theme_path.clone()
        } else {
            String::new()
        }
    }

    fn category(&self) -> ksni::Category {
        ksni::Category::Hardware
    }

    fn tool_tip(&self) -> ToolTip {
        let description = match group::device_count(&self.rows()) {
            0 => "No USB devices".to_string(),
            1 => "1 USB device".to_string(),
            n => format!("{n} USB devices"),
        };
        ToolTip {
            title: "USB Connection Information".into(),
            description,
            ..Default::default()
        }
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let mut items: Vec<MenuItem<Self>> = Vec::new();

        if self.settings.show_fastest_port {
            // A connected device running faster than the root hubs report
            // proves the port supports at least that.
            let in_use = self.devices.iter().filter_map(|d| d.speed_mbps);
            if let Some(best) = self
                .fastest_port_mbps
                .into_iter()
                .chain(in_use)
                .reduce(f64::max)
            {
                let speed = device::speed_label(best, self.settings.long_speed_names);
                items.push(self.copy_item(&format!("Fastest port: {speed}"), speed));
                items.push(MenuItem::Separator);
            }
        }

        let rows = self.rows();
        if rows.is_empty() {
            items.push(disabled("No USB devices connected"));
        }
        items.extend(rows.iter().map(|r| self.device_entry(r)));

        items.push(MenuItem::Separator);
        items.push(
            StandardItem {
                label: "Settings\u{2026}".into(),
                icon_name: "preferences-system".into(),
                activate: Box::new(|_| open_settings()),
                ..Default::default()
            }
            .into(),
        );
        items.push(
            StandardItem {
                label: "Quit".into(),
                icon_name: "application-exit".into(),
                activate: Box::new(|_| std::process::exit(0)),
                ..Default::default()
            }
            .into(),
        );
        items
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ksni::Tray;

    fn label(item: &MenuItem<UsbTray>) -> String {
        match item {
            MenuItem::Standard(s) => s.label.clone(),
            MenuItem::SubMenu(s) => format!("{} >", s.label),
            MenuItem::Separator => "--".into(),
            _ => "?".into(),
        }
    }

    fn stick() -> Device {
        Device {
            sysfs_name: "1-2".into(),
            name: "My_Stick".into(),
            vendor_id: 0x0781,
            product_id: 0x5583,
            vendor: Some("SanDisk".into()),
            serial: Some("ABC".into()),
            speed_mbps: Some(5000.0),
            usb_version: Some("USB 3.2".into()),
            max_power_ma: Some(896),
            is_hub: false,
            controller: None,
            port: Some("2".into()),
            parent_hub: None,
            mounts: vec!["/media/stick".into()],
        }
    }

    fn tray(devices: Vec<Device>) -> UsbTray {
        UsbTray {
            devices,
            fastest_port_mbps: Some(10000.0),
            settings: Settings::default(),
            icon_theme_path: "/icons".into(),
        }
    }

    #[test]
    fn device_submenu() {
        let t = tray(vec![stick()]);
        let menu = t.menu();
        let top: Vec<String> = menu.iter().map(label).collect();
        assert_eq!(top, ["My__Stick >", "--", "Settings\u{2026}", "Quit"]);

        let MenuItem::SubMenu(sub) = &menu[0] else {
            panic!("device entry is a submenu")
        };
        let rows: Vec<String> = sub.submenu.iter().map(label).collect();
        assert_eq!(
            rows,
            [
                "Vendor: SanDisk",
                "Speed: 5 Gbps",
                "Version: USB 3.2",
                "Power: 4.5 W (896 mA)",
                "ID: 0781:5583",
                "Serial: ABC",
                "Drive: /media/stick",
                "--",
                "Copy All Details",
            ]
        );
        assert_eq!(t.tool_tip().description, "1 USB device");
    }

    #[test]
    fn details_are_never_greyed_out() {
        let mut t = tray(vec![stick()]);
        t.settings.show_fastest_port = true;
        for copy_on_click in [true, false] {
            t.settings.copy_on_click = copy_on_click;
            let menu = t.menu();
            let MenuItem::Standard(fastest) = &menu[0] else {
                panic!("fastest port row")
            };
            assert!(fastest.enabled, "copy_on_click = {copy_on_click}");
            let MenuItem::SubMenu(sub) = &menu[2] else {
                panic!("device entry is a submenu")
            };
            for item in &sub.submenu {
                if let MenuItem::Standard(row) = item {
                    assert!(row.enabled, "{} greyed out", row.label);
                }
            }
        }
    }

    #[test]
    fn fastest_port_and_empty_state() {
        let mut t = tray(vec![]);
        t.settings.show_fastest_port = true;
        let top: Vec<String> = t.menu().iter().map(label).collect();
        assert_eq!(
            top,
            [
                "Fastest port: 10 Gbps",
                "--",
                "No USB devices connected",
                "--",
                "Settings\u{2026}",
                "Quit"
            ]
        );
    }

    #[test]
    fn icon_follows_setting() {
        let mut t = tray(vec![]);
        assert_eq!(t.icon_name(), icon::COLORED);
        assert_eq!(
            t.icon_theme_path(),
            "",
            "colored icon comes from the system theme"
        );
        t.settings.monochrome_icon = true;
        assert_eq!(t.icon_name(), icon::MONOCHROME);
        assert_eq!(t.icon_theme_path(), "/icons");
        t.icon_theme_path.clear();
        assert_eq!(
            t.icon_name(),
            icon::COLORED,
            "falls back if the icon couldn't be installed"
        );
    }

    #[test]
    fn identical_devices_show_count() {
        let mut other = stick();
        other.sysfs_name = "1-3".into();
        other.serial = Some("DEF".into());
        let t = tray(vec![stick(), other]);
        assert_eq!(label(&t.menu()[0]), "My__Stick (\u{00D7}2) >");
        assert_eq!(t.tool_tip().description, "2 USB devices");
    }
}
