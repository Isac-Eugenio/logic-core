use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub start_col: usize,
    pub end_col: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorReport<T> {
    pub kind: T,
    pub line: usize,
    pub span: Option<Span>,
    pub snippet: Option<String>,
    pub file: Option<PathBuf>,
    pub message: Option<String>,
}

impl<T> ErrorReport<T> {
    pub fn new(kind: T, line: usize) -> Self {
        Self {
            kind,
            line,
            span: None,
            snippet: None,
            file: None,
            message: None,
        }
    }

    pub fn with_snippet(mut self, snippet: impl Into<String>) -> Self {
        self.snippet = Some(snippet.into());
        self
    }

    pub fn with_span(mut self, start_col: usize, end_col: usize) -> Self {
        self.span = Some(Span { start_col, end_col });
        self
    }

    pub fn with_file(mut self, file: impl Into<PathBuf>) -> Self {
        self.file = Some(file.into());
        self
    }

    pub fn with_message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }
}

impl<T: fmt::Display> fmt::Display for ErrorReport<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(file) = &self.file {
            write!(f, "{}:", file.display())?;
        }
        write!(f, "linha {}: {}", self.line, self.kind)?;

        if let Some(span) = &self.span {
            write!(f, " [cols {}..{}]", span.start_col, span.end_col)?;
        }
        if let Some(msg) = &self.message {
            write!(f, " ({})", msg)?;
        }
        if let Some(snippet) = &self.snippet {
            write!(f, "\n  > {}", snippet)?;
        }
        Ok(())
    }
}

impl<T: fmt::Display + fmt::Debug> std::error::Error for ErrorReport<T> {}