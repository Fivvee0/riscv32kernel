#![no_std]
#![no_main]

use core::arch::naked_asm;
extern crate alloc;

#[macro_use]
mod console;
mod allocator;
mod dev;
mod ipi;
mod mmu;
mod panic;
mod pmm;
mod smp;
mod thread;
mod timer;
mod trap;

use core::arch::asm;
use core::sync::atomic::AtomicUsize;
use spin::Mutex;

use crate::ipi::IpiFlags;
use crate::mmu::PageTable;

pub static SHARED_SATP: AtomicUsize = AtomicUsize::new(0);
pub static KERNEL_PT: Mutex<Option<&mut PageTable>> = Mutex::new(Option::None);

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

#[unsafe(no_mangle)]
extern "C" fn main(hartid: usize, dtb_addr: usize) -> ! {
    // init trap as name suggests
    trap::init_traps();

    println!("hartid {hartid}\ndtb_addr {dtb_addr:#x}");

    // check device tree blob
    dev::init_dev(dtb_addr);

    // init vmm and heap
    allocator::init_heap();
    let root_pt = mmu::init_vmm();

    // save pagetable
    *KERNEL_PT.lock() = Some(root_pt);

    // generate new stack and jump into stage2
    let new_stack = smp::alloc_hart_stack();
    unsafe {
        asm!(
            "mv sp, {stack}", // set stack pointer to new stack
            "j {next}", // jump into stage2
            stack = in(reg) new_stack,
            in("a0") hartid, // move hart_id foward
            in("a1") dtb_addr, // move dtb_addr foward
            next = sym main_stage2,
            options(noreturn) // we don't return after that
        );
    }
    // TODO: use plic
    // TODO: use uart16550
}

extern "C" fn main_stage2(hartid: usize, dtb_addr: usize) -> ! {
    // init smp and ipi
    dev::init_smp(dtb_addr, hartid);
    ipi::init_hart();

    // test heap
    let boxed = alloc::boxed::Box::new(10101);
    println!("{}", boxed);

    // test ipi
    ipi::send_ipi_all_others(IpiFlags::TEST);

    // init timer
    timer::init_timer();

    // nothing more to do
    loop {
        riscv::asm::wfi();
    }
}
