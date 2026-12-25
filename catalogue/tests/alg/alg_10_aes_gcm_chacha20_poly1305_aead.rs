#[test]
fn rfc8439_quarter_round_vector() {
    let mut state = [0u32; 16];
    state[2] = 0x1111_1111;
    state[7] = 0x0102_0304;
    state[8] = 0x9b8d_6f43;
    state[13] = 0x0123_4567;
    quarter_round(&mut state, 2, 7, 8, 13);
    assert_eq!(state[2], 0xea2a_92f4);
    assert_eq!(state[7], 0xcb1c_f8ce);
    assert_eq!(state[8], 0x4581_472e);
    assert_eq!(state[13], 0x5881_c4bb);
}

#[test]
fn rfc8439_block_function_vector() {
    let key: [u8; 32] = std::array::from_fn(|i| i as u8);
    let nonce: [u8; 12] = [0, 0, 0, 9, 0, 0, 0, 0x4a, 0, 0, 0, 0];
    let block = chacha20_block(&key, 1, &nonce);
    let expected_words: [u32; 16] = [
        0xe4e7_f110, 0x1559_3bd1, 0x1fdd_0f50, 0xc471_20a3,
        0xc7f4_d1c7, 0x0368_c033, 0x9aaa_2204, 0x4e6c_d4c3,
        0x4664_82d2, 0x09aa_9f07, 0x05d7_c214, 0xa202_8bd9,
        0xd19c_12b5, 0xb94e_16de, 0xe883_d0cb, 0x4e3c_50a2,
    ];
    for (i, &exp) in expected_words.iter().enumerate() {
        let got = u32::from_le_bytes(block[i * 4..i * 4 + 4].try_into().unwrap());
        assert_eq!(got, exp, "word mismatch at index {i}");
    }
}

#[test]
fn xor_encrypt_decrypt_round_trip_multiblock() {
    let key: [u8; 32] = std::array::from_fn(|i| (i as u8).wrapping_mul(3).wrapping_add(1));
    let nonce = [0u8, 0, 0, 0, 0, 0, 0, 0x4a, 0, 0, 0, 0];
    let plaintext = b"Ladies and Gentlemen of the class of '99: \
        If I could offer you only one tip for the future, sunscreen would be it.";
    let ciphertext = chacha20_xor(&key, 1, &nonce, plaintext);
    assert_ne!(&ciphertext[..], &plaintext[..]);
    let decrypted = chacha20_xor(&key, 1, &nonce, &ciphertext);
    assert_eq!(decrypted, plaintext);
}
