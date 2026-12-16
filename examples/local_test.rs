use Koraknic::unix_worker::WorkSession;
use Koraknic::zipper_vm::*;

fn main() {
    println!("Starting local test [1 device]...");
    let mut vm: ZipperCore = ZipperCore::new();
    vm.run(buf);
}
