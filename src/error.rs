use std::fmt;

/// A single entry in the call stack for diagnostics / tracebacks.
#[derive(Clone, Debug, PartialEq)]
pub struct StackFrame {
    pub name: String,
    pub file: Option<String>,
    pub line: usize,
}

/// An error tied to the source line that caused it, so messages can tell the
/// user *where* things went wrong.
#[derive(Clone, Debug, PartialEq)]
pub struct Error {
    /// The file that caused the error, when known.
    pub file: Option<String>,
    pub line: usize,
    pub message: String,
    pub call_stack: Vec<StackFrame>,
}

impl Error {
    pub fn new(line: usize, message: impl Into<String>) -> Self {
        Error {
            file: None,
            line,
            message: message.into(),
            call_stack: Vec::new(),
        }
    }

    /// Attaches a file name without overwriting an inner error's own file.
    pub fn with_file(mut self, file: impl Into<String>) -> Self {
        if self.file.is_none() {
            self.file = Some(file.into());
        }
        self
    }

    pub fn with_call_stack(mut self, stack: Vec<StackFrame>) -> Self {
        if self.call_stack.is_empty() {
            self.call_stack = stack;
        }
        self
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.call_stack.is_empty() {
            writeln!(f, "Traceback (most recent call last):")?;
            for frame in &self.call_stack {
                let file = frame.file.as_deref().unwrap_or("<unknown>");
                writeln!(f, "  File \"{}\", line {}, in {}", file, frame.line, frame.name)?;
            }
        }
        match &self.file {
            Some(file) => write!(f, "{file}:line {}: {}", self.line, self.message),
            None => write!(f, "line {}: {}", self.line, self.message),
        }
    }
}

impl std::error::Error for Error {}
