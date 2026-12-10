//! Turning the scanned device list into menu rows.
//!
//! Identical devices (say, two of the same flash drive) can share one row
//! with a count. Devices only share a row when everything the menu would show
//! for them matches, so a twin that's running slower, or drawing different
//! power, always gets a row of its own.

use crate::usb::Device;

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// The first device in the group; per-device fields that differ across
    /// the group (port, parent hub) are cleared.
    pub device: Device,
    pub count: usize,
    /// Every serial number in the group, in scan order.
    pub serials: Vec<String>,
}

pub fn rows(devices: &[Device], show_hubs: bool, group_identical: bool) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    for d in devices.iter().filter(|d| show_hubs || !d.is_hub) {
        if group_identical {
            if let Some(row) = rows.iter_mut().find(|r| same_row(&r.device, d)) {
                row.count += 1;
                row.serials.extend(d.serial.clone());
                row.device.mounts.extend(d.mounts.iter().cloned());
                if row.device.port != d.port {
                    row.device.port = None;
                }
                if row.device.parent_hub != d.parent_hub {
                    row.device.parent_hub = None;
                }
                continue;
            }
        }
        rows.push(Row {
            device: d.clone(),
            count: 1,
            serials: d.serial.iter().cloned().collect(),
        });
    }
    rows
}

/// Physical devices plugged in (hubs excluded), counting grouped rows in full.
pub fn device_count(rows: &[Row]) -> usize {
    rows.iter()
        .filter(|r| !r.device.is_hub)
        .map(|r| r.count)
        .sum()
}

fn same_row(a: &Device, b: &Device) -> bool {
    a.vendor_id == b.vendor_id
        && a.product_id == b.product_id
        && a.name == b.name
        && a.is_hub == b.is_hub
        && a.speed_mbps == b.speed_mbps
        && a.usb_version == b.usb_version
        && a.max_power_ma == b.max_power_ma
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(port: &str, serial: Option<&str>, speed: f64) -> Device {
        Device {
            sysfs_name: format!("1-{port}"),
            name: "Ultra Fit".into(),
            vendor_id: 0x0781,
            product_id: 0x5583,
            vendor: Some("SanDisk".into()),
            serial: serial.map(str::to_string),
            speed_mbps: Some(speed),
            usb_version: Some("USB 3.2".into()),
            max_power_ma: Some(896),
            is_hub: false,
            controller: None,
            port: Some(port.into()),
            parent_hub: None,
            mounts: vec![format!("/media/{port}")],
        }
    }

    #[test]
    fn identical_devices_share_a_row() {
        let rows = rows(
            &[dev("1", Some("A"), 5000.0), dev("2", Some("B"), 5000.0)],
            false,
            true,
        );
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].count, 2);
        assert_eq!(rows[0].serials, ["A", "B"]);
        assert_eq!(rows[0].device.port, None, "a shared row spans two ports");
        assert_eq!(rows[0].device.mounts, ["/media/1", "/media/2"]);
        assert_eq!(device_count(&rows), 2);
    }

    #[test]
    fn slower_twin_gets_its_own_row() {
        let rows = rows(
            &[dev("1", Some("A"), 5000.0), dev("2", Some("B"), 480.0)],
            false,
            true,
        );
        assert_eq!(rows.len(), 2);
    }

    #[test]
    fn grouping_off_and_hub_filter() {
        let mut hub = dev("3", None, 5000.0);
        hub.is_hub = true;
        hub.name = "Hub".into();
        let devices = [dev("1", None, 5000.0), dev("2", None, 5000.0), hub];
        assert_eq!(rows(&devices, false, false).len(), 2);
        assert_eq!(rows(&devices, true, false).len(), 3);
        let grouped = rows(&devices, true, true);
        assert_eq!(grouped.len(), 2);
        assert_eq!(device_count(&grouped), 2, "hubs aren't counted as devices");
    }
}
