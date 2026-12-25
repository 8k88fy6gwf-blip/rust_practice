//! Project 47: Time-Series Database (TSDB)

struct BitWriter {
    bytes: Vec<u8>,
    bit_pos: u8, // bits used in current byte (0..=7)
}

impl BitWriter {
    fn new() -> Self {
        Self {
            bytes: Vec::new(),
            bit_pos: 0,
        }
    }

    fn write_bit(&mut self, bit: bool) {
        if self.bit_pos == 0 {
            self.bytes.push(0);
        }
        if bit {
            let last = self.bytes.len() - 1;
            self.bytes[last] |= 1 << (7 - self.bit_pos);
        }
        self.bit_pos = (self.bit_pos + 1) & 7;
    }

    fn write_bits(&mut self, value: u64, nbits: u8) {
        for i in (0..nbits).rev() {
            self.write_bit(((value >> i) & 1) != 0);
        }
    }

    fn finish(self) -> Vec<u8> {
        self.bytes
    }
}

struct BitReader<'a> {
    bytes: &'a [u8],
    bit_idx: usize,
}

impl<'a> BitReader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, bit_idx: 0 }
    }

    fn read_bit(&mut self) -> Result<bool, &'static str> {
        let byte_idx = self.bit_idx / 8;
        let offset = 7 - (self.bit_idx % 8);
        let b = *self.bytes.get(byte_idx).ok_or("unexpected end of bitstream")?;
        self.bit_idx += 1;
        Ok(((b >> offset) & 1) != 0)
    }

    fn read_bits(&mut self, nbits: u8) -> Result<u64, &'static str> {
        let mut out = 0_u64;
        for _ in 0..nbits {
            out = (out << 1) | (self.read_bit()? as u64);
        }
        Ok(out)
    }
}

/// Compresses a sequence of timestamps using Gorilla delta-of-delta bit-packing.
pub fn encode_timestamps_gorilla(timestamps: &[i64]) -> Vec<u8> {
    if timestamps.is_empty() {
        return Vec::new();
    }
    let mut w = BitWriter::new();
    w.write_bits(timestamps[0] as u64, 64);
    if timestamps.len() == 1 {
        return w.finish();
    }
    let mut prev_ts = timestamps[1];
    let mut prev_delta = prev_ts.wrapping_sub(timestamps[0]);
    w.write_bits(prev_delta as u64, 64);

    for &ts in &timestamps[2..] {
        let delta = ts.wrapping_sub(prev_ts);
        let dod = delta.wrapping_sub(prev_delta);
        if dod == 0 {
            w.write_bit(false);
        } else if (-63..=64).contains(&dod) {
            w.write_bits(0b10, 2);
            w.write_bits((dod + 63) as u64, 7);
        } else if (-255..=256).contains(&dod) {
            w.write_bits(0b110, 3);
            w.write_bits((dod + 255) as u64, 9);
        } else if (-2047..=2048).contains(&dod) {
            w.write_bits(0b1110, 4);
            w.write_bits((dod + 2047) as u64, 12);
        } else {
            w.write_bits(0b1111, 4);
            w.write_bits(dod as u64, 64);
        }
        prev_ts = ts;
        prev_delta = delta;
    }
    w.finish()
}

/// Decompresses `count` timestamps previously encoded with `encode_timestamps_gorilla`.
pub fn decode_timestamps_gorilla(bytes: &[u8], count: usize) -> Result<Vec<i64>, &'static str> {
    if count == 0 {
        return Ok(Vec::new());
    }
    let mut r = BitReader::new(bytes);
    let mut out = Vec::with_capacity(count);
    let t0 = r.read_bits(64)? as i64;
    out.push(t0);
    if count == 1 {
        return Ok(out);
    }
    let mut prev_delta = r.read_bits(64)? as i64;
    let mut prev_ts = t0.wrapping_add(prev_delta);
    out.push(prev_ts);

    for _ in 2..count {
        let dod = if !r.read_bit()? {
            0
        } else if !r.read_bit()? {
            r.read_bits(7)? as i64 - 63
        } else if !r.read_bit()? {
            r.read_bits(9)? as i64 - 255
        } else if !r.read_bit()? {
            r.read_bits(12)? as i64 - 2047
        } else {
            r.read_bits(64)? as i64
        };
        let delta = prev_delta.wrapping_add(dod);
        let ts = prev_ts.wrapping_add(delta);
        out.push(ts);
        prev_delta = delta;
        prev_ts = ts;
    }
    Ok(out)
}
