use super::*;

#[test]
fn rfc7541_no_huffman_request_vector() {
    // RFC 7541 C.2.1: :method GET, :scheme http, :path /, :authority www.example.com
    let expected = [
        0x82, 0x86, 0x84, 0x41, 0x0f, b'w', b'w', b'w', b'.', b'e', b'x', b'a', b'm', b'p',
        b'l', b'e', b'.', b'c', b'o', b'm',
    ];
    let headers = vec![
        HeaderField::new(":method", "GET"),
        HeaderField::new(":scheme", "http"),
        HeaderField::new(":path", "/"),
        HeaderField::new(":authority", "www.example.com"),
    ];
    let mut ctx = HpackContext::new(4096);
    let encoded = ctx.encode_headers(&headers);
    assert_eq!(encoded, expected);
    let decoded = decode_headers(&encoded, 4096).unwrap();
    assert_eq!(decoded, headers);
}

#[test]
fn dynamic_table_reuses_entries_and_evicts_by_size() {
    let headers = vec![HeaderField::new("custom-header", "one"), HeaderField::new("custom-header", "one")];
    let mut ctx = HpackContext::new(4096);
    let bytes = ctx.encode_headers(&headers);
    // First literal must be longer than second indexed representation.
    assert!(bytes.len() > 2);
    assert_eq!(ctx.dynamic.len(), 1);
    let decoded = decode_headers(&bytes, 4096).unwrap();
    assert_eq!(decoded, headers);
    assert_eq!(ctx.dynamic[0].name, "custom-header");
    let mut small = HpackContext::new(30);
    small.insert_dynamic(HeaderField::new("x", "y"));
    assert_eq!(small.dynamic.len(), 0, "entry larger than max table size is dropped");
}

#[test]
fn prefix_integers_and_errors() {
    let mut out = Vec::new();
    encode_int(&mut out, 5, 0x20, 1337);
    let mut pos = 0;
    assert_eq!(decode_int(&out, &mut pos, 5).unwrap(), 1337);
    let mut tiny = Vec::new();
    encode_int(&mut tiny, 7, 0, 5);
    assert_eq!(tiny, vec![5]);
    assert_eq!(decode_int(&tiny, &mut 0, 7).unwrap(), 5);
    assert!(decode_headers(&[0xff], 4096).is_err());
    assert!(decode_headers(&[0x82, 0xff], 4096).is_err());
    assert_eq!(STATIC_TABLE.len(), 61);
}
