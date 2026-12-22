use core::arch::asm;

use alloc::boxed::Box;

// TODO: store more things?

#[repr(align(64))]
struct Thread {
    pub hart_id: usize,
}

pub fn init_thread(hart_id: usize) {
    let thread = Box::new(Thread { hart_id });
    let thread_ptr = Box::into_raw(thread) as usize;

    unsafe {
        asm!("mv tp, {}", in(reg) thread_ptr, options(nomem, nostack));
    }
}
