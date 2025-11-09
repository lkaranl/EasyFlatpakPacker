mod app;
mod ui;

use gtk4 as gtk;
use gtk4::gio;
use gtk4::prelude::*;
use libadwaita as adw;
use ui::EasyFlatpakPackerWindow;

const APP_ID: &str = "com.easyflatpakpacker.app";

fn main() -> glib::ExitCode {
    // Initialize logger
    env_logger::init();

    // Load resources
    gio::resources_register_include!("compiled.gresource")
        .expect("Failed to register resources");

    // Create application
    let app = adw::Application::builder()
        .application_id(APP_ID)
        .build();

    app.connect_startup(|_| {
        log::info!("Application startup");
    });

    app.connect_activate(build_ui);

    // Setup about action
    app.set_accels_for_action("app.about", &["F1"]);

    app.run()
}

fn build_ui(app: &adw::Application) {
    let window = EasyFlatpakPackerWindow::new(app);

    // Setup about action
    let about_action = gio::SimpleAction::new("about", None);
    about_action.connect_activate(glib::clone!(
        #[weak]
        window,
        move |_, _| {
            show_about_dialog(&window);
        }
    ));
    app.add_action(&about_action);

    window.present();
}

fn show_about_dialog(window: &EasyFlatpakPackerWindow) {
    let dialog = adw::AboutWindow::builder()
        .application_name("Easy Flatpak Packer")
        .application_icon(APP_ID)
        .developer_name("EasyFlatpakPacker Team")
        .version("0.1.0")
        .comments("Package any binary into a Flatpak with ease")
        .license_type(gtk::License::MitX11)
        .website("https://github.com/yourusername/easy-flatpak-packer")
        .issue_url("https://github.com/yourusername/easy-flatpak-packer/issues")
        .transient_for(window)
        .build();

    dialog.add_credit_section(
        Some("Contributors"),
        &["Your Name <your.email@example.com>"],
    );

    dialog.present();
}
