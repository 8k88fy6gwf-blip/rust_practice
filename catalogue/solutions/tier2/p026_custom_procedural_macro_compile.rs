//! Project 26: Custom Procedural Macro & Compile-Time DSL Crate

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldType {
    U8,
    U32,
    U64,
    Bool,
    String,
    Bytes,
    Custom(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldSpec {
    pub name: String,
    pub ty: FieldType,
    pub skip: bool,
    pub tag: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructSpec {
    pub name: String,
    pub fields: Vec<FieldSpec>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpecError {
    MissingStructHeader,
    UnclosedBrace,
    InvalidField(String),
    InvalidAttribute(String),
}

fn parse_type(raw: &str) -> FieldType {
    match raw.trim() {
        "u8" => FieldType::U8,
        "u32" => FieldType::U32,
        "u64" => FieldType::U64,
        "bool" => FieldType::Bool,
        "String" => FieldType::String,
        "Vec<u8>" => FieldType::Bytes,
        other => FieldType::Custom(other.to_string()),
    }
}

pub fn parse_struct_spec(src: &str) -> Result<StructSpec, SpecError> {
    let open = src.find('{').ok_or(SpecError::MissingStructHeader)?;
    let close = src.rfind('}').ok_or(SpecError::UnclosedBrace)?;
    if close < open {
        return Err(SpecError::UnclosedBrace);
    }
    let header = src[..open].trim();
    let name = header
        .split_whitespace()
        .collect::<Vec<_>>()
        .windows(2)
        .find(|w| w[0] == "struct")
        .map(|w| w[1].to_string())
        .ok_or(SpecError::MissingStructHeader)?;

    let body = &src[open + 1..close];
    let mut fields = Vec::new();
    let mut pending_skip = false;
    let mut pending_tag: Option<u32> = None;

    for raw_line in body.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if let Some(inner) = line.strip_prefix("#[wire(").and_then(|s| s.strip_suffix(")]")) {
            let attr = inner.trim();
            if attr == "skip" {
                pending_skip = true;
            } else if let Some(val) = attr.strip_prefix("tag").map(str::trim).and_then(|s| s.strip_prefix('=')) {
                let parsed = val
                    .trim()
                    .parse::<u32>()
                    .map_err(|_| SpecError::InvalidAttribute(line.to_string()))?;
                pending_tag = Some(parsed);
            } else {
                return Err(SpecError::InvalidAttribute(line.to_string()));
            }
            continue;
        }
        let cleaned = line.trim_end_matches(',').trim();
        let cleaned = cleaned.strip_prefix("pub ").unwrap_or(cleaned);
        let (fname, fty) = cleaned
            .split_once(':')
            .ok_or_else(|| SpecError::InvalidField(line.to_string()))?;
        let fname = fname.trim();
        let fty = fty.trim();
        if fname.is_empty() || fty.is_empty() {
            return Err(SpecError::InvalidField(line.to_string()));
        }
        fields.push(FieldSpec {
            name: fname.to_string(),
            ty: parse_type(fty),
            skip: pending_skip,
            tag: pending_tag,
        });
        pending_skip = false;
        pending_tag = None;
    }

    Ok(StructSpec { name, fields })
}

pub fn generate_wire_encode(spec: &StructSpec) -> String {
    let mut out = String::new();
    out.push_str(&format!("impl WireEncode for {} {{\n", spec.name));
    out.push_str("    fn encode_into(&self, buf: &mut Vec<u8>) {\n");
    for field in &spec.fields {
        if field.skip {
            continue;
        }
        if let Some(tag) = field.tag {
            out.push_str(&format!(
                "        buf.extend_from_slice(&{tag}u32.to_le_bytes());\n"
            ));
        }
        match &field.ty {
            FieldType::U8 => out.push_str(&format!("        buf.push(self.{});\n", field.name)),
            FieldType::U32 | FieldType::U64 => out.push_str(&format!(
                "        buf.extend_from_slice(&self.{}.to_le_bytes());\n",
                field.name
            )),
            FieldType::Bool => {
                out.push_str(&format!("        buf.push(u8::from(self.{}));\n", field.name))
            }
            FieldType::String => out.push_str(&format!(
                "        buf.extend_from_slice(&(self.{n}.len() as u32).to_le_bytes());\n        buf.extend_from_slice(self.{n}.as_bytes());\n",
                n = field.name
            )),
            FieldType::Bytes => out.push_str(&format!(
                "        buf.extend_from_slice(&(self.{n}.len() as u32).to_le_bytes());\n        buf.extend_from_slice(&self.{n});\n",
                n = field.name
            )),
            FieldType::Custom(_) => {
                out.push_str(&format!("        self.{}.encode_into(buf);\n", field.name))
            }
        }
    }
    out.push_str("    }\n}\n");
    out
}
