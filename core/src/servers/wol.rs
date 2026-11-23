//! Wake on LAN (Inventar 10.1, D50): the "magic packet", six bytes 0xFF and then the MAC address
//! sixteen times, sent by UDP to the broadcast address of the server's network. Needs no special
//! rights on Windows or Linux.

use std::net::{Ipv4Addr, UdpSocket};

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

/// Sends the magic packet for `server`. Success only means it left this computer: whether the
/// server wakes depends on its network card, its BIOS and the network.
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
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).map_err(failed)?;
    socket.set_broadcast(true).map_err(failed)?;
    socket
        .send_to(&packet, (broadcast, server.wol_port))
        .map_err(failed)?;
    log::info!(
        "Wake on LAN sent to {} ({}) via {broadcast}:{}",
        server.name,
        server.mac,
        server.wol_port
    );
    Ok(())
}
