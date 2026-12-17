use Koraknic::arena::allocate_ram_arena;
use Koraknic::unix_worker::WorkSession;
use Koraknic::zipper_vm::*;

fn main() {
    println!("Starting local test [1 device]...");
    let mut vm: ZipperCore = ZipperCore::new();
    let arena = allocate_ram_arena(4096);
    vm.run();
}
