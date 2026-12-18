# TODO more contents in README...

This project is in a very early state of work. And quick documentation and guides for its systems will be added in the future.

local testing
```bash
cargo run --example local_test
```

zipper vm

OISC

constant register operations

0 XNOR
1 AND
2 OR
3 NOT
4 XOR
5 SHL
6 SHR
7 PCNT (POPCNT)
8 REV
9 THR (If y greator than x then y else 0 )
10 ADD/SUB
11 TAPEOP bits 
[0: load flag, 1: save flag, 2: inc flag, 3: dec flag, rest: amt]
12 Nothing/RELU_threshold 
13 Nothing/LoadSpot
14 Nothing/SaveSpot
15 Nothing

instruction is 16 bits
4 bits per reg

[dest reg 4bits]
[arg0 reg 4bits]
[literal ORed into dest after op 8bits]

#### License

<sup>
Licensed under either of <a href="LICENSE-APACHE">Apache License, Version
2.0</a> or <a href="LICENSE-MIT">MIT license</a> at your option.
</sup>

<br>

<sub>
Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this repository by you, as defined in the Apache-2.0 license, shall
be dual licensed as above, without any additional terms or conditions.
</sub>
