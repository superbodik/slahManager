use std::net::Ipv4Addr;
use std::time::Instant;

use windows::Win32::Foundation::HANDLE;
use windows::Win32::NetworkManagement::IpHelper::{
    ICMP_ECHO_REPLY, IP_OPTION_INFORMATION, IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho,
};

const TIMEOUT_MILLISECONDS: u32 = 1000;
const PAYLOAD: [u8; 32] = [0; 32];
const SUCCESS: u32 = 0;
const TTL_EXPIRED: u32 = 11013;
const DEFAULT_TTL: u8 = 128;
const DO_NOT_FRAGMENT: u8 = 0x2;
const REPLY_PADDING: usize = 8;

pub enum Echo {
    Reply(f64),
    Expired(Ipv4Addr, f64),
    Lost,
}

pub struct Icmp {
    handle: HANDLE,
}

impl Icmp {
    pub fn open() -> Option<Self> {
        unsafe { IcmpCreateFile() }.ok().map(|handle| Self { handle })
    }

    pub fn send(&self, target: Ipv4Addr, ttl: Option<u8>) -> Echo {
        let options = IP_OPTION_INFORMATION {
            Ttl: ttl.unwrap_or(DEFAULT_TTL),
            Flags: DO_NOT_FRAGMENT,
            ..Default::default()
        };
        let size = size_of::<ICMP_ECHO_REPLY>() + PAYLOAD.len() + REPLY_PADDING;
        let mut buffer = vec![0u64; size.div_ceil(8)];
        let started = Instant::now();

        let replies = unsafe {
            IcmpSendEcho(
                self.handle,
                u32::from_ne_bytes(target.octets()),
                PAYLOAD.as_ptr() as *const core::ffi::c_void,
                PAYLOAD.len() as u16,
                Some(&options),
                buffer.as_mut_ptr() as *mut core::ffi::c_void,
                (buffer.len() * 8) as u32,
                TIMEOUT_MILLISECONDS,
            )
        };
        let elapsed = started.elapsed().as_secs_f64() * 1000.0;

        if replies == 0 {
            return Echo::Lost;
        }

        let reply = unsafe { &*(buffer.as_ptr() as *const ICMP_ECHO_REPLY) };
        match reply.Status {
            SUCCESS => Echo::Reply(f64::from(reply.RoundTripTime)),
            TTL_EXPIRED => Echo::Expired(Ipv4Addr::from(reply.Address.to_ne_bytes()), elapsed),
            _ => Echo::Lost,
        }
    }
}

impl Drop for Icmp {
    fn drop(&mut self) {
        unsafe {
            let _ = IcmpCloseHandle(self.handle);
        }
    }
}
