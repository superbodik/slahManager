use crate::ntdll;

const UNITS_PER_MILLISECOND: f64 = 10_000.0;

#[derive(Default)]
pub struct TimerBooster {
    requested: u32,
}

impl TimerBooster {
    pub fn is_held(&self) -> bool {
        self.requested != 0
    }

    pub fn current_milliseconds(&self) -> Option<f64> {
        let (mut coarsest, mut finest, mut current) = (0u32, 0u32, 0u32);
        let status = unsafe { ntdll::NtQueryTimerResolution(&mut coarsest, &mut finest, &mut current) };
        (status == 0).then_some(current as f64 / UNITS_PER_MILLISECOND)
    }

    pub fn acquire(&mut self) -> bool {
        if self.is_held() {
            return true;
        }
        let (mut coarsest, mut finest, mut current) = (0u32, 0u32, 0u32);
        unsafe {
            if ntdll::NtQueryTimerResolution(&mut coarsest, &mut finest, &mut current) != 0 {
                return false;
            }
            if ntdll::NtSetTimerResolution(finest, 1, &mut current) != 0 {
                return false;
            }
        }
        self.requested = finest;
        true
    }

    pub fn release(&mut self) {
        if !self.is_held() {
            return;
        }
        let mut current = 0u32;
        unsafe {
            let _ = ntdll::NtSetTimerResolution(self.requested, 0, &mut current);
        }
        self.requested = 0;
    }
}
