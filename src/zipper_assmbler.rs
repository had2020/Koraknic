use std::{fs::File, io::read_to_string};

use crate::zipper_assmbler::ExpectTok::OPCODE;

#[derive(PartialEq)]
#[repr(u8)]
enum Tok {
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
    SUB,
    LOAD,
    SAVE,
    MOV,
    SET,
    REG { idx: u8 },
    ADDR { addr: usize },
    Binary,
}

enum ExpectTok {
    OPCODE,
    REG,
    ADDR,
    Literal,
    Binary,
}

pub fn parse_zipper_asm_file(filepath: &str) {
    let f =
        File::open(filepath).expect(&format!("Assembler could not open filepath: {}", filepath));
    let contents =
        read_to_string(f).expect(&format!("Assembler failed to read filepath: {}", filepath));
    let txt_buf = contents.as_bytes();
    let mut word_buf = [' '; 4];
    let mut wbuf_ptr = 0_usize;
    let mut toks: Vec<Tok> = Vec::new();
    let mut line_cnt = 0_usize;
    let mut expected: ExpectTok = ExpectTok::OPCODE;

    for i in 0..txt_buf.len() {
        print!("{}", (txt_buf[i] as char)); // DEBUG
        let cur_char = txt_buf[i] as char;
        if cur_char.is_ascii_alphanumeric() {
            word_buf[wbuf_ptr] = cur_char;
            if wbuf_ptr < 8 {
                wbuf_ptr += 1;
            } else {
                wbuf_ptr = 0;
            }
        } else {
            match expected {
                OPCODE => match word_buf {
                    ['X', 'N', 'O', 'R'] => {
                        toks.push(Tok::XNOR);
                        expected = ExpectTok::REG
                    }
                    ['A', 'N', 'D', ' '] => {
                        toks.push(Tok::AND);
                        expected = ExpectTok::REG
                    }
                    ['O', 'R', ' ', ' '] => {
                        toks.push(Tok::OR);
                        expected = ExpectTok::REG
                    }
                    ['N', 'O', 'T', ' '] => {
                        toks.push(Tok::NOT);
                        expected = ExpectTok::REG
                    }
                    ['X', 'O', 'R', ' '] => {
                        toks.push(Tok::XOR);
                        expected = ExpectTok::REG
                    }
                    ['S', 'H', 'L', ' '] => {
                        toks.push(Tok::SHL);
                        expected = ExpectTok::REG
                    }
                    ['S', 'H', 'R', ' '] => {
                        toks.push(Tok::SHR);
                        expected = ExpectTok::REG
                    }
                    ['P', 'C', 'N', 'T'] => {
                        toks.push(Tok::POPCNT);
                        expected = ExpectTok::REG
                    }
                    ['R', 'E', 'V', ' '] => {
                        toks.push(Tok::REV);
                        expected = ExpectTok::REG
                    }
                    ['T', 'H', 'R', ' '] => {
                        toks.push(Tok::THR);
                        expected = ExpectTok::REG
                    }
                    ['A', 'D', 'D', ' '] => {
                        toks.push(Tok::ADD);
                        expected = ExpectTok::REG
                    }
                    ['S', 'U', 'B', ' '] => {
                        toks.push(Tok::SUB);
                        expected = ExpectTok::REG
                    }
                    ['L', 'O', 'A', 'D'] => {
                        toks.push(Tok::LOAD);
                        expected = ExpectTok::ADDR
                    }
                    ['S', 'A', 'V', 'E'] => {
                        toks.push(Tok::SAVE);
                        expected = ExpectTok::ADDR
                    }
                    ['M', 'O', 'V', ' '] => {
                        toks.push(Tok::MOV);
                        expected = ExpectTok::REG
                    }
                    ['S', 'E', 'T', ' '] => {
                        toks.push(Tok::SET);
                        expected = ExpectTok::Literal
                    }
                    _ => {
                        panic!("Improper token line: {}, token: {:?}", line_cnt, word_buf);
                    }
                },
                ExpectTok::REG => {
                    let mut acc = String::new();
                    for ch in word_buf {
                        if ch.is_numeric() {
                            acc.push(ch);
                        } else if !ch.is_whitespace() {
                            panic!(
                                "Improper register numerical line: {}, token: {:?}",
                                line_cnt, word_buf
                            );
                        } else {
                            let num = acc.parse().expect(&format!(
                                "Failed to parse register numerical line: {}, token: {:?}",
                                line_cnt, word_buf,
                            ));
                            if toks[toks.len() - 1] == Tok::MOV {
                                expected = ExpectTok::REG;
                            } else {
                                expected = ExpectTok::OPCODE;
                            }
                            toks.push(Tok::REG { idx: num });
                            break;
                        }
                    }
                }
                ExpectTok::ADDR => {}
                ExpectTok::Binary => {}
                ExpectTok::Literal => {}
            }

            line_cnt += 1;
            println!("{:?}", word_buf); // DEBUG

            word_buf = [' '; 4];
            wbuf_ptr = 0;
        }
    }
}
