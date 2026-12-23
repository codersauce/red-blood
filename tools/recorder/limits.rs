//! Ends the program when it allocates too much or one sequence takes too long. These limits also hold inside a
//! single call into vimlet, where the recorder can't look.
use std::alloc::{GlobalAlloc, Layout, System};
use std::io::Write;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::time::Duration;

const MOST_BYTES: usize = 512 << 20;
const MOST_SECONDS: u64 = 5;

// Counting makes vimlet about 10% slower, so the build for timing goes without.
#[cfg_attr(not(speed), global_allocator)]
#[cfg_attr(speed, allow(dead_code))]
static LIMITED: Limited = Limited;
static USED: AtomicUsize = AtomicUsize::new(0);
static SEQUENCE: AtomicU64 = AtomicU64::new(0);

struct Limited;

unsafe impl GlobalAlloc for Limited {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        add(layout.size());
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, start: *mut u8, layout: Layout) {
        USED.fetch_sub(layout.size(), Relaxed);
        unsafe { System.dealloc(start, layout) }
    }

    unsafe fn realloc(&self, start: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        add(size);
        USED.fetch_sub(layout.size(), Relaxed);
        unsafe { System.realloc(start, layout, size) }
    }
}

fn add(bytes: usize) {
    if USED.fetch_add(bytes, Relaxed).saturating_add(bytes) > MOST_BYTES {
        stop("record: stopped at 512 MB\n");
    }
}

fn stop(message: &str) -> ! {
    USED.store(0, Relaxed); // Writing can allocate too, and would end up here again.
    let _ = std::io::stderr().write_all(message.as_bytes());
    std::process::abort()
}

/// Starts a thread that ends the program when it sees the same sequence for too long.
pub fn watch_time() {
    std::thread::spawn(|| {
        let (mut current, mut ticks) = (0, 0);
        loop {
            std::thread::sleep(Duration::from_millis(100));
            let now = SEQUENCE.load(Relaxed);
            ticks = if now == current { ticks + 1 } else { 0 };
            current = now;
            if ticks > MOST_SECONDS * 10 {
                stop("record: stopped after 5 seconds\n");
            }
        }
    });
}

pub fn next_sequence() {
    SEQUENCE.fetch_add(1, Relaxed);
}

/// Breaks a limit on purpose, inside one call, to prove that the limits work.
pub fn misbehave(how: &str) {
    match how {
        "allocates without end" => {
            let mut text = String::from("x");
            loop {
                text.push_str(&text.clone());
            }
        }
        "never ends" => loop {
            std::hint::spin_loop();
        },
        _ => {}
    }
}
