//! Find & replace with optional regex, case-sensitivity, and whole-word matching.

use regex::Regex;

#[derive(Debug, Clone)]
pub struct FindReplace {
    pub search: String,
    pub replace: String,
    pub case_sens: bool,
    pub whole_word: bool,
    pub regex: bool,
}

impl Default for FindReplace {
    fn default() -> Self {
        Self::new()
    }
}

impl FindReplace {
    pub fn new() -> Self {
        Self {
            search: String::new(),
            replace: String::new(),
            case_sens: false,
            whole_word: false,
            regex: false,
        }
    }

    /// Returns the indices of lines that contain a match.
    pub fn search(&self, content: &str) -> Vec<usize> {
        if self.search.is_empty() {
            return vec![];
        }
        let n = if self.whole_word {
            format!(r"\b{}\b", regex::escape(&self.search))
        } else {
            regex::escape(&self.search)
        };
        let p = if self.case_sens { n } else { format!("(?i){n}") };
        if let Ok(re) = Regex::new(&p) {
            content
                .lines()
                .enumerate()
                .filter(|(_, l)| re.is_match(l))
                .map(|(i, _)| i)
                .collect()
        } else {
            vec![]
        }
    }

    pub fn replace(&self, content: &str) -> String {
        if self.search.is_empty() {
            return content.to_string();
        }
        let n = if self.whole_word {
            format!(r"\b{}\b", regex::escape(&self.search))
        } else {
            regex::escape(&self.search)
        };
        let p = if self.case_sens { n } else { format!("(?i){n}") };
        if let Ok(re) = Regex::new(&p) {
            re.replace_all(content, &self.replace).to_string()
        } else {
            content.to_string()
        }
    }
}
