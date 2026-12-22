use crate::{
    smp::ALL_CPUS,
    thread::{self, current},
};
use bitflags::bitflags;
use core::sync::atomic::Ordering;
use riscv::register::{sie, sip};
use sbi_rt::{HartMask, send_ipi};

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct IpiFlags: usize {
        const TLB_FLUSH = 1 << 0;
        const PANIC = 1 << 1;
        const TEST = 1 << 2;
    }
}

pub fn init_hart() {
    unsafe {
        sie::set_ssoft();
    }
}

pub fn send_ipi_all_others(flags: IpiFlags) {
    let my_hartid = thread::current().hart_id;
    let cpus = ALL_CPUS.get().expect("smp wasn't initialized");

    for &cpu in cpus {
        if cpu.hart_id != my_hartid {
            cpu.ipi_flags.fetch_or(flags.bits(), Ordering::Release);
        }
    }

    send_ipi(HartMask::all());
}

pub fn handle_ipi() {
    unsafe {
        sip::clear_ssoft();
    }

    let raw_flags = thread::current().ipi_flags.swap(0, Ordering::AcqRel);
    let flags = IpiFlags::from_bits_truncate(raw_flags);

    if flags.contains(IpiFlags::PANIC) {
        riscv::interrupt::supervisor::disable();

        let _ = sbi_rt::hart_stop();
        loop {
            riscv::asm::wfi();
        }
    }

    if flags.contains(IpiFlags::TLB_FLUSH) {
        riscv::asm::sfence_vma_all();
    }

    if flags.contains(IpiFlags::TEST) {
        println!("ipi worked, hart_id = {:?}", current())
    }
}
