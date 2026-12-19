// inspired by my other kernel very much
use crate::pmm;
use bit_field::BitField;
use bitflags::bitflags;
use riscv::register::satp;

pub const PAGE_SIZE: usize = 4096;
pub const PAGE_SHIFT: usize = 12;
pub const ENTRIES_PPN: usize = 1024;
pub const KERNEL_ASID: usize = 0;
pub const KERNEL_ADDR: usize = 0x80400000;

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct PteFlags: usize {
        const V = 1 << 0; // Valid - does page even exists
        const R = 1 << 1; // Read - can you read the page
        const W = 1 << 2; // Write - can you write into the page
        const X = 1 << 3; // Execute - can you execute the page
        const U = 1 << 4; // User - is it users (1) or kernel (0)
        const G = 1 << 5; // Global - should be in cache every time
        const A = 1 << 6; // Accessed - was it read by someone after zerozing it
        const D = 1 << 7; // Dirty - was it modified by someone after zerozing it
        const RS1 = 1 << 8; // Reserved for software 1
        const RS2 = 1 << 9; // Reserved for software 2
    }
}

#[inline]
pub const fn phys_to_ppn(phys_addr: usize) -> usize {
    phys_addr >> PAGE_SHIFT
}

#[inline]
pub const fn ppn_to_phys(ppn: usize) -> usize {
    ppn << PAGE_SHIFT
}

#[inline]
fn virt_to_vpn(virt_addr: usize) -> [usize; 2] {
    [
        virt_addr.get_bits(12..=21), // vpn[0]
        virt_addr.get_bits(22..=31), // vpn[1]
    ]
}

#[repr(transparent)]
#[derive(Debug, Copy, Clone)]
pub struct PageTableEntry(pub usize);
// [ PPN(31-10) ] [ FLAGS(9-0) ]

impl PageTableEntry {
    pub fn flags(&self) -> Option<PteFlags> {
        PteFlags::from_bits(self.0.get_bits(0..=9))
    }

    pub fn is_valid(&self) -> bool {
        self.0.get_bit(0)
    }

    pub fn set(&mut self, ppn: usize, flags: PteFlags) {
        self.0 = 0;
        self.0.set_bits(0..=9, flags.bits());
        self.0.set_bits(10..=31, ppn);
    }

    pub fn ppn(&self) -> usize {
        self.0.get_bits(10..=31)
    }

    pub fn is_leaf(&self) -> bool {
        self.0.get_bit(1) || self.0.get_bit(2) || self.0.get_bit(3)
    }
}

#[repr(C, align(4096))]
pub struct PageTable {
    pub entries: [PageTableEntry; ENTRIES_PPN],
}

impl PageTable {
    pub fn zero(&mut self) {
        self.entries.fill(PageTableEntry(0));
    }

    pub fn map_page(&mut self, phys_addr: usize, virt_addr: usize, flags: PteFlags) {
        assert!(
            phys_addr.is_multiple_of(PAGE_SIZE),
            "unaligned physical address: {phys_addr:#x}"
        );
        assert!(
            virt_addr.is_multiple_of(PAGE_SIZE),
            "unaligned virtual address: {virt_addr:#x}"
        );
        assert!(
            !flags.contains(PteFlags::X | PteFlags::W),
            "W^X violation virtual address: {virt_addr:#x}"
        );
        assert!(
            !(flags.contains(PteFlags::W) && !flags.contains(PteFlags::R)),
            "W&!R violation virtual address: {virt_addr:#x}"
        );
        assert!(phys_addr.is_multiple_of(PAGE_SIZE));
        assert!(virt_addr.is_multiple_of(PAGE_SIZE));

        let mut current_table = self;
        let vpn = virt_to_vpn(virt_addr);

        for level in (1..2).rev() {
            let entry = &mut current_table.entries[vpn[level] as usize];

            if !entry.is_valid() {
                let pt_phys = pmm::alloc_page().expect("OOM (probably)");
                let pt_virt = pt_phys as *mut PageTable;

                unsafe {
                    (*pt_virt).zero();
                }

                entry.set(phys_to_ppn(pt_phys), PteFlags::V);
            }

            let pt_phys = ppn_to_phys(entry.ppn());
            let pt_virt = pt_phys as *mut PageTable;
            current_table = unsafe { &mut *pt_virt };
        }

        let leaf = &mut current_table.entries[vpn[0] as usize];

        leaf.set(
            phys_to_ppn(phys_addr),
            flags | PteFlags::V | PteFlags::A | PteFlags::D,
        );

        riscv::asm::sfence_vma(KERNEL_ASID, virt_addr as usize);
    }

    pub fn unmap_page(&mut self, virt_addr: usize) {
        assert!(
            virt_addr.is_multiple_of(PAGE_SIZE),
            "unaligned virtual address: {virt_addr:#x}"
        );
        assert!(virt_addr.is_multiple_of(PAGE_SIZE));

        let mut current_table = self;
        let vpn = virt_to_vpn(virt_addr);

        for level in (1..2).rev() {
            let entry = &mut current_table.entries[vpn[level] as usize];

            if !entry.is_valid() {
                return;
            }

            let pt_phys = ppn_to_phys(entry.ppn());
            let pt_virt = pt_phys as *mut PageTable;
            current_table = unsafe { &mut *pt_virt };
        }

        let leaf = &mut current_table.entries[vpn[0] as usize];

        if !leaf.is_valid() {
            return;
        }

        *leaf = PageTableEntry(0);

        riscv::asm::sfence_vma(KERNEL_ASID, virt_addr as usize);
    }

    pub fn protect_page(&mut self, virt_addr: usize, new_flags: PteFlags) {
        assert!(
            virt_addr.is_multiple_of(PAGE_SIZE),
            "unaligned virtual address: {virt_addr:#x}"
        );
        assert!(
            !new_flags.contains(PteFlags::X | PteFlags::W),
            "W^X violation virtual address: {virt_addr:#x}"
        );
        assert!(virt_addr.is_multiple_of(PAGE_SIZE));

        let mut current_table = self;
        let vpn = virt_to_vpn(virt_addr);

        for level in (1..2).rev() {
            let entry = &mut current_table.entries[vpn[level] as usize];

            assert!(entry.is_valid(), "can't change flags of unmapped page");

            let pt_phys = ppn_to_phys(entry.ppn());
            let pt_virt = pt_phys as *mut PageTable;
            current_table = unsafe { &mut *pt_virt };
        }

        let leaf = &mut current_table.entries[vpn[0] as usize];
        let ppn = leaf.ppn();

        leaf.set(ppn, new_flags | PteFlags::V | PteFlags::A | PteFlags::D);

        riscv::asm::sfence_vma(KERNEL_ASID, virt_addr as usize);
    }

    pub fn map_mmio(&mut self, phys_base: usize, size: usize) -> usize {
        let start = *phys_base.clone().set_bits(0..12, 0);
        let end = (phys_base + size).next_multiple_of(PAGE_SIZE);

        for phys in (start..end).step_by(PAGE_SIZE) {
            self.map_page(phys, phys, PteFlags::R | PteFlags::W | PteFlags::G);
        }

        phys_base
    }

    pub fn map_range(
        &mut self,
        start: *const u8,
        end: *const u8,
        phys_base: usize,
        virt_base: usize,
        flags: PteFlags,
    ) {
        let start_v = start as usize;
        let end_v = end as usize;

        for virt in (start_v..end_v).step_by(PAGE_SIZE) {
            let phys = phys_base + (virt - virt_base);
            self.map_page(phys, virt, flags);
        }
    }
}

unsafe extern "C" {
    static __text_start: u8;
    static __text_end: u8;
    static __rodata_start: u8;
    static __rodata_end: u8;
    static __data_start: u8;
    static __data_end: u8;
    static __bss_start: u8;
    static __bss_end: u8;
}

pub fn map_kernel(root_pt: &mut PageTable) {
    let phys_base = KERNEL_ADDR;
    let virt_base = KERNEL_ADDR;
    // .text -> R | X
    root_pt.map_range(
        &raw const __text_start,
        &raw const __text_end,
        phys_base,
        virt_base,
        PteFlags::R | PteFlags::X | PteFlags::G,
    );
    // .rodata -> R
    root_pt.map_range(
        &raw const __rodata_start,
        &raw const __rodata_end,
        phys_base,
        virt_base,
        PteFlags::R | PteFlags::G,
    );
    // .data -> R | W
    root_pt.map_range(
        &raw const __data_start,
        &raw const __data_end,
        phys_base,
        virt_base,
        PteFlags::R | PteFlags::W | PteFlags::G,
    );
    // .bss -> R | W
    root_pt.map_range(
        &raw const __bss_start,
        &raw const __bss_end,
        phys_base,
        virt_base,
        PteFlags::R | PteFlags::W | PteFlags::G,
    );
}

pub fn map_heap(root_pt: &mut PageTable) {
    let kernel_end = (&raw const crate::allocator::__kernel_end) as usize;
    let ram = crate::dev::RAM.get().unwrap();
    let ram_end = ram.start + ram.size;

    root_pt.map_range(
        kernel_end as *const u8,
        ram_end as *const u8,
        kernel_end,
        kernel_end,
        PteFlags::R | PteFlags::W | PteFlags::G,
    );
}

pub fn init_vmm() -> &'static mut PageTable {
    let root_pt = alloc_page_table();
    map_kernel(root_pt);
    map_heap(root_pt);
    activate(root_pt, KERNEL_ASID);
    root_pt
}

pub fn activate(root_pt: &PageTable, asid: usize) {
    let root_virt = root_pt as *const PageTable as usize;
    let root_phys = root_virt;

    unsafe {
        satp::set(satp::Mode::Sv32, asid, phys_to_ppn(root_phys));
        riscv::asm::sfence_vma_all();
    }
}

pub fn alloc_page_table() -> &'static mut PageTable {
    let root_phys = pmm::alloc_page().expect("OOM (probably)");
    let root_virt = root_phys as *mut PageTable;
    let pt = unsafe { &mut *root_virt };
    pt.zero();
    pt
}
