use std::net::{Ipv4Addr, SocketAddrV4};

pub struct WorkSession {
    pub manager_ip: SocketAddrV4,
    pub use_wgpu: bool,
    //pub virtual_machines: Vec<>
}
impl WorkSession {
    /// In the @para ipv4_addr the first 4 bytes are the ipv4_addr,
    /// but the last 16bits is the service port.
    /// This layout made the most since to me personally.
    pub fn new(ipv4_addr: (u8, u8, u8, u8, u16)) -> Self {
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
