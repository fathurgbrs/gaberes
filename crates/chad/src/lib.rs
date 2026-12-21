#![allow(non_snake_case, non_camel_case_types, clippy::missing_safety_doc)]

use core::ffi::c_void;

pub type HRESULT = i32;
const S_OK: HRESULT = 0;

#[repr(C)]
pub struct ChadContextHandle {
    pub magic: u32,
    pub sample_rate: u32,
    pub channels: u32,
}

static mut DEFAULT_CHAD_CTX: ChadContextHandle = ChadContextHandle {
    magic: 0x4348_4144,
    sample_rate: 48000,
    channels: 2,
};

#[unsafe(no_mangle)]
pub unsafe extern "system" fn ChadInitialize(out_ctx: *mut *mut ChadContextHandle) -> HRESULT {
    if !out_ctx.is_null() {
        unsafe {
            *out_ctx = core::ptr::addr_of_mut!(DEFAULT_CHAD_CTX);
        }
    }
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn ChadShutdown(_ctx: *mut ChadContextHandle) -> HRESULT {
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn ChadCreateDecoder(
    _ctx: *mut ChadContextHandle,
    _format: *const c_void,
    out_decoder: *mut *mut c_void,
) -> HRESULT {
    if !out_decoder.is_null() {
        unsafe {
            *out_decoder = core::ptr::addr_of_mut!(DEFAULT_CHAD_CTX) as *mut c_void;
        }
    }
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn ChadDestroyDecoder(_decoder: *mut c_void) -> HRESULT {
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn ChadDecodePacket(
    _decoder: *mut c_void,
    _in_packet: *const u8,
    _in_bytes: u32,
    out_pcm: *mut i16,
    max_samples: u32,
    out_samples_written: *mut u32,
) -> HRESULT {
    if !out_pcm.is_null() && max_samples > 0 {
        unsafe {
            core::ptr::write_bytes(out_pcm, 0, max_samples as usize);
        }
    }
    if !out_samples_written.is_null() {
        unsafe {
            *out_samples_written = 0;
        }
    }
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn ChadResetDecoder(_decoder: *mut c_void) -> HRESULT {
    S_OK
}
