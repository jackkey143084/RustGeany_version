//! Native file/folder dialogs (thin wrappers over rfd).

use rfd::FileDialog;
use std::path::PathBuf;

pub fn open_file() -> Option<PathBuf> {
    FileDialog::new()
        .add_filter(
            "Source Files",
            &[
                "rs", "c", "cpp", "h", "py", "js", "ts", "html", "css", "json", "toml",
            ],
        )
        .add_filter("Geany Projects", &["geany"])
        .add_filter("All Files", &["*"])
        .pick_file()
}

pub fn save_file(default_name: &str) -> Option<PathBuf> {
    FileDialog::new()
        .set_file_name(default_name)
        .add_filter("Source Files", &["rs", "c", "cpp", "py", "js"])
        .add_filter("All Files", &["*"])
        .save_file()
}

pub fn save_project() -> Option<PathBuf> {
    FileDialog::new()
        .set_file_name("project.geany")
        .add_filter("Geany Project", &["geany"])
        .save_file()
}

pub fn pick_folder() -> Option<PathBuf> {
    FileDialog::new().pick_folder()
}
