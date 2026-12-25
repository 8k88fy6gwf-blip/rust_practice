//! Project 0.01: Interactive CLI Unit & Base Converter — Reference Solution.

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

pub fn convert_temp(value: f64, from: TempUnit, to: TempUnit) -> f64 {
    let celsius = match from {
        TempUnit::Celsius => value,
        TempUnit::Fahrenheit => (value - 32.0) * 5.0 / 9.0,
        TempUnit::Kelvin => value - 273.15,
    };
    match to {
        TempUnit::Celsius => celsius,
        TempUnit::Fahrenheit => celsius * 9.0 / 5.0 + 32.0,
        TempUnit::Kelvin => celsius + 273.15,
    }
}

pub fn convert_distance(value: f64, from: DistanceUnit, to: DistanceUnit) -> f64 {
    let meters = match from {
        DistanceUnit::Meters => value,
        DistanceUnit::Kilometers => value * 1000.0,
        DistanceUnit::Miles => value * 1609.344,
        DistanceUnit::Feet => value * 0.3048,
    };
    match to {
        DistanceUnit::Meters => meters,
        DistanceUnit::Kilometers => meters / 1000.0,
        DistanceUnit::Miles => meters / 1609.344,
        DistanceUnit::Feet => meters / 0.3048,
    }
}

impl Base {
    fn radix(self) -> u32 {
        match self {
            Base::Binary => 2,
            Base::Octal => 8,
            Base::Decimal => 10,
            Base::Hex => 16,
        }
    }

    fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "bin" | "binary" | "b" => Some(Base::Binary),
            "oct" | "octal" | "o" => Some(Base::Octal),
            "dec" | "decimal" | "d" => Some(Base::Decimal),
            "hex" | "hexadecimal" | "x" => Some(Base::Hex),
            _ => None,
        }
    }
}

pub fn convert_base(input: &str, from: Base, to: Base) -> Result<String, ConvertError> {
    let trimmed = input.trim();
    let value = u64::from_str_radix(trimmed, from.radix())
        .map_err(|_| ConvertError::InvalidNumber(trimmed.to_string()))?;
    let out = match to {
        Base::Binary => format!("{value:b}"),
        Base::Octal => format!("{value:o}"),
        Base::Decimal => format!("{value}"),
        Base::Hex => format!("{value:x}"),
    };
    Ok(out)
}

fn parse_temp_unit(s: &str) -> Option<TempUnit> {
    match s.to_ascii_lowercase().as_str() {
        "c" | "celsius" => Some(TempUnit::Celsius),
        "f" | "fahrenheit" => Some(TempUnit::Fahrenheit),
        "k" | "kelvin" => Some(TempUnit::Kelvin),
        _ => None,
    }
}

fn parse_distance_unit(s: &str) -> Option<DistanceUnit> {
    match s.to_ascii_lowercase().as_str() {
        "m" | "meters" => Some(DistanceUnit::Meters),
        "km" | "kilometers" => Some(DistanceUnit::Kilometers),
        "mi" | "miles" => Some(DistanceUnit::Miles),
        "ft" | "feet" => Some(DistanceUnit::Feet),
        _ => None,
    }
}

pub fn eval_command(line: &str) -> Result<String, ConvertError> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() != 3 {
        return Err(ConvertError::InvalidSyntax);
    }
    let (raw_val, from_s, to_s) = (parts[0], parts[1], parts[2]);

    if let (Some(from), Some(to)) = (Base::parse(from_s), Base::parse(to_s)) {
        return convert_base(raw_val, from, to);
    }
    if let (Some(from), Some(to)) = (parse_temp_unit(from_s), parse_temp_unit(to_s)) {
        let v: f64 = raw_val
            .parse()
            .map_err(|_| ConvertError::InvalidNumber(raw_val.to_string()))?;
        return Ok(format!("{:.2}", convert_temp(v, from, to)));
    }
    if let (Some(from), Some(to)) = (parse_distance_unit(from_s), parse_distance_unit(to_s)) {
        let v: f64 = raw_val
            .parse()
            .map_err(|_| ConvertError::InvalidNumber(raw_val.to_string()))?;
        return Ok(format!("{:.4}", convert_distance(v, from, to)));
    }
    if Base::parse(from_s).is_some() || Base::parse(to_s).is_some() {
        return Err(ConvertError::InvalidBase(format!("{from_s} -> {to_s}")));
    }
    Err(ConvertError::UnknownUnit(format!("{from_s} -> {to_s}")))
}
