use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn block_on_ready_value() {
    let val = block_on(async { 21 * 2 });
    assert_eq!(val, 42);
}

#[test]
fn block_on_yield_countdown() {
    let polls = block_on(YieldCountdown::new(4));
    assert_eq!(polls, 5);
}

#[test]
fn executor_interleaves_tasks_cooperatively() {
    let mut exec = Executor::new();
    let log = Rc::new(RefCell::new(Vec::new()));

    let l1 = Rc::clone(&log);
    exec.spawn(async move {
        l1.borrow_mut().push("a1");
        YieldCountdown::new(1).await;
        l1.borrow_mut().push("a2");
    });

    let l2 = Rc::clone(&log);
    exec.spawn(async move {
        l2.borrow_mut().push("b1");
        YieldCountdown::new(1).await;
        l2.borrow_mut().push("b2");
    });

    let polls = exec.run_until_idle();
    assert_eq!(exec.active_tasks(), 0);
    assert!(polls >= 4);
    assert_eq!(*log.borrow(), vec!["a1", "b1", "a2", "b2"]);
}

#[test]
fn timer_wakes_only_after_deadline() {
    let mut exec = Executor::new();
    let timer = exec.timer();
    let done = Rc::new(RefCell::new(Vec::new()));

    let d1 = Rc::clone(&done);
    let t1 = timer.clone();
    exec.spawn(async move {
        t1.sleep_ticks(10).await;
        d1.borrow_mut().push(10);
    });

    let d2 = Rc::clone(&done);
    let t2 = timer.clone();
    exec.spawn(async move {
        t2.sleep_ticks(5).await;
        d2.borrow_mut().push(5);
    });

    exec.run_until_idle();
    assert!(done.borrow().is_empty());
    assert_eq!(exec.active_tasks(), 2);

    exec.advance_to(4);
    exec.run_until_idle();
    assert!(done.borrow().is_empty());

    exec.advance_to(5);
    exec.run_until_idle();
    assert_eq!(*done.borrow(), vec![5]);
    assert_eq!(exec.active_tasks(), 1);

    exec.advance_to(12);
    exec.run_until_idle();
    assert_eq!(*done.borrow(), vec![5, 10]);
    assert_eq!(exec.active_tasks(), 0);
}
