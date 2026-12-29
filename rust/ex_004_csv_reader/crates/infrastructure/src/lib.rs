// Infrastructure layer — CSV parsing and file I/O.
// Depends on csv-domain for Row, Document, and CsvError.
// Nothing here knows about formatting or CLI arguments.

use csv_domain::{CsvError, Document, Row};

// Splits one line of CSV text into fields.
// Handles quoted fields: "hello, world" is one field.
// Does not handle escaped quotes (not needed for this exercise).
pub fn parse_line(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;

    for b in line.bytes() {
        if in_quotes {
            if b == b'"' {
                // Closing quote — end of quoted field.
                in_quotes = false;
            } else {
                // Any byte inside quotes is part of the field.
                // push() on String takes a char; cast the ASCII byte directly.
                current.push(b as char);
            }
        } else if b == b',' {
            // Field separator — commit the current field.
            fields.push(std::mem::take(&mut current));
        } else if b == b'"' {
            // Opening quote — switch into quoted mode.
            in_quotes = true;
        } else {
            current.push(b as char);
        }
    }

    // Push the last field (there is no trailing comma to trigger it).
    fields.push(current);
    fields
}

// Parses a full CSV string into a Document.
// The first line is the header; subsequent lines are data rows.
pub fn parse_csv(text: &str) -> Result<Document, CsvError> {
    let mut lines = text.lines();

    // .next() on an empty iterator returns None.
    let header_line = lines.next().ok_or(CsvError::EmptyFile)?;
    let header = Row { fields: parse_line(header_line) };
    let col_count = header.fields.len();

    let mut rows = Vec::new();

    // row_num is 1-based for error messages (header is row 1, first data row is row 2).
    for (row_num, line) in lines.enumerate() {
        // Skip blank lines (trailing newline at end of file).
        if line.trim().is_empty() {
            continue;
        }
        let fields = parse_line(line);
        if fields.len() != col_count {
            return Err(CsvError::FieldCountMismatch {
                row:      row_num + 2,
                expected: col_count,
                got:      fields.len(),
            });
        }
        rows.push(Row { fields });
    }

    Ok(Document { header, rows })
}

// Reads a file from disk and parses it as CSV.
pub fn read_csv(path: &str) -> Result<Document, CsvError> {
    // std::fs::read_to_string reads the whole file as UTF-8.
    // The From<io::Error> impl on CsvError converts the error with `?`.
    let text = std::fs::read_to_string(path)?;
    parse_csv(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_single_line() {
        let fields = parse_line("alice,30,engineer");
        assert_eq!(fields, vec!["alice", "30", "engineer"]);
    }

    #[test]
    fn parse_quoted_field() {
        let fields = parse_line("\"hello, world\",42");
        assert_eq!(fields, vec!["hello, world", "42"]);
    }

    #[test]
    fn parse_csv_header_and_rows() {
        let text = "id,name,age\n1,alice,30\n2,bob,25\n";
        let doc = parse_csv(text).unwrap();
        assert_eq!(doc.header.fields.len(), 3);
        assert_eq!(doc.rows.len(), 2);
        assert_eq!(doc.rows[0].fields[1], "alice");
    }

    #[test]
    fn parse_csv_empty() {
        assert_eq!(parse_csv(""), Err(CsvError::EmptyFile));
    }

    #[test]
    fn parse_csv_field_count_mismatch() {
        let result = parse_csv("a,b\n1,2,3");
        assert!(matches!(result, Err(CsvError::FieldCountMismatch { .. })));
    }
}
