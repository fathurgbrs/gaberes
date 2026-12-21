#![allow(non_snake_case, non_camel_case_types, clippy::missing_safety_doc)]

use core::ffi::c_void;

pub type HRESULT = i32;
const S_OK: HRESULT = 0;

#[repr(C)]
pub struct XapuInstance {
    pub magic: u32,
    pub sample_rate: u32,
    pub max_voices: u32,
}

static mut DEFAULT_XAPU: XapuInstance = XapuInstance {
    magic: 0x5841_5055,
    sample_rate: 48000,
    max_voices: 256,
};

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XapuCreate(
    _flags: u32,
    out_instance: *mut *mut XapuInstance,
) -> HRESULT {
    if !out_instance.is_null() {
        unsafe {
            *out_instance = core::ptr::addr_of_mut!(DEFAULT_XAPU);
        }
    }
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XapuDestroy(_instance: *mut XapuInstance) -> HRESULT {
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XapuAllocateVoice(
    _instance: *mut XapuInstance,
    _desc: *const c_void,
    out_voice: *mut *mut c_void,
) -> HRESULT {
    if !out_voice.is_null() {
        unsafe {
            *out_voice = core::ptr::addr_of_mut!(DEFAULT_XAPU) as *mut c_void;
        }
    }
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XapuFreeVoice(_voice: *mut c_void) -> HRESULT {
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XapuSubmitBuffer(
    _voice: *mut c_void,
    _buffer: *const c_void,
    _byte_count: u32,
) -> HRESULT {
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XapuProcessFrame(_instance: *mut XapuInstance) -> HRESULT {
    S_OK
}
