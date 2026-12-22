use crate::{SHARED_SATP, ipi, thread, trap};
use alloc::alloc::{Layout, alloc_zeroed};
use alloc::vec::Vec;
use core::arch::naked_asm;
use core::sync::atomic::Ordering;
use riscv::{
    asm,
    register::{self, satp::Satp},
};
use spin::Once;

pub static ALL_CPUS: Once<Vec<&'static thread::Thread>> = Once::new();

const STACK_SIZE: usize = 64 * 1024; // 64kb seems a good value
const STACK_ALIGN: usize = 16; // mandatory by riscv abi

const STACK_LAYOUT: Layout = match Layout::from_size_align(STACK_SIZE, STACK_ALIGN) {
    Ok(layout) => layout,
    Err(_) => panic!("invalid stack layout"),
};

pub fn alloc_hart_stack() -> usize {
    unsafe {
        let base_ptr = alloc_zeroed(STACK_LAYOUT);
        (base_ptr as usize) + STACK_SIZE
    }
}

#[unsafe(naked)]
pub unsafe extern "C" fn hart_entry_asm(_hart_id: usize, _stack: usize) -> ! {
    naked_asm!(
        // we don't touch a0 (_hart_id) because we wan't to pass it into hart_enty_rust
        "mv sp, a1", // set stack pointer to _stack (a1)
        "j {rust_entry}", // jump into rust_entry
        rust_entry = sym hart_entry_rust,
    );
}

extern "C" fn hart_entry_rust(hart_id: usize) -> ! {
    // enable paging
    let satp_val = SHARED_SATP.load(Ordering::Acquire);
    unsafe {
        register::satp::write(Satp::from_bits(satp_val));
    }
    asm::sfence_vma_all();

    let my_thread = ALL_CPUS
        .get()
        .unwrap()
        .iter()
        .find(|t| t.hart_id == hart_id)
        .expect("hart not in ALL_CPUS");
    thread::init_thread(my_thread);

    trap::init_traps();
    ipi::init_hart();

    println!("hi from {hart_id} thread");
    loop {
        asm::wfi()
    }
}
