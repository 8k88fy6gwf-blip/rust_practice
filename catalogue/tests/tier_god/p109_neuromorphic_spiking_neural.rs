#[test]
fn lif_neuron_integrates_and_resets_on_spike() {
    let mut n = LifNeuron::new(LifParams {
        tau_m: 10.0,
        v_rest: -70.0,
        v_reset: -75.0,
        v_thresh: -55.0,
        r_mem: 10.0,
    });
    let mut spikes = 0;
    for _ in 0..100 {
        if n.step(2.5, 0.5) {
            spikes += 1;
            assert!((n.v - (-75.0)).abs() < 1e-6);
        }
    }
    assert!(spikes >= 2);
}

#[test]
fn stdp_ltp_ltd_and_clamping() {
    let p = StdpParams {
        a_plus: 0.1,
        a_minus: 0.12,
        tau_plus: 20.0,
        tau_minus: 20.0,
        w_min: 0.0,
        w_max: 1.0,
    };
    assert!(stdp_delta(&p, 5.0) > 0.0);
    assert!(stdp_delta(&p, -5.0) < 0.0);
    assert_eq!(stdp_delta(&p, 0.0), 0.0);
    assert_eq!(apply_stdp(&p, 0.98, 1.0), 1.0);
    assert_eq!(apply_stdp(&p, 0.02, -1.0), 0.0);
}

#[test]
fn sparse_event_propagation_fires_above_threshold() {
    let weights = vec![
        vec![0.4, 0.2, 0.9],
        vec![0.7, 0.1, 0.0],
    ];
    let fired = propagate_spikes(&[0, 1], &weights, 0.9);
    assert_eq!(fired, vec![0, 2]);
}
