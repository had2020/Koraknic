use Koraknic::arena::allocate_ram_arena;
use Koraknic::unix_worker::WorkSession;
use Koraknic::zipper_assmbler::*;
use Koraknic::zipper_vm::*;

fn main() {
    println!("Starting local test [1 device] ...");
    let arena = allocate_ram_arena(4096);
    parse_zipper_asm_file("asm/tests/zipper/test.s");
    //vm.run();
}
