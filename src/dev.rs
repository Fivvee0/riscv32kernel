use crate::SHARED_SATP;
use crate::smp;
use core::sync::atomic::Ordering;
use fdt::Fdt;
use riscv::register;
use spin::Once;

pub static TIMER_FREQ: Once<usize> = Once::new();
pub static RAM: Once<Ram> = Once::new();

pub struct Ram {
    pub start: usize,
    pub size: usize,
}

pub fn init_dev(dtb_addr: usize) {
    let fdt = unsafe { Fdt::from_ptr(dtb_addr as *const u8).expect("invalid dtb pointer") };

    if let Some(region) = fdt.memory().regions().next() {
        let start = region.starting_address as usize;
        let size = region.size.unwrap_or(0);
        RAM.call_once(|| Ram { start, size });
        println!("ram: {:#010x} .. {:#010x}", start, start + size);
    }

    let timebase = fdt
        .cpus()
        .next()
        .map(|cpu| cpu.timebase_frequency())
        .expect("timebase freq not found");

    println!("timebase: {} hz", timebase);
    TIMER_FREQ.call_once(|| timebase);
}

pub fn init_smp(dtb_addr: usize, boot_hart_id: usize) {
    let fdt = unsafe { Fdt::from_ptr(dtb_addr as *const u8).expect("invalid dtb pointer") };

    // save satp address for other threads
    let current_satp = register::satp::read().bits();
    SHARED_SATP.store(current_satp, Ordering::Release);

    for cpu in fdt.cpus() {
        let hart_id = cpu.ids().first();

        if hart_id == boot_hart_id {
            continue;
        }

        let stack = smp::alloc_hart_stack();
        sbi_rt::hart_start(hart_id, smp::hart_entry_asm as *const () as usize, stack);
    }
}
