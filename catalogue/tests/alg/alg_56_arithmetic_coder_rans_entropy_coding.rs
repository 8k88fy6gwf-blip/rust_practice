#[test]
fn arithmetic_and_rans_round_trip_varied_inputs() {
    let datasets: Vec<Vec<u8>> = vec![
        b"abracadabra abracadabra".to_vec(),
        (0..=255u8).collect(),
        vec![b'z'; 300],
        {
            let mut v = Vec::new();
            let mut x = 1u32;
            for _ in 0..500 { x = x * 1664525 + 1013904223; v.push((x >> 24) as u8 % 7); }
            v
        },
    ];
    for data in datasets {
        let model = Model::from_data(&data);
        let a = arithmetic_encode(&data, &model);
        assert_eq!(arithmetic_decode(&a, &model, data.len()), data);
        let r = rans_encode(&data, &model);
        assert_eq!(rans_decode(&r, &model, data.len()), data);
    }
}

#[test]
fn skewed_data_compresses_below_fixed_width() {
    let data = vec![b'a'; 2000];
    let model = Model::from_data(&data);
    let r = rans_encode(&data, &model);
    let a = arithmetic_encode(&data, &model);
    assert!(r.len() < 20, "rans len {}", r.len());
    assert!(a.len() < 20, "arith len {}", a.len());
    assert_eq!(rans_decode(&r, &model, data.len()), data);
    assert_eq!(arithmetic_decode(&a, &model, data.len()), data);
}

#[test]
fn model_frequency_invariants_and_empty_inputs() {
    let model = Model::from_data(b"aaabbbccd");
    assert_eq!(model.total(), 4096);
    let mut sum = 0;
    for s in 0..=255u8 {
        let f = model.freq(s);
        assert_eq!(model.cum(s), sum);
        sum += f;
        if f > 0 { assert_eq!(model.symbol_for(model.cum(s)), s); }
    }
    assert_eq!(sum, 4096);
    assert!(model.freq(b'a') > model.freq(b'd'));
    let empty = Model::from_data(&[]);
    assert_eq!(empty.total(), 0);
    assert!(arithmetic_encode(&[], &empty).is_empty());
    assert!(rans_encode(&[], &empty).is_empty());
}
