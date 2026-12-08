//! The CSV text itself: the header row, and the rows it names.
//!
//! THE PARSER IS HAND-WRITTEN: the crate reads a dictionary with a few columns, and a dependency
//! for that would be a dependency the whole engine carries.

/// A CSV table: the header's names, and the rows under them.
pub(crate) struct Table {
    /// the header, as the column names
    header: Vec<String>,
    /// the rows, each with as many fields as the header
    rows: Vec<Vec<String>>,
}

impl Table {
    /// Whether the header names the column.
    pub(crate) fn has_column(&self, name: &str) -> bool {
        self.header
            .iter()
            .any(|column| column.trim().eq_ignore_ascii_case(name))
    }

    /// The rows, as the objects the importer parses.
    ///
    /// THE HEADER NAMES THE FIELDS: every field of a row is keyed by the column it was under, so
    /// the importer reads the columns by name rather than by position.
    pub(crate) fn into_rows(self) -> Vec<serde_json::Value> {
        self.rows
            .iter()
            .map(|row| {
                let mut columns = serde_json::Map::new();
                for (name, value) in self.header.iter().zip(row.iter()) {
                    columns.insert(
                        name.trim().to_string(),
                        serde_json::Value::String(value.clone()),
                    );
                }
                serde_json::Value::Object(columns)
            })
            .collect()
    }
}

/// The table the text holds.
///
/// THE HEADER IS THE FIRST ROW: it names the columns, and every other row must have as many
/// fields as it does — a row that does not is an error that says which row it was.
pub(crate) fn read(text: &str) -> Result<Table, String> {
    let mut records = records(text)?.into_iter();
    let header = records
        .next()
        .ok_or_else(|| String::from("the CSV holds no header row"))?;
    let mut rows = Vec::new();
    for (index, record) in records.enumerate() {
        if record.len() != header.len() {
            return Err(format!(
                "the CSV row {} holds {} fields, the header holds {}",
                index + 2,
                record.len(),
                header.len()
            ));
        }
        rows.push(record);
    }
    Ok(Table { header, rows })
}

/// The records the text holds: each a row of fields.
///
/// A field may be quoted, and a quoted field may hold commas and line breaks; inside a quoted
/// field a doubled quote is one quote.
fn records(text: &str) -> Result<Vec<Vec<String>>, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut record: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' if quoted => {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    quoted = false;
                }
            }
            '"' => quoted = true,
            ',' if !quoted => record.push(std::mem::take(&mut field)),
            '\n' if !quoted => {
                record.push(std::mem::take(&mut field));
                records.push(std::mem::take(&mut record));
            }
            '\r' if !quoted => {}
            _ => field.push(ch),
        }
    }
    if quoted {
        return Err(String::from("the CSV holds a quoted field that is never closed"));
    }
    if !field.is_empty() || !record.is_empty() {
        record.push(field);
        records.push(record);
    }
    // A blank line is not a row: it is the space between two of them.
    records.retain(|record| !(record.len() == 1 && record[0].trim().is_empty()));
    Ok(records)
}
