//! Built-in terminal emulator (file/shell commands).

use crate::VERSION;
use std::process::Command;

pub struct Terminal {
    pub visible: bool,
    pub history: Vec<String>,
    pub dir: String,
    pub input: String,
}

impl Default for Terminal {
    fn default() -> Self {
        Self {
            visible: false,
            history: Vec::new(),
            dir: ".".to_string(),
            input: String::new(),
        }
    }
}

impl Terminal {
    pub fn new() -> Self {
        let home = dirs::home_dir()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| ".".to_string());
        Self {
            visible: false,
            history: vec![
                format!("Geany-Rs Terminal v{VERSION}"),
                "Type 'help' for commands".to_string(),
            ],
            dir: home,
            input: String::new(),
        }
    }

    /// Execute `cmd` in the current directory, appending output to `history`.
    /// `messages` receives a one-line activity log (the IDE message panel).
    pub fn exec(&mut self, cmd: &str, messages: &mut Vec<String>) {
        if cmd.trim().is_empty() {
            return;
        }
        self.history.push(format!("$ {cmd}"));
        match cmd.trim() {
            "help" => {
                self.history
                    .push("help, clear, pwd, cd, ls, cat, mkdir, touch, rm, echo".to_string());
            }
            "clear" => {
                self.history.clear();
            }
            "pwd" => {
                self.history.push(self.dir.replace(&whoami::username(), "~"));
            }
            "whoami" => {
                self.history.push(whoami::username());
            }
            cmd if cmd.starts_with("cd ") => {
                let d = cmd.trim_start_matches("cd ").replace('~', &whoami::username());
                if let Ok(p) = std::fs::canonicalize(&d) {
                    self.dir = p.to_string_lossy().to_string();
                } else {
                    self.history.push(format!("cd: {d} not found"));
                }
            }
            "ls" => {
                if let Ok(e) = std::fs::read_dir(&self.dir) {
                    for x in e.filter_map(|e| e.ok()) {
                        self.history.push(x.file_name().to_string_lossy().to_string());
                    }
                }
            }
            cmd if cmd.starts_with("cat ") => {
                if let Ok(c) = std::fs::read_to_string(cmd.trim_start_matches("cat ")) {
                    for l in c.lines().take(30) {
                        self.history.push(l.to_string());
                    }
                }
            }
            cmd if cmd.starts_with("mkdir ") => {
                let _ = std::fs::create_dir_all(cmd.trim_start_matches("mkdir "));
            }
            cmd if cmd.starts_with("touch ") => {
                let _ = std::fs::write(cmd.trim_start_matches("touch "), "");
            }
            cmd if cmd.starts_with("rm ") => {
                let _ = std::fs::remove_file(cmd.trim_start_matches("rm "));
            }
            cmd if cmd.starts_with("echo ") => {
                self.history.push(cmd.trim_start_matches("echo ").to_string());
            }
            _ => {
                #[cfg(windows)]
                let (s, a) = ("cmd", "/C");
                #[cfg(not(windows))]
                let (s, a) = ("sh", "-c");
                if let Ok(o) = Command::new(s)
                    .arg(a)
                    .arg(cmd)
                    .current_dir(&self.dir)
                    .output()
                {
                    if !o.stdout.is_empty() {
                        for l in String::from_utf8_lossy(&o.stdout).lines().take(30) {
                            self.history.push(l.to_string());
                        }
                    }
                    if !o.stderr.is_empty() {
                        for l in String::from_utf8_lossy(&o.stderr).lines().take(30) {
                            self.history.push(format!("[err] {l}"));
                        }
                    }
                }
            }
        }
        if self.history.len() > 200 {
            self.history = self.history.split_off(self.history.len() - 200);
        }
        messages.push(format!("Executed: {cmd}"));
        if messages.len() > 100 {
            messages.remove(0);
        }
    }
}
