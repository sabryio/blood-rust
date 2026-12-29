// Application layer — use-case logic.
// Knows about the domain; knows nothing about files, CLI, or formatting.

use csv_domain::Document;

// Returns every value in the named column, in row order.
// Returns None if the column name does not exist in the header.
pub fn column_values(doc: &Document, name: &str) -> Option<Vec<String>> {
    // column_index returns Option<usize>; `?` on Option returns None early.
    let idx = doc.column_index(name)?;
    let values = doc.rows.iter()
        // get() on a slice returns Option<&String>; cloned() makes it owned.
        .map(|row| row.fields.get(idx).cloned().unwrap_or_default())
        .collect();
    Some(values)
}

// Returns the number of data rows (not counting the header).
pub fn row_count(doc: &Document) -> usize {
    doc.rows.len()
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
                Row { fields: vec!["2".into(), "bob".into()] },
            ],
        }
    }

    #[test]
    fn column_values_found() {
        let names = column_values(&doc(), "name").unwrap();
        assert_eq!(names, vec!["alice", "bob"]);
    }

    #[test]
    fn column_values_missing() {
        assert_eq!(column_values(&doc(), "email"), None);
    }

    #[test]
    fn row_count_returns_data_rows() {
        assert_eq!(row_count(&doc()), 2);
    }
}
