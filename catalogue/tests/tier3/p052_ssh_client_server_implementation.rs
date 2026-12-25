#[test]
fn ssh_packet_roundtrips_and_aligns_to_block_size() {
    let key = b"session-mac-key";
    let payload = b"ssh-userauth-request";
    let frame = encode_packet(payload, 16, key, 7);
    assert_eq!((frame.len() - MAC_LEN) % 16, 0);
    let (decoded, consumed) = decode_packet(&frame, 16, key, 7).unwrap();
    assert_eq!(decoded, payload);
    assert_eq!(consumed, frame.len());
}

#[test]
fn ssh_packet_detects_tampering_and_wrong_sequence() {
    let key = b"k";
    let mut frame = encode_packet(b"hello", 8, key, 1);
    assert_eq!(decode_packet(&frame, 8, key, 2), Err(SshPacketError::MacMismatch));
    frame[6] ^= 0x01;
    assert_eq!(decode_packet(&frame, 8, key, 1), Err(SshPacketError::MacMismatch));
}

#[test]
fn ssh_packet_handles_multiple_concatenated_frames() {
    let key = b"multi";
    let mut stream = encode_packet(b"one", 8, key, 0);
    stream.extend_from_slice(&encode_packet(b"second-packet", 8, key, 1));
    let (p1, n1) = decode_packet(&stream, 8, key, 0).unwrap();
    let (p2, n2) = decode_packet(&stream[n1..], 8, key, 1).unwrap();
    assert_eq!(p1, b"one");
    assert_eq!(p2, b"second-packet");
    assert_eq!(n1 + n2, stream.len());
}
