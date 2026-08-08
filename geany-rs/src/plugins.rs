//! Built-in plugin registry.

#[derive(Debug, Clone)]
pub struct Plugin {
    pub name: String,
    pub desc: String,
    pub author: String,
    pub version: String,
    pub enabled: bool,
}

pub struct PluginManager {
    pub plugins: Vec<Plugin>,
}

impl Default for PluginManager {
    fn default() -> Self {
        Self::new()
    }
}

impl PluginManager {
    pub fn new() -> Self {
        Self {
            plugins: vec![
                Plugin {
                    name: "CodeFormatter".into(),
                    desc: "Auto-format code on save".into(),
                    author: "Geany-Rs".into(),
                    version: "1.0.0".into(),
                    enabled: false,
                },
                Plugin {
                    name: "BracketHighlighter".into(),
                    desc: "Highlight matching brackets".into(),
                    author: "Geany-Rs".into(),
                    version: "1.0.0".into(),
                    enabled: false,
                },
                Plugin {
                    name: "TodoViewer".into(),
                    desc: "Show TODO/FIXME in sidebar".into(),
                    author: "Geany-Rs".into(),
                    version: "1.0.0".into(),
                    enabled: false,
                },
                Plugin {
                    name: "AutoSave".into(),
                    desc: "Auto-save every 60 seconds".into(),
                    author: "Geany-Rs".into(),
                    version: "1.0.0".into(),
                    enabled: false,
                },
            ],
        }
    }
}
