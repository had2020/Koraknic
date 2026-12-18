// Nicknamed the Zipper because each workgroup on a
// gpu runs a single vm the incriments with all the others forward
// though a memory arena.

/// [|(lhs) Instructions (rhs)|(lhs) Data (rhs)|]
pub fn run(
    rhs_inst_start: *const u64,
    lhs_inst_end: *const u64,
    lhs_data_start: *const u64,
    rhs_data_end: *const u64,
) {
    let mut regs = [0_u64; 16];
    unsafe {
        let mut pc: *mut u64 = rhs_inst_start.clone().cast_mut();
        let mut tape_ptr: *mut u64 = lhs_data_start.clone().cast_mut();
        while pc.addr() >= lhs_inst_end.addr() {
            // decode inst 0
            let dest_reg0 = pc.read() & 0b1111;
            let arg_reg0 = (pc.read() & 0b0000_1111) << 4;
            let arg_reg0 = (pc.read() & 0b0000_0000_1111) << 8;
            let literal0 = (pc.read() & 0b0000_0000_0000_1111) << 12;

            // decode inst 1
            let dest_reg1 = (pc.read() & 0b0000_0000_0000_0000_1111) << 16;
            let arg_reg1 = (pc.read() & 0b0000_0000_0000_0000_0000_1111) << 20;
            let arg_reg1 = (pc.read() & 0b0000_0000_0000_0000_0000_0000_1111) << 24;
            let literal1 = (pc.read() & 0b0000_0000_0000_0000_0000_0000_0000_1111) << 28;

            // decode inst 2
            let dest_reg2 = (pc.read() & 0b0000_0000_0000_0000_0000_0000_0000_0000_1111) << 32;
            let arg_reg2 = (pc.read() & 0b0000_0000_0000_0000_0000_0000_0000_0000_0000_1111) << 36;
            let arg_reg2 =
                (pc.read() & 0b0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_1111) << 40;
            let literal2 =
                (pc.read() & 0b0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_1111) << 44;

            // decode inst 3
            let dest_reg3 = (pc.read()
                & 0b0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_1111)
                << 48;
            let arg_reg3 = (pc.read()
                & 0b0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_1111)
                << 52;
            let arg_reg3 = (pc.read()
                & 0b0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_1111)
                << 56;
            let literal3 = (pc.read()
                & 0b0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_1111)
                << 60;

            // execute inst 0
            regs[dest_reg0 as usize] = regs[arg_reg0 as uszie]

            pc = pc.add(1);
        }
    }
}
