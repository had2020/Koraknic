// Nicknamed the Zipper because each workgroup on a
// gpu runs a single vm the incriments with all the others forward
// though a memory arena.
pub struct ZipperCore {
    pc: usize,
    regs: [u64; 16],
}

impl ZipperCore {
    pub fn new() -> Self {
        return Self {
            pc: 0,
            regs: [0; 16],
        };
    }

    pub fn run(&mut self, buf: Box<[u8]>) {
        for i in buf {
            println!("{:?}", i);
        }
    }
}
