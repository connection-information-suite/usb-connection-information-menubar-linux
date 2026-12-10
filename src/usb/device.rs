//! One connected USB device, as read from sysfs, plus the display formatting
//! for its fields.

#[derive(Debug, Clone, PartialEq)]
pub struct Device {
    /// sysfs name, e.g. `2-1.3` (bus 2, root port 1, hub port 3). Stable for
    /// as long as the device stays in the same port.
    pub sysfs_name: String,
    pub name: String,
    pub vendor_id: u16,
    pub product_id: u16,
    /// The device's manufacturer string, else the usb.ids vendor name.
    pub vendor: Option<String>,
    pub serial: Option<String>,
    /// Negotiated link speed in Mbps (1.5, 12, 480, 5000, 10000, 20000, …).
    pub speed_mbps: Option<f64>,
    /// bcdUSB, already formatted: "USB 2.0", "USB 3.2".
    pub usb_version: Option<String>,
    /// Maximum bus current the active configuration asks for.
    pub max_power_ma: Option<u32>,
    pub is_hub: bool,
    /// The host controller the device's bus belongs to (e.g. `0000:00:14.0`).
    pub controller: Option<String>,
    /// Port on the parent hub, e.g. "3" or "3 (USB-C)".
    pub port: Option<String>,
    /// Name of the hub the device is plugged into; None on a root port.
    pub parent_hub: Option<String>,
    /// Mount points of its drives.
    pub mounts: Vec<String>,
}

impl Device {
    pub fn vid_pid(&self) -> String {
        format!("{:04x}:{:04x}", self.vendor_id, self.product_id)
    }

    pub fn speed_label(&self, long: bool) -> Option<String> {
        self.speed_mbps.map(|m| speed_label(m, long))
    }

    /// Watts at 5 V. None when the device declares no bus power.
    pub fn power_label(&self) -> Option<String> {
        let ma = self.max_power_ma.filter(|&ma| ma > 0)?;
        Some(format!("{:.1} W ({ma} mA)", ma as f64 * 5.0 / 1000.0))
    }
}

/// 480 → "480 Mbps"; with `long`, the USB-IF speed name is added:
/// "480 Mbps (High Speed)".
pub fn speed_label(mbps: f64, long: bool) -> String {
    let short = if mbps >= 1000.0 {
        let gbps = mbps / 1000.0;
        if gbps.fract() == 0.0 {
            format!("{gbps} Gbps")
        } else {
            format!("{gbps:.1} Gbps")
        }
    } else {
        format!("{mbps} Mbps")
    };
    if !long {
        return short;
    }
    let tier = match mbps as u64 {
        0..=2 => "Low Speed",
        3..=12 => "Full Speed",
        13..=480 => "High Speed",
        481..=5000 => "SuperSpeed",
        5001..=10000 => "SuperSpeed+",
        10001..=20000 => "SuperSpeed+ 2x2",
        _ => "USB4",
    };
    format!("{short} ({tier})")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speeds() {
        assert_eq!(speed_label(1.5, false), "1.5 Mbps");
        assert_eq!(speed_label(480.0, true), "480 Mbps (High Speed)");
        assert_eq!(speed_label(5000.0, false), "5 Gbps");
        assert_eq!(speed_label(10000.0, true), "10 Gbps (SuperSpeed+)");
        assert_eq!(speed_label(20000.0, true), "20 Gbps (SuperSpeed+ 2x2)");
    }
}
