#[test]
fn lwe_encrypt_decrypt_round_trip() {
    let params = LweParams { q: 1024, t: 8, n: 4 };
    let sk = [1, 0, 1, 1];
    for m in 0..8 {
        let ct = encrypt(&params, &sk, m, vec![123, 456, 789, 321], -7);
        assert_eq!(decrypt(&params, &sk, &ct), m);
        assert_eq!(noise_estimate(&params, &sk, &ct, m), -7);
    }
}

#[test]
fn lwe_homomorphic_add_and_sub() {
    let params = LweParams { q: 4096, t: 16, n: 4 };
    let sk = [1, 1, 0, 1];
    let c1 = encrypt(&params, &sk, 5, vec![17, 90, 211, 3003], 4);
    let c2 = encrypt(&params, &sk, 13, vec![401, 55, 999, 12], -6);
    let c_sum = add(&params, &c1, &c2);
    assert_eq!(decrypt(&params, &sk, &c_sum), (5 + 13) % 16);
    assert_eq!(noise_estimate(&params, &sk, &c_sum, 18), -2);

    let c_diff = sub(&params, &c1, &c2);
    assert_eq!(decrypt(&params, &sk, &c_diff), (5 + 16 - 13) % 16);
    assert_eq!(noise_estimate(&params, &sk, &c_diff, 8), 10);
}

#[test]
fn lwe_scale_plain_grows_noise_linearly() {
    let params = LweParams { q: 8192, t: 16, n: 3 };
    let sk = [1, 0, 1];
    let ct = encrypt(&params, &sk, 3, vec![101, 202, 303], 5);
    let scaled = scale_plain(&params, &ct, 4);
    assert_eq!(decrypt(&params, &sk, &scaled), (3 * 4) % 16);
    assert_eq!(noise_estimate(&params, &sk, &scaled, 12), 20);
}
