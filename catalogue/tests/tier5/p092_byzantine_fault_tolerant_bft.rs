#[test]
fn quorum_thresholds_follow_3f_plus_1() {
    let vs4 = ValidatorSet::new(vec![1, 2, 3, 4]);
    assert_eq!(vs4.max_faults(), 1);
    assert_eq!(vs4.quorum_size(), 3);

    let vs7 = ValidatorSet::new(vec![1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(vs7.max_faults(), 2);
    assert_eq!(vs7.quorum_size(), 5);
}

#[test]
fn validates_honest_qc_and_rejects_bad_votes() {
    let vs = ValidatorSet::new(vec![1, 2, 3, 4]);
    let good = QuorumCert {
        view: 3,
        block_hash: 0xabc,
        votes: vec![
            Vote { view: 3, block_hash: 0xabc, voter: 1 },
            Vote { view: 3, block_hash: 0xabc, voter: 2 },
            Vote { view: 3, block_hash: 0xabc, voter: 3 },
        ],
    };
    assert_eq!(vs.validate_qc(&good), Ok(()));

    let dup = QuorumCert {
        view: 3,
        block_hash: 0xabc,
        votes: vec![
            Vote { view: 3, block_hash: 0xabc, voter: 1 },
            Vote { view: 3, block_hash: 0xabc, voter: 1 },
            Vote { view: 3, block_hash: 0xabc, voter: 2 },
        ],
    };
    assert_eq!(vs.validate_qc(&dup), Err(QcError::DuplicateVoter(1)));

    let stranger = QuorumCert {
        view: 3,
        block_hash: 0xabc,
        votes: vec![
            Vote { view: 3, block_hash: 0xabc, voter: 99 },
            Vote { view: 3, block_hash: 0xabc, voter: 1 },
            Vote { view: 3, block_hash: 0xabc, voter: 2 },
        ],
    };
    assert_eq!(vs.validate_qc(&stranger), Err(QcError::UnknownVoter(99)));
}

#[test]
fn detects_equivocation_in_same_view() {
    let votes = [
        Vote { view: 5, block_hash: 100, voter: 1 },
        Vote { view: 5, block_hash: 100, voter: 2 },
        Vote { view: 6, block_hash: 200, voter: 1 },
        Vote { view: 5, block_hash: 999, voter: 2 },
    ];
    assert_eq!(ValidatorSet::find_equivocator(&votes), Some(2));
    assert_eq!(ValidatorSet::find_equivocator(&votes[..3]), None);
}
