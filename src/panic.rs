use crate::console::CONSOLE;
use core::panic::PanicInfo;
use core::sync::atomic::{AtomicBool, Ordering};
use sbi_rt::{Shutdown, SystemFailure, system_reset};

pub static PANICKED: AtomicBool = AtomicBool::new(false);

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    unsafe {
        CONSOLE.force_unlock();
    }
    if PANICKED.load(Ordering::Relaxed) {
        println!("\nDOUBLE KERNEL PANIC {}", info);
        system_reset(Shutdown, SystemFailure);
        loop {
            riscv::asm::wfi();
        }
    }
    PANICKED.store(true, Ordering::Relaxed);
    println!("\nKERNEL PANIC: {}", info);
    system_reset(Shutdown, SystemFailure);
    loop {
        riscv::asm::wfi();
    }
}
