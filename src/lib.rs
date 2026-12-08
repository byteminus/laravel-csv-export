//! Lazy CSV record encoding for Laravel Rust and Axum response bodies.

#![forbid(unsafe_code)]

use std::io;

use csv::{Terminator, WriterBuilder};

/// Controls how fields that spreadsheets could interpret as formulas are encoded.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CellPolicy {
    /// Preserve field values exactly, for trusted data and programmatic exports.
    #[default]
    Preserve,
    /// Prefix formula-like values with an apostrophe, changing their text.
    PrefixSpreadsheetFormulas,
}

/// Encodes one CSV record with a CRLF terminator.
pub fn encode_row<R, F>(row: R, policy: CellPolicy) -> io::Result<Vec<u8>>
where
    R: IntoIterator<Item = F>,
    F: AsRef<str>,
{
    let mut writer = WriterBuilder::new()
        .terminator(Terminator::CRLF)
        .from_writer(Vec::new());
    for field in row {
        let field = field.as_ref();
        if policy == CellPolicy::PrefixSpreadsheetFormulas && looks_like_formula(field) {
            writer.write_field(format!("'{field}"))?;
        } else {
            writer.write_field(field)?;
        }
    }
    writer.write_record(std::iter::empty::<&str>())?;
    writer.into_inner().map_err(|error| error.into_error())
}

/// Lazily encodes each input record. Include the headers as the first item
/// when the response should contain a header row.
pub fn stream_rows<I, R, F>(
    rows: I,
    policy: CellPolicy,
) -> impl Iterator<Item = io::Result<Vec<u8>>>
where
    I: IntoIterator<Item = R>,
    R: IntoIterator<Item = F>,
    F: AsRef<str>,
{
    rows.into_iter().map(move |row| encode_row(row, policy))
}

fn looks_like_formula(field: &str) -> bool {
    if matches!(field.chars().next(), Some('\t' | '\r' | '\n')) {
        return true;
    }

    let first = field
        .trim_start_matches(|character: char| character.is_whitespace() || character == '\u{feff}')
        .chars()
        .next();

    matches!(
        first,
        Some('=' | '+' | '-' | '@' | '＝' | '＋' | '－' | '＠')
    )
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    #[test]
    fn quotes_delimiters_quotes_and_newlines() {
        let encoded = encode_row(
            ["comma,value", "\"quote\"", "line\nbreak"],
            CellPolicy::Preserve,
        )
        .unwrap();
        assert_eq!(
            encoded,
            b"\"comma,value\",\"\"\"quote\"\"\",\"line\nbreak\"\r\n"
        );
    }

    #[test]
    fn spreadsheet_policy_changes_only_formula_like_fields() {
        let encoded = encode_row(
            ["=1+1", "  +1", "-1", "@SUM(1)", "＝二", "\ttext", "plain"],
            CellPolicy::PrefixSpreadsheetFormulas,
        )
        .unwrap();
        let mut reader = csv::ReaderBuilder::new()
            .has_headers(false)
            .from_reader(encoded.as_slice());
        let parsed = reader.records().next().unwrap().unwrap();
        assert_eq!(
            parsed.iter().collect::<Vec<_>>(),
            vec!["'=1+1", "'  +1", "'-1", "'@SUM(1)", "'＝二", "'\ttext", "plain"]
        );
        assert_eq!(
            encode_row(["=1+1"], CellPolicy::Preserve).unwrap(),
            b"=1+1\r\n"
        );
    }

    #[test]
    fn encodes_on_demand() {
        let consumed = Cell::new(0);
        let rows = [["name"], ["tea"], ["milk"]].into_iter().inspect(|_| {
            consumed.set(consumed.get() + 1);
        });
        let mut encoded = stream_rows(rows, CellPolicy::Preserve);
        assert_eq!(consumed.get(), 0);
        assert_eq!(encoded.next().unwrap().unwrap(), b"name\r\n");
        assert_eq!(consumed.get(), 1);
        assert_eq!(encoded.next().unwrap().unwrap(), b"tea\r\n");
        assert_eq!(consumed.get(), 2);
    }
}
