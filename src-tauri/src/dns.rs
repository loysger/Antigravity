use std::net::{SocketAddr, ToSocketAddrs};

/// Standard OS hostname resolution helper.
pub fn resolve_host(host: &str, port: u16) -> Result<Vec<SocketAddr>, String> {
    (host, port)
        .to_socket_addrs()
        .map(|iter| iter.collect())
        .map_err(|e| format!("DNS lookup failed: {}", e))
}
