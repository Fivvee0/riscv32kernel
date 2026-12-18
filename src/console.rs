use core::fmt::{self, Write};
use spin::Mutex;

pub struct Kout;

impl Write for Kout {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for byte in s.bytes() {
            sbi_rt::console_write_byte(byte);
        }
        Ok(())
    }
}

pub static CONSOLE: Mutex<Kout> = Mutex::new(Kout);

#[doc(hidden)]
pub fn _print(args: fmt::Arguments) {
    riscv::interrupt::supervisor::free(|| {
        CONSOLE.lock().write_fmt(args).unwrap();
    });
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ($crate::console::_print(format_args!($($arg)*)));
}

#[macro_export]
macro_rules! println {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => ($crate::print!("{}\n", format_args!($($arg)*)));
}
