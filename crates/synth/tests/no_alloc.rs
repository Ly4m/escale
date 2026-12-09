use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};

use synth::{Event, Source, Synth};
use theory::Note;

struct Counting;

static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    static THIS_THREAD_COUNTS_ALLOCATIONS: Cell<bool> = const { Cell::new(false) };
}

fn record() {
    if THIS_THREAD_COUNTS_ALLOCATIONS
        .try_with(Cell::get)
        .unwrap_or(false)
    {
        ALLOCATIONS.fetch_add(1, Ordering::SeqCst);
    }
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record();
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record();
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record();
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

#[test]
fn handle_and_fill_do_not_allocate() {
    let mut synth = Synth::new(48_000);
    let mut buffer = vec![0.0f32; 256 * 2];

    THIS_THREAD_COUNTS_ALLOCATIONS.with(|c| c.set(true));
    for i in 0..40u8 {
        synth.handle(Event::Down {
            source: if i % 2 == 0 {
                Source::Mouse
            } else {
                Source::Midi
            },
            note: Note::from_midi(40 + i),
            velocity: 100,
        });
        synth.fill(&mut buffer, 2);
    }
    synth.handle(Event::Up {
        source: Source::Mouse,
        note: Note::from_midi(40),
    });
    synth.handle(Event::ReleaseAll(Source::Midi));
    for _ in 0..400 {
        synth.fill(&mut buffer, 2);
    }
    THIS_THREAD_COUNTS_ALLOCATIONS.with(|c| c.set(false));

    assert_eq!(ALLOCATIONS.load(Ordering::SeqCst), 0);
    assert!(buffer.iter().any(|s| *s != 0.0), "the synth did sound");
}
