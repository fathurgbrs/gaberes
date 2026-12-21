#![allow(non_snake_case, non_camel_case_types, clippy::missing_safety_doc)]

use core::ffi::c_void;

pub type HRESULT = i32;
const S_OK: HRESULT = 0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct XG_RESOURCE_LAYOUT {
    pub size_bytes: u64,
    pub alignment_bytes: u64,
    pub mip_levels: u32,
    pub planes: u32,
}

#[repr(C)]
pub struct XgComputerObject {
    pub magic: u32,
    pub default_layout: XG_RESOURCE_LAYOUT,
}

static mut DEFAULT_XG_COMPUTER: XgComputerObject = XgComputerObject {
    magic: 0x5847_5853,
    default_layout: XG_RESOURCE_LAYOUT {
        size_bytes: 65536,
        alignment_bytes: 65536,
        mip_levels: 1,
        planes: 1,
    },
};

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XGCreateTextureComputer(
    _desc: *const c_void,
    out_computer: *mut *mut XgComputerObject,
) -> HRESULT {
    if !out_computer.is_null() {
        unsafe {
            *out_computer = core::ptr::addr_of_mut!(DEFAULT_XG_COMPUTER);
        }
    }
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XGCreateTexture1DComputer(
    desc: *const c_void,
    out_computer: *mut *mut XgComputerObject,
) -> HRESULT {
    unsafe { XGCreateTextureComputer(desc, out_computer) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XGCreateTexture2DComputer(
    desc: *const c_void,
    out_computer: *mut *mut XgComputerObject,
) -> HRESULT {
    unsafe { XGCreateTextureComputer(desc, out_computer) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XGCreateTexture3DComputer(
    desc: *const c_void,
    out_computer: *mut *mut XgComputerObject,
) -> HRESULT {
    unsafe { XGCreateTextureComputer(desc, out_computer) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XGCreateBufferComputer(
    desc: *const c_void,
    out_computer: *mut *mut XgComputerObject,
) -> HRESULT {
    unsafe { XGCreateTextureComputer(desc, out_computer) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XGSuggestSwizzleMode(
    _dimension: u32,
    _format: u32,
    _width: u64,
    _height: u32,
    _depth_or_array: u16,
    _mip_levels: u16,
    _sample_count: u32,
    _bind_flags: u32,
    out_swizzle_mode: *mut u32,
) -> HRESULT {
    if !out_swizzle_mode.is_null() {
        unsafe {
            *out_swizzle_mode = 0;
        }
    }
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XGComputeOptimalSwizzle(
    _format: u32,
    _dimension: u32,
    _width: u64,
    _height: u32,
    _depth_or_array: u16,
    _mip_levels: u16,
    _sample_count: u32,
    _bind_flags: u32,
    out_swizzle: *mut u32,
) -> HRESULT {
    if !out_swizzle.is_null() {
        unsafe {
            *out_swizzle = 0;
        }
    }
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XGValidateSwizzleMode(
    _dimension: u32,
    _format: u32,
    _swizzle_mode: u32,
) -> HRESULT {
    S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XGGetTiledSize(
    width_bytes: u64,
    height: u32,
    depth: u32,
    out_layout: *mut XG_RESOURCE_LAYOUT,
) -> HRESULT {
    if !out_layout.is_null() {
        let raw = width_bytes.max(256) * (height.max(1) as u64) * (depth.max(1) as u64);
        let aligned = (raw + 65535) & !65535;
        unsafe {
            *out_layout = XG_RESOURCE_LAYOUT {
                size_bytes: aligned,
                alignment_bytes: 65536,
                mip_levels: 1,
                planes: 1,
            };
        }
    }
    S_OK
}
