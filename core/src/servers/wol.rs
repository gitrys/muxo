//! Wake on LAN (Inventar 10.1, D50): the "magic packet", six bytes 0xFF and then the MAC address
//! sixteen times, sent by UDP to the broadcast address of the server's network. Needs no special
//! rights on Windows or Linux.
//!
//! The packet leaves through the network adapter on the way to the server: with several adapters
//! (VPN, WSL, Hyper-V) Windows otherwise picks any of them for 255.255.255.255, and the packet
//! never reaches the home network (D50 addendum).

use std::net::{Ipv4Addr, SocketAddr, ToSocketAddrs, UdpSocket};

use super::Server;
use crate::AppError;

/// The magic packet for `mac` ("AA:BB:CC:DD:EE:FF", as [`super::normalise_mac`] writes it).
pub fn magic_packet(mac: &str) -> Result<[u8; 102], AppError> {
    let bytes = mac
        .split(':')
        .map(|pair| u8::from_str_radix(pair, 16))
        .collect::<Result<Vec<u8>, _>>()
        .ok()
        .filter(|b| b.len() == 6)
        .ok_or_else(|| AppError::InvalidInput(format!("\"{mac}\" is not a MAC address.")))?;
    let mut packet = [0xFF_u8; 102];
    for (i, byte) in packet.iter_mut().skip(6).enumerate() {
        *byte = bytes.get(i % 6).copied().unwrap_or(0);
    }
    Ok(packet)
}

/// This computer's IPv4 address on the way to `address` (host name or IP), as the routing table
/// says; `None` when the name cannot be resolved or there is no route. Connecting a UDP socket
/// only looks up the route; nothing is sent.
pub fn local_address_toward(address: &str) -> Option<Ipv4Addr> {
    let target = (address, 9)
        .to_socket_addrs()
        .ok()?
        .find(SocketAddr::is_ipv4)?;
    let probe = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    probe.connect(target).ok()?;
    match probe.local_addr().ok()? {
        SocketAddr::V4(local) if !local.ip().is_unspecified() => Some(*local.ip()),
        _ => None,
    }
}

/// Sends the magic packet for `server`, from this computer's address toward the server when it is
/// known (else from any adapter). Success only means it left this computer: whether the server
/// wakes depends on its network card, its BIOS and the network. Resolves the server's name, so
/// it may take a moment: call it off the window's thread.
pub fn wake(server: &Server) -> Result<(), AppError> {
    let packet = magic_packet(&server.mac)?;
    let broadcast: Ipv4Addr = server.broadcast.parse().map_err(|_| {
        AppError::InvalidInput(format!("\"{}\" is not an IPv4 address.", server.broadcast))
    })?;
    let failed = |e: std::io::Error| {
        AppError::Io(format!(
            "The Wake-on-LAN packet for {} could not be sent to {broadcast}:{}: {e}.",
            server.name, server.wol_port
        ))
    };
    let local = local_address_toward(&server.address);
    let socket = match local.map(|ip| UdpSocket::bind((ip, 0))) {
        Some(Ok(socket)) => socket,
        // No route known, or that address cannot be bound: let the system choose, as before.
        _ => UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).map_err(failed)?,
    };
    socket.set_broadcast(true).map_err(failed)?;
    socket
        .send_to(&packet, (broadcast, server.wol_port))
        .map_err(failed)?;
    let from = socket
        .local_addr()
        .map_or_else(|_| "an unknown address".to_owned(), |a| a.ip().to_string());
    log::info!(
        "Wake on LAN sent to {} ({}) via {broadcast}:{} from {from}",
        server.name,
        server.mac,
        server.wol_port
    );
    Ok(())
}
