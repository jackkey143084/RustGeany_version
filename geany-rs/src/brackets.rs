//! Bracket matching: find the counterpart of a bracket at the cursor.

#[derive(Debug, Clone)]
pub struct BracketHighlight {
    pub open_pos: Option<usize>,
    pub close_pos: Option<usize>,
    pub bracket_type: BracketType,
}

#[derive(Debug, Clone, Copy)]
pub enum BracketType {
    Paren,
    Curly,
    Square,
    Angle,
}

impl BracketHighlight {
    pub fn find(content: &str, cursor_pos: usize) -> Option<Self> {
        let chars: Vec<char> = content.chars().collect();
        if cursor_pos >= chars.len() {
            return None;
        }

        let c = chars[cursor_pos];
        let (open, close, bt) = match c {
            '(' | ')' => ('(', ')', BracketType::Paren),
            '{' | '}' => ('{', '}', BracketType::Curly),
            '[' | ']' => ('[', ']', BracketType::Square),
            '<' | '>' => ('<', '>', BracketType::Angle),
            _ => return None,
        };

        let is_open = c == open;
        let mut depth = 1;
        let mut i = cursor_pos as isize + if is_open { 1 } else { -1 };

        while i >= 0 && i < chars.len() as isize {
            let curr = chars[i as usize];
            if curr == open {
                depth += 1;
            } else if curr == close {
                depth -= 1;
            }
            if depth == 0 {
                return Some(Self {
                    open_pos: Some(if is_open { cursor_pos } else { i as usize }),
                    close_pos: Some(if is_open { i as usize } else { cursor_pos }),
                    bracket_type: bt,
                });
            }
            i += if is_open { 1 } else { -1 };
        }
        None
    }
}
