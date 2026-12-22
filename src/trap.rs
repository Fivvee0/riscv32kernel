use core::arch::naked_asm;

// t - temporary
// s - saved
// a - arguments / return values
// x0  | zero - always zero
// x1  | ra - return address
// x2  | sp - stack pointer
// x3  | gp - global pointer
// x4  | tp - thread pointer
// x5  | t0
// x6  | t1
// x7  | t2
// x8  | s0/fp - frame pointer
// x9  | s1
// x10 | a0
// x11 | a1
// x12 | a2
// x13 | a3
// x14 | a4
// x15 | a5
// x16 | a6
// x17 | a7
// x18 | s2
// x19 | s3
// x20 | s4
// x21 | s5
// x22 | s6
// x23 | s7
// x24 | s8
// x25 | s9
// x26 | s10
// x27 | s11
// x28 | t3
// x29 | t4
// x30 | t5
// x31 | t6

#[derive(Debug)]
#[repr(C)]
pub struct TrapFrame {
    #[allow(unused, reason = "backtrace")]
    pub regs: [usize; 31],
}

#[unsafe(naked)]
#[unsafe(no_mangle)]
extern "C" fn trap_entry() {
    naked_asm!(
        ".balign 4",
        // allocate 128 bytes on stack (16b align)
        "addi sp, sp, -128",
        // save registers
        "sw x1,  0*4(sp)",
        "sw x2,  1*4(sp)",
        "sw x3,  2*4(sp)",
        "sw x4,  3*4(sp)",
        "sw x5,  4*4(sp)",
        "sw x6,  5*4(sp)",
        "sw x7,  6*4(sp)",
        "sw x8,  7*4(sp)",
        "sw x9,  8*4(sp)",
        "sw x10, 9*4(sp)",
        "sw x11, 10*4(sp)",
        "sw x12, 11*4(sp)",
        "sw x13, 12*4(sp)",
        "sw x14, 13*4(sp)",
        "sw x15, 14*4(sp)",
        "sw x16, 15*4(sp)",
        "sw x17, 16*4(sp)",
        "sw x18, 17*4(sp)",
        "sw x19, 18*4(sp)",
        "sw x20, 19*4(sp)",
        "sw x21, 20*4(sp)",
        "sw x22, 21*4(sp)",
        "sw x23, 22*4(sp)",
        "sw x24, 23*4(sp)",
        "sw x25, 24*4(sp)",
        "sw x26, 25*4(sp)",
        "sw x27, 26*4(sp)",
        "sw x28, 27*4(sp)",
        "sw x29, 28*4(sp)",
        "sw x30, 29*4(sp)",
        "sw x31, 30*4(sp)",
        // call handler_function with TrapFrame as arg (a0)
        "mv a0, sp",
        "call {handler}",
        // restore original registers
        "lw x1,  0*4(sp)",
        "lw x3,  2*4(sp)",
        "lw x4,  3*4(sp)",
        "lw x5,  4*4(sp)",
        "lw x6,  5*4(sp)",
        "lw x7,  6*4(sp)",
        "lw x8,  7*4(sp)",
        "lw x9,  8*4(sp)",
        "lw x10, 9*4(sp)",
        "lw x11, 10*4(sp)",
        "lw x12, 11*4(sp)",
        "lw x13, 12*4(sp)",
        "lw x14, 13*4(sp)",
        "lw x15, 14*4(sp)",
        "lw x16, 15*4(sp)",
        "lw x17, 16*4(sp)",
        "lw x18, 17*4(sp)",
        "lw x19, 18*4(sp)",
        "lw x20, 19*4(sp)",
        "lw x21, 20*4(sp)",
        "lw x22, 21*4(sp)",
        "lw x23, 22*4(sp)",
        "lw x24, 23*4(sp)",
        "lw x25, 24*4(sp)",
        "lw x26, 25*4(sp)",
        "lw x27, 26*4(sp)",
        "lw x28, 27*4(sp)",
        "lw x29, 28*4(sp)",
        "lw x30, 29*4(sp)",
        "lw x31, 30*4(sp)",
        // free stack memory and return
        "addi sp, sp, 128",
        "sret",
        handler = sym handler_function,
    )
}

use riscv::register::{
    scause::{self, Trap},
    sepc, stval,
    stvec::{self, Stvec, TrapMode},
};
use riscv::{
    ExceptionNumber, InterruptNumber,
    interrupt::supervisor::{self, Exception, Interrupt},
};

use crate::ipi;

#[unsafe(no_mangle)]
extern "C" fn handler_function(frame: &mut TrapFrame) {
    let cause = scause::read();
    let epc = sepc::read();
    let tval = stval::read();

    match cause.cause() {
        Trap::Exception(code) => {
            let exc = Exception::from_number(code).expect("unknown exception");
            panic!(
                "\nexception {:?}\nsepc:  {:#010x}\nstval: {:#010x}\nframe: {:x?}",
                exc, epc, tval, frame
            );
        }
        Trap::Interrupt(code) => match Interrupt::from_number(code).expect("unknown interrupt") {
            Interrupt::SupervisorExternal => {
                println!("external interrupt");
            }
            Interrupt::SupervisorSoft => {
                ipi::handle_ipi();
            }
            Interrupt::SupervisorTimer => {
                println!("timer clicked");
                crate::timer::set_next_timer();
            }
        },
    }
}

pub fn init_traps() {
    unsafe {
        stvec::write(Stvec::new(
            trap_entry as *const () as usize,
            TrapMode::Direct,
        ));
        supervisor::enable();
    }
}
