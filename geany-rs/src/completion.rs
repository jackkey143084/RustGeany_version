//! Auto-completion: keyword + symbol suggestions by prefix.

use crate::filetype::Filetype;
use egui::Color32;

#[derive(Debug, Clone)]
pub struct CompletionItem {
    pub label: String,
    pub kind: CompletionKind,
    pub detail: String,
    pub insert: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CompletionKind {
    Keyword,
    Function,
    Type,
    Snippet,
}

impl CompletionKind {
    pub fn icon(&self) -> &'static str {
        match self {
            CompletionKind::Keyword => "🔑",
            CompletionKind::Function => "ƒ",
            CompletionKind::Type => "T",
            CompletionKind::Snippet => "⚡",
        }
    }
    pub fn color(&self) -> Color32 {
        match self {
            CompletionKind::Keyword => Color32::from_rgb(86, 156, 214),
            CompletionKind::Function => Color32::from_rgb(220, 220, 170),
            CompletionKind::Type => Color32::from_rgb(78, 201, 176),
            CompletionKind::Snippet => Color32::from_rgb(206, 145, 120),
        }
    }
}

pub struct AutoCompleter {
    pub enabled: bool,
    pub show: bool,
    pub items: Vec<CompletionItem>,
    pub selected: usize,
}

impl Default for AutoCompleter {
    fn default() -> Self {
        Self::new()
    }
}

impl AutoCompleter {
    pub fn new() -> Self {
        Self {
            enabled: true,
            show: false,
            items: Vec::new(),
            selected: 0,
        }
    }

    fn keywords(ft: Filetype) -> Vec<(&'static str, &'static str, &'static str)> {
        match ft {
            Filetype::Rust => vec![
                ("fn", "fn name() {}", "Function"),
                ("let", "let x = val", "Variable"),
                ("let mut", "let mut x = val", "Mutable"),
                ("struct", "struct Name {}", "Struct"),
                ("impl", "impl Type {}", "Impl"),
                ("enum", "enum Name {}", "Enum"),
                ("trait", "trait Name {}", "Trait"),
                ("match", "match x {}", "Match"),
                ("if", "if cond {}", "If"),
                ("for", "for x in iter {}", "For"),
                ("while", "while cond {}", "While"),
                ("return", "return val;", "Return"),
                ("pub", "pub item", "Public"),
            ],
            Filetype::Python => vec![
                ("def", "def func_name():", "Function"),
                ("class", "class Name:", "Class"),
                ("if", "if condition:", "If"),
                ("for", "for item in iter:", "For"),
                ("while", "while condition:", "While"),
                ("try", "try:", "Try"),
                ("except", "except Exception:", "Except"),
                ("with", "with open() as f:", "With"),
                ("import", "import module", "Import"),
                ("from", "from module import", "From"),
                ("async", "async def func():", "Async"),
                ("lambda", "lambda x: x", "Lambda"),
            ],
            Filetype::JavaScript => vec![
                ("function", "function name() {}", "Function"),
                ("const", "const x = val", "Const"),
                ("let", "let x = val", "Let"),
                ("class", "class Name {}", "Class"),
                ("async", "async function() {}", "Async"),
                ("import", "import x from 'mod'", "Import"),
                ("export", "export x", "Export"),
                ("if", "if (cond) {}", "If"),
                ("for", "for (let i = 0; i < n; i++) {}", "For"),
                ("try", "try {} catch (e) {}", "Try"),
            ],
            _ => vec![],
        }
    }

    pub fn trigger(&mut self, content: &str, ft: Filetype, symbols: &[String]) {
        self.items.clear();
        self.selected = 0;

        let word: String = content
            .chars()
            .rev()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        if word.is_empty() {
            self.show = false;
            return;
        }

        for (label, insert, detail) in Self::keywords(ft) {
            if label.to_lowercase().starts_with(&word.to_lowercase()) {
                self.items.push(CompletionItem {
                    label: label.to_string(),
                    kind: CompletionKind::Keyword,
                    detail: detail.to_string(),
                    insert: insert.to_string(),
                });
            }
        }

        for sym in symbols {
            if sym.to_lowercase().starts_with(&word.to_lowercase()) {
                self.items.push(CompletionItem {
                    label: sym.clone(),
                    kind: CompletionKind::Function,
                    detail: "Symbol".to_string(),
                    insert: sym.clone(),
                });
            }
        }

        self.show = !self.items.is_empty();
    }

    pub fn next(&mut self) {
        if !self.items.is_empty() {
            self.selected = (self.selected + 1) % self.items.len();
        }
    }
    pub fn prev(&mut self) {
        if !self.items.is_empty() {
            self.selected = if self.selected == 0 {
                self.items.len() - 1
            } else {
                self.selected - 1
            };
        }
    }
    pub fn insert(&self) -> Option<String> {
        self.items.get(self.selected).map(|i| i.insert.clone())
    }
}
