//! Symbol outline parser (functions, structs, enums, etc.).

use crate::filetype::Filetype;
use egui::Color32;
use regex::Regex;

#[derive(Debug, Clone)]
pub struct Symbol {
    pub name: String,
    pub kind: SymbolKind,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SymbolKind {
    Function,
    Struct,
    Enum,
    Trait,
    Class,
    Module,
}

impl SymbolKind {
    pub fn icon(&self) -> &'static str {
        match self {
            SymbolKind::Function => "ƒ",
            SymbolKind::Struct => "S",
            SymbolKind::Enum => "E",
            SymbolKind::Trait => "T",
            SymbolKind::Class => "C",
            SymbolKind::Module => "M",
        }
    }
    pub fn color(&self) -> Color32 {
        match self {
            SymbolKind::Function => Color32::from_rgb(230, 192, 123),
            SymbolKind::Struct | SymbolKind::Class => Color32::from_rgb(78, 201, 176),
            SymbolKind::Enum => Color32::from_rgb(86, 156, 214),
            SymbolKind::Trait => Color32::from_rgb(206, 145, 120),
            SymbolKind::Module => Color32::from_rgb(197, 134, 192),
        }
    }
}

pub struct SymbolParser;

impl SymbolParser {
    pub fn parse(content: &str, ft: Filetype) -> Vec<Symbol> {
        let mut syms = Vec::new();
        let pats: Vec<(&str, SymbolKind)> = match ft {
            Filetype::Rust => vec![
                (r"(?m)^(?:pub\s+)?(?:async\s+)?fn\s+(\w+)", SymbolKind::Function),
                (r"(?m)^(?:pub\s+)?struct\s+(\w+)", SymbolKind::Struct),
                (r"(?m)^(?:pub\s+)?enum\s+(\w+)", SymbolKind::Enum),
                (r"(?m)^(?:pub\s+)?trait\s+(\w+)", SymbolKind::Trait),
                (r"(?m)^(?:pub\s+)?mod\s+(\w+)", SymbolKind::Module),
            ],
            Filetype::Python => vec![
                (r"(?m)^class\s+(\w+)", SymbolKind::Class),
                (r"(?m)^(?:async\s+)?def\s+(\w+)", SymbolKind::Function),
            ],
            Filetype::JavaScript | Filetype::TypeScript => vec![
                (r"(?m)^class\s+(\w+)", SymbolKind::Class),
                (r"(?m)^function\s+(\w+)", SymbolKind::Function),
            ],
            _ => vec![],
        };

        for (pat, kind) in pats {
            if let Ok(re) = Regex::new(pat) {
                for cap in re.captures_iter(content) {
                    if let Some(m) = cap.get(1) {
                        syms.push(Symbol {
                            name: m.as_str().to_string(),
                            kind: kind.clone(),
                            line: content[..m.start()].matches('\n').count(),
                        });
                    }
                }
            }
        }
        syms.sort_by_key(|s| s.line);
        syms
    }
    pub fn names(syms: &[Symbol]) -> Vec<String> {
        syms.iter().map(|s| s.name.clone()).collect()
    }
}
