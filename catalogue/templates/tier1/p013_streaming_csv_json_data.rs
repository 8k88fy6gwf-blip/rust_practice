//! Project 13 — Streaming CSV & JSON Data Transformer (RFC 4180 CSV Core)
//!
//! State-machine CSV parser supporting quoted fields, escaped `""` quotes,
//! embedded commas/newlines, CRLF/LF endings, and trailing empty fields.

/// Errors produced when parsing malformed CSV input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CsvError {
    UnterminatedQuote,
    UnexpectedCharAfterQuote(char),
}

/// Parses a full CSV document into a list of records (rows of fields).
pub fn parse_csv(input: &str) -> Result<Vec<Vec<String>>, CsvError> {
    todo!("implement RFC 4180 state machine over input characters")
}

/// Parses a single CSV line into its fields.
pub fn parse_csv_line(line: &str) -> Result<Vec<String>, CsvError> {
    todo!("reuse parse_csv and ensure at most one record")
}
