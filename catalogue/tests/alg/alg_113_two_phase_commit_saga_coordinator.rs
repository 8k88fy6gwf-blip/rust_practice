use super::*;

#[test]
fn two_phase_commit_commits_all_on_yes_votes() {
    let mut tx = TwoPhaseCommit::new(3);
    assert!(tx.run(&[true, true, true]));
    assert!(tx.all_in(ParticipantState::Committed));
    assert_eq!(tx.log.iter().filter(|e| matches!(e, CoordEvent::Commit(_))).count(), 3);
    assert_eq!(tx.log.last(), Some(&CoordEvent::Done));
}

#[test]
fn any_no_vote_aborts_everyone() {
    let mut tx = TwoPhaseCommit::new(3);
    assert!(!tx.run(&[true, false, true]));
    assert!(tx.all_in(ParticipantState::Aborted));
    assert_eq!(tx.log.iter().filter(|e| matches!(e, CoordEvent::Abort(_))).count(), 3);
    assert!(tx.log.iter().any(|e| e == &CoordEvent::Vote(1, false)));
}

#[test]
fn saga_compensates_completed_steps_in_reverse() {
    let ok = vec![SagaStep::new("reserve", "release", true), SagaStep::new("charge", "refund", true)];
    let (success, trace) = run_saga(&ok);
    assert!(success);
    assert_eq!(trace, vec!["do:reserve", "do:charge"]);
    let fail = vec![
        SagaStep::new("reserve", "release", true),
        SagaStep::new("charge", "refund", true),
        SagaStep::new("ship", "cancel-ship", false),
    ];
    let (success, trace) = run_saga(&fail);
    assert!(!success);
    assert_eq!(trace, vec!["do:reserve", "do:charge", "do:ship", "undo:refund", "undo:release"]);
    let (s0, t0) = run_saga(&[SagaStep::new("first", "undo-first", false)]);
    assert!(!s0 && t0 == vec!["do:first"]);
}
