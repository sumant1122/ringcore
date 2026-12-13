use ringcore::{run, spawn, op, sys::__kernel_timespec};
use std::time::{Duration, Instant};

#[test]
fn test_timer() {
    let start = Instant::now();
    spawn(async move {
        let mut ts = __kernel_timespec {
            tv_sec: 0,
            tv_nsec: 100_000_000, // 100ms
        };
        op::timeout(&mut ts).await.ok();
    });
    run();
    let elapsed = start.elapsed();
    assert!(elapsed >= Duration::from_millis(100));
    assert!(elapsed < Duration::from_millis(500));
}

#[test]
fn test_spawn_multiple() {
    let _count = 0;
    // Note: We'd need a way to share state safely in a single-threaded Rc world
    // For now, let's just ensure they both run.
    spawn(async {
        println!("Task 1");
    });
    spawn(async {
        println!("Task 2");
    });
    run();
}

#[test]
fn test_sq_ring_overflow_does_not_livelock() {
    use std::cell::Cell;
    use std::rc::Rc;

    const SQ_ENTRIES: u32 = 256;
    const NUM_OPS: usize = 257;

    ringcore::init(SQ_ENTRIES, 0).expect("failed to initialize ring");
    let completed = Rc::new(Cell::new(0usize));

    for _ in 0..NUM_OPS {
        let completed = completed.clone();
        spawn(async move {
            let mut ts = __kernel_timespec {
                tv_sec: 0,
                tv_nsec: 50_000_000, // 50ms
            };
            match op::timeout(&mut ts).await {
                Err(e) if e.raw_os_error() == Some(libc::ETIME) => {
                    completed.set(completed.get() + 1);
                }
                other => panic!("unexpected timeout result: {:?}", other),
            }
        });
    }

    run();
    assert_eq!(completed.get(), NUM_OPS);
}
