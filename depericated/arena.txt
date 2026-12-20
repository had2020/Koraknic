/*pub struct MPage { //TODO remove dead code once settled on arch design.
    ptr: *mut u8,
}*/
/*
pub fn allocate_ram_arena(bytes: usize) -> Box<[u8]> {
    assert!((bytes % 4096) == 0, "Must be multiple of 4096!");
    vec![0u8; bytes].into_boxed_slice()
}*/

use std::alloc::{Layout, alloc_zeroed};

pub fn allocate_ram_arena(bytes: usize) -> *mut u64 {
    let layout = Layout::array::<u8>(bytes).expect("Alloc layout failed!");
    unsafe { alloc_zeroed(layout).cast() }
}

pub const fn gegabytes_to_bytes(gb: usize) -> usize {
    gb * 1024 * 1024 * 1024
}

pub const fn megabytes_to_bytes(mb: usize) -> usize {
    mb * 1024 * 1024
}
