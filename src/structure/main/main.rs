use crate::pipeline::source_line::SourceLine;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MainSection {
    pub start_line: usize,
    pub end_line: usize,
    pub lines: Vec<SourceLine>,
    pub has_threads: bool,
}

impl Default for MainSection {
    fn default() -> Self {
        Self::new(0, 0)
    }
}

impl MainSection {
    pub fn new(start_line: usize, end_line: usize) -> Self {
        Self {
            start_line,
            end_line,
            lines: Vec::new(),
            has_threads: false,
        }
    }

    pub fn with_lines(mut self, lines: Vec<SourceLine>) -> Self {
        self.lines = lines;
        self
    }

    pub fn with_has_threads(mut self, has_threads: bool) -> Self {
        self.has_threads = has_threads;
        self
    }

    pub fn push_line(&mut self, line: SourceLine) {
        self.lines.push(line);
    }

    pub fn mark_has_threads(&mut self) {
        self.has_threads = true;
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn line_count(&self) -> usize {
        self.end_line.saturating_sub(self.start_line) + 1
    }

    pub fn contains_line(&self, line_number: usize) -> bool {
        line_number >= self.start_line && line_number <= self.end_line
    }
}