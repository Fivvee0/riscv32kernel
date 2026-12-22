use core::arch::asm;
use core::sync::atomic::AtomicUsize;

#[derive(Debug)]
#[repr(align(64))]
pub struct Thread {
    pub hart_id: usize,
    pub ipi_flags: AtomicUsize,
}

impl Thread {
    pub fn new(hart_id: usize) -> Self {
        Self {
            hart_id,
            ipi_flags: AtomicUsize::new(0),
        }
    }
}

pub fn init_thread(thread: &'static Thread) {
    let thread_ptr = thread as *const Thread as usize;
    unsafe {
        asm!("mv tp, {}", in(reg) thread_ptr, options(nomem, nostack));
    }
}

pub fn current() -> &'static Thread {
    let ptr: usize;
    unsafe {
        asm!("mv {}, tp", out(reg) ptr, options(nomem, nostack, preserves_flags));
        assert!(ptr != 0, "tp not initialized on this hart");
        &*(ptr as *const Thread)
    }
}
