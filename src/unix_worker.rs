use crate::vm_state_abi::{RunnerStates, VMState, VMType};
use std::net::{Ipv4Addr, SocketAddrV4};

pub struct WorkSession {
    pub manager_ip: SocketAddrV4,
    pub vm_states: RunnerStates,
    pub bit_flags: u8, // 0 has_wgpu, 1 streamed_recompiling, 2 run_arena_cycler, 3 run_reg_cycler, 4 run_wasm, 5 run_misc, 6 is_linux, 7 is_bsd
    pub ssd_arena_size: u64, //TODO! Might need somekind of tree
    pub ram_arena_size: usize,
}
impl WorkSession {
    /// In the @para ipv4_addr the first 4 bytes are the ipv4_addr,
    /// but the last 16bits is the service port.
    /// This layout made the most since to me personally.
    pub fn new(
        ipv4_addr: (u8, u8, u8, u8, u16),
        ram_to_alloc: usize,
        gpu: bool,
        streamed_recompiling: bool,
        run_arena_cycler_vm: bool,
        run_reg_cycler_vm: bool,
        run_wasm_vm: bool,
        run_misc_vm: bool,
    ) -> Self {
        let bit_flags: u8 = (gpu as u8)
            | ((streamed_recompiling as u8) << 1)
            | ((run_arena_cycler_vm as u8) << 2)
            | ((run_reg_cycler_vm as u8) << 3)
            | ((run_wasm_vm as u8) << 4);

        let mut vm_states = RunnerStates::new();
        if !run_arena_cycler_vm {
            vm_states.set_vm_state(VMType::Zipper, VMState::Unsupported);
        }
        if !run_reg_cycler_vm {
            vm_states.set_vm_state(VMType::Unknown, VMState::Unsupported);
        }
        if !run_wasm_vm {
            vm_states.set_vm_state(VMType::WASM, VMState::Unsupported);
        }
        if !run_misc_vm {
            vm_states.set_vm_state(VMType::MISC, VMState::Unsupported);
        }

        Self {
            manager_ip: SocketAddrV4::new(
                Ipv4Addr::new(ipv4_addr.0, ipv4_addr.1, ipv4_addr.2, ipv4_addr.3),
                ipv4_addr.4,
            ),
            vm_states: vm_states,
            bit_flags: bit_flags,
            ssd_arena_size: 0,
            ram_arena_size: ram_to_alloc,
        }
    }

    pub fn conn() {
        println!("Failed to establish connection to manager!");
    }
}
