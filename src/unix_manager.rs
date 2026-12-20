use crate::networking::get_lan_ip;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};

struct Worker {
    ip: SocketAddr,
    hostname: String,
    threads: usize,
}

pub struct Manager {
    workers: Vec<Worker>,
}

impl Manager {
    pub fn startup(port: u16) {
        let listener =
            TcpListener::bind(SocketAddr::new(IpAddr::V4(Ipv4Addr::new(0, 0, 0, 0)), port))
                .expect("Manager TcpListener failed to bind to port!");
        println!(
            "Manager server listening, reachable at: {}",
            get_lan_ip().expect("Failed to get local net address!")
        );
        while true {
            let acp = listener.accept();
            println!("Accepted worker connection: {:?}", acp);
        }
    }
}
