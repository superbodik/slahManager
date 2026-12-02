use std::sync::OnceLock;

use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::core::{s, w};

const INITIALIZE: u32 = 0x0150_E828;
const ENUM_DISPLAY: u32 = 0x9ABD_D40D;
const DISPLAY_NAME: u32 = 0x22A7_8B05;
const GET_VIBRANCE: u32 = 0x0E45_002D;
const SET_VIBRANCE: u32 = 0x4A82_C2B1;
const MAX_DISPLAYS: i32 = 16;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct VibranceInfo {
    pub version: u32,
    pub current: i32,
    pub min: i32,
    pub max: i32,
    pub default: i32,
}

type Query = unsafe extern "C" fn(u32) -> *mut core::ffi::c_void;
type Initialize = unsafe extern "C" fn() -> i32;
type EnumDisplay = unsafe extern "C" fn(i32, *mut isize) -> i32;
type DisplayName = unsafe extern "C" fn(isize, *mut u8) -> i32;
type VibranceCall = unsafe extern "C" fn(isize, u32, *mut VibranceInfo) -> i32;

struct Functions {
    enum_display: EnumDisplay,
    display_name: DisplayName,
    get_vibrance: VibranceCall,
    set_vibrance: VibranceCall,
}

static LOADED: OnceLock<Option<Functions>> = OnceLock::new();

fn functions() -> Option<&'static Functions> {
    LOADED.get_or_init(load).as_ref()
}

fn load() -> Option<Functions> {
    unsafe {
        let library = LoadLibraryW(w!("nvapi64.dll")).ok()?;
        let query: Query = std::mem::transmute(GetProcAddress(library, s!("nvapi_QueryInterface"))?);
        let resolve = |id: u32| {
            let pointer = query(id);
            (!pointer.is_null()).then_some(pointer)
        };
        let initialize: Initialize = std::mem::transmute(resolve(INITIALIZE)?);
        if initialize() != 0 {
            return None;
        }
        Some(Functions {
            enum_display: std::mem::transmute(resolve(ENUM_DISPLAY)?),
            display_name: std::mem::transmute(resolve(DISPLAY_NAME)?),
            get_vibrance: std::mem::transmute(resolve(GET_VIBRANCE)?),
            set_vibrance: std::mem::transmute(resolve(SET_VIBRANCE)?),
        })
    }
}

fn fresh() -> VibranceInfo {
    VibranceInfo { version: (size_of::<VibranceInfo>() as u32) | (1 << 16), ..Default::default() }
}

pub fn displays() -> Vec<(String, isize)> {
    let Some(api) = functions() else {
        return Vec::new();
    };
    let mut list = Vec::new();
    for index in 0..MAX_DISPLAYS {
        let mut handle = 0isize;
        if unsafe { (api.enum_display)(index, &mut handle) } != 0 {
            break;
        }
        let mut name = [0u8; 64];
        unsafe { (api.display_name)(handle, name.as_mut_ptr()) };
        let length = name.iter().position(|byte| *byte == 0).unwrap_or(name.len());
        list.push((String::from_utf8_lossy(&name[..length]).into_owned(), handle));
    }
    list
}

pub fn read(display: isize) -> Option<VibranceInfo> {
    let api = functions()?;
    let mut info = fresh();
    (unsafe { (api.get_vibrance)(display, 0, &mut info) } == 0).then_some(info)
}

pub fn write(display: isize, level: i32) -> bool {
    let Some(api) = functions() else {
        return false;
    };
    let mut info = fresh();
    info.current = level;
    unsafe { (api.set_vibrance)(display, 0, &mut info) == 0 }
}
