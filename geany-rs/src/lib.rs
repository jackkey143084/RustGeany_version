//! Geany-Rs - a lightweight IDE built with Rust and egui.
//!
//! Features:
//! - Project management (.geany project files)
//! - Auto-completion (language keywords + parsed symbols)
//! - Plugin system
//! - Macros (record / playback)
//! - Code folding (clickable gutter)
//! - Bracket matching
//! - Syntax highlighting
//! - Auto-indent
//! - Multiple themes

pub mod app;
pub mod brackets;
pub mod build_system;
pub mod completion;
pub mod document;
pub mod file_dialogs;
pub mod filetype;
pub mod find_replace;
pub mod folding;
pub mod macros;
pub mod menu;
pub mod plugins;
pub mod project;
pub mod symbols;
pub mod syntax;
pub mod terminal;
pub mod themes;

pub use app::GeanyApp;

pub const VERSION: &str = "0.6.1";

#[cfg(test)]
mod tests;
