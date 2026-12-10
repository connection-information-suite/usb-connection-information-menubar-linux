//! Vendor and product names from the system's `usb.ids` database (the
//! linux-usb.org list that `lsusb` uses, shipped by the hwdata or usbutils
//! package). Only consulted when a device doesn't report its own strings.

use std::collections::HashMap;
use std::sync::OnceLock;

const CANDIDATES: &[&str] = &[
    "/usr/share/hwdata/usb.ids",
    "/usr/share/misc/usb.ids",
    "/usr/share/usb.ids",
    "/var/lib/usbutils/usb.ids",
];

#[derive(Debug, Default)]
pub struct UsbIds {
    vendors: HashMap<u16, Vendor>,
}

#[derive(Debug, Default)]
struct Vendor {
    name: String,
    products: HashMap<u16, String>,
}

impl UsbIds {
    /// The system database, read once on first use. Empty if none is installed.
    pub fn system() -> &'static UsbIds {
        static IDS: OnceLock<UsbIds> = OnceLock::new();
        IDS.get_or_init(|| {
            // Inside a snap the database is staged under $SNAP.
            let snap = std::env::var("SNAP").unwrap_or_default();
            CANDIDATES
                .iter()
                .flat_map(|p| [format!("{snap}{p}"), p.to_string()])
                .find_map(|p| std::fs::read(p).ok())
                .map(|bytes| UsbIds::parse(&String::from_utf8_lossy(&bytes)))
                .unwrap_or_default()
        })
    }

    /// Parses the vendor section: `vvvv  Name` lines, each followed by
    /// tab-indented `pppp  Name` product lines. Stops at the first other
    /// section (device classes, HID tables, …).
    pub fn parse(text: &str) -> UsbIds {
        let mut vendors: HashMap<u16, Vendor> = HashMap::new();
        let mut current: Option<u16> = None;
        for line in text.lines() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(rest) = line.strip_prefix('\t') {
                if rest.starts_with('\t') {
                    continue; // interface lines: not needed
                }
                if let (Some(vid), Some((pid, name))) = (current, id_line(rest)) {
                    if let Some(v) = vendors.get_mut(&vid) {
                        v.products.insert(pid, name.to_string());
                    }
                }
                continue;
            }
            match id_line(line) {
                Some((vid, name)) => {
                    vendors.insert(
                        vid,
                        Vendor {
                            name: name.to_string(),
                            products: HashMap::new(),
                        },
                    );
                    current = Some(vid);
                }
                None => break,
            }
        }
        UsbIds { vendors }
    }

    pub fn vendor(&self, vid: u16) -> Option<&str> {
        self.vendors.get(&vid).map(|v| v.name.as_str())
    }

    pub fn product(&self, vid: u16, pid: u16) -> Option<&str> {
        self.vendors
            .get(&vid)?
            .products
            .get(&pid)
            .map(String::as_str)
    }
}

/// `"0781  SanDisk Corp."` → `(0x0781, "SanDisk Corp.")`.
fn id_line(line: &str) -> Option<(u16, &str)> {
    let (id, name) = line.split_once("  ")?;
    if id.len() != 4 {
        return None;
    }
    let id = u16::from_str_radix(id, 16).ok()?;
    let name = name.trim();
    (!name.is_empty()).then_some((id, name))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
# comment
0781  SanDisk Corp.
\t5583  Ultra Fit
\t5591  Ultra Flair
\t\t00  some interface
1d6b  Linux Foundation
\t0003  3.0 root hub

C 00  (Defined at Interface level)
\t01  Audio
";

    #[test]
    fn parses_vendors_and_products() {
        let ids = UsbIds::parse(SAMPLE);
        assert_eq!(ids.vendor(0x0781), Some("SanDisk Corp."));
        assert_eq!(ids.product(0x0781, 0x5583), Some("Ultra Fit"));
        assert_eq!(ids.product(0x1d6b, 0x0003), Some("3.0 root hub"));
        assert_eq!(ids.vendor(0xffff), None);
        assert_eq!(ids.vendors.len(), 2, "class section is not read as vendors");
    }
}
