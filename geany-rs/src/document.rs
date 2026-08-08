//! A single open document/buffer in the editor.

use crate::filetype::Filetype;

#[derive(Debug, Clone)]
pub struct Document {
    pub id: usize,
    pub name: String,
    pub path: Option<String>,
    pub content: String,
    pub ft: Filetype,
    pub modified: bool,
    pub cursor_line: usize,
    pub cursor_col: usize,
}

impl Document {
    pub fn new(id: usize) -> Self {
        Self {
            id,
            name: format!("untitled_{id}"),
            path: None,
            content: String::new(),
            ft: Filetype::PlainText,
            modified: false,
            cursor_line: 1,
            cursor_col: 1,
        }
    }

    pub fn from_file(path: &str, content: String) -> Self {
        let p = std::path::Path::new(path);
        let name = p
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| path.to_string());
        let ext = p
            .extension()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        Self {
            id: 0,
            name,
            path: Some(path.to_string()),
            content,
            ft: Filetype::from_ext(&ext),
            modified: false,
            cursor_line: 1,
            cursor_col: 1,
        }
    }
}
