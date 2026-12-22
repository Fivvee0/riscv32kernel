use crate::console::CONSOLE;
use core::panic::PanicInfo;
use core::sync::atomic::{AtomicBool, Ordering};
use sbi_rt::{Shutdown, SystemFailure, system_reset};

pub static PANICKED: AtomicBool = AtomicBool::new(false);

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    riscv::interrupt::supervisor::disable();

    if PANICKED.swap(true, Ordering::AcqRel) {
        let _ = sbi_rt::hart_stop();
        loop {
            riscv::asm::wfi();
        }
    }

    crate::ipi::send_ipi_all_others(crate::ipi::IpiFlags::PANIC);

    unsafe {
        CONSOLE.force_unlock();
    }
    println!("\nKERNEL PANIC: {}", info);

    system_reset(Shutdown, SystemFailure);
    loop {
        riscv::asm::wfi();
    }
}
