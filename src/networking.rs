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

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn test_send_recv_buffer_roundtrip() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        // Spawn a server that reads the buffer and echoes it back
        std::thread::spawn(move || {
            let (mut client, _) = listener.accept().unwrap();
            let received = recv_buffer(&mut client).unwrap();
            send_buffer(&mut client, &received).unwrap();
        });

        let mut stream = TcpStream::connect(addr).unwrap();
        send_buffer(&mut stream, b"hello").unwrap();
        let result = recv_buffer(&mut stream).unwrap();
        assert_eq!(result, b"hello");
    }

    #[test]
    fn test_empty_buffer() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        std::thread::spawn(move || {
            let (mut client, _) = listener.accept().unwrap();
            let received = recv_buffer(&mut client).unwrap();
            send_buffer(&mut client, &received).unwrap();
        });

        let mut stream = TcpStream::connect(addr).unwrap();
        send_buffer(&mut stream, &[]).unwrap();
        let result = recv_buffer(&mut stream).unwrap();
        assert_eq!(result, b"");
    }

    #[test]
    fn test_large_buffer() {
        let data: Vec<u8> = (0..1024).map(|i| (i % 256) as u8).collect();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        std::thread::spawn(move || {
            let (mut client, _) = listener.accept().unwrap();
            let received = recv_buffer(&mut client).unwrap();
            send_buffer(&mut client, &received).unwrap();
        });

        let mut stream = TcpStream::connect(addr).unwrap();
        send_buffer(&mut stream, &data).unwrap();
        let result = recv_buffer(&mut stream).unwrap();
        assert_eq!(result, data);
    }

    #[test]
    fn test_tcp_request_response_roundtrip() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        std::thread::spawn(move || {
            let (mut client, _) = listener.accept().unwrap();
            let request = recv_buffer(&mut client).unwrap();
            let response = format!("received: {}", String::from_utf8_lossy(&request))
                .as_bytes()
                .to_vec();
            send_buffer(&mut client, &response).unwrap();
        });

        let result = tcp_request("127.0.0.1", addr.port(), b"test").unwrap();
        assert!(String::from_utf8_lossy(&result).contains("received: test"));
    }

    #[test]
    fn test_get_lan_ip() {
        // get_lan_ip should return Some on a system with a network interface
        let ip = get_lan_ip();
        assert!(ip.is_some());
    }
}
