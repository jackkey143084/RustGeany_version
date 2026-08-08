//! Project management: load/save `.geany` project files.

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GeanyProject {
    pub name: String,
    pub description: String,
    pub base_path: String,
    pub file_patterns: Vec<String>,
    pub recent_files: Vec<String>,
    pub build_commands: Vec<BuildCmd>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BuildCmd {
    pub label: String,
    pub command: String,
    pub working_dir: String,
}

impl Default for GeanyProject {
    fn default() -> Self {
        Self {
            name: "New Project".to_string(),
            description: String::new(),
            base_path: String::new(),
            file_patterns: vec!["*.rs".to_string(), "*.c".to_string()],
            recent_files: Vec::new(),
            build_commands: vec![
                BuildCmd {
                    label: "Build".to_string(),
                    command: "cargo build".to_string(),
                    working_dir: ".".to_string(),
                },
                BuildCmd {
                    label: "Run".to_string(),
                    command: "cargo run".to_string(),
                    working_dir: ".".to_string(),
                },
            ],
        }
    }
}

impl GeanyProject {
    pub fn save(&self, path: &str) -> Result<(), String> {
        std::fs::write(
            path,
            serde_json::to_string_pretty(self).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())
    }
    pub fn load(path: &str) -> Result<Self, String> {
        serde_json::from_str(&std::fs::read_to_string(path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())
    }
}
