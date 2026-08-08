//! Build & run commands per filetype, with `{file}`/`{name}` expansion.

use crate::filetype::Filetype;
use std::process::{Command, Stdio};

pub struct BuildSystem;

impl BuildSystem {
    pub fn cmds(ft: Filetype) -> Vec<(&'static str, &'static str)> {
        match ft {
            Filetype::Rust => vec![("🔨 Build (F8)", "cargo build"), ("▶ Run (F9)", "cargo run")],
            Filetype::C | Filetype::Cpp => vec![
                ("🔨 Compile (F8)", "gcc \"{file}\" -o \"{name}\" -Wall"),
                ("▶ Run (F9)", "\"./{name}\""),
            ],
            Filetype::Python => vec![("▶ Run (F9)", "python3 \"{file}\"")],
            Filetype::JavaScript => vec![("▶ Run (F9)", "node \"{file}\"")],
            Filetype::Html => vec![("🌐 Open (F9)", "xdg-open \"{file}\"")],
            _ => vec![],
        }
    }

    pub fn expand(cmd: &str, path: &Option<String>) -> String {
        let mut r = cmd.to_string();
        if let Some(p) = path {
            let pp = std::path::Path::new(p);
            r = r.replace("{file}", p);
            r = r.replace(
                "{name}",
                &pp.file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default(),
            );
        }
        r
    }

    /// Run `cmd` and append its output (and a status line) to `messages`.
    pub fn exec(cmd: &str, messages: &mut Vec<String>) {
        push_log(messages, format!("> {cmd}"));
        #[cfg(windows)]
        let (s, a) = ("cmd", "/C");
        #[cfg(not(windows))]
        let (s, a) = ("sh", "-c");
        if let Ok(mut c) = Command::new(s)
            .arg(a)
            .arg(cmd)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
        {
            use std::io::Read;
            if let Some(ref mut o) = c.stdout {
                let mut st = String::new();
                if o.read_to_string(&mut st).is_ok() && !st.is_empty() {
                    for l in st.lines().take(50) {
                        push_log(messages, l.to_string());
                    }
                }
            }
            if let Some(ref mut e) = c.stderr {
                let mut st = String::new();
                if e.read_to_string(&mut st).is_ok() && !st.is_empty() {
                    for l in st.lines().take(50) {
                        push_log(messages, format!("[err] {l}"));
                    }
                }
            }
            if let Ok(s) = c.wait() {
                push_log(
                    messages,
                    if s.success() {
                        "✓ Success".to_string()
                    } else {
                        format!("✗ Exit: {:?}", s.code())
                    },
                );
            }
        }
    }
}

fn push_log(messages: &mut Vec<String>, line: String) {
    messages.push(line);
    if messages.len() > 100 {
        messages.remove(0);
    }
}
