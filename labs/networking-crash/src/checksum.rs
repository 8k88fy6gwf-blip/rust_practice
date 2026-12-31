//! Stage 2 — Error detection: Internet checksum, CRC32, CRC32C.
//!
//! Links need to notice corrupted bits. The Internet checksum (RFC 1071) is cheap
//! and used by IPv4/TCP/UDP; CRC32/CRC32C catch burst errors and are used by
//! Ethernet, PCIe, and storage.

/// RFC 1071 one's-complement checksum over big-endian 16-bit words (odd byte is
/// padded with a trailing zero). Returns the checksum field value.
pub fn internet_checksum(data: &[u8]) -> u16 {
    let mut sum: u32 = 0;
    let mut chunks = data.chunks_exact(2);
    for chunk in &mut chunks {
        sum += u16::from_be_bytes([chunk[0], chunk[1]]) as u32;
    }
    if let Some(&last) = chunks.remainder().first() {
        sum += (last as u32) << 8;
    }
    while sum >> 16 != 0 {
        sum = (sum & 0xffff) + (sum >> 16);
    }
    !(sum as u16)
}

/// A buffer that includes its own checksum field verifies to zero.
pub fn verify_internet_checksum(data_with_checksum: &[u8]) -> bool {
    internet_checksum(data_with_checksum) == 0
}

fn crc32_with_poly(data: &[u8], poly: u32) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ poly
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// Standard CRC-32 (IEEE 802.3, reflected polynomial `0xEDB88320`).
pub fn crc32(data: &[u8]) -> u32 {
    crc32_with_poly(data, 0xedb8_8320)
}

/// CRC-32C (Castagnoli, reflected polynomial `0x82F63B78`), used by iSCSI/ext4.
pub fn crc32c(data: &[u8]) -> u32 {
    crc32_with_poly(data, 0x82f6_3b78)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn internet_checksum_matches_rfc_example_and_verifies() {
        // RFC 1071 example: 0001 + f203 + f4f5 + f6f7 = 2ddf0 -> folded ddf2
        // -> one's complement 220d.
        let data = [0x00, 0x01, 0xf2, 0x03, 0xf4, 0xf5, 0xf6, 0xf7];
        assert_eq!(internet_checksum(&data), 0x220d);

        let header = [0x45, 0x00, 0x00, 0x73, 0x00, 0x00, 0x40, 0x00, 0x40, 0x11, 0x00, 0x00, 0xc0, 0xa8, 0x00, 0x01, 0xc0, 0xa8, 0x00, 0xc7];
        let checksum = internet_checksum(&header);
        assert_eq!(checksum, 0xb861);
        let mut with_csum = header;
        with_csum[10] = (checksum >> 8) as u8;
        with_csum[11] = checksum as u8;
        assert!(verify_internet_checksum(&with_csum));
    }

    #[test]
    fn internet_checksum_handles_odd_lengths_and_corruption() {
        assert_eq!(internet_checksum(&[]), 0xffff);
        // Last byte is padded with a zero on the right: 1234 + 5600 = 6834.
        let odd = [0x12, 0x34, 0x56];
        assert_eq!(internet_checksum(&odd), !0x6834u16);
        // Verification with the checksum inserted works for even-length buffers
        // (all real checksum fields sit on a 16-bit boundary).
        let even = [0x12, 0x34, 0x56, 0x78];
        let csum = internet_checksum(&even);
        let mut framed = even.to_vec();
        framed.extend_from_slice(&csum.to_be_bytes());
        assert!(verify_internet_checksum(&framed));
        framed[0] ^= 0x01;
        assert!(!verify_internet_checksum(&framed));
    }

    #[test]
    fn crc32_check_values() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        assert_eq!(crc32(b""), 0);
        assert_eq!(crc32(b"hello"), 0x3610_a686);
        // Single-bit flip changes the checksum.
        assert_ne!(crc32(b"hello"), crc32(b"hellp"));
    }

    #[test]
    fn crc32c_check_values() {
        assert_eq!(crc32c(b"123456789"), 0xe306_9283);
        assert_eq!(crc32c(b""), 0);
        assert_ne!(crc32c(b"123456789"), crc32(b"123456789"));
    }
}
