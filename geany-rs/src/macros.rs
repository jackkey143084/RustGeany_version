//! Macro recording and playback.

#[derive(Debug, Clone)]
pub struct MacroAction {
    pub kind: MacroActionKind,
    pub text: Option<String>,
}

#[derive(Debug, Clone)]
pub enum MacroActionKind {
    Insert,
    Delete,
    NewLine,
    Tab,
    Undo,
    Redo,
}

#[derive(Debug, Clone)]
pub struct Macro {
    pub name: String,
    pub actions: Vec<MacroAction>,
}

impl Macro {
    pub fn new(n: &str) -> Self {
        Self {
            name: n.to_string(),
            actions: Vec::new(),
        }
    }
}

pub struct MacroManager {
    pub recording: bool,
    pub current: Option<Macro>,
    pub saved: Vec<Macro>,
    pub count: usize,
}

impl Default for MacroManager {
    fn default() -> Self {
        Self::new()
    }
}

impl MacroManager {
    pub fn new() -> Self {
        Self {
            recording: false,
            current: None,
            saved: Vec::new(),
            count: 0,
        }
    }

    pub fn start(&mut self) {
        self.recording = true;
        self.current = Some(Macro::new(&format!("Macro {}", self.saved.len() + 1)));
        self.count = 0;
    }

    pub fn stop(&mut self) -> Option<Macro> {
        self.recording = false;
        if let Some(mut m) = self.current.take() {
            m.actions
                .retain(|a| !matches!(a.kind, MacroActionKind::Undo | MacroActionKind::Redo));
            if !m.actions.is_empty() {
                self.saved.push(m.clone());
                return Some(m);
            }
        }
        None
    }

    pub fn record(&mut self, kind: MacroActionKind, text: Option<String>) {
        if self.recording {
            self.count += 1;
            if let Some(m) = self.current.as_mut() {
                m.actions.push(MacroAction { kind, text });
            }
        }
    }

    /// Replay the most recently recorded macro against `content`, returning the new text.
    pub fn execute(&self, content: &str) -> String {
        let mut r = content.to_string();
        if let Some(m) = self.saved.last() {
            for a in &m.actions {
                match a.kind {
                    MacroActionKind::Insert => {
                        if let Some(t) = a.text.as_ref() {
                            r.push_str(t);
                        }
                    }
                    MacroActionKind::NewLine => r.push('\n'),
                    MacroActionKind::Tab => r.push_str("    "),
                    _ => {}
                }
            }
        }
        r
    }
}
