// Presentation layer — human-readable output.
// Knows about domain and application; knows nothing about files or CLI args.

use csv_application::row_count;
use csv_domain::Document;

// Renders a Document as an aligned table for terminal output.
// Each column is padded to the width of its widest value (including the header).
pub fn format_table(doc: &Document) -> String {
    // Seed column widths from the header fields.
    let mut col_widths: Vec<usize> = doc.header.fields.iter()
        .map(|f| f.len())
        .collect();

    // Expand each width if a data row has a wider value.
    for row in &doc.rows {
        for (i, field) in row.fields.iter().enumerate() {
            if let Some(w) = col_widths.get_mut(i) {
                // get_mut returns &mut usize; dereference to update in place.
                if field.len() > *w {
                    *w = field.len();
                }
            }
        }
    }

    let mut out = String::new();

    // Render the header row.
    out.push_str(&format_row(&doc.header.fields, &col_widths));
    out.push('\n');

    // Render a separator line under the header.
    out.push_str(&format_separator(&col_widths));
    out.push('\n');

    // Render each data row.
    for row in &doc.rows {
        out.push_str(&format_row(&row.fields, &col_widths));
        out.push('\n');
    }

    out
}

// Renders one row, padding each field to its column width.
fn format_row(fields: &[String], widths: &[usize]) -> String {
    fields.iter()
        .enumerate()
        .map(|(i, f)| {
            let w = widths.get(i).copied().unwrap_or(f.len());
            // format!("{:<w$}") left-pads to width w.
            format!("{f:<w$}")
        })
        .collect::<Vec<_>>()
        .join("  ")
}

// Renders a row of dashes matching each column width.
fn format_separator(widths: &[usize]) -> String {
    widths.iter()
        .map(|&w| "-".repeat(w))
        .collect::<Vec<_>>()
        .join("  ")
}

// Formats a summary line: row count and column count.
pub fn format_summary(doc: &Document) -> String {
    format!("{} rows, {} columns", row_count(doc), doc.column_count())
}

#[cfg(test)]
mod tests {
    use super::*;
    use csv_domain::{Document, Row};

    fn doc() -> Document {
        Document {
            header: Row { fields: vec!["id".into(), "name".into()] },
            rows: vec![
                Row { fields: vec!["1".into(), "alice".into()] },
            ],
        }
    }

    #[test]
    fn format_summary_shows_counts() {
        assert_eq!(format_summary(&doc()), "1 rows, 2 columns");
    }

    #[test]
    fn format_table_aligns_columns() {
        let out = format_table(&doc());
        // Header line: "id  name "
        assert!(out.contains("id"));
        assert!(out.contains("name"));
        // Separator line
        assert!(out.contains("--"));
        // Data row
        assert!(out.contains("alice"));
    }
}
