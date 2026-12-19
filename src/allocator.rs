use crate::dev::RAM;
use spin::Mutex;
use talc::{TalcLock, source::Manual};

unsafe extern "C" {
    pub static __kernel_end: u8;
}

#[global_allocator]
static ALLOCATOR: TalcLock<Mutex<()>, Manual> = TalcLock::new(Manual);

pub fn init_heap() -> usize {
    let mut alloc = ALLOCATOR.lock();
    let ram = RAM.get().expect("too early call of init heap");

    let start = (&raw const __kernel_end) as usize;
    let end = ram.start + ram.size;
    let size = end - start;

    assert!(size > 0, "no ram for kernel heap");

    unsafe {
        alloc.claim(start as *mut u8, size);
    }

    size
}
