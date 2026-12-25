//! Project 13 — Streaming CSV & JSON Data Transformer (RFC 4180 CSV Core) — Reference Solution

/// Errors produced when parsing malformed CSV input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CsvError {
    UnterminatedQuote,
    UnexpectedCharAfterQuote(char),
}

/// Parses a full CSV document into a list of records (rows of fields).
pub fn parse_csv(input: &str) -> Result<Vec<Vec<String>>, CsvError> {
    if input.is_empty() {
        return Ok(Vec::new());
    }

    let mut records = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut chars = input.chars().peekable();
    let mut in_quotes = false;
    let mut after_quote = false;
    let mut field_started = false;

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                    after_quote = true;
                }
            } else {
                field.push(ch);
            }
            continue;
        }

        if after_quote {
            match ch {
                ',' => {
                    row.push(std::mem::take(&mut field));
                    after_quote = false;
                    field_started = true;
                }
                '\r' => {
                    if chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                    row.push(std::mem::take(&mut field));
                    records.push(std::mem::take(&mut row));
                    after_quote = false;
                    field_started = false;
                }
                '\n' => {
                    row.push(std::mem::take(&mut field));
                    records.push(std::mem::take(&mut row));
                    after_quote = false;
                    field_started = false;
                }
                other => return Err(CsvError::UnexpectedCharAfterQuote(other)),
            }
            continue;
        }

        match ch {
            '"' if field.is_empty() && !in_quotes => {
                in_quotes = true;
                field_started = true;
            }
            ',' => {
                row.push(std::mem::take(&mut field));
                field_started = true;
            }
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                if field_started || !field.is_empty() || !row.is_empty() {
                    row.push(std::mem::take(&mut field));
                    records.push(std::mem::take(&mut row));
                }
                field_started = false;
            }
            '\n' => {
                if field_started || !field.is_empty() || !row.is_empty() {
                    row.push(std::mem::take(&mut field));
                    records.push(std::mem::take(&mut row));
                }
                field_started = false;
            }
            other => {
                field.push(other);
                field_started = true;
            }
        }
    }

    if in_quotes {
        return Err(CsvError::UnterminatedQuote);
    }
    if field_started || !field.is_empty() || !row.is_empty() {
        row.push(field);
        records.push(row);
    }

    Ok(records)
}

/// Parses a single CSV line into its fields.
pub fn parse_csv_line(line: &str) -> Result<Vec<String>, CsvError> {
    let mut records = parse_csv(line)?;
    Ok(records.pop().unwrap_or_default())
}
