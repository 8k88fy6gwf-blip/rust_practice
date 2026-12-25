use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[test]
fn spsc_fifo_and_wraparound() {
    let (tx, rx) = spsc_channel::<i32>(3);
    assert_eq!(tx.capacity(), 3);
    assert!(rx.is_empty());

    assert_eq!(tx.try_push(1), Ok(()));
    assert_eq!(tx.try_push(2), Ok(()));
    assert_eq!(tx.try_push(3), Ok(()));
    assert_eq!(tx.try_push(4), Err(4));

    assert_eq!(rx.try_pop(), Some(1));
    assert_eq!(tx.try_push(4), Ok(()));
    assert_eq!(rx.try_pop(), Some(2));
    assert_eq!(rx.try_pop(), Some(3));
    assert_eq!(rx.try_pop(), Some(4));
    assert_eq!(rx.try_pop(), None);
}

#[test]
fn spsc_multithreaded_transfer() {
    let (tx, rx) = spsc_channel::<u64>(64);
    let n = 20_000u64;

    let producer = std::thread::spawn(move || {
        for i in 0..n {
            let mut val = i;
            while let Err(v) = tx.try_push(val) {
                val = v;
                std::hint::spin_loop();
            }
        }
    });

    let mut received = 0u64;
    while received < n {
        if let Some(v) = rx.try_pop() {
            assert_eq!(v, received);
            received += 1;
        } else {
            std::hint::spin_loop();
        }
    }
    producer.join().unwrap();
}

#[test]
fn spsc_drops_remaining_elements() {
    struct DropCounter(Arc<AtomicUsize>);
    impl Drop for DropCounter {
        fn drop(&mut self) {
            self.0.fetch_add(1, Ordering::Relaxed);
        }
    }

    let drops = Arc::new(AtomicUsize::new(0));
    {
        let (tx, rx) = spsc_channel(4);
        tx.try_push(DropCounter(Arc::clone(&drops))).ok();
        tx.try_push(DropCounter(Arc::clone(&drops))).ok();
        tx.try_push(DropCounter(Arc::clone(&drops))).ok();
        let _ = rx.try_pop();
        assert_eq!(drops.load(Ordering::Relaxed), 1);
    }
    assert_eq!(drops.load(Ordering::Relaxed), 3);
}

#[test]
fn bump_allocator_alignment_and_reset() {
    let mut alloc = BumpAllocator::new(32);
    assert_eq!(alloc.alloc(1, 1), Some(0));
    assert_eq!(alloc.alloc(4, 8), Some(8));
    assert_eq!(alloc.alloc(3, 4), Some(12));
    assert_eq!(alloc.alloc(18, 1), None);
    assert_eq!(alloc.alloc(4, 3), None);
    assert_eq!(alloc.used(), 15);
    assert_eq!(alloc.remaining(), 17);

    let slice = alloc.slice_mut(8, 4).unwrap();
    slice.copy_from_slice(&[1, 2, 3, 4]);
    alloc.reset();
    assert_eq!(alloc.used(), 0);
    assert_eq!(alloc.alloc(32, 8), Some(0));
}
