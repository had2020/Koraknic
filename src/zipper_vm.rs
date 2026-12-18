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
            let literal0 = (pc.read() & 0b0000_0000_1111_1111) << 8;

            // decode inst 1
            let dest_reg1 = (pc.read() & 0b0000_0000_0000_0000_1111) << 16;
            let arg_reg1 = (pc.read() & 0b0000_0000_0000_0000_0000_1111) << 20;
            let literal1 = (pc.read() & 0b0000_0000_0000_0000_0000_0000_1111_1111) << 24;

            // decode inst 2
            let dest_reg2 = (pc.read() & 0b0000_0000_0000_0000_0000_0000_0000_0000_1111) << 32;
            let arg_reg2 = (pc.read() & 0b0000_0000_0000_0000_0000_0000_0000_0000_0000_1111) << 36;
            let literal2 =
                (pc.read() & 0b0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_1111_1111) << 40;

            // decode inst 3
            let dest_reg3 = (pc.read()
                & 0b0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_1111)
                << 48;
            let arg_reg3 = (pc.read()
                & 0b0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_1111)
                << 52;
            let literal3 = (pc.read()
                & 0b0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_1111_1111)
                << 56;

            // execute inst 0
            // XNOR
            regs[0] = !(regs[0] ^ regs[arg_reg0 as usize]);
            // AND
            regs[1] = regs[1] & regs[arg_reg0 as usize];
            // OR
            regs[2] = regs[2] | regs[arg_reg0 as usize];
            // NOT
            regs[3] = !regs[arg_reg0 as usize];
            // XOR
            regs[4] = regs[4] ^ regs[arg_reg0 as usize];
            // SHL
            regs[5] = regs[5].unchecked_shl(regs[arg_reg0 as usize] as u32);
            // SHR
            regs[6] = regs[6].unchecked_shr(regs[arg_reg0 as usize] as u32);
            // POPCNT
            regs[7] = regs[arg_reg0 as usize].count_ones() as u64;
            // REV
            regs[8] = regs[arg_reg0 as usize].reverse_bits();
            // THR
            let matches = (!(regs[12] ^ regs[arg_reg0 as usize])).count_ones();
            let passed = matches & 0b1;
            regs[9] = regs[arg_reg0 as usize] * (passed as u64);
            // ADD

            // MOV result to dest reg
            regs[dest_reg0 as usize] = regs[arg_reg0 as usize] | literal0;

            pc = pc.add(1);
        }
    }
}
