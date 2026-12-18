#![no_std]
#![no_main]

use core::arch::naked_asm;
use core::fmt::{self, Write};
use core::panic::PanicInfo;

mod trap;

#[unsafe(link_section = ".text.entry")]
#[unsafe(no_mangle)]
#[unsafe(naked)]
extern "C" fn kmain() -> ! {
    naked_asm!(
        // Set stack pointer (grows down btw)
        "la sp, __stack_top", // load stack addr to sp register

        // zeroize .bss section
        "la t0, __bss_start", // load start addr into t0
        "la t1, __bss_end", // load end addr into t1

        "zeroize:", // zeroize function
        "bgeu t0, t1, main_jump", // if t0 >= t1 go into main_jumps
        "sw zero, 0(t0)", // store 4 bytes (zeros) into t0 addr
        "addi t0, t0, 4", // move ptr 4 bytes
        "j zeroize", // jump into zeroize

        // jump into kernel (a0 = hartid, a1 = dtb_addr)
        "main_jump:", // main_jump function
        "j {main}", // jump into main kernel function
        main = sym main, // pass main function
    )
}

struct Kout;

impl Write for Kout {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for byte in s.bytes() {
            sbi_rt::console_write_byte(byte);
        }
        Ok(())
    }
}

#[unsafe(no_mangle)]
extern "C" fn main() -> ! {
    let _ = writeln!(Kout, "i am working\n");
    trap::init_traps();
    loop {
        riscv::asm::wfi();
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let _ = writeln!(Kout, "\nKERNEL PANIC: {}", info);
    loop {
        riscv::asm::wfi();
    }
}
