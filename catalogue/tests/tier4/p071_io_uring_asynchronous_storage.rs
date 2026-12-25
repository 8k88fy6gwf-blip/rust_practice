#[test]
fn submit_complete_reap_transfers_buffer_ownership() {
    let mut ring = IoRing::new(4, 2);
    assert_eq!(ring.buf_state(0), Ok(BufState::UserOwned));

    let id = ring.submit(Op::Read { buf_id: 0, offset: 0, len: 512 }).unwrap();
    assert_eq!(ring.sq_len(), 1);
    assert_eq!(ring.buf_state(0), Ok(BufState::InFlight(id)));
    assert_eq!(
        ring.submit(Op::Write { buf_id: 0, offset: 0, len: 512 }),
        Err(RingError::BufferInFlight(0))
    );

    // Still InFlight until CQE is reaped by userspace!
    let cqe = ring.complete_next(512).unwrap();
    assert_eq!(cqe, Cqe { user_data: id, result: 512 });
    assert_eq!(ring.buf_state(0), Ok(BufState::InFlight(id)));
    assert_eq!(ring.cq_len(), 1);

    assert_eq!(ring.reap_cqe(), Some(cqe));
    assert_eq!(ring.buf_state(0), Ok(BufState::UserOwned));
    assert_eq!(ring.cq_len(), 0);
}

#[test]
fn sq_full_and_invalid_buffer_errors() {
    let mut ring = IoRing::new(2, 1);
    assert_eq!(ring.submit(Op::Read { buf_id: 5, offset: 0, len: 8 }), Err(RingError::InvalidBuffer(5)));
    ring.submit(Op::Nop).unwrap();
    ring.submit(Op::Nop).unwrap();
    assert_eq!(ring.submit(Op::Nop), Err(RingError::SqFull));
}

#[test]
fn cancel_posts_ecanceled_and_frees_buffer_on_reap() {
    let mut ring = IoRing::new(4, 2);
    let id = ring.submit(Op::Read { buf_id: 1, offset: 64, len: 128 }).unwrap();
    ring.cancel(id).unwrap();
    assert_eq!(ring.sq_len(), 0);
    assert_eq!(ring.buf_state(1), Ok(BufState::InFlight(id)));

    assert_eq!(ring.reap_cqe(), Some(Cqe { user_data: id, result: ECANCELED }));
    assert_eq!(ring.buf_state(1), Ok(BufState::UserOwned));
    assert_eq!(ring.cancel(999), Err(RingError::UnknownSubmission(999)));
}
