// Nicknamed the Zipper because each workgroup on a
// gpu runs a single vm the incriments with all the others forward
// though a memory arena.

/// [|(lhs) Instructions (rhs)|(lhs) Data (rhs)|]
pub fn run(
    rhs_inst_start: *const u64,
    lhs_inst_end: *const u64,
    lhs_data_start: *const u64,
    //rhs_data_end: *const u64, programmer error if passed
) -> [u64; 16] {
    let mut regs = [0_u64; 16];
    unsafe {
        let mut pc: *mut u64 = rhs_inst_start.clone().cast_mut();
        let mut tape_ptr: *mut u64 = lhs_data_start.clone().cast_mut();
        while pc.addr() >= lhs_inst_end.addr() {
            let group: u64 = pc.read();
            // decode inst 0
            let dest_reg0 = (group >> 0) & 0b1111;
            let arg_reg0 = (group >> 4) & 0b1111;
            let literal0 = (group >> 8) & 0b1111_1111;

            // decode inst 1
            let dest_reg1 = (group >> 16) & 0b1111;
            let arg_reg1 = (group >> 20) & 0b1111;
            let literal1 = (group >> 24) & 0b1111_1111;

            // decode inst 2
            let dest_reg2 = (group >> 32) & 0b1111;
            let arg_reg2 = (group >> 36) & 0b1111;
            let literal2 = (group >> 40) & 0b1111_1111;

            // decode inst 3
            let dest_reg3 = (group >> 48) & 0b1111;
            let arg_reg3 = (group >> 52) & 0b1111;
            let literal3 = (group >> 56) & 0b1111_1111;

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
            regs[5] = regs[5].wrapping_shl(regs[arg_reg0 as usize] as u32);
            // SHR
            regs[6] = regs[6].wrapping_shr(regs[arg_reg0 as usize] as u32);
            // POPCNT
            regs[7] = regs[arg_reg0 as usize].count_ones() as u64;
            // REV
            regs[8] = regs[arg_reg0 as usize].reverse_bits();
            // THR
            let x = regs[arg_reg0 as usize];
            let y = regs[12];
            let mask = (y > x) as u64;
            regs[9] = y & mask.wrapping_neg();
            // ADD/SUB
            let add_part = regs[arg_reg0 as usize]
                .wrapping_add(regs[10] & 0b1111_1111_1111_1111_1111_1111_1111_1111);
            let sub_part = regs[arg_reg0 as usize].wrapping_sub((regs[10] & 0b1111_1111_1111_1111_1111_1111_1111_1111_0000_0000_0000_0000_0000_0000_0000_0000) >> 32 );
            regs[10] = add_part | (sub_part << 32);
            // TAPEOP
            let load_flag = regs[11] & 0b1;
            let save_flag = (regs[11] & 0b10) >> 1;
            let inc_flag = (regs[11] & 0b100) >> 2;
            let dec_flag = (regs[11] & 0b1000) >> 3;
            let amt = regs[11] >> 5;
            tape_ptr = tape_ptr.add((inc_flag * amt) as usize);
            tape_ptr = tape_ptr.sub((dec_flag * amt) as usize);
            regs[13] = (tape_ptr.read() * load_flag) | regs[13];
            let before_write = tape_ptr.read();
            tape_ptr.write((regs[14] * save_flag) | (before_write * !save_flag));
            // MOV result to dest reg
            regs[dest_reg0 as usize] = regs[arg_reg0 as usize] | literal0;

            // execute inst 1
            // XNOR
            regs[0] = !(regs[0] ^ regs[arg_reg1 as usize]);
            // AND
            regs[1] = regs[1] & regs[arg_reg1 as usize];
            // OR
            regs[2] = regs[2] | regs[arg_reg1 as usize];
            // NOT
            regs[3] = !regs[arg_reg1 as usize];
            // XOR
            regs[4] = regs[4] ^ regs[arg_reg1 as usize];
            // SHL
            regs[5] = regs[5].wrapping_shl(regs[arg_reg1 as usize] as u32);
            // SHR
            regs[6] = regs[6].wrapping_shr(regs[arg_reg1 as usize] as u32);
            // POPCNT
            regs[7] = regs[arg_reg1 as usize].count_ones() as u64;
            // REV
            regs[8] = regs[arg_reg1 as usize].reverse_bits();
            // THR
            let target = regs[12];
            let diff = regs[arg_reg1 as usize] ^ target;
            let is_nonzero = (diff | diff.wrapping_neg()) >> 63;
            let mask = is_nonzero.wrapping_sub(1);
            regs[9] = target & mask;
            // ADD
            regs[10] = regs[arg_reg1 as usize].wrapping_add(regs[10]);
            // TAPEOP
            let load_flag = regs[11] & 0b1;
            let save_flag = (regs[11] & 0b10) >> 1;
            let inc_flag = (regs[11] & 0b100) >> 2;
            let dec_flag = (regs[11] & 0b1000) >> 3;
            let amt = regs[11] >> 5;
            tape_ptr = tape_ptr.add((inc_flag * amt) as usize);
            tape_ptr = tape_ptr.sub((dec_flag * amt) as usize);
            regs[13] = (tape_ptr.read() * load_flag) | regs[13];
            let before_write = tape_ptr.read();
            tape_ptr.write((regs[14] * save_flag) | (before_write * !save_flag));
            // MOV result to dest reg
            regs[dest_reg1 as usize] = regs[arg_reg1 as usize] | literal1;

            // execute inst 2
            // XNOR
            regs[0] = !(regs[0] ^ regs[arg_reg2 as usize]);
            // AND
            regs[1] = regs[1] & regs[arg_reg2 as usize];
            // OR
            regs[2] = regs[2] | regs[arg_reg2 as usize];
            // NOT
            regs[3] = !regs[arg_reg2 as usize];
            // XOR
            regs[4] = regs[4] ^ regs[arg_reg2 as usize];
            // SHL
            regs[5] = regs[5].wrapping_shl(regs[arg_reg2 as usize] as u32);
            // SHR
            regs[6] = regs[6].wrapping_shr(regs[arg_reg2 as usize] as u32);
            // POPCNT
            regs[7] = regs[arg_reg2 as usize].count_ones() as u64;
            // REV
            regs[8] = regs[arg_reg2 as usize].reverse_bits();
            // THR
            let target = regs[12];
            let diff = regs[arg_reg2 as usize] ^ target;
            let is_nonzero = (diff | diff.wrapping_neg()) >> 63;
            let mask = is_nonzero.wrapping_sub(1);
            regs[9] = target & mask;
            // ADD
            regs[10] = regs[arg_reg2 as usize].wrapping_add(regs[10]);
            // TAPEOP
            let load_flag = regs[11] & 0b1;
            let save_flag = (regs[11] & 0b10) >> 1;
            let inc_flag = (regs[11] & 0b100) >> 2;
            let dec_flag = (regs[11] & 0b1000) >> 3;
            let amt = regs[11] >> 5;
            tape_ptr = tape_ptr.add((inc_flag * amt) as usize);
            tape_ptr = tape_ptr.sub((dec_flag * amt) as usize);
            regs[13] = (tape_ptr.read() * load_flag) | regs[13];
            let before_write = tape_ptr.read();
            tape_ptr.write((regs[14] * save_flag) | (before_write * !save_flag));
            // MOV result to dest reg
            regs[dest_reg2 as usize] = regs[arg_reg2 as usize] | literal2;

            // execute inst 3
            // XNOR
            regs[0] = !(regs[0] ^ regs[arg_reg3 as usize]);
            // AND
            regs[1] = regs[1] & regs[arg_reg3 as usize];
            // OR
            regs[2] = regs[2] | regs[arg_reg3 as usize];
            // NOT
            regs[3] = !regs[arg_reg3 as usize];
            // XOR
            regs[4] = regs[4] ^ regs[arg_reg3 as usize];
            // SHL
            regs[5] = regs[5].wrapping_shl(regs[arg_reg3 as usize] as u32);
            // SHR
            regs[6] = regs[6].wrapping_shr(regs[arg_reg3 as usize] as u32);
            // POPCNT
            regs[7] = regs[arg_reg3 as usize].count_ones() as u64;
            // REV
            regs[8] = regs[arg_reg3 as usize].reverse_bits();
            // THR
            let target = regs[12];
            let diff = regs[arg_reg3 as usize] ^ target;
            let is_nonzero = (diff | diff.wrapping_neg()) >> 63;
            let mask = is_nonzero.wrapping_sub(1);
            regs[9] = target & mask;
            // ADD
            regs[10] = regs[arg_reg3 as usize].wrapping_add(regs[10]);
            // TAPEOP
            let load_flag = regs[11] & 0b1;
            let save_flag = (regs[11] & 0b10) >> 1;
            let inc_flag = (regs[11] & 0b100) >> 2;
            let dec_flag = (regs[11] & 0b1000) >> 3;
            let amt = regs[11] >> 5;
            tape_ptr = tape_ptr.add((inc_flag * amt) as usize);
            tape_ptr = tape_ptr.sub((dec_flag * amt) as usize);
            regs[13] = (tape_ptr.read() * load_flag) | regs[13];
            let before_write = tape_ptr.read();
            tape_ptr.write((regs[14] * save_flag) | (before_write * !save_flag));
            // MOV result to dest reg
            regs[dest_reg3 as usize] = regs[arg_reg3 as usize] | literal3;

            pc = pc.add(1);
        }
    }
    return regs;
}
