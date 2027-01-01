//! Minimal safe ELF64 header parser with bounds-checked
//! program/section-header table ranges. Malformed offsets never panic.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElfHeader {
    pub entry: u64,
    pub phoff: u64,
    pub shoff: u64,
    pub phentsize: u16,
    pub phnum: u16,
    pub shentsize: u16,
    pub shnum: u16,
}
fn u16(b: &[u8], o: usize) -> Result<u16, String> {
    b.get(o..o + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
        .ok_or_else(|| "truncated ELF header".into())
}
fn u64(b: &[u8], o: usize) -> Result<u64, String> {
    let s = b.get(o..o + 8).ok_or("truncated ELF header")?;
    let mut a = [0u8; 8];
    a.copy_from_slice(s);
    Ok(u64::from_le_bytes(a))
}
fn check_table(
    bytes: &[u8],
    offset: u64,
    count: u16,
    entry_size: u16,
    table: &str,
) -> Result<(), String> {
    if count == 0 {
        return Ok(());
    }
    let size = u64::from(count)
        .checked_mul(u64::from(entry_size))
        .ok_or_else(|| format!("{table} out of bounds"))?;
    let end = offset
        .checked_add(size)
        .ok_or_else(|| format!("{table} out of bounds"))?;
    if end > bytes.len() as u64 {
        return Err(format!("{table} out of bounds"));
    }
    Ok(())
}

pub fn parse_header(bytes: &[u8]) -> Result<ElfHeader, String> {
    if bytes.len() < 64 || &bytes[0..4] != b"\x7fELF" {
        return Err("not an ELF64 file".into());
    }
    if bytes[4] != 2 || bytes[5] != 1 {
        return Err("expected little-endian ELF64".into());
    }
    let header = ElfHeader {
        entry: u64(bytes, 24)?,
        phoff: u64(bytes, 32)?,
        shoff: u64(bytes, 40)?,
        phentsize: u16(bytes, 54)?,
        phnum: u16(bytes, 56)?,
        shentsize: u16(bytes, 58)?,
        shnum: u16(bytes, 60)?,
    };
    check_table(
        bytes,
        header.phoff,
        header.phnum,
        header.phentsize,
        "program headers",
    )?;
    check_table(
        bytes,
        header.shoff,
        header.shnum,
        header.shentsize,
        "section headers",
    )?;
    Ok(header)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn elf_header() -> Vec<u8> {
        let mut b = vec![0u8; 128];
        b[0..4].copy_from_slice(b"\x7fELF");
        b[4] = 2;
        b[5] = 1;
        b[6] = 1;
        b[24..32].copy_from_slice(&0x401000u64.to_le_bytes());
        b[32..40].copy_from_slice(&64u64.to_le_bytes());
        b[54..56].copy_from_slice(&56u16.to_le_bytes());
        b[56..58].copy_from_slice(&1u16.to_le_bytes());
        b
    }

    #[test]
    fn parses_header_and_bounds() {
        let h = parse_header(&elf_header()).unwrap();
        assert_eq!(h.entry, 0x401000);
        assert_eq!(h.phnum, 1);
        assert!(parse_header(b"oops").is_err());
        let mut bad = elf_header();
        bad[4] = 1;
        assert!(parse_header(&bad).is_err());
    }

    #[test]
    fn rejects_out_of_bounds_headers() {
        let mut b = elf_header();
        b[56..58].copy_from_slice(&10u16.to_le_bytes());
        assert!(parse_header(&b).is_err());
        let mut c = elf_header();
        c[60..62].copy_from_slice(&1u16.to_le_bytes());
        c[58..60].copy_from_slice(&64u16.to_le_bytes());
        c[40..48].copy_from_slice(&200u64.to_le_bytes());
        assert!(parse_header(&c).is_err());
    }

    #[test]
    fn rejects_overflowing_table_ranges_without_panicking() {
        // Huge offsets/counts must return Err rather than overflow usize/u64.
        let mut huge_phoff = elf_header();
        huge_phoff[32..40].copy_from_slice(&u64::MAX.to_le_bytes());
        assert!(parse_header(&huge_phoff).is_err());

        let mut huge_shoff = elf_header();
        huge_shoff[60..62].copy_from_slice(&1u16.to_le_bytes());
        huge_shoff[58..60].copy_from_slice(&64u16.to_le_bytes());
        huge_shoff[40..48].copy_from_slice(&u64::MAX.to_le_bytes());
        assert!(parse_header(&huge_shoff).is_err());

        let mut huge_count = elf_header();
        huge_count[56..58].copy_from_slice(&u16::MAX.to_le_bytes());
        huge_count[54..56].copy_from_slice(&u16::MAX.to_le_bytes());
        assert!(parse_header(&huge_count).is_err());

        // Zero-count tables ignore their offset fields.
        let mut empty_tables = elf_header();
        empty_tables[56..58].copy_from_slice(&0u16.to_le_bytes());
        empty_tables[32..40].copy_from_slice(&u64::MAX.to_le_bytes());
        assert!(parse_header(&empty_tables).is_ok());
    }
}
