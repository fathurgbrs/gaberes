#![allow(non_snake_case, non_camel_case_types, clippy::missing_safety_doc)]

use core::ffi::c_void;

pub type HRESULT = i32;
const S_OK: HRESULT = 0;

#[repr(C)]
pub struct XcrdContext {
    pub magic: u32,
    pub version: u32,
}

static mut DEFAULT_XCRD_CTX: XcrdContext = XcrdContext {
    magic: 0x5843_5244,
    version: 1,
};

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XcrdInitialize(out_ctx: *mut *mut XcrdContext) -> HRESULT {
    if !out_ctx.is_null() {
        unsafe {
            *out_ctx = core::ptr::addr_of_mut!(DEFAULT_XCRD_CTX);
        }
    }
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XcrdShutdown(_ctx: *mut XcrdContext) -> HRESULT {
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XcrdOpenDataStore(
    _name: *const u16,
    out_handle: *mut *mut c_void,
) -> HRESULT {
    if !out_handle.is_null() {
        unsafe {
            *out_handle = core::ptr::addr_of_mut!(DEFAULT_XCRD_CTX) as *mut c_void;
        }
    }
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XcrdCloseDataStore(_handle: *mut c_void) -> HRESULT {
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XcrdReadData(
    _handle: *mut c_void,
    _offset: u64,
    buffer: *mut u8,
    bytes_to_read: u32,
    out_bytes_read: *mut u32,
) -> HRESULT {
    if !buffer.is_null() && bytes_to_read > 0 {
        unsafe {
            core::ptr::write_bytes(buffer, 0, bytes_to_read as usize);
        }
    }
    if !out_bytes_read.is_null() {
        unsafe {
            *out_bytes_read = 0;
        }
    }
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XcrdWriteData(
    _handle: *mut c_void,
    _offset: u64,
    _buffer: *const u8,
    bytes_to_write: u32,
    out_bytes_written: *mut u32,
) -> HRESULT {
    if !out_bytes_written.is_null() {
        unsafe {
            *out_bytes_written = bytes_to_write;
        }
    }
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XcrdQueryConsoleMode(out_mode: *mut u32) -> HRESULT {
    if !out_mode.is_null() {
        unsafe {
            *out_mode = 1;
        }
    }
    S_OK
}
