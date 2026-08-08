//! The main application state and egui rendering.

use crate::brackets::BracketHighlight;
use crate::build_system::BuildSystem;
use crate::completion::AutoCompleter;
use crate::document::Document;
use crate::file_dialogs;
use crate::filetype::Filetype;
use crate::folding::FoldState;
use crate::macros::{MacroActionKind, MacroManager};
use crate::menu::{menu_bar, menu_dropdown, Menu, SidebarTab};
use crate::plugins::PluginManager;
use crate::project::GeanyProject;
use crate::symbols::SymbolParser;
use crate::terminal::Terminal;
use crate::themes::{Theme, ThemeColors};
use crate::find_replace::FindReplace;
use egui::{Align, Color32, ComboBox, FontId, RichText, ScrollArea, TextEdit, Window};

pub struct GeanyApp {
    pub docs: Vec<Document>,
    pub active: Option<usize>,
    pub project: Option<GeanyProject>,
    pub sidebar: bool,
    pub sidebar_tab: SidebarTab,
    pub messages: Vec<String>,
    pub terminal: Terminal,
    pub completer: AutoCompleter,
    pub macros: MacroManager,
    pub plugins: PluginManager,
    pub theme: Theme,
    pub theme_colors: ThemeColors,
    pub find: FindReplace,
    pub show_find: bool,
    pub show_goto: bool,
    pub goto_line: String,
    pub fold: FoldState,
    pub bracket: Option<BracketHighlight>,
    pub menu: Option<Menu>,
    pub menu_anchor: egui::Pos2,
    pub line_numbers: bool,
    pub word_wrap: bool,
}

impl GeanyApp {
    pub fn new(_: &eframe::CreationContext<'_>) -> Self {
        let theme = Theme::Dark;
        let mut app = Self {
            docs: vec![Document::new(1)],
            active: Some(0),
            project: None,
            sidebar: true,
            sidebar_tab: SidebarTab::Files,
            messages: vec![
                format!("Geany-Rs v{} - Rust + egui IDE", crate::VERSION),
                "Features: folding, brackets, themes, syntax, completion".to_string(),
            ],
            terminal: Terminal::new(),
            completer: AutoCompleter::new(),
            macros: MacroManager::new(),
            plugins: PluginManager::new(),
            theme,
            theme_colors: ThemeColors::from_theme(theme),
            find: FindReplace::new(),
            show_find: false,
            show_goto: false,
            goto_line: String::new(),
            fold: FoldState::new(),
            bracket: None,
            menu: None,
            menu_anchor: egui::pos2(0.0, 0.0),
            line_numbers: true,
            word_wrap: false,
        };
        if let Some(d) = app.docs.first_mut() {
            d.content = include_str!("example.rs").to_string();
            d.ft = Filetype::Rust;
            d.name = "example.rs".to_string();
        }
        app.fold.parse(&app.docs[0].content);
        app
    }

    pub fn log(&mut self, m: impl Into<String>) {
        self.messages.push(m.into());
        if self.messages.len() > 100 {
            self.messages.remove(0);
        }
    }

    pub fn new_doc(&mut self) {
        let id = self.docs.len() + 1;
        self.docs.push(Document::new(id));
        self.active = Some(self.docs.len() - 1);
    }

    pub fn close_doc(&mut self, i: usize) {
        if self.docs.len() > 1 {
            self.docs.remove(i);
            if let Some(a) = self.active {
                self.active = Some(if a >= i && a > 0 {
                    a - 1
                } else if a >= self.docs.len() {
                    self.docs.len() - 1
                } else {
                    a
                });
            }
        }
    }

    pub fn open_file(&mut self) {
        if let Some(p) = file_dialogs::open_file() {
            let s = p.to_string_lossy().to_string();
            if s.ends_with(".geany") {
                if let Ok(pr) = GeanyProject::load(&s) {
                    self.project = Some(pr.clone());
                    self.log(format!("Opened project: {}", pr.name));
                }
            } else if let Ok(c) = std::fs::read_to_string(&s) {
                let mut d = Document::from_file(&s, c);
                d.id = self.docs.len() + 1;
                self.docs.push(d);
                self.active = Some(self.docs.len() - 1);
                let content = self.docs.last().unwrap().content.clone();
                self.fold.parse(&content);
                self.log(format!("Opened: {s}"));
            }
        }
    }

    pub fn save_file(&mut self) {
        if let Some(i) = self.active {
            let d = &mut self.docs[i];
            let n = d
                .path
                .as_ref()
                .map(|p| {
                    std::path::Path::new(p)
                        .file_name()
                        .map(|f| f.to_string_lossy().to_string())
                        .unwrap_or_else(|| d.name.clone())
                })
                .unwrap_or_else(|| d.name.clone());
            if let Some(p) = file_dialogs::save_file(&n) {
                let s = p.to_string_lossy().to_string();
                if std::fs::write(&s, &d.content).is_ok() {
                    d.path = Some(s.clone());
                    d.modified = false;
                    d.name = std::path::Path::new(&s)
                        .file_name()
                        .map(|f| f.to_string_lossy().to_string())
                        .unwrap_or_default();
                    self.log(format!("Saved: {s}"));
                }
            }
        }
    }

    pub fn save_project(&mut self) {
        if let Some(p) = self.project.as_ref()
            && let Some(path) = file_dialogs::save_project()
        {
            let s = path.to_string_lossy().to_string();
            if p.save(&s).is_ok() {
                self.log(format!("Project saved: {s}"));
            }
        }
    }

    pub fn open_project(&mut self) {
        if let Some(p) = file_dialogs::pick_folder() {
            let s = p.to_string_lossy().to_string();
            let name = std::path::Path::new(&s)
                .file_name()
                .map(|f| f.to_string_lossy().to_string())
                .unwrap_or_else(|| "Project".to_string());
            let pr = GeanyProject {
                name,
                base_path: s.clone(),
                ..Default::default()
            };
            self.project = Some(pr);
            self.log(format!("Opened: {s}"));
        }
    }

    pub fn new_project(&mut self) {
        self.project = Some(GeanyProject::default());
        self.log("New project created");
    }

    /// Replay the last macro into the active document (if any).
    pub fn run_last_macro(&mut self) {
        if let Some(i) = self.active {
            let new_content = self.macros.execute(&self.docs[i].content);
            if let Some(d) = self.docs.get_mut(i) {
                d.content = new_content;
                d.modified = true;
                self.fold.parse(&d.content);
            }
        }
    }

    /// Insert a completion snippet into the active document.
    fn insert_completion(&mut self) {
        if let Some(t) = self.completer.insert()
            && let Some(i) = self.active
            && let Some(d) = self.docs.get_mut(i)
        {
            d.content.push_str(&t);
            d.modified = true;
            self.fold.parse(&d.content);
        }
        self.completer.show = false;
    }

    /// Apply the active document's first build command (F8).
    fn build_first(&mut self) {
        if let Some(i) = self.active {
            let (cmd, path) = {
                let d = &self.docs[i];
                let cmd = BuildSystem::cmds(d.ft).first().map(|(_, c)| c.to_string());
                (cmd, d.path.clone())
            };
            if let Some(cmd) = cmd {
                BuildSystem::exec(&BuildSystem::expand(&cmd, &path), &mut self.messages);
            }
        }
    }

    /// Apply the active document's second (or fallback first) build command (F9).
    fn build_run(&mut self) {
        if let Some(i) = self.active {
            let (cmd, path) = {
                let d = &self.docs[i];
                let cmds = BuildSystem::cmds(d.ft);
                let cmd = cmds.get(1).or_else(|| cmds.first()).map(|(_, c)| c.to_string());
                (cmd, d.path.clone())
            };
            if let Some(cmd) = cmd {
                BuildSystem::exec(&BuildSystem::expand(&cmd, &path), &mut self.messages);
            }
        }
    }

    /// Trigger auto-completion from the active document's current text.
    fn trigger_completion(&mut self) {
        if !self.completer.enabled {
            return;
        }
        if let Some(i) = self.active {
            let (content, ft) = {
                let d = &self.docs[i];
                (d.content.clone(), d.ft)
            };
            let syms = SymbolParser::parse(&content, ft);
            self.completer
                .trigger(&content, ft, &SymbolParser::names(&syms));
        }
    }
}

impl eframe::App for GeanyApp {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let mods = ctx.input(|i| i.modifiers);

        // Keyboard shortcuts
        if mods.command && ctx.input(|i| i.key_pressed(egui::Key::N)) {
            self.new_doc();
        }
        if mods.command && ctx.input(|i| i.key_pressed(egui::Key::O)) {
            self.open_file();
        }
        if mods.command && ctx.input(|i| i.key_pressed(egui::Key::S)) {
            self.save_file();
        }
        if mods.command && ctx.input(|i| i.key_pressed(egui::Key::F)) {
            self.show_find = !self.show_find;
        }
        if mods.command && ctx.input(|i| i.key_pressed(egui::Key::G)) {
            self.show_goto = true;
        }
        if mods.command && ctx.input(|i| i.key_pressed(egui::Key::W))
            && let Some(i) = self.active
        {
            self.close_doc(i);
        }
        if mods.command && ctx.input(|i| i.key_pressed(egui::Key::Space)) {
            self.trigger_completion();
        }
        if mods.command && mods.shift && ctx.input(|i| i.key_pressed(egui::Key::R)) {
            if self.macros.recording {
                if let Some(m) = self.macros.stop() {
                    self.log(format!("Saved: {}", m.name));
                }
            } else {
                self.macros.start();
            }
        }
        if self.completer.show {
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                self.completer.next();
            }
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                self.completer.prev();
            }
            if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
                self.insert_completion();
            }
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.completer.show = false;
            }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::F8)) {
            self.build_first();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::F9)) {
            self.build_run();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.show_find = false;
            self.show_goto = false;
            self.menu = None;
        }

        ctx.set_visuals(if self.theme.is_dark() {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        });

        // Toolbar + menu bar
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            menu_bar(self, ui);
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("📄").clicked() {
                    self.new_doc();
                }
                if ui.button("📂").clicked() {
                    self.open_file();
                }
                if ui.button("💾").clicked() {
                    self.save_file();
                }
                ui.separator();
                if ui
                    .button(if self.macros.recording { "⏹" } else { "⏺" })
                    .on_hover_text("Record Macro (Ctrl+Shift+R)")
                    .clicked()
                {
                    if self.macros.recording {
                        if let Some(m) = self.macros.stop() {
                            self.log(format!("Saved: {}", m.name));
                        }
                    } else {
                        self.macros.start();
                    }
                }
                ui.separator();
                ui.toggle_value(&mut self.sidebar, "📑").on_hover_text("Toggle sidebar");
                ui.toggle_value(&mut self.terminal.visible, "🖥").on_hover_text("Toggle terminal");
                ComboBox::from_id_salt("theme")
                    .selected_text(self.theme.name())
                    .show_ui(ui, |ui| {
                        for t in Theme::all() {
                            ui.selectable_value(&mut self.theme, t, t.name());
                        }
                    });
            });
        });

        // Menu dropdown anchored under the button that opened it (fixed position).
        if let Some(m) = self.menu {
            let anchor = self.menu_anchor;
            Window::new(format!("{m:?}"))
                .collapsible(false)
                .resizable(false)
                .movable(false)
                .title_bar(false)
                .auto_sized()
                .anchor(egui::Align2::LEFT_TOP, [anchor.x, anchor.y])
                .show(ctx, |ui| menu_dropdown(self, ui, m));
        }

        // Sidebar
        if self.sidebar {
            egui::SidePanel::left("sidebar")
                .resizable(true)
                .default_width(230.0)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        for (tab, icon) in [
                            (SidebarTab::Files, "📁"),
                            (SidebarTab::Symbols, "🔣"),
                            (SidebarTab::Macros, "⏺"),
                            (SidebarTab::Plugins, "🔌"),
                            (SidebarTab::Project, "📁"),
                        ] {
                            let mut sel = self.sidebar_tab == tab;
                            if ui.toggle_value(&mut sel, icon).clicked() {
                                self.sidebar_tab = tab;
                            }
                        }
                    });
                    ui.separator();

                    match self.sidebar_tab {
                        SidebarTab::Files => {
                            ScrollArea::vertical().show(ui, |ui| {
                                for (i, d) in self.docs.iter().enumerate() {
                                    let a = self.active == Some(i);
                                    let mut t = RichText::new(&d.name);
                                    if d.modified {
                                        t = t.color(Color32::from_rgb(255, 200, 0));
                                    }
                                    if a {
                                        t = t.strong();
                                    }
                                    if ui.selectable_label(a, t).clicked() {
                                        self.active = Some(i);
                                    }
                                }
                            });
                        }
                        SidebarTab::Symbols => {
                            if let Some(i) = self.active {
                                let syms =
                                    SymbolParser::parse(&self.docs[i].content, self.docs[i].ft);
                                if syms.is_empty() {
                                    ui.label(RichText::new("No symbols").color(Color32::GRAY));
                                } else {
                                    ScrollArea::vertical().show(ui, |ui| {
                                        for s in &syms {
                                            ui.horizontal(|ui| {
                                                ui.label(RichText::new(s.kind.icon()).color(s.kind.color()));
                                                if ui.link(&s.name).clicked()
                                                    && let Some(d) = self.docs.get_mut(i)
                                                {
                                                    d.cursor_line = s.line + 1;
                                                }
                                            });
                                        }
                                    });
                                }
                            }
                        }
                        SidebarTab::Macros => {
                            if self.macros.recording {
                                ui.label(
                                    RichText::new(format!("⏺ {} actions", self.macros.count))
                                        .color(Color32::from_rgb(255, 100, 100)),
                                );
                            } else {
                                ui.label("Not recording");
                            }
                            ui.separator();
                            if self.macros.saved.is_empty() {
                                ui.label("No macros");
                            } else {
                                let mut remove: Option<usize> = None;
                                let mut run = false;
                                for (i, m) in self.macros.saved.iter().enumerate() {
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
                                    self.run_last_macro();
                                }
                                if let Some(i) = remove {
                                    self.macros.saved.remove(i);
                                }
                            }
                        }
                        SidebarTab::Plugins => {
                            let count = self.plugins.plugins.len();
                            for idx in 0..count {
                                let (name, desc, enabled) = {
                                    let p = &self.plugins.plugins[idx];
                                    (p.name.clone(), p.desc.clone(), p.enabled)
                                };
                                let mut new_enabled = enabled;
                                let changed = ui
                                    .horizontal(|ui| {
                                        ui.checkbox(&mut new_enabled, &name).changed()
                                    })
                                    .inner;
                                if changed {
                                    self.plugins.plugins[idx].enabled = new_enabled;
                                    self.log(format!(
                                        "Plugin '{}' {}",
                                        name,
                                        if new_enabled { "enabled" } else { "disabled" }
                                    ));
                                }
                                ui.label(RichText::new(&desc).small().color(Color32::GRAY));
                            }
                        }
                        SidebarTab::Project => {
                            if let Some(p) = self.project.as_ref() {
                                ui.label(RichText::new(&p.name).strong());
                            } else {
                                ui.label("No project");
                            }
                        }
                    }
                });
        }

        // Main editor area
        egui::CentralPanel::default().show(ctx, |ui| {
            ScrollArea::horizontal().show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (i, d) in self.docs.iter().enumerate() {
                        let a = self.active == Some(i);
                        let mut l = d.name.clone();
                        if d.modified {
                            l.push_str(" ●");
                        }
                        if ui.selectable_label(a, l).clicked() {
                            self.active = Some(i);
                            let content = self.docs[i].content.clone();
                            self.fold.parse(&content);
                        }
                    }
                    if ui.button("+").clicked() {
                        self.new_doc();
                    }
                });
            });
            ui.separator();

            if self.show_find {
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label("🔍 Find:");
                        TextEdit::singleline(&mut self.find.search)
                            .desired_width(150.0)
                            .show(ui);
                        if ui.button("Find").clicked()
                            && let Some(i) = self.active
                        {
                            let r = self.find.search(&self.docs[i].content);
                            self.log(format!("Found {} matches", r.len()));
                        }
                        ui.separator();
                        ui.label("↔ Replace:");
                        TextEdit::singleline(&mut self.find.replace)
                            .desired_width(150.0)
                            .show(ui);
                        if ui.button("Replace All").clicked()
                            && let Some(i) = self.active
                        {
                            self.docs[i].content = self.find.replace(&self.docs[i].content);
                            let content = self.docs[i].content.clone();
                            self.fold.parse(&content);
                        }
                        if ui.button("✕").clicked() {
                            self.show_find = false;
                        }
                    });
                });
                ui.separator();
            }

            if let Some(i) = self.active
                && let Some(d) = self.docs.get_mut(i)
            {
                ui.horizontal(|ui| {
                    ui.label(format!("📝 {}", d.ft.name()));
                    ComboBox::from_id_salt("ft")
                        .selected_text(d.ft.name())
                        .show_ui(ui, |ui| {
                            for ft in [
                                Filetype::Rust,
                                Filetype::C,
                                Filetype::Cpp,
                                Filetype::Python,
                                Filetype::JavaScript,
                                Filetype::TypeScript,
                                Filetype::Html,
                                Filetype::Css,
                                Filetype::Json,
                                Filetype::PlainText,
                            ] {
                                ui.selectable_value(&mut d.ft, ft, ft.name());
                            }
                        });
                    ui.separator();
                    ui.label(format!("Ln {}, Col {}", d.cursor_line, d.cursor_col));
                    if d.modified {
                        ui.label(RichText::new("●").color(Color32::from_rgb(255, 200, 0)));
                    }
                    if ui.button("✨ Complete").clicked() {
                        let (content, ft) = (d.content.clone(), d.ft);
                        let syms = SymbolParser::parse(&content, ft);
                        self.completer
                            .trigger(&content, ft, &SymbolParser::names(&syms));
                    }
                });
                ui.separator();

                let line_numbers = self.line_numbers;
                let word_wrap = self.word_wrap;
                ScrollArea::vertical().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if line_numbers {
                            ui.vertical(|ui| {
                                ui.set_width(50.0);
                                let lines = d.content.lines().count().max(1);
                                let vlines = self.fold.get_visual_lines(lines);
                                for ln in 1..=lines {
                                    if let Some(vl) = vlines.get(ln - 1) {
                                        if !vl.visible {
                                            ui.label(RichText::new("...").small().color(Color32::GRAY));
                                        } else {
                                            if vl.is_fold_start {
                                                let txt = if vl.fold_collapsed { "▶" } else { "▼" };
                                                let r = ui.put(
                                                    ui.available_rect_before_wrap().expand(2.0),
                                                    egui::Button::new(txt).small(),
                                                );
                                                if r.clicked() {
                                                    self.fold.toggle(vl.line);
                                                }
                                            }
                                            ui.label(
                                                RichText::new(format!("{ln:>4}"))
                                                    .small()
                                                    .monospace()
                                                    .color(Color32::GRAY),
                                            );
                                        }
                                    }
                                }
                            });
                            ui.separator();
                        }

                        self.bracket = BracketHighlight::find(&d.content, d.content.len().min(100));

                        let mut text = d.content.clone();
                        TextEdit::multiline(&mut text)
                            .font(FontId::monospace(14.0))
                            .desired_width(if word_wrap { 800.0 } else { f32::INFINITY })
                            .show(ui);
                        if text != d.content {
                            self.macros.record(MacroActionKind::Insert, Some(text.clone()));
                            d.content = text;
                            d.modified = true;
                            self.fold.parse(&d.content);
                        }
                    });
                });
            }
        });

        // Completion popup
        if self.completer.show && !self.completer.items.is_empty() {
            Window::new("Completions")
                .collapsible(false)
                .resizable(false)
                .auto_sized()
                .anchor(egui::Align2::LEFT_BOTTOM, [50.0, 400.0])
                .show(ctx, |ui| {
                    for (i, item) in self.completer.items.iter().enumerate() {
                        let sel = i == self.completer.selected;
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(item.kind.icon()).color(item.kind.color()));
                            ui.label(if sel {
                                RichText::new(&item.label).strong()
                            } else {
                                RichText::new(&item.label)
                            });
                        });
                        ui.label(RichText::new(&item.detail).small().color(Color32::GRAY));
                    }
                    ui.separator();
                    ui.label("↑↓ Navigate  Enter Insert  Esc Close");
                });
        }

        // Status bar
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if let Some(i) = self.active
                    && let Some(d) = self.docs.get(i)
                {
                    ui.label(RichText::new(&d.name).small().strong());
                    ui.separator();
                    ui.label(RichText::new(format!("Ln {}, Col {}", d.cursor_line, d.cursor_col)).small());
                    ui.separator();
                    ui.label(RichText::new(d.ft.name()).small());
                }
                if let Some(p) = self.project.as_ref() {
                    ui.separator();
                    ui.label(
                        RichText::new(format!("📁 {}", p.name))
                            .small()
                            .color(Color32::from_rgb(200, 150, 100)),
                    );
                }
                if self.macros.recording {
                    ui.separator();
                    ui.label(RichText::new("⏺ REC").small().color(Color32::from_rgb(255, 100, 100)));
                }
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{} folds", self.fold.regions.len()))
                            .small()
                            .color(Color32::GRAY),
                    );
                    ui.separator();
                    ui.label(
                        RichText::new(format!("Geany-Rs v{}", crate::VERSION))
                            .small()
                            .color(Color32::GRAY),
                    );
                });
            });
        });

        // Messages panel
        egui::TopBottomPanel::bottom("messages")
            .resizable(true)
            .default_height(80.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("📋");
                    if ui.button("Clear").clicked() {
                        self.messages.clear();
                    }
                });
                ui.separator();
                ScrollArea::vertical().show(ui, |ui| {
                    for m in &self.messages {
                        ui.label(m);
                    }
                });
            });

        // Terminal panel
        if self.terminal.visible {
            egui::TopBottomPanel::bottom("terminal")
                .resizable(true)
                .default_height(150.0)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("🖥 Terminal:");
                        if ui.button("Clear").clicked() {
                            self.terminal.history.clear();
                        }
                    });
                    ui.separator();
                    ScrollArea::vertical().show(ui, |ui| {
                        ui.label(
                            RichText::new(self.terminal.history.join("\n"))
                                .monospace()
                                .size(12.0),
                        );
                    });
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label("$");
                        let r = TextEdit::singleline(&mut self.terminal.input).show(ui);
                        if r.response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            let input = std::mem::take(&mut self.terminal.input);
                            let mut terminal = std::mem::take(&mut self.terminal);
                            terminal.exec(&input, &mut self.messages);
                            self.terminal = terminal;
                        }
                    });
                });
        }

        // Go to line dialog
        if self.show_goto {
            Window::new("Go to Line")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label("Line:");
                    TextEdit::singleline(&mut self.goto_line)
                        .desired_width(100.0)
                        .show(ui)
                        .response
                        .request_focus();
                    ui.horizontal(|ui| {
                        if ui.button("Go").clicked() {
                            if let Ok(l) = self.goto_line.parse::<usize>()
                                && let Some(i) = self.active
                                && let Some(d) = self.docs.get_mut(i)
                            {
                                d.cursor_line = l;
                            }
                            self.show_goto = false;
                            self.goto_line.clear();
                        }
                        if ui.button("Cancel").clicked() {
                            self.show_goto = false;
                            self.goto_line.clear();
                        }
                    });
                });
        }
    }
}
