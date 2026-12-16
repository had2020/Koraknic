/*pub struct MPage {
    ptr: *mut u8,
}*/

pub fn allocate_ram_arena(bytes: usize) -> Box<[u8]> {
    assert!((bytes % 4096) == 0, "Must be multiple of 4096!");
    vec![0u8; bytes].into_boxed_slice()
}
