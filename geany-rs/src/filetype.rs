//! File type detection for source files.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Filetype {
    PlainText,
    C,
    Cpp,
    Rust,
    Python,
    JavaScript,
    TypeScript,
    Html,
    Css,
    Json,
    Markdown,
    Yaml,
    Toml,
    Go,
    Java,
    Php,
    Sql,
    Shell,
}

impl Filetype {
    pub fn from_ext(ext: &str) -> Self {
        match ext.to_lowercase().as_str() {
            "c" => Self::C,
            "cpp" | "cc" | "cxx" | "h" | "hpp" => Self::Cpp,
            "rs" => Self::Rust,
            "py" => Self::Python,
            "js" | "mjs" => Self::JavaScript,
            "ts" | "tsx" => Self::TypeScript,
            "html" | "htm" => Self::Html,
            "css" => Self::Css,
            "json" => Self::Json,
            "md" => Self::Markdown,
            "yaml" | "yml" => Self::Yaml,
            "toml" => Self::Toml,
            "go" => Self::Go,
            "java" => Self::Java,
            "php" => Self::Php,
            "sql" => Self::Sql,
            "sh" | "bash" => Self::Shell,
            _ => Self::PlainText,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::PlainText => "Plain",
            Self::C => "C",
            Self::Cpp => "C++",
            Self::Rust => "Rust",
            Self::Python => "Python",
            Self::JavaScript => "JavaScript",
            Self::TypeScript => "TypeScript",
            Self::Html => "HTML",
            Self::Css => "CSS",
            Self::Json => "JSON",
            Self::Markdown => "Markdown",
            Self::Yaml => "YAML",
            Self::Toml => "TOML",
            Self::Go => "Go",
            Self::Java => "Java",
            Self::Php => "PHP",
            Self::Sql => "SQL",
            Self::Shell => "Shell",
        }
    }
}
