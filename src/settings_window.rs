//! The settings window, opened from the tray's "Settings…" item.
//!
//! It runs as its own process (`usb-connection-information --settings`) so
//! GTK owns that process's main thread and never has to share it with the
//! tray. Every switch saves immediately; the tray notices the settings file
//! changed and reloads it. GApplication keeps it single-instance: choosing
//! Settings again brings the open window to the front.

use crate::settings::{autostart, Settings, SECTIONS};
use adw::gtk::glib;
use adw::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

const APP_ID: &str = "io.github.connection_information_suite.UsbConnectionInformation";

pub fn run() -> glib::ExitCode {
    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_activate(|app| match app.active_window() {
        Some(window) => window.present(),
        None => build_window(app).present(),
    });
    // Our own `--settings` flag is not for GTK.
    app.run_with_args::<&str>(&[])
}

fn build_window(app: &adw::Application) -> adw::ApplicationWindow {
    let settings = Rc::new(RefCell::new(Settings::load()));
    let page = adw::PreferencesPage::new();

    let general = adw::PreferencesGroup::builder().title("General").build();
    let login = adw::SwitchRow::builder()
        .title("Start at Login")
        .subtitle("Open USB Connection Information automatically when you log in, so the icon is always there.")
        .active(autostart::is_enabled())
        .build();
    login.connect_active_notify(|row| {
        // Reflect what actually happened if the autostart file couldn't be written.
        let now = autostart::set_enabled(row.is_active());
        if now != row.is_active() {
            row.set_active(now);
        }
    });
    general.add(&login);
    page.add(&general);

    for section in SECTIONS {
        let group = adw::PreferencesGroup::builder()
            .title(section.title)
            .build();
        if !section.description.is_empty() {
            group.set_description(Some(section.description));
        }
        for option in section.options {
            let field = option.field;
            let row = adw::SwitchRow::builder()
                .title(option.title)
                .subtitle(option.help)
                .active(*field(&mut settings.borrow_mut()))
                .build();
            let settings = settings.clone();
            row.connect_active_notify(move |row| {
                let mut s = settings.borrow_mut();
                *field(&mut s) = row.is_active();
                s.save();
            });
            group.add(&row);
        }
        page.add(&group);
    }

    let view = adw::ToolbarView::new();
    view.add_top_bar(&adw::HeaderBar::new());
    view.set_content(Some(&page));

    adw::ApplicationWindow::builder()
        .application(app)
        .title("USB Connection Information Settings")
        .default_width(560)
        .default_height(720)
        .content(&view)
        .build()
}
