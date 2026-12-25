#[test]
fn rfc1071_checksum_known_vector_and_verify() {
    let sample = [
        0x00, 0x01, 0xf2, 0x03, 0xf4, 0xf5, 0xf6, 0xf7,
    ];
    let csum = internet_checksum(&sample);
    assert_eq!(csum, 0x220d);

    let mut verified = sample.to_vec();
    verified.extend_from_slice(&csum.to_be_bytes());
    assert_eq!(internet_checksum(&verified), 0);

    // Odd-length input check.
    let odd = [0x01, 0x02, 0x03];
    let odd_sum = internet_checksum(&odd);
    assert_ne!(odd_sum, 0);
}

#[test]
fn tcp_header_roundtrip_and_checksum() {
    let mut hdr = TcpHeader {
        src_port: 12345,
        dst_port: 80,
        seq: 0x0102_0304,
        ack: 0x0506_0708,
        data_offset: 5,
        flags: FLAG_SYN | FLAG_ACK,
        window: 4096,
        checksum: 0,
        urgent: 0,
    };
    let mut seg = hdr.encode().to_vec();
    let src = [10, 0, 0, 1];
    let dst = [10, 0, 0, 2];
    let csum = tcp_checksum(src, dst, &seg);
    hdr.checksum = csum;
    seg = hdr.encode().to_vec();
    assert_eq!(tcp_checksum(src, dst, &seg), 0);

    let decoded = TcpHeader::decode(&seg).unwrap();
    assert_eq!(decoded, hdr);
    assert_eq!(TcpHeader::decode(&seg[..19]), Err(CodecError::Truncated));
    seg[12] = 0x40;
    assert_eq!(TcpHeader::decode(&seg), Err(CodecError::InvalidDataOffset(4)));
}

#[test]
fn passive_three_way_handshake_and_teardown() {
    let mut conn = TcpConn::listen(8080, 1000);
    let syn = TcpHeader {
        src_port: 50000,
        dst_port: 8080,
        seq: 500,
        ack: 0,
        data_offset: 5,
        flags: FLAG_SYN,
        window: 1024,
        checksum: 0,
        urgent: 0,
    };
    let syn_ack = conn.on_segment(&syn, 0).unwrap();
    assert_eq!(conn.state, TcpState::SynReceived);
    assert_eq!(syn_ack.flags, FLAG_SYN | FLAG_ACK);
    assert_eq!(syn_ack.seq, 1000);
    assert_eq!(syn_ack.ack, 501);

    let ack = TcpHeader {
        flags: FLAG_ACK,
        seq: 501,
        ack: 1001,
        ..syn.clone()
    };
    assert!(conn.on_segment(&ack, 0).is_none());
    assert_eq!(conn.state, TcpState::Established);

    let fin = TcpHeader {
        flags: FLAG_FIN | FLAG_ACK,
        seq: 501,
        ack: 1001,
        ..syn.clone()
    };
    let fin_ack = conn.on_segment(&fin, 0).unwrap();
    assert_eq!(conn.state, TcpState::LastAck);
    assert_eq!(fin_ack.flags, FLAG_FIN | FLAG_ACK);
    assert_eq!(fin_ack.ack, 502);

    let last_ack = TcpHeader {
        flags: FLAG_ACK,
        seq: 502,
        ack: 1002,
        ..syn
    };
    assert!(conn.on_segment(&last_ack, 0).is_none());
    assert_eq!(conn.state, TcpState::Closed);
}

#[test]
fn rst_closes_connection() {
    let mut conn = TcpConn::listen(80, 10);
    conn.state = TcpState::Established;
    let rst = TcpHeader {
        src_port: 9999,
        dst_port: 80,
        seq: 0,
        ack: 0,
        data_offset: 5,
        flags: FLAG_RST,
        window: 0,
        checksum: 0,
        urgent: 0,
    };
    assert!(conn.on_segment(&rst, 0).is_none());
    assert_eq!(conn.state, TcpState::Closed);
}
