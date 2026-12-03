use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use sha2::{Digest, Sha256};
use slah_core::paths;
use windows::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{
    CreateEventW, CreateMutexW, EVENT_MODIFY_STATE, OpenEventW, SetEvent, WaitForSingleObject,
};
use windows::core::HSTRING;

const KEY_LENGTH: usize = 12;
const POLL: Duration = Duration::from_millis(500);
const CLOSE_ATTEMPTS: usize = 20;

pub struct InstanceGuard {
    mutex: Option<HANDLE>,
    first: bool,
    signal_name: String,
    stopped: Arc<AtomicBool>,
}

impl InstanceGuard {
    pub fn acquire() -> Self {
        let key = key();
        let signal_name = format!("Local\\slahManager.{key}.show");
        let name = HSTRING::from(format!("Local\\slahManager.{key}"));

        let (mutex, first) = match unsafe { CreateMutexW(None, true, &name) } {
            Ok(handle) => {
                let existed = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
                (Some(handle), !existed)
            }
            Err(_) => (None, false),
        };

        Self { mutex, first, signal_name, stopped: Arc::new(AtomicBool::new(false)) }
    }

    pub fn is_first(&self) -> bool {
        self.first
    }

    pub fn signal_existing(&self) {
        signal(&self.signal_name);
    }

    pub fn close_running() -> bool {
        for attempt in 0..CLOSE_ATTEMPTS {
            if Self::acquire().is_first() {
                return true;
            }
            if attempt == 0 {
                signal(&quit_name());
            }
            std::thread::sleep(POLL);
        }
        false
    }

    pub fn listen(&self, on_signal: impl Fn() + Send + 'static) {
        self.watch(&self.signal_name, on_signal);
    }

    pub fn listen_quit(&self, on_signal: impl Fn() + Send + 'static) {
        self.watch(&quit_name(), on_signal);
    }

    fn watch(&self, event_name: &str, on_signal: impl Fn() + Send + 'static) {
        let name = HSTRING::from(event_name);
        let Ok(event) = (unsafe { CreateEventW(None, false, false, &name) }) else {
            return;
        };
        let event = event.0 as isize;
        let stopped = self.stopped.clone();

        std::thread::spawn(move || {
            let handle = HANDLE(event as *mut core::ffi::c_void);
            while !stopped.load(Ordering::SeqCst) {
                if unsafe { WaitForSingleObject(handle, POLL.as_millis() as u32) } == WAIT_OBJECT_0 {
                    on_signal();
                }
            }
            unsafe {
                let _ = CloseHandle(handle);
            }
        });
    }
}

impl Drop for InstanceGuard {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::SeqCst);
        if let Some(handle) = self.mutex.take() {
            unsafe {
                let _ = CloseHandle(handle);
            }
        }
    }
}

fn quit_name() -> String {
    format!("Local\\slahManager.{}.quit", key())
}

fn signal(event_name: &str) {
    let name = HSTRING::from(event_name);
    unsafe {
        if let Ok(handle) = OpenEventW(EVENT_MODIFY_STATE, false, &name) {
            let _ = SetEvent(handle);
            let _ = CloseHandle(handle);
        }
    }
}

fn key() -> String {
    let root = paths::data_root().to_string_lossy().to_lowercase();
    let digest = Sha256::digest(root.as_bytes());
    digest.iter().map(|byte| format!("{byte:02X}")).collect::<String>()[..KEY_LENGTH].to_string()
}
