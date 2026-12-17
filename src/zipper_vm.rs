// Nicknamed the Zipper because each workgroup on a
// gpu runs a single vm the incriments with all the others forward
// though a memory arena.
pub struct ZipperCore {
    regs: [u64; 16],
}

impl ZipperCore {
    pub fn new() -> Self {
        return Self { regs: [0; 16] };
    }

    /// [|(lhs) Instructions (rhs)|(lhs) Data (rhs)|]
    pub fn run(
        &mut self,
        rhs_inst_start: *const u64,
        lhs_inst_end: *const u64,
        lhs_data_start: *const u64,
        rhs_data_end: *const u64,
    ) {
        unsafe {
            let mut pc: *mut u64 = rhs_inst_start.clone().cast_mut();
            let mut tape_ptr: *mut u64 = lhs_data_start.clone().cast_mut();
            while rhs_inst_start.addr() != lhs_inst_end.addr() {
                pc = pc.add(1);
            }
        }
    }
}
