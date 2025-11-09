use gtk4 as gtk;
use gtk4::{gio, glib, prelude::*};
use libadwaita as adw;
use libadwaita::prelude::ComboRowExt;
use libadwaita::subclass::prelude::*;
use std::cell::RefCell;
use std::path::PathBuf;

use crate::app::{detect_installed_sdks, suggest_app_id, validate_app_id, FlatpakBuilder, ManifestTemplate};

mod imp {
    use super::*;

    #[derive(Default, gtk::CompositeTemplate)]
    #[template(resource = "/com/easyflatpakpacker/app/window.ui")]
    pub struct EasyFlatpakPackerWindow {
        #[template_child]
        pub app_name_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub app_id_entry: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub sdk_version_combo: TemplateChild<adw::ComboRow>,
        #[template_child]
        pub binary_label: TemplateChild<gtk::Label>,
        #[template_child]
        pub select_binary_btn: TemplateChild<gtk::Button>,
        #[template_child]
        pub build_btn: TemplateChild<gtk::Button>,
        #[template_child]
        pub build_spinner: TemplateChild<gtk::Spinner>,
        #[template_child]
        pub log_view: TemplateChild<gtk::TextView>,
        #[template_child]
        pub toast_overlay: TemplateChild<adw::ToastOverlay>,

        pub binary_path: RefCell<Option<PathBuf>>,
        pub is_building: RefCell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for EasyFlatpakPackerWindow {
        const NAME: &'static str = "EasyFlatpakPackerWindow";
        type Type = super::EasyFlatpakPackerWindow;
        type ParentType = adw::ApplicationWindow;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
            klass.bind_template_callbacks();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for EasyFlatpakPackerWindow {
        fn constructed(&self) {
            self.parent_constructed();
            let obj = self.obj();
            obj.setup_callbacks();
        }
    }

    impl WidgetImpl for EasyFlatpakPackerWindow {}
    impl WindowImpl for EasyFlatpakPackerWindow {}
    impl ApplicationWindowImpl for EasyFlatpakPackerWindow {}
    impl AdwApplicationWindowImpl for EasyFlatpakPackerWindow {}

    #[gtk::template_callbacks]
    impl EasyFlatpakPackerWindow {}
}

glib::wrapper! {
    pub struct EasyFlatpakPackerWindow(ObjectSubclass<imp::EasyFlatpakPackerWindow>)
        @extends gtk::Widget, gtk::Window, gtk::ApplicationWindow, adw::ApplicationWindow,
        @implements gio::ActionGroup, gio::ActionMap;
}

impl EasyFlatpakPackerWindow {
    pub fn new(app: &adw::Application) -> Self {
        glib::Object::builder().property("application", app).build()
    }

    fn setup_callbacks(&self) {
        let imp = self.imp();

        println!("=== Setting up callbacks ===");
        println!("Binary button exists and is_sensitive: {}", imp.select_binary_btn.is_sensitive());
        log::info!("Setting up callbacks...");
        log::info!("Binary button is_sensitive: {}", imp.select_binary_btn.is_sensitive());

        // Detect and populate SDK versions
        self.populate_sdk_versions();

        // Auto-suggest app ID when app name changes
        imp.app_name_entry.connect_changed(glib::clone!(
            #[weak(rename_to = window)]
            self,
            move |entry| {
                let app_name = entry.text();
                if !app_name.is_empty() {
                    let suggested_id = suggest_app_id(&app_name);
                    window.imp().app_id_entry.set_text(&suggested_id);
                }
            }
        ));

        // Binary selection button
        println!("Connecting binary button click handler...");
        imp.select_binary_btn.connect_clicked(glib::clone!(
            #[weak(rename_to = window)]
            self,
            move |_| {
                println!("=== BINARY BUTTON CLICKED ===");
                log::info!("Binary button clicked!");
                window.select_binary_file();
            }
        ));
        println!("Binary button handler connected!");

        // Build button
        imp.build_btn.connect_clicked(glib::clone!(
            #[weak(rename_to = window)]
            self,
            move |_| {
                log::info!("Build button clicked!");
                window.start_build();
            }
        ));

        log::info!("Callbacks setup complete");
    }

    fn select_binary_file(&self) {
        println!("=== select_binary_file() called ===");

        let file_chooser = gtk::FileChooserDialog::new(
            Some("Select Binary File"),
            Some(self),
            gtk::FileChooserAction::Open,
            &[("_Cancel", gtk::ResponseType::Cancel), ("_Open", gtk::ResponseType::Accept)],
        );

        file_chooser.set_modal(true);

        file_chooser.connect_response(glib::clone!(
            #[weak(rename_to = window)]
            self,
            move |dialog, response| {
                println!("Dialog response: {:?}", response);
                if response == gtk::ResponseType::Accept {
                    if let Some(file) = dialog.file() {
                        if let Some(path) = file.path() {
                            println!("Selected file: {:?}", path);
                            window.set_binary_path(path);
                        }
                    }
                }
                dialog.close();
            }
        ));

        println!("Showing file chooser dialog...");
        file_chooser.show();
        println!("File chooser dialog shown");
    }

    fn set_binary_path(&self, path: PathBuf) {
        let imp = self.imp();
        let filename = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Unknown");

        imp.binary_label.set_text(filename);
        imp.binary_label.remove_css_class("dim-label");
        *imp.binary_path.borrow_mut() = Some(path);
    }

    fn start_build(&self) {
        let imp = self.imp();

        // Check if already building
        if *imp.is_building.borrow() {
            self.show_toast("Build already in progress");
            return;
        }

        // Validate inputs
        let app_name = imp.app_name_entry.text().to_string();
        let app_id = imp.app_id_entry.text().to_string();
        let binary_path = imp.binary_path.borrow().clone();

        if app_name.is_empty() {
            self.show_toast("Please enter an application name");
            return;
        }

        if let Err(e) = validate_app_id(&app_id) {
            self.show_toast(&format!("Invalid Application ID: {}", e));
            return;
        }

        let Some(binary_path) = binary_path else {
            self.show_toast("Please select a binary file");
            return;
        };

        if !binary_path.exists() {
            self.show_toast("Selected binary file does not exist");
            return;
        }

        // Set building state
        *imp.is_building.borrow_mut() = true;
        imp.build_btn.set_sensitive(false);
        imp.build_spinner.set_visible(true);
        imp.build_spinner.start();

        // Clear log
        let buffer = imp.log_view.buffer();
        buffer.set_text("");

        // Get selected SDK version
        let sdk_version = match self.get_selected_sdk_version() {
            Some(v) => v,
            None => {
                self.show_toast("No SDK version selected. Please select one.");
                self.finish_build(false);
                return;
            }
        };

        self.append_log("=== Starting Flatpak Build Process ===\n\n");
        self.append_log(&format!("Application Name: {}\n", app_name));
        self.append_log(&format!("Application ID: {}\n", app_id));
        self.append_log(&format!("SDK Version: {}\n\n", sdk_version));

        // Create manifest
        self.append_log("[1/5] Creating manifest template...\n");
        let manifest = match ManifestTemplate::new(app_name.clone(), app_id.clone(), binary_path, sdk_version) {
            Ok(m) => {
                self.append_log("✓ Manifest template created successfully\n\n");
                m
            },
            Err(e) => {
                self.append_log(&format!("✗ ERROR: Failed to create manifest: {}\n", e));
                self.finish_build(false);
                return;
            }
        };

        // Create build directory
        self.append_log("[2/5] Creating build directory...\n");
        let build_base = std::env::temp_dir().join("easy-flatpak-packer").join(&app_id);
        if let Err(e) = std::fs::create_dir_all(&build_base) {
            self.append_log(&format!("✗ ERROR: Failed to create build directory: {}\n", e));
            self.finish_build(false);
            return;
        }
        self.append_log(&format!("✓ Build directory created at: {}\n\n", build_base.display()));

        let manifest_path = build_base.join(format!("{}.yaml", app_id));

        // Write manifest
        self.append_log("[3/5] Writing manifest file...\n");
        if let Err(e) = manifest.render_to_file(&manifest_path) {
            self.append_log(&format!("✗ ERROR: Failed to write manifest: {}\n", e));
            self.finish_build(false);
            return;
        }
        self.append_log(&format!("✓ Manifest file created at: {}\n\n", manifest_path.display()));

        // Create builder
        self.append_log("[4/5] Initializing Flatpak builder...\n");
        let builder = match FlatpakBuilder::new(manifest_path) {
            Ok(b) => {
                self.append_log("✓ Builder initialized successfully\n\n");
                b
            },
            Err(e) => {
                self.append_log(&format!("✗ ERROR: Failed to initialize builder: {}\n", e));
                self.finish_build(false);
                return;
            }
        };

        self.append_log("[5/5] Running flatpak-builder (this may take several minutes)...\n");
        self.append_log("─────────────────────────────────────────────────────────\n");

        // Execute build asynchronously in a blocking task
        let (sender, receiver) = async_channel::unbounded::<String>();

        // Spawn the build task in a blocking thread pool
        let sender_clone = sender.clone();
        std::thread::spawn(move || {
            let result = builder.build(move |output| {
                let _ = sender_clone.try_send(output);
            });

            // Send completion signal
            match result {
                Ok(_) => {
                    let _ = sender.try_send("BUILD_SUCCESS".to_string());
                }
                Err(e) => {
                    let _ = sender.try_send(format!("BUILD_ERROR: {}", e));
                }
            }
        });

        // Receive output in a separate task
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = window)]
            self,
            async move {
                while let Ok(msg) = receiver.recv().await {
                    if msg == "BUILD_SUCCESS" {
                        window.append_log("\n─────────────────────────────────────────────────────────\n");
                        window.append_log("✓ BUILD COMPLETED SUCCESSFULLY!\n\n");
                        window.finish_build(true);
                        break;
                    } else if msg.starts_with("BUILD_ERROR:") {
                        let error = msg.strip_prefix("BUILD_ERROR: ").unwrap_or("Unknown error");
                        window.append_log("\n─────────────────────────────────────────────────────────\n");
                        window.append_log(&format!("✗ BUILD FAILED: {}\n", error));
                        window.append_log("\nPlease check the log above for more details.\n");
                        window.finish_build(false);
                        break;
                    } else {
                        window.append_log(&msg);
                    }
                }
            }
        ));
    }

    fn finish_build(&self, success: bool) {
        let imp = self.imp();
        *imp.is_building.borrow_mut() = false;
        imp.build_btn.set_sensitive(true);
        imp.build_spinner.set_visible(false);
        imp.build_spinner.stop();

        if success {
            self.append_log("\n=== Build process finished successfully ===\n");
            self.show_toast("Build completed successfully!");
        } else {
            self.append_log("\n=== Build process finished with errors ===\n");
            self.show_toast("Build failed. Check the log for details.");
        }
    }

    fn populate_sdk_versions(&self) {
        let imp = self.imp();

        // Detect installed SDKs
        match detect_installed_sdks() {
            Ok(sdks) => {
                if sdks.is_empty() {
                    self.show_toast("No Freedesktop SDK found. Please install one.");
                    log::warn!("No Freedesktop SDKs detected");
                    return;
                }

                // Create a StringList model for the combo box
                let model = gtk::StringList::new(&[]);
                for (idx, sdk) in sdks.iter().enumerate() {
                    // Add label indicating the recommended version
                    let label = if idx == 0 {
                        format!("{} (Latest)", sdk.display_name)
                    } else {
                        sdk.display_name.clone()
                    };
                    model.append(&label);
                }

                // Create a custom factory to prevent ellipsizing
                let factory = gtk::SignalListItemFactory::new();
                factory.connect_setup(|_, list_item| {
                    let label = gtk::Label::new(None);
                    label.set_xalign(0.0);
                    label.set_ellipsize(gtk::pango::EllipsizeMode::None);
                    label.set_wrap(true);
                    label.set_wrap_mode(gtk::pango::WrapMode::Word);
                    list_item.set_child(Some(&label));
                });

                factory.connect_bind(|_, list_item| {
                    let label = list_item
                        .child()
                        .and_downcast::<gtk::Label>()
                        .expect("Child should be Label");

                    let string_object = list_item
                        .item()
                        .and_downcast::<gtk::StringObject>()
                        .expect("Item should be StringObject");

                    label.set_text(&string_object.string());
                });

                imp.sdk_version_combo.set_model(Some(&model));
                imp.sdk_version_combo.set_factory(Some(&factory));

                // Select the first (newest) version by default
                imp.sdk_version_combo.set_selected(0);

                log::info!("Found {} SDK version(s), selected: {}", sdks.len(), sdks[0].version);
            }
            Err(e) => {
                let error_msg = format!("Failed to detect SDKs: {}", e);
                self.show_toast(&error_msg);
                log::error!("{}", error_msg);
            }
        }
    }

    fn get_selected_sdk_version(&self) -> Option<String> {
        let imp = self.imp();
        let selected = imp.sdk_version_combo.selected();

        // Re-detect SDKs to get the version string
        if let Ok(sdks) = detect_installed_sdks() {
            sdks.get(selected as usize).map(|sdk| sdk.version.clone())
        } else {
            None
        }
    }

    fn append_log(&self, text: &str) {
        let imp = self.imp();
        let buffer = imp.log_view.buffer();
        let mut end_iter = buffer.end_iter();
        buffer.insert(&mut end_iter, text);

        // Auto-scroll to bottom
        imp.log_view.scroll_to_iter(&mut buffer.end_iter(), 0.0, false, 0.0, 0.0);
    }

    fn show_toast(&self, message: &str) {
        let toast = adw::Toast::new(message);
        toast.set_timeout(3);
        self.imp().toast_overlay.add_toast(toast);
    }
}
