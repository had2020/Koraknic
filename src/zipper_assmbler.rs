use std::{
    fs::File,
    io::{prelude::*, read_to_string},
    path::Path,
};

pub enum Tok {
    XNOR,
    AND,
    OR,
    NOT,
    XOR,
    SHL,
    SHR,
    POPCNT,
    REV,
    THR,
    ADD,
    TAPEOP,
    MOV,
    LIT,
    DISTREG,
    ARGREG,
    ADDR,
}

pub fn parse_zipper_asm_file(filepath: &str) {
    let f =
        File::open(filepath).expect(&format!("Assembler could not open filepath: {}", filepath));
    let contents =
        read_to_string(f).expect(&format!("Assembler failed to read filepath: {}", filepath));
    let txt_buf = contents.as_bytes();
    let mut word_buf = [0_u8; 8];
    let mut wbuf_ptr = 0;
    let mut toks: Vec<Tok> = Vec::new();

    for i in 0..txt_buf.len() {
        print!("{}", (txt_buf[i] as char));
    }
}
