use fdt::Fdt;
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
