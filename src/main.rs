//! USB Connection Information for Linux: a tray icon listing connected USB
//! devices and their details. Rust rewrite of the original Python/GTK app.

mod clipboard;
mod group;
mod icon;
// Much of settings is only used by the window.
#[cfg_attr(not(feature = "window"), allow(dead_code))]
mod settings;
#[cfg(feature = "window")]
mod settings_window;
mod tray;
mod usb;

use ksni::TrayMethods;
use std::time::Duration;
use usb::ids::UsbIds;
use usb::sysfs::{self, Roots};

/// How often to look for changes. A poll costs one small directory listing
/// plus /proc/self/mounts, so this needs no udev/netlink machinery.
const POLL: Duration = Duration::from_secs(1);
/// Wait after a change before rescanning: a new device's strings, and its
/// drive's mount, appear a beat after the device node.
const SETTLE: Duration = Duration::from_millis(800);

async fn scan() -> (Vec<usb::Device>, Option<f64>) {
    tokio::task::spawn_blocking(|| {
        let roots = Roots::default();
        (
            sysfs::enumerate(&roots, UsbIds::system()),
            sysfs::fastest_port_mbps(&roots),
        )
    })
    .await
    .unwrap_or_default()
}

fn main() {
    if std::env::args().any(|a| a == "--settings") {
        #[cfg(feature = "window")]
        std::process::exit(
            if settings_window::run() == adw::gtk::glib::ExitCode::SUCCESS {
                0
            } else {
                1
            },
        );
        #[cfg(not(feature = "window"))]
        {
            eprintln!(
                "Built without the settings window. Edit {} instead.",
                settings::path_for_display()
            );
            std::process::exit(1);
        }
    }
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("tokio runtime")
        .block_on(run_tray());
}

async fn run_tray() {
    if std::env::args().any(|a| a == "--list") {
        // Debug aid: dump what the menu would be built from.
        let roots = Roots::default();
        for d in sysfs::enumerate(&roots, UsbIds::system()) {
            println!("{d:#?}");
        }
        println!("fastest port: {:?} Mbps", sysfs::fastest_port_mbps(&roots));
        return;
    }

    let (devices, fastest) = scan().await;
    let handle = match tray::UsbTray::new(devices, fastest).spawn().await {
        Ok(handle) => handle,
        Err(e) => {
            eprintln!("Could not create the tray icon: {e:?}");
            eprintln!(
                "The desktop needs a StatusNotifierItem host. On GNOME, enable the \
                 AppIndicator extension (gnome-shell-extension-appindicator)."
            );
            std::process::exit(1);
        }
    };
    println!("USB Connection Information started. Check the system tray for the icon.");

    let roots = Roots::default();
    let mut last = sysfs::fingerprint(&roots);
    let mut settings_changed = settings::modified();
    let mut ticker = tokio::time::interval(POLL);
    loop {
        ticker.tick().await;
        // The settings window saves to disk; pick its changes up.
        let modified = settings::modified();
        if modified != settings_changed {
            settings_changed = modified;
            let fresh = settings::Settings::load();
            handle
                .update(move |t: &mut tray::UsbTray| t.settings = fresh)
                .await;
        }
        if sysfs::fingerprint(&roots) == last {
            continue;
        }
        tokio::time::sleep(SETTLE).await;
        last = sysfs::fingerprint(&roots);
        let (devices, fastest) = scan().await;
        handle
            .update(move |t: &mut tray::UsbTray| {
                t.devices = devices;
                t.fastest_port_mbps = fastest;
            })
            .await;
    }
}
