// Domain layer — pure types only.
// No I/O, no parsing, no std::fs deps.
// Every other layer depends on this one; this one depends on nothing.

use std::fmt;

// A single parsed row: an ordered list of string fields.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub fields: Vec<String>,
}

// The header row plus all data rows from one CSV document.
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    pub header: Row,
    pub rows: Vec<Row>,
}

impl Document {
    // Returns the number of columns (driven by the header).
    pub fn column_count(&self) -> usize {
        self.header.fields.len()
    }

    // Returns the index of a named column, or None if not found.
    pub fn column_index(&self, name: &str) -> Option<usize> {
        self.header.fields.iter().position(|f| f == name)
    }
}

// All errors this workspace can produce, in one place.
// Keeping errors in domain means every layer can use the same type
// without circular dependencies.
#[derive(Debug, PartialEq)]
pub enum CsvError {
    // The file contained no lines at all.
    EmptyFile,
    // A data row had a different number of fields than the header.
    // `row` is 1-based so error messages read naturally.
    FieldCountMismatch {
        row: usize,
        expected: usize,
        got: usize,
    },
    // The file could not be read from disk.
    Io(String),
}

impl fmt::Display for CsvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CsvError::EmptyFile => write!(f, "file is empty"),
            CsvError::FieldCountMismatch { row, expected, got } => {
                write!(f, "row {row}: expected {expected} fields, got {got}")
            }
            CsvError::Io(msg) => write!(f, "io error: {msg}"),
        }
    }
}

impl std::error::Error for CsvError {}

// Convert std::io::Error into CsvError so callers use one error type.
impl From<std::io::Error> for CsvError {
    fn from(e: std::io::Error) -> Self {
        CsvError::Io(e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc() -> Document {
        Document {
            header: Row {
                fields: vec!["id".into(), "name".into(), "age".into()],
            },
            rows: vec![],
        }
    }

    #[test]
    fn column_count() {
        assert_eq!(doc().column_count(), 3);
    }

    #[test]
    fn column_index_found() {
        assert_eq!(doc().column_index("name"), Some(1));
    }

    #[test]
    fn column_index_missing() {
        assert_eq!(doc().column_index("email"), None);
    }
}
