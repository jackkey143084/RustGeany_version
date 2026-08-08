//! Menu bar and dropdown contents.

use crate::app::GeanyApp;
use crate::build_system::BuildSystem;
use crate::macros::MacroActionKind;
use crate::themes::{Theme, ThemeColors};
use egui::{Color32, RichText, Ui};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SidebarTab {
    Files,
    Symbols,
    Macros,
    Plugins,
    Project,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Menu {
    File,
    Project,
    Edit,
    View,
    Search,
    Build,
    Tools,
    Macros,
    Plugins,
    Help,
}

pub fn menu_bar(app: &mut GeanyApp, ui: &mut Ui) {
    for (n, m) in [
        ("File", Menu::File),
        ("Project", Menu::Project),
        ("Edit", Menu::Edit),
        ("View", Menu::View),
        ("Search", Menu::Search),
        ("Build", Menu::Build),
        ("Tools", Menu::Tools),
        ("Macros", Menu::Macros),
        ("Plugins", Menu::Plugins),
        ("Help", Menu::Help),
    ] {
        let resp = ui.selectable_label(app.menu == Some(m), n);
        if resp.clicked() {
            if app.menu == Some(m) {
                app.menu = None;
            } else {
                // Anchor the dropdown at the bottom-left of the clicked button.
                let rect = resp.rect;
                app.menu_anchor = egui::pos2(rect.left(), rect.bottom());
                app.menu = Some(m);
            }
        }
    }
}

pub fn menu_dropdown(app: &mut GeanyApp, ui: &mut Ui, m: Menu) {
    match m {
        Menu::File => {
            if ui.button("📄 New         Ctrl+N").clicked() {
                app.new_doc();
                app.menu = None;
            }
            if ui.button("📂 Open        Ctrl+O").clicked() {
                app.open_file();
                app.menu = None;
            }
            ui.separator();
            if ui.button("💾 Save       Ctrl+S").clicked() {
                app.save_file();
                app.menu = None;
            }
            if ui.button("💾 Save As").clicked() {
                app.save_file();
                app.menu = None;
            }
            ui.separator();
            if ui.button("✕ Close      Ctrl+W").clicked() {
                if let Some(i) = app.active {
                    app.close_doc(i);
                }
                app.menu = None;
            }
        }
        Menu::Project => {
            if ui.button("📁 New Project").clicked() {
                app.new_project();
                app.menu = None;
            }
            if ui.button("💾 Save Project").clicked() {
                app.save_project();
                app.menu = None;
            }
            if ui.button("📂 Open Folder").clicked() {
                app.open_project();
                app.menu = None;
            }
            ui.separator();
            if let Some(p) = app.project.as_ref() {
                ui.label(RichText::new(format!("📁 {}", p.name)).strong());
            } else {
                ui.label("No project");
            }
        }
        Menu::Edit => {
            if ui.button("↩ Undo").clicked() {
                app.macros.record(MacroActionKind::Undo, None);
                app.menu = None;
            }
            if ui.button("↪ Redo").clicked() {
                app.macros.record(MacroActionKind::Redo, None);
                app.menu = None;
            }
            ui.separator();
            if ui.button("✂ Cut").clicked() {
                app.log("Cut");
                app.menu = None;
            }
            if ui.button("📋 Copy").clicked() {
                app.log("Copy");
                app.menu = None;
            }
            if ui.button("📄 Paste").clicked() {
                app.log("Paste");
                app.menu = None;
            }
        }
        Menu::View => {
            if ui.button(if app.sidebar { "✓ Sidebar" } else { "Sidebar" }).clicked() {
                app.sidebar = !app.sidebar;
            }
            if ui.button(if app.line_numbers { "✓ Line Numbers" } else { "Line Numbers" }).clicked() {
                app.line_numbers = !app.line_numbers;
            }
            if ui.button(if app.word_wrap { "✓ Word Wrap" } else { "Word Wrap" }).clicked() {
                app.word_wrap = !app.word_wrap;
            }
            ui.separator();
            ui.label("Theme:");
            for t in Theme::all() {
                if ui.button(t.name()).clicked() {
                    app.theme = t;
                    app.theme_colors = ThemeColors::from_theme(t);
                    app.menu = None;
                }
            }
        }
        Menu::Search => {
            if ui.button("🔍 Find      Ctrl+F").clicked() {
                app.show_find = !app.show_find;
                app.menu = None;
            }
            if ui.button("📍 Go to Line Ctrl+G").clicked() {
                app.show_goto = true;
                app.menu = None;
            }
        }
        Menu::Build => {
            if let Some(i) = app.active {
                let cmds: Vec<(&'static str, &'static str)> = BuildSystem::cmds(app.docs[i].ft);
                for (lbl, cmd) in cmds {
                    let path = app.docs[i].path.clone();
                    if ui.button(lbl).clicked() {
                        let expanded = BuildSystem::expand(cmd, &path);
                        BuildSystem::exec(&expanded, &mut app.messages);
                        app.menu = None;
                    }
                }
            }
        }
        Menu::Tools => {
            if ui.button(if app.terminal.visible { "✓ Terminal" } else { "🖥 Terminal" }).clicked() {
                app.terminal.visible = !app.terminal.visible;
            }
            if ui.button(if app.completer.enabled { "✓ Auto-complete" } else { "Auto-complete" })
                .clicked()
            {
                app.completer.enabled = !app.completer.enabled;
            }
        }
        Menu::Macros => {
            if ui.button(if app.macros.recording { "⏹ Stop" } else { "⏺ Record" }).clicked() {
                if app.macros.recording {
                    if let Some(m) = app.macros.stop() {
                        app.log(format!("Saved: {} ({} actions)", m.name, m.actions.len()));
                    }
                } else {
                    app.macros.start();
                    app.log("Recording...");
                }
            }
            ui.separator();
            let mut remove: Option<usize> = None;
            let mut run = false;
            for (i, m) in app.macros.saved.iter().enumerate() {
                ui.horizontal(|ui| {
                    if ui.button(format!("▶ {}", m.name)).clicked() {
                        run = true;
                    }
                    if ui.button("🗑").clicked() {
                        remove = Some(i);
                    }
                });
            }
            if run {
                app.run_last_macro();
            }
            if let Some(i) = remove {
                app.macros.saved.remove(i);
            }
            if app.macros.recording {
                ui.separator();
                ui.label(
                    RichText::new(format!("⏺ {} actions", app.macros.count))
                        .color(Color32::from_rgb(255, 100, 100)),
                );
            }
        }
        Menu::Plugins => {
            let count = app.plugins.plugins.len();
            for idx in 0..count {
                let (name, desc, enabled) = {
                    let p = &app.plugins.plugins[idx];
                    (p.name.clone(), p.desc.clone(), p.enabled)
                };
                let mut new_enabled = enabled;
                let changed = ui
                    .horizontal(|ui| ui.checkbox(&mut new_enabled, &name).changed())
                    .inner;
                if changed {
                    app.plugins.plugins[idx].enabled = new_enabled;
                    app.log(format!(
                        "Plugin '{}' {}",
                        name,
                        if new_enabled { "enabled" } else { "disabled" }
                    ));
                }
                ui.label(RichText::new(&desc).small().color(Color32::GRAY));
            }
        }
        Menu::Help => {
            if ui.button("⌨ Shortcuts").clicked() {
                app.log("Ctrl+N/O/S/F/G/W | F8/F9 | Ctrl+Space | Ctrl+Shift+R");
                app.menu = None;
            }
            if ui.button("ℹ About").clicked() {
                app.log(format!("Geany-Rs v{} - Rust + egui IDE", crate::VERSION));
                app.menu = None;
            }
        }
    }
}
