//! Code folding: brace-based foldable block detection and visibility.

#[derive(Debug, Clone)]
pub struct FoldRegion {
    pub start: usize,
    pub end: usize,
    pub collapsed: bool,
    pub level: usize,
}

#[derive(Debug, Clone)]
pub struct FoldState {
    pub regions: Vec<FoldRegion>,
    pub hovered_line: Option<usize>,
}

impl Default for FoldState {
    fn default() -> Self {
        Self::new()
    }
}

impl FoldState {
    pub fn new() -> Self {
        Self {
            regions: Vec::new(),
            hovered_line: None,
        }
    }

    /// Scan brace nesting to discover foldable blocks (line ranges).
    /// Each region is `[start, end]` inclusive in 0-based line indices.
    pub fn parse(&mut self, content: &str) {
        self.regions.clear();
        let lines: Vec<&str> = content.lines().collect();
        if lines.is_empty() {
            return;
        }
        let mut stack: Vec<usize> = Vec::new();
        let mut depth: i64 = 0;

        for (i, line) in lines.iter().enumerate() {
            let trimmed = line.trim();
            // Ignore braces inside line comments (rust/c-style). Small heuristic.
            let code = match trimmed.find("//") {
                Some(pos) => &trimmed[..pos],
                None => trimmed,
            };
            let opens = code.matches('{').count();
            let closes = code.matches('}').count();

            let depth_before = depth;
            depth += opens as i64 - closes as i64;

            if depth > depth_before {
                stack.push(i);
            }
            let mut decrease = depth_before - depth;
            while decrease > 0 {
                if let Some(start) = stack.pop() {
                    self.regions.push(FoldRegion {
                        start,
                        end: i,
                        collapsed: false,
                        level: stack.len(),
                    });
                    decrease -= 1;
                } else {
                    break;
                }
            }
        }

        while let Some(start) = stack.pop() {
            self.regions.push(FoldRegion {
                start,
                end: lines.len() - 1,
                collapsed: false,
                level: stack.len(),
            });
        }

        self.regions.sort_by_key(|r| (r.start, r.end));
    }

    pub fn toggle(&mut self, line: usize) {
        if let Some(r) = self.regions.iter_mut().find(|r| r.start == line) {
            r.collapsed = !r.collapsed;
        }
    }

    /// Describe the visibility of each source line given the current collapse state.
    pub fn get_visual_lines(&self, total: usize) -> Vec<VisualLine> {
        let mut result = Vec::with_capacity(total);
        let collapsed: Vec<&FoldRegion> = self.regions.iter().filter(|r| r.collapsed).collect();

        for i in 0..total {
            let fold_start = self.regions.iter().find(|r| r.start == i);
            let fold_end = self.regions.iter().any(|r| r.end == i);
            let is_hidden = collapsed.iter().any(|r| i > r.start && i <= r.end);

            result.push(VisualLine {
                line: i,
                visible: !is_hidden,
                is_fold_start: fold_start.is_some(),
                fold_collapsed: fold_start.map(|r| r.collapsed).unwrap_or(false),
                fold_end,
                level: fold_start.map(|r| r.level).unwrap_or(0),
            });
        }

        result
    }
}

#[derive(Debug, Clone)]
pub struct VisualLine {
    pub line: usize,
    pub visible: bool,
    pub is_fold_start: bool,
    pub fold_collapsed: bool,
    pub fold_end: bool,
    pub level: usize,
}
