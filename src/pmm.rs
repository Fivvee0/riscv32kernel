use crate::mmu::PAGE_SIZE;
use alloc::alloc::{Layout, alloc_zeroed, dealloc};

const PAGE_LAYOUT: Layout = match Layout::from_size_align(PAGE_SIZE as usize, PAGE_SIZE as usize) {
    Ok(layout) => layout,
    Err(_) => panic!("Invalid PAGE_LAYOUT"),
};

pub fn alloc_page() -> Option<usize> {
    let ptr = unsafe { alloc_zeroed(PAGE_LAYOUT) };
    if ptr.is_null() {
        return None;
    }
    Some(ptr as usize)
}

pub fn free_page(phys_addr: usize) {
    assert!(
        phys_addr.is_multiple_of(PAGE_SIZE),
        "unaligned physical address: {phys_addr:#x}"
    );
    let ptr = phys_addr as *mut u8;
    unsafe { dealloc(ptr, PAGE_LAYOUT) };
}
