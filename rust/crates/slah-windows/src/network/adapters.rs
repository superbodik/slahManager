use std::net::{Ipv4Addr, SocketAddr, UdpSocket};

use slah_core::network::ConnectionKind;
use windows::Win32::NetworkManagement::IpHelper::{
    GAA_FLAG_INCLUDE_GATEWAYS, GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_MULTICAST, GetAdaptersAddresses, IP_ADAPTER_ADDRESSES_LH,
};
use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows::Win32::Networking::WinSock::{AF_INET, AF_UNSPEC, SOCKADDR_IN, SOCKET_ADDRESS};

const ETHERNET: u32 = 6;
const LOOPBACK: u32 = 24;
const WIRELESS: u32 = 71;
const TUNNEL: u32 = 131;
const BUFFER_OVERFLOW: u32 = 111;

struct Candidate {
    kind: ConnectionKind,
    gateway: Ipv4Addr,
    routes_traffic: bool,
}

pub fn detect(target: Ipv4Addr) -> (ConnectionKind, Option<Ipv4Addr>) {
    let route = local_address_towards(target);
    let mut candidates = candidates(route);
    candidates.sort_by_key(|candidate| !candidate.routes_traffic);

    match candidates.first() {
        Some(candidate) => (candidate.kind, Some(candidate.gateway)),
        None => (ConnectionKind::None, None),
    }
}

fn local_address_towards(target: Ipv4Addr) -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect((target, 53)).ok()?;
    match socket.local_addr().ok()? {
        SocketAddr::V4(address) => Some(*address.ip()),
        SocketAddr::V6(_) => None,
    }
}

fn candidates(route: Option<Ipv4Addr>) -> Vec<Candidate> {
    let flags = GAA_FLAG_INCLUDE_GATEWAYS | GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST;
    let mut size = 32_768u32;
    let mut buffer = vec![0u64; (size as usize).div_ceil(8)];
    let mut result = Vec::new();

    unsafe {
        let mut status = GetAdaptersAddresses(AF_UNSPEC.0 as u32, flags, None, Some(buffer.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH), &mut size);
        if status == BUFFER_OVERFLOW {
            buffer = vec![0u64; (size as usize).div_ceil(8)];
            status = GetAdaptersAddresses(AF_UNSPEC.0 as u32, flags, None, Some(buffer.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH), &mut size);
        }
        if status != 0 {
            return result;
        }

        let mut current = buffer.as_ptr() as *const IP_ADAPTER_ADDRESSES_LH;
        while !current.is_null() {
            let adapter = &*current;
            current = adapter.Next;

            if adapter.OperStatus != IfOperStatusUp || adapter.IfType == LOOPBACK || adapter.IfType == TUNNEL {
                continue;
            }

            let mut gateway = None;
            let mut entry = adapter.FirstGatewayAddress;
            while !entry.is_null() && gateway.is_none() {
                gateway = ipv4(&(*entry).Address).filter(|address| !address.is_unspecified());
                entry = (*entry).Next;
            }
            let Some(gateway) = gateway else {
                continue;
            };

            let mut routes_traffic = false;
            let mut unicast = adapter.FirstUnicastAddress;
            while !unicast.is_null() {
                if route.is_some() && ipv4(&(*unicast).Address) == route {
                    routes_traffic = true;
                }
                unicast = (*unicast).Next;
            }

            let kind = match adapter.IfType {
                WIRELESS => ConnectionKind::WiFi,
                ETHERNET => ConnectionKind::Cable,
                _ => ConnectionKind::Other,
            };
            result.push(Candidate { kind, gateway, routes_traffic });
        }
    }

    result
}

fn ipv4(address: &SOCKET_ADDRESS) -> Option<Ipv4Addr> {
    if address.lpSockaddr.is_null() {
        return None;
    }
    unsafe {
        if (*address.lpSockaddr).sa_family != AF_INET {
            return None;
        }
        let socket = &*(address.lpSockaddr as *const SOCKADDR_IN);
        Some(Ipv4Addr::from(socket.sin_addr.S_un.S_addr.to_ne_bytes()))
    }
}
