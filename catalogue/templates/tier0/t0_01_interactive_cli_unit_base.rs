//! Project 0.01: Interactive CLI Unit & Base Converter.
//!
//! Pure-`std` conversion engine for temperatures, distances, and integer bases
//! (binary, octal, decimal, hexadecimal), plus a line command parser.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TempUnit {
    Celsius,
    Fahrenheit,
    Kelvin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistanceUnit {
    Meters,
    Kilometers,
    Miles,
    Feet,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Base {
    Binary,
    Octal,
    Decimal,
    Hex,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConvertError {
    InvalidNumber(String),
    UnknownUnit(String),
    InvalidBase(String),
    InvalidSyntax,
}

/// Convert a temperature value between Celsius, Fahrenheit, and Kelvin.
pub fn convert_temp(value: f64, from: TempUnit, to: TempUnit) -> f64 {
    let _ = (value, from, to);
    todo!()
}

/// Convert a distance value between meters, kilometers, miles, and feet.
pub fn convert_distance(value: f64, from: DistanceUnit, to: DistanceUnit) -> f64 {
    let _ = (value, from, to);
    todo!()
}

/// Convert an integer string (e.g. `"ff"`, `"1010"`, `"42"`) between number bases.
/// Output uses lowercase hex digits without a prefix.
pub fn convert_base(input: &str, from: Base, to: Base) -> Result<String, ConvertError> {
    let _ = (input, from, to);
    todo!()
}

/// Parse and evaluate a command like `"100 c f"`, `"5 km mi"`, or `"ff hex dec"`.
pub fn eval_command(line: &str) -> Result<String, ConvertError> {
    let _ = line;
    todo!()
}
