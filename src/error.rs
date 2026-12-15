use std::fmt;

pub type PlustResult<T> = Result<T, RuntimeError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StackFrame {
    pub name: String,
    pub line: usize,
    pub column: usize,
    pub file: Option<String>,
}

impl StackFrame {
    pub fn new(name: impl Into<String>, line: usize, column: usize) -> Self {
        StackFrame {
            name: name.into(),
            line,
            column,
            file: None,
        }
    }

    pub fn with_file(mut self, file: impl Into<String>) -> Self {
        self.file = Some(file.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeError {
    pub message: String,
    pub line: usize,
    pub column: usize,
    pub file: Option<String>,
    pub stack: Vec<StackFrame>,
    pub(crate) related: Vec<RuntimeError>,
}

impl RuntimeError {
    pub fn new(message: impl Into<String>, line: usize, column: usize) -> Self {
        RuntimeError {
            message: message.into(),
            line,
            column,
            file: None,
            stack: Vec::new(),
            related: Vec::new(),
        }
    }

    pub fn with_file(mut self, file: impl Into<String>) -> Self {
        self.file = Some(file.into());
        self
    }

    pub fn with_frame(mut self, frame: StackFrame) -> Self {
        self.push_frame(frame);
        self
    }

    // Ajoute en fin de pile : au déroulage par `?`, l'appel le plus profond arrive en premier (index 0)
    pub fn push_frame(&mut self, frame: StackFrame) {
        self.stack.push(frame);
    }
}

fn format_location(
    f: &mut fmt::Formatter<'_>,
    file: Option<&str>,
    line: usize,
    column: usize,
) -> fmt::Result {
    match file {
        Some(path) => write!(f, "{path}:{line}:{column}"),
        None => write!(f, "{line}:{column}"),
    }
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "RuntimeError: {} (", self.message)?;
        format_location(f, self.file.as_deref(), self.line, self.column)?;
        f.write_str(")")?;
        for frame in &self.stack {
            write!(f, "\n  at {} (", frame.name)?;
            // Fichier propre à la frame si présent, sinon repli sur celui de l'erreur
            let frame_file = frame.file.as_deref().or(self.file.as_deref());
            format_location(f, frame_file, frame.line, frame.column)?;
            f.write_str(")")?;
        }
        for error in &self.related {
            write!(f, "\n{error}")?;
        }
        Ok(())
    }
}

impl std::error::Error for RuntimeError {}

#[cfg(test)]
mod tests;
