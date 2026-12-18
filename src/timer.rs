use crate::dev::TIMER_FREQ;
use riscv::register::{sie, time};

pub fn init_timer() {
    unsafe {
        set_next_timer();
        sie::set_stimer();
    }
}

pub fn set_next_timer() {
    let now = time::read64();
    let freq = *TIMER_FREQ.get().expect("timebase freq not found") as u64;
    let interval = freq;
    sbi_rt::set_timer(now + interval);
}
