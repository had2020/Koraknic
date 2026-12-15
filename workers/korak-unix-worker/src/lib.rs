use shared_abi::{RunnerStates, VMState, VMType};
use std::net::{Ipv4Addr, SocketAddrV4};

pub struct WorkSession {
    pub manager_ip: SocketAddrV4,
    pub vm_states: RunnerStates,
    pub bit_flags: u8, // 0 has_wgpu, 1 has_vm,  2 streamed_recompiling, 3 is_linux, 4 is_bsd,
    pub ssd: u64,
    pub ram: u64,
}
impl WorkSession {
    /// In the @para ipv4_addr the first 4 bytes are the ipv4_addr,
    /// but the last 16bits is the service port.
    /// This layout made the most since to me personally.
    pub fn new(ipv4_addr: (u8, u8, u8, u8, u16), use_gpu: bool) -> Self {
        Self {
            manager_ip: SocketAddrV4::new(
                Ipv4Addr::new(ipv4_addr.0, ipv4_addr.1, ipv4_addr.2, ipv4_addr.3),
                ipv4_addr.4,
            ),
        }
    }

    pub fn conn() {
        println!("Failed to establish connection to manager!");
    }
}
