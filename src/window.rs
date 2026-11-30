
// SPDX-License-Identifier: GPL-2.0-only

use crate::autostart::{AutostartEntry, SandboxType};
use crate::entry_row::EntryRow;
use libadwaita as adw;
use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use glib::prelude::IsA;
use gtk::{gio, glib};
use std::cell::RefCell;
use std::rc::Rc;

mod imp {
    use super::*;

    #[derive(Debug, Default, gtk::CompositeTemplate)]
    #[template(resource = "/me/rueegger/bootmate/ui/window.ui")]
    pub struct BootMateWindow {
        #[template_child]
        pub header_bar: TemplateChild<adw::HeaderBar>,
        #[template_child]
        pub sandbox_banner: TemplateChild<adw::Banner>,
        #[template_child]
        pub toast_overlay: TemplateChild<adw::ToastOverlay>,
        #[template_child]
        pub main_stack: TemplateChild<gtk::Stack>,
        #[template_child]
        pub status_page: TemplateChild<adw::StatusPage>,
        #[template_child]
        pub scrolled_window: TemplateChild<gtk::ScrolledWindow>,
        #[template_child]
        pub user_group: TemplateChild<gtk::Box>,
        #[template_child]
        pub user_list_box: TemplateChild<gtk::ListBox>,
        #[template_child]
        pub system_group: TemplateChild<gtk::Box>,
        #[template_child]
        pub system_list_box: TemplateChild<gtk::ListBox>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for BootMateWindow {
        const NAME: &'static str = "BootMateWindow";
        type Type = super::BootMateWindow;
        type ParentType = adw::ApplicationWindow;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for BootMateWindow {
        fn constructed(&self) {
            self.parent_constructed();
            let obj = self.obj();
            obj.setup_actions();
            obj.load_autostart_entries();
        }
    }

    impl WidgetImpl for BootMateWindow {}
    impl WindowImpl for BootMateWindow {}
    impl ApplicationWindowImpl for BootMateWindow {}
    impl AdwApplicationWindowImpl for BootMateWindow {}
}

glib::wrapper! {
    pub struct BootMateWindow(ObjectSubclass<imp::BootMateWindow>)
        @extends gtk::Widget, gtk::Window, gtk::ApplicationWindow, adw::ApplicationWindow,
        @implements gio::ActionGroup, gio::ActionMap, gtk::Accessible, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Native, gtk::Root, gtk::ShortcutManager;
}

impl BootMateWindow {
    pub fn new<P: IsA<adw::Application>>(app: &P) -> Self {
        glib::Object::builder().property("application", app).build()
    }

    fn setup_actions(&self) {
        let action_refresh = gio::ActionEntry::builder("refresh")
            .activate(|window: &Self, _, _| {
                window.load_autostart_entries();
            })
            .build();

        let action_add_entry = gio::ActionEntry::builder("add-entry")
            .activate(|window: &Self, _, _| {
                window.show_add_entry_dialog();
            })
            .build();

        let action_show_shortcuts = gio::ActionEntry::builder("show-shortcuts")
            .activate(|window: &Self, _, _| {
                window.show_shortcuts();
            })
            .build();

        self.add_action_entries([action_refresh, action_add_entry, action_show_shortcuts]);
    }

    /// Show a short message at the bottom of the window
    pub fn show_toast(&self, message: &str) {
        let toast = adw::Toast::new(&glib::markup_escape_text(message));
        self.imp().toast_overlay.add_toast(toast);
    }

    /// Tell the user if a saved command will probably not start correctly
    pub fn warn_about_command(&self, command: &str) {
        if crate::autostart::has_unreliable_characters(command) {
            self.show_toast(&gettext(
                "Commands with $ or a backslash may not start correctly",
            ));
        }
    }

    pub fn load_autostart_entries(&self) {
        let imp = self.imp();

        // Check directory access and show warning if needed
        self.check_sandbox_permissions();

        // Clear existing entries from both lists
        while let Some(child) = imp.user_list_box.first_child() {
            imp.user_list_box.remove(&child);
        }
        while let Some(child) = imp.system_list_box.first_child() {
            imp.system_list_box.remove(&child);
        }

        // Load autostart entries
        let entries = AutostartEntry::load_all();

        if entries.is_empty() {
            imp.status_page.set_title(&gettext("No Autostart Entries"));
            imp.status_page.set_description(Some(&gettext(
                "No applications are configured to start automatically"
            )));
            imp.main_stack.set_visible_child_name("empty");
        } else {
            // Separate entries into user and system
            let mut user_entries = Vec::new();
            let mut system_entries = Vec::new();

            for entry in entries {
                if entry.is_user_entry {
                    user_entries.push(entry);
                } else {
                    system_entries.push(entry);
                }
            }

            // Add user entries to user list
            for entry in &user_entries {
                let row = EntryRow::new(entry);
                imp.user_list_box.append(&row);
            }

            // Add system entries to system list
            for entry in &system_entries {
                let row = EntryRow::new(entry);
                imp.system_list_box.append(&row);
            }

            // Show/hide groups based on whether they have entries
            imp.user_group.set_visible(!user_entries.is_empty());
            imp.system_group.set_visible(!system_entries.is_empty());

            imp.main_stack.set_visible_child_name("list");
        }
    }

    fn show_add_entry_dialog(&self) {
        let dialog = adw::AlertDialog::builder()
            .heading(gettext("Add Autostart Entry"))
            .build();

        dialog.add_response("cancel", &gettext("Cancel"));
        dialog.add_response("add", &gettext("Add"));
        dialog.set_response_appearance("add", adw::ResponseAppearance::Suggested);
        dialog.set_default_response(Some("add"));
        dialog.set_close_response("cancel");

        // Create the form with two modes: program selection or custom command
        let main_box = gtk::Box::new(gtk::Orientation::Vertical, 12);
        // Wider than the default alert dialog, so commands stay readable
        main_box.set_width_request(crate::entry_row::DIALOG_FORM_WIDTH);

        // Name entry
        let name_row = adw::EntryRow::builder()
            .title(gettext("Name"))
            .build();

        // Mode selection: installed application or custom command
        let mode_group = adw::ToggleGroup::builder().homogeneous(true).build();
        mode_group.add(
            adw::Toggle::builder()
                .name("program")
                .label(gettext("Application"))
                .build(),
        );
        mode_group.add(
            adw::Toggle::builder()
                .name("custom")
                .label(gettext("Custom Command"))
                .build(),
        );
        mode_group.set_active_name(Some("program"));

        // Program dropdown (initially visible)
        let program_row = adw::ComboRow::builder()
            .title(gettext("Application"))
            .enable_search(true)
            .build();

        // Tell the filter which property of each StringObject to match against.
        program_row.set_expression(Some(&gtk::PropertyExpression::new(
            gtk::StringObject::static_type(),
            gtk::Expression::NONE,
            "string",
        )));

        // Load available .desktop files from applications directory (host-aware)
        let programs = gtk::StringList::new(&[]);
        let applications_dir = AutostartEntry::usr_share_applications_path();
        let app_commands: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));

        if let Ok(entries) = std::fs::read_dir(&applications_dir) {
            let mut app_list: Vec<(String, String)> = Vec::new();

            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) == Some("desktop") {
                    if let Ok(entry_data) = AutostartEntry::from_file(&path) {
                        app_list.push((entry_data.name.clone(), entry_data.exec.clone()));
                    }
                }
            }

            // Sort by name
            app_list.sort_by(|a, b| a.0.cmp(&b.0));

            // Add to the list and store commands
            for (name, command) in &app_list {
                programs.append(name);
                app_commands.borrow_mut().push(command.clone());
            }
        }

        program_row.set_model(Some(&programs));

        // Custom command entry (initially hidden)
        let command_row = adw::EntryRow::builder()
            .title(gettext("Command"))
            .visible(false)
            .build();

        // File chooser button for custom command
        let file_button = gtk::Button::builder()
            .icon_name("document-open-symbolic")
            .tooltip_text(gettext("Browse..."))
            .valign(gtk::Align::Center)
            .css_classes(["flat"])
            .build();
        command_row.add_suffix(&file_button);

        // The "Add" button is only available once name and command are filled in
        let update_add_enabled = Rc::new(glib::clone!(
            #[weak] dialog,
            #[weak] name_row,
            #[weak] command_row,
            #[weak] program_row,
            #[weak] mode_group,
            move || {
                let has_command = if mode_group.active_name().as_deref() == Some("program") {
                    program_row.selected() != gtk::INVALID_LIST_POSITION
                } else {
                    !command_row.text().trim().is_empty()
                };
                let has_name = !name_row.text().trim().is_empty();
                dialog.set_response_enabled("add", has_name && has_command);
            }
        ));

        // Toggle visibility based on mode
        mode_group.connect_active_notify(glib::clone!(
            #[weak] program_row,
            #[weak] command_row,
            #[strong] update_add_enabled,
            move |group| {
                let use_program = group.active_name().as_deref() == Some("program");
                program_row.set_visible(use_program);
                command_row.set_visible(!use_program);
                update_add_enabled();
            }
        ));
        name_row.connect_changed(glib::clone!(
            #[strong] update_add_enabled,
            move |_| update_add_enabled()
        ));
        command_row.connect_changed(glib::clone!(
            #[strong] update_add_enabled,
            move |_| update_add_enabled()
        ));
        program_row.connect_selected_notify(glib::clone!(
            #[strong] update_add_enabled,
            move |_| update_add_enabled()
        ));
        update_add_enabled();

        // Build the preferences group
        let preferences_group = adw::PreferencesGroup::new();
        preferences_group.add(&name_row);
        main_box.append(&mode_group);
        preferences_group.add(&program_row);
        preferences_group.add(&command_row);

        let delay_row = crate::entry_row::EntryRow::delay_row(0);
        preferences_group.add(&delay_row);

        main_box.append(&preferences_group);
        dialog.set_extra_child(Some(&main_box));

        // Handle file chooser
        file_button.connect_clicked(glib::clone!(
            #[weak(rename_to = window)] self,
            #[weak] command_row,
            move |_| {
                let file_dialog = gtk::FileDialog::new();
                file_dialog.open(
                    Some(&window),
                    gio::Cancellable::NONE,
                    glib::clone!(
                        #[weak] command_row,
                        move |result| {
                            if let Ok(file) = result {
                                if let Some(path) = file.path() {
                                    command_row.set_text(&path.display().to_string());
                                }
                            }
                        }
                    ),
                );
            }
        ));

        // Handle add response
        dialog.connect_response(
            Some("add"),
            glib::clone!(
                #[weak(rename_to = window)] self,
                #[weak] name_row,
                #[weak] command_row,
                #[weak] mode_group,
                #[weak] program_row,
                move |_, _| {
                    let name = name_row.text().trim().to_string();
                    let command = if mode_group.active_name().as_deref() == Some("program") {
                        // Get selected program command
                        let selected = program_row.selected();
                        if selected == gtk::INVALID_LIST_POSITION {
                            return;
                        }
                        match app_commands.borrow().get(selected as usize) {
                            Some(cmd) => cmd.clone(),
                            None => return,
                        }
                    } else {
                        command_row.text().trim().to_string()
                    };

                    window.add_entry(name, command, delay_row.value() as u32);
                }
            ),
        );

        dialog.set_focus(Some(&name_row));
        dialog.present(Some(self));
    }

    /// Create a new user autostart entry.
    ///
    /// Kept outside of the `glib::clone!` closure above on purpose: xgettext
    /// does not look into macro invocations, so translatable strings in
    /// there would be missing from the translation template.
    fn add_entry(&self, name: String, command: String, delay: u32) {
        // Cannot happen via the UI: "Add" is disabled until both are set
        if name.is_empty() || command.is_empty() {
            return;
        }

        // Generate a filename from the entry name
        let stem = name
            .to_lowercase()
            .replace(" ", "-")
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == '-')
            .collect::<String>();

        if !stem.chars().any(|c| c.is_alphanumeric()) {
            self.show_toast(&gettext("The name must contain letters or digits"));
            return;
        }

        let filename = stem + ".desktop";
        let file_path = AutostartEntry::user_autostart_path().join(&filename);

        // Check if file already exists
        if file_path.exists() {
            let error_dialog = adw::AlertDialog::builder()
                .heading(gettext("Entry Already Exists"))
                .body(gettext("An autostart entry with this name already exists. Please choose a different name."))
                .build();
            error_dialog.add_response("ok", &gettext("OK"));
            error_dialog.set_default_response(Some("ok"));
            error_dialog.set_close_response("ok");
            error_dialog.present(Some(self));
            return;
        }

        // Create new autostart entry
        let entry = AutostartEntry {
            name,
            exec: command,
            delay,
            icon: None,
            comment: None,
            enabled: true,
            file_path,
            is_user_entry: true,
        };

        if let Err(e) = entry.save(&entry.exec, entry.delay) {
            eprintln!("Failed to save entry: {}", e);
            self.show_toast(&format!("{}: {}", gettext("Could not save entry"), e));
        } else {
            self.load_autostart_entries();
            self.warn_about_command(&entry.exec);
        }
    }

    fn show_shortcuts(&self) {
        let builder = gtk::Builder::from_resource("/me/rueegger/bootmate/ui/shortcuts.ui");
        let dialog = builder
            .object::<adw::ShortcutsDialog>("shortcuts_dialog")
            .unwrap();
        dialog.present(Some(self));
    }

    fn check_sandbox_permissions(&self) {
        let imp = self.imp();
        let access = AutostartEntry::check_directory_access();

        // Check if we're missing any permissions
        let missing_permissions = !access.user_autostart
            || !access.etc_xdg_autostart
            || !access.usr_share_gnome_autostart
            || !access.usr_share_applications;

        if missing_permissions && access.sandbox_type != SandboxType::None {
            let header = gettext("Limited access detected. Run these commands to enable full functionality:");
            let message = match access.sandbox_type {
                SandboxType::Flatpak => {
                    let mut msg = format!("{}\n", header);

                    if !access.user_autostart {
                        msg.push_str("flatpak override --user me.rueegger.bootmate --filesystem=xdg-config/autostart\n");
                    }
                    if !access.etc_xdg_autostart || !access.usr_share_gnome_autostart {
                        msg.push_str("flatpak override --user me.rueegger.bootmate --filesystem=host-etc:ro\n");
                    }
                    if !access.usr_share_applications {
                        msg.push_str("flatpak override --user me.rueegger.bootmate --filesystem=host-os:ro\n");
                    }
                    msg
                },
                SandboxType::None => String::new(),
            };

            imp.sandbox_banner.set_title(&message);
            imp.sandbox_banner.set_revealed(true);
        } else {
            imp.sandbox_banner.set_revealed(false);
        }
    }
}
