//! USB enumeration from sysfs. Replaces the Python app's parsing of
//! `usb-devices` output: that script reads these same files, so going to them
//! directly drops the usbutils dependency and the text format.
//!
//! Layout relied on (stable kernel ABI, Documentation/ABI/stable/sysfs-bus-usb):
//! - `/sys/bus/usb/devices/<bus>-<port>[.<port>...]`: one entry per device, a
//!   symlink into `/sys/devices/...`. `usbN` entries are root hubs; names
//!   containing `:` are interfaces.
//! - per device: `idVendor`, `idProduct`, `manufacturer`, `product`, `serial`,
//!   `speed` (Mbps), `version` (bcdUSB, " 2.10"), `bMaxPower` (already in mA),
//!   `bDeviceClass` ("09" = hub), `busnum`, and `port/` (the hub port it
//!   occupies: `connect_type`, plus a `connector` link to the Type-C port
//!   when the firmware describes one).
//! - `/sys/class/block/*`: links into the device tree, so a disk's real path
//!   runs through the USB device it belongs to.

use super::device::Device;
use super::ids::UsbIds;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Where to read from. Tests point this at a fake tree.
#[derive(Debug, Clone)]
pub struct Roots {
    pub sys: PathBuf,
    pub mounts: PathBuf,
}

impl Default for Roots {
    fn default() -> Self {
        Roots {
            sys: PathBuf::from("/sys"),
            mounts: PathBuf::from("/proc/self/mounts"),
        }
    }
}

impl Roots {
    fn usb_devices(&self) -> PathBuf {
        self.sys.join("bus/usb/devices")
    }
}

/// All connected USB devices (root hubs excluded), in sysfs-name order.
pub fn enumerate(roots: &Roots, ids: &UsbIds) -> Vec<Device> {
    let mut names = device_names(&roots.usb_devices());
    names.sort_by_key(|n| sort_key(n));
    let mounts = mounts_by_device(roots);
    names
        .iter()
        .filter_map(|n| read_device(roots, ids, n, &mounts))
        .collect()
}

/// Cheap snapshot used to decide whether a full rescan is needed: the device
/// names plus the mount table (a drive mounts a moment after it appears).
pub fn fingerprint(roots: &Roots) -> String {
    let mut names = device_names(&roots.usb_devices());
    names.sort();
    let mounts = fs::read_to_string(&roots.mounts).unwrap_or_default();
    format!("{}\n--\n{mounts}", names.join("\n"))
}

/// The fastest link any root hub offers, in Mbps. Each xHCI controller
/// registers a USB 2 root hub and a SuperSpeed one whose `speed` is the
/// bus's top rate, so this is read rather than guessed.
pub fn fastest_port_mbps(roots: &Roots) -> Option<f64> {
    fs::read_dir(roots.usb_devices())
        .ok()?
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("usb"))
        .filter_map(|e| attr(&e.path(), "speed")?.parse::<f64>().ok())
        .fold(None, |best: Option<f64>, s| {
            Some(best.map_or(s, |b| b.max(s)))
        })
}

/// Device entry names: `1-2`, `3-1.4.2`; not root hubs (`usb1`) or interfaces (`1-2:1.0`).
pub fn is_device_name(name: &str) -> bool {
    let Some((bus, ports)) = name.split_once('-') else {
        return false;
    };
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    digits(bus) && ports.split('.').all(digits)
}

/// Numeric ordering, so `1-10` sorts after `1-2`.
fn sort_key(name: &str) -> Vec<u32> {
    name.split(['-', '.'])
        .filter_map(|p| p.parse().ok())
        .collect()
}

fn device_names(dir: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| is_device_name(n))
        .collect()
}

fn attr(dir: &Path, name: &str) -> Option<String> {
    let raw = fs::read(dir.join(name)).ok()?;
    let s = String::from_utf8_lossy(&raw).trim().to_string();
    (!s.is_empty()).then_some(s)
}

fn hex_attr(dir: &Path, name: &str) -> Option<u16> {
    u16::from_str_radix(&attr(dir, name)?, 16).ok()
}

fn read_device(
    roots: &Roots,
    ids: &UsbIds,
    sysfs_name: &str,
    mounts: &HashMap<String, Vec<String>>,
) -> Option<Device> {
    let dir = roots.usb_devices().join(sysfs_name);
    // A device unplugged mid-scan loses its attributes; skip it.
    let vendor_id = hex_attr(&dir, "idVendor")?;
    let product_id = hex_attr(&dir, "idProduct").unwrap_or(0);

    let controller = attr(&dir, "busnum").and_then(|bus| {
        let root = fs::canonicalize(roots.usb_devices().join(format!("usb{bus}"))).ok()?;
        Some(root.parent()?.file_name()?.to_string_lossy().into_owned())
    });
    let parent_hub = parent_name(sysfs_name).map(|p| {
        let pdir = roots.usb_devices().join(&p);
        let pvid = hex_attr(&pdir, "idVendor").unwrap_or(0);
        let ppid = hex_attr(&pdir, "idProduct").unwrap_or(0);
        display_name(&pdir, ids, pvid, ppid)
    });

    Some(Device {
        sysfs_name: sysfs_name.to_string(),
        name: display_name(&dir, ids, vendor_id, product_id),
        vendor_id,
        product_id,
        vendor: attr(&dir, "manufacturer").or_else(|| ids.vendor(vendor_id).map(str::to_string)),
        serial: attr(&dir, "serial"),
        speed_mbps: attr(&dir, "speed")
            .and_then(|s| s.parse().ok())
            .filter(|&m: &f64| m > 0.0),
        usb_version: attr(&dir, "version").and_then(|v| format_version(&v)),
        max_power_ma: attr(&dir, "bMaxPower")
            .and_then(|p| p.trim_end_matches("mA").trim().parse().ok()),
        is_hub: attr(&dir, "bDeviceClass").as_deref() == Some("09"),
        controller,
        port: port_label(&dir, sysfs_name),
        parent_hub,
        mounts: mounts.get(sysfs_name).cloned().unwrap_or_default(),
    })
}

/// The device's own product string, else its usb.ids product name, else
/// "<vendor> device", else "USB device".
fn display_name(dir: &Path, ids: &UsbIds, vid: u16, pid: u16) -> String {
    attr(dir, "product")
        .or_else(|| ids.product(vid, pid).map(str::to_string))
        .or_else(|| {
            let vendor =
                attr(dir, "manufacturer").or_else(|| ids.vendor(vid).map(str::to_string))?;
            Some(format!("{vendor} device"))
        })
        .unwrap_or_else(|| "USB device".to_string())
}

/// `1-2.3` → `1-2`. A device on a root port (`1-2`) has no hub parent.
pub fn parent_name(name: &str) -> Option<String> {
    name.rfind('.').map(|i| name[..i].to_string())
}

/// Port number on the parent hub, noting USB-C and built-in (hardwired) ports.
fn port_label(dir: &Path, name: &str) -> Option<String> {
    let number = name.rsplit(['-', '.']).next()?;
    let port = dir.join("port");
    let kind = if port.join("connector").exists() {
        " (USB-C)"
    } else if attr(&port, "connect_type").as_deref() == Some("hardwired") {
        " (built-in)"
    } else {
        ""
    };
    Some(format!("{number}{kind}"))
}

/// " 2.10" → "USB 2.1", " 3.20" → "USB 3.2", " 2.00" → "USB 2.0".
pub fn format_version(raw: &str) -> Option<String> {
    let (major, minor) = raw.trim().split_once('.')?;
    let major: u32 = major.parse().ok()?;
    let minor = minor.trim_end_matches('0');
    Some(format!(
        "USB {major}.{}",
        if minor.is_empty() { "0" } else { minor }
    ))
}

/// Mount points of every mounted block device, keyed by the sysfs name of
/// the USB device that owns it.
fn mounts_by_device(roots: &Roots) -> HashMap<String, Vec<String>> {
    let table = parse_mounts(&fs::read_to_string(&roots.mounts).unwrap_or_default());
    let mut out: HashMap<String, Vec<String>> = HashMap::new();
    let Ok(entries) = fs::read_dir(roots.sys.join("class/block")) else {
        return out;
    };
    for entry in entries.flatten() {
        let block = entry.file_name().to_string_lossy().into_owned();
        let Some(points) = table.get(&format!("/dev/{block}")) else {
            continue;
        };
        let Ok(real) = fs::canonicalize(entry.path()) else {
            continue;
        };
        // A hub's path is a prefix of its children's, so the owner is the
        // *last* USB device on the path.
        let owner = real
            .components()
            .filter_map(|c| c.as_os_str().to_str())
            .rfind(|c| is_device_name(c));
        if let Some(owner) = owner {
            let list = out.entry(owner.to_string()).or_default();
            list.extend(points.iter().cloned());
            list.sort();
            list.dedup();
        }
    }
    out
}

/// /proc/self/mounts → device path → mount points.
fn parse_mounts(text: &str) -> HashMap<String, Vec<String>> {
    let mut out: HashMap<String, Vec<String>> = HashMap::new();
    for line in text.lines() {
        let mut fields = line.split(' ');
        let (Some(dev), Some(point)) = (fields.next(), fields.next()) else {
            continue;
        };
        if dev.starts_with("/dev/") {
            out.entry(dev.to_string())
                .or_default()
                .push(unescape_mount(point));
        }
    }
    out
}

/// The kernel octal-escapes space, tab, newline and backslash in mount paths.
fn unescape_mount(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 4 <= bytes.len() {
            let code = std::str::from_utf8(&bytes[i + 1..i + 4]).ok();
            if let Some(v) = code.and_then(|c| u8::from_str_radix(c, 8).ok()) {
                out.push(v);
                i += 4;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    /// A sysfs-shaped tree: real directories under `devices/`, linked from
    /// `bus/usb/devices/` and `class/block/` as the kernel does.
    struct FakeSys {
        dir: tempfile::TempDir,
    }

    impl FakeSys {
        fn new() -> Self {
            let s = FakeSys {
                dir: tempfile::tempdir().unwrap(),
            };
            fs::create_dir_all(s.root().join("bus/usb/devices")).unwrap();
            fs::create_dir_all(s.root().join("class/block")).unwrap();
            s
        }
        fn root(&self) -> &Path {
            self.dir.path()
        }
        fn roots(&self) -> Roots {
            Roots {
                sys: self.root().to_path_buf(),
                mounts: self.root().join("mounts"),
            }
        }
        /// `rel` is the path under devices/, e.g. "pci0000:00/0000:00:14.0/usb1/1-2".
        fn device(&self, rel: &str, attrs: &[(&str, &str)]) -> PathBuf {
            let dir = self.root().join("devices").join(rel);
            fs::create_dir_all(&dir).unwrap();
            for (k, v) in attrs {
                let p = dir.join(k);
                fs::create_dir_all(p.parent().unwrap()).unwrap();
                fs::write(p, format!("{v}\n")).unwrap();
            }
            symlink(
                &dir,
                self.root()
                    .join("bus/usb/devices")
                    .join(dir.file_name().unwrap()),
            )
            .unwrap();
            dir
        }
        fn disk(&self, under: &Path, name: &str) {
            let dir = under
                .join("2-1.3:1.0/host0/target0:0:0/0:0:0:0/block")
                .join(name);
            fs::create_dir_all(&dir).unwrap();
            symlink(&dir, self.root().join("class/block").join(name)).unwrap();
        }
    }

    const HC: &str = "pci0000:00/0000:00:14.0";

    #[test]
    fn names_and_formats() {
        assert!(is_device_name("1-2"));
        assert!(is_device_name("3-1.4.2"));
        assert!(!is_device_name("usb1"));
        assert!(!is_device_name("1-2:1.0"));
        assert!(!is_device_name("1-2."));
        assert_eq!(format_version(" 2.00").as_deref(), Some("USB 2.0"));
        assert_eq!(format_version(" 2.10").as_deref(), Some("USB 2.1"));
        assert_eq!(format_version(" 3.20").as_deref(), Some("USB 3.2"));
        assert_eq!(unescape_mount("/media/me/My\\040Disk"), "/media/me/My Disk");
        assert!(sort_key("1-2") < sort_key("1-10"));
    }

    #[test]
    fn reads_devices_hubs_ports_and_mounts() {
        let fake = FakeSys::new();
        fake.device(&format!("{HC}/usb1"), &[("speed", "480")]);
        fake.device(&format!("{HC}/usb2"), &[("speed", "10000")]);
        fake.device(
            &format!("{HC}/usb2/2-1"),
            &[
                ("idVendor", "2109"),
                ("idProduct", "0817"),
                ("product", "USB3.0 Hub"),
                ("speed", "5000"),
                ("version", " 3.20"),
                ("bDeviceClass", "09"),
                ("busnum", "2"),
                ("bMaxPower", "0mA"),
                ("port/connect_type", "hotplug"),
            ],
        );
        let stick = fake.device(
            &format!("{HC}/usb2/2-1/2-1.3"),
            &[
                ("idVendor", "0781"),
                ("idProduct", "5583"),
                ("product", "Ultra Fit"),
                ("manufacturer", "SanDisk"),
                ("serial", "4C530001"),
                ("speed", "5000"),
                ("version", " 3.20"),
                ("bDeviceClass", "00"),
                ("busnum", "2"),
                ("bMaxPower", "896mA"),
            ],
        );
        fs::create_dir_all(stick.join("port/connector")).unwrap();
        fake.disk(&stick, "sdb");
        fake.disk(&stick, "sdb1");
        fs::write(
            fake.root().join("mounts"),
            "/dev/nvme0n1p2 / ext4 rw 0 0\n/dev/sdb1 /media/me/My\\040Stick vfat rw 0 0\n",
        )
        .unwrap();

        let roots = fake.roots();
        let devices = enumerate(&roots, &UsbIds::default());
        assert_eq!(devices.len(), 2, "root hubs are not listed");

        let hub = &devices[0];
        assert_eq!(hub.name, "USB3.0 Hub");
        assert!(hub.is_hub);
        assert_eq!(hub.port.as_deref(), Some("1"));
        assert_eq!(hub.parent_hub, None);
        assert_eq!(hub.serial, None);
        assert_eq!(hub.power_label(), None);
        assert!(hub.mounts.is_empty());

        let stick = &devices[1];
        assert_eq!(stick.sysfs_name, "2-1.3");
        assert_eq!(stick.vid_pid(), "0781:5583");
        assert_eq!(stick.vendor.as_deref(), Some("SanDisk"));
        assert_eq!(stick.speed_label(false).as_deref(), Some("5 Gbps"));
        assert_eq!(stick.usb_version.as_deref(), Some("USB 3.2"));
        assert_eq!(stick.power_label().as_deref(), Some("4.5 W (896 mA)"));
        assert_eq!(stick.serial.as_deref(), Some("4C530001"));
        assert_eq!(stick.port.as_deref(), Some("3 (USB-C)"));
        assert_eq!(stick.parent_hub.as_deref(), Some("USB3.0 Hub"));
        assert_eq!(stick.controller.as_deref(), Some("0000:00:14.0"));
        assert_eq!(stick.mounts, vec!["/media/me/My Stick".to_string()]);

        assert_eq!(fastest_port_mbps(&roots), Some(10000.0));
    }

    #[test]
    fn name_falls_back_to_usb_ids() {
        let fake = FakeSys::new();
        fake.device(&format!("{HC}/usb1"), &[("speed", "480")]);
        fake.device(
            &format!("{HC}/usb1/1-4"),
            &[("idVendor", "0781"), ("idProduct", "5583")],
        );
        fake.device(
            &format!("{HC}/usb1/1-5"),
            &[("idVendor", "0781"), ("idProduct", "9999")],
        );
        fake.device(
            &format!("{HC}/usb1/1-6"),
            &[("idVendor", "ffff"), ("idProduct", "0001")],
        );
        let ids = UsbIds::parse("0781  SanDisk Corp.\n\t5583  Ultra Fit\n");
        let names: Vec<String> = enumerate(&fake.roots(), &ids)
            .into_iter()
            .map(|d| d.name)
            .collect();
        assert_eq!(names, ["Ultra Fit", "SanDisk Corp. device", "USB device"]);
    }

    #[test]
    fn fingerprint_changes_on_plug_and_mount() {
        let fake = FakeSys::new();
        let roots = fake.roots();
        let a = fingerprint(&roots);
        fake.device(&format!("{HC}/usb1/1-1"), &[("idVendor", "046d")]);
        let b = fingerprint(&roots);
        assert_ne!(a, b);
        fs::write(fake.root().join("mounts"), "/dev/sdb1 /mnt vfat rw 0 0\n").unwrap();
        assert_ne!(b, fingerprint(&roots));
    }
}
