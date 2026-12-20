use crate::networking::get_lan_ip;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream};
use std::thread;
use std::time::Duration;

pub fn thread_count() -> usize {
    thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
}

pub struct WorkSession {
    manager_ip: SocketAddr,
    hostname: String,
    threads: usize,
}
impl WorkSession {
    /// In the @para ipv4_addr the first 4 bytes are the ipv4_addr,
    /// but the last 16bits is the service port.
    /// This layout made the most since to me personally.
    pub fn new(ip_addr: (u8, u8, u8, u8, u16)) -> Self {
        let hostname = Self::get_hostname();
        Self {
            manager_ip: SocketAddr::new(
                IpAddr::V4(Ipv4Addr::new(ip_addr.0, ip_addr.1, ip_addr.2, ip_addr.3)),
                ip_addr.4,
            ),
            hostname,
            threads: thread_count(),
        }
    }

    fn get_hostname() -> String {
        if let Ok(h) = std::fs::read_to_string("/proc/sys/kernel/hostname") {
            return h;
        }
        let socket_path = "/var/run/macosx_hostname";
        if let Ok(h) = std::fs::read_to_string(socket_path) {
            return h;
        }
        "Unsupported_OS".to_string()
    }

    pub fn conn(self) -> Result<(), std::io::Error> {
        TcpStream::connect_timeout(&self.manager_ip, Duration::from_secs(5))?;
        Ok(())
    }
}
