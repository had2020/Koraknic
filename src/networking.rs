use std::io::{self, Read, Write};
use std::net::{IpAddr, TcpStream, UdpSocket};

pub fn send_buffer(stream: &mut TcpStream, buffer: &[u8]) -> io::Result<()> {
    let length = buffer.len();
    let length_bytes = (length as u32).to_be_bytes();
    stream.write_all(&length_bytes)?;
    stream.write_all(buffer)?;
    Ok(())
}

/// Receives a buffer from a TCP stream, reading the length prefix first.
pub fn recv_buffer(stream: &mut TcpStream) -> io::Result<Vec<u8>> {
    let mut length_bytes = [0u8; 4];
    stream.read_exact(&mut length_bytes)?;
    let length = u32::from_be_bytes(length_bytes) as usize;
    let mut buffer = vec![0u8; length];
    stream.read_exact(&mut buffer)?;
    Ok(buffer)
}

pub fn tcp_request(host: &str, port: u16, buffer: &[u8]) -> io::Result<Vec<u8>> {
    let mut stream = TcpStream::connect((host, port))?;
    send_buffer(&mut stream, buffer)?;
    recv_buffer(&mut stream)
}

pub fn tcp_response(mut stream: TcpStream, response: &[u8]) -> io::Result<()> {
    send_buffer(&mut stream, response)
}

pub fn get_lan_ip() -> Option<IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    socket.local_addr().ok().map(|addr| addr.ip())
}
