use std::{fs::File, io::read_to_string};

use crate::zipper_assmbler::ExpectTok::OPCODE;

#[derive(PartialEq, Debug)]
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
    INC,
    DEC,
    LOOP { times: u64 },
    RET,
    MOV,
    SET { val: u8 },
    REG { idx: u8 },
    ADDR { addr: usize },
}

#[derive(Clone, Copy)]
enum ExpectTok {
    OPCODE,
    REG,
    REGTHANLITERAL,
    ADDR,
    Literal,
    Binary,
    EndComment,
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
    let mut expected_before_comment: ExpectTok = ExpectTok::OPCODE;
    let mut binary_nibble_cnt = 0_u8;
    let mut nibble_acc = 0_u8;

    for i in 0..txt_buf.len() {
        print!("{}", (txt_buf[i] as char)); // DEBUG
        let cur_char = txt_buf[i] as char;
        if cur_char.is_ascii_alphanumeric() || cur_char == ';' {
            if wbuf_ptr < 4 {
                word_buf[wbuf_ptr] = cur_char;
                wbuf_ptr += 1;
            } else {
                wbuf_ptr = 0;
            }
        } else {
            match expected {
                ExpectTok::OPCODE => {
                    expected_before_comment = expected;
                    match word_buf {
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
                            expected = ExpectTok::OPCODE
                        }
                        ['S', 'A', 'V', 'E'] => {
                            toks.push(Tok::SAVE);
                            expected = ExpectTok::OPCODE
                        }
                        ['M', 'O', 'V', ' '] => {
                            toks.push(Tok::MOV);
                            expected = ExpectTok::REG
                        }
                        ['S', 'E', 'T', ' '] => expected = ExpectTok::REGTHANLITERAL,
                        [';', ' ', ' ', ' '] => {
                            expected = ExpectTok::EndComment;
                        }
                        [' ', ' ', ' ', ' '] => {}
                        _ => {
                            panic!("Improper token line: {}, token: {:?}", line_cnt, word_buf);
                        }
                    };
                    line_cnt += 1;
                }
                ExpectTok::REG => {
                    if word_buf != [';', ' ', ' ', ' '] {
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
                                if num < 16 {
                                    toks.push(Tok::REG { idx: num });
                                } else {
                                    panic!(
                                        "Improper register addr, (regs 0-15) line: {}, token: {:?}",
                                        line_cnt, word_buf
                                    );
                                }
                                break;
                            }
                        }
                    }
                    expected_before_comment = expected;
                }
                ExpectTok::ADDR => {
                    if word_buf != [';', ' ', ' ', ' '] {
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
                                toks.push(Tok::ADDR { addr: num });
                                expected = ExpectTok::OPCODE;
                                break;
                            }
                        }
                    }
                    expected_before_comment = expected;
                }
                ExpectTok::Binary => {
                    if word_buf != [';', ' ', ' ', ' '] {
                        if word_buf == ['b', '0', ' ', ' '] {
                            expected = ExpectTok::OPCODE;
                            toks.push(Tok::SET { val: nibble_acc });
                            binary_nibble_cnt = 0;
                            nibble_acc = 0;
                        } else {
                            if binary_nibble_cnt < 2 {
                                for ch in word_buf {
                                    if ch == '0' {
                                        nibble_acc = (nibble_acc << 1) | 0;
                                    } else if ch == '1' {
                                        nibble_acc = (nibble_acc << 1) | 1;
                                    } else {
                                        panic!(
                                            "Improper binary literal! line {}, token: {:?}",
                                            line_cnt, word_buf
                                        );
                                    }
                                }
                                expected = ExpectTok::Binary;
                                binary_nibble_cnt += 1;
                            } else {
                                panic!(
                                    "Too many binary 4bit nibbles must be less than 4 nibbles! line {}, token: {:?}",
                                    line_cnt, word_buf
                                );
                            }
                        }
                    }
                    expected_before_comment = expected;
                }
                ExpectTok::Literal => {
                    if word_buf != [';', ' ', ' ', ' '] {
                        if word_buf == ['0', 'b', ' ', ' '] {
                            expected = ExpectTok::Binary;
                        } else {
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
                                    toks.insert(toks.len() - 1, Tok::SET { val: num });
                                    expected = ExpectTok::OPCODE;
                                    break;
                                }
                            }
                        }
                    }
                    expected_before_comment = expected;
                }
                ExpectTok::REGTHANLITERAL => {
                    if word_buf != [';', ' ', ' ', ' '] {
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
                                toks.push(Tok::REG { idx: num });
                                expected = ExpectTok::Literal;
                                break;
                            }
                        }
                    }
                    expected_before_comment = expected;
                }
                ExpectTok::EndComment => {
                    if word_buf == [';', ' ', ' ', ' '] {
                        expected = expected_before_comment;
                    }
                }
            }

            println!("{:?}", word_buf); // DEBUG
            word_buf = [' '; 4];
            wbuf_ptr = 0;
        }
    }

    // second pass
    for tok in toks {
        print!("{:?}, ", tok);
    }
}
