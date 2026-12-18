use crate::console::CONSOLE;
use core::panic::PanicInfo;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    unsafe {
        CONSOLE.force_unlock();
    }
    println!("\nKERNEL PANIC: {}", info);
    loop {
        riscv::asm::wfi();
    }
}
