#![allow(non_snake_case, non_camel_case_types, clippy::missing_safety_doc)]

use core::ffi::c_void;

pub type HRESULT = i32;
const S_OK: HRESULT = 0;

#[repr(C)]
pub struct AcpHalHandle {
    pub magic: u32,
    pub queue_depth: u32,
}

static mut DEFAULT_ACPHAL: AcpHalHandle = AcpHalHandle {
    magic: 0x4143_5048,
    queue_depth: 64,
};

#[unsafe(no_mangle)]
pub unsafe extern "system" fn AcpHalAllocateShapeContexts(
    _count: u32,
    out_contexts: *mut *mut c_void,
) -> HRESULT {
    if !out_contexts.is_null() {
        unsafe {
            *out_contexts = core::ptr::addr_of_mut!(DEFAULT_ACPHAL) as *mut c_void;
        }
    }
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn AcpHalReleaseShapeContexts(_contexts: *mut c_void) -> HRESULT {
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn AcpHalCreate(out_handle: *mut *mut AcpHalHandle) -> HRESULT {
    if !out_handle.is_null() {
        unsafe {
            *out_handle = core::ptr::addr_of_mut!(DEFAULT_ACPHAL);
        }
    }
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn AcpHalDestroy(_handle: *mut AcpHalHandle) -> HRESULT {
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn AcpHalSubmitCommandList(
    _handle: *mut AcpHalHandle,
    _cmd_list: *const c_void,
    _cmd_bytes: u32,
) -> HRESULT {
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn AcpHalWaitForCompletion(
    _handle: *mut AcpHalHandle,
    _timeout_ms: u32,
) -> HRESULT {
    S_OK
}
