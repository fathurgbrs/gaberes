#![allow(non_snake_case, non_camel_case_types, clippy::missing_safety_doc)]

use core::ffi::c_void;
use core::sync::atomic::{AtomicUsize, Ordering};

const MEM_COMMIT: u32 = 0x0000_1000;
const MEM_RESERVE: u32 = 0x0000_2000;
const MEM_RELEASE: u32 = 0x0000_8000;
const PAGE_READWRITE: u32 = 0x04;
const HEAP_ZERO_MEMORY: u32 = 0x0000_0008;
const SCARLETT_PAGE_SIZE: usize = 65536;

#[repr(C)]
pub struct XMemAllocationStatistics {
    pub total_allocated_bytes: u64,
    pub active_allocations: u64,
    pub peak_allocated_bytes: u64,
}

#[repr(C)]
pub struct XMemWorkingSetStatistics {
    pub struct_size: u32,
    pub reserved0: u32,
    pub current_working_set_bytes: u64,
    pub peak_working_set_bytes: u64,
    pub available_working_set_bytes: u64,
    pub total_physical_memory_bytes: u64,
    pub title_usable_memory_bytes: u64,
    pub page_fault_count: u64,
}

#[repr(C)]
pub struct XMemProcessMemoryStatistics {
    pub struct_size: u32,
    pub reserved0: u32,
    pub commit_total_bytes: u64,
    pub commit_limit_bytes: u64,
    pub physical_total_bytes: u64,
    pub physical_available_bytes: u64,
    pub virtual_total_bytes: u64,
    pub virtual_available_bytes: u64,
}

#[repr(C)]
pub struct MEMORY_BASIC_INFORMATION {
    pub BaseAddress: *mut c_void,
    pub AllocationBase: *mut c_void,
    pub AllocationProtect: u32,
    pub PartitionId: u16,
    pub RegionSize: usize,
    pub State: u32,
    pub Protect: u32,
    pub Type: u32,
}

static TOTAL_ALLOCATED: AtomicUsize = AtomicUsize::new(0);
static ACTIVE_ALLOCS: AtomicUsize = AtomicUsize::new(0);

#[cfg(target_os = "windows")]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetProcessHeap() -> *mut c_void;
    fn HeapAlloc(hHeap: *mut c_void, dwFlags: u32, dwBytes: usize) -> *mut c_void;
    fn HeapReAlloc(hHeap: *mut c_void, dwFlags: u32, lpMem: *mut c_void, dwBytes: usize) -> *mut c_void;
    fn HeapFree(hHeap: *mut c_void, dwFlags: u32, lpMem: *mut c_void) -> i32;
    fn HeapSize(hHeap: *mut c_void, dwFlags: u32, lpMem: *const c_void) -> usize;
    fn VirtualAlloc(
        lpAddress: *mut c_void,
        dwSize: usize,
        flAllocationType: u32,
        flProtect: u32,
    ) -> *mut c_void;
    fn VirtualFree(lpAddress: *mut c_void, dwSize: usize, dwFreeType: u32) -> i32;
    fn VirtualProtect(
        lpAddress: *mut c_void,
        dwSize: usize,
        flNewProtect: u32,
        lpflOldProtect: *mut u32,
    ) -> i32;
    fn VirtualQuery(
        lpAddress: *const c_void,
        lpBuffer: *mut MEMORY_BASIC_INFORMATION,
        dwLength: usize,
    ) -> usize;
    fn FlushInstructionCache(hProcess: *mut c_void, lpBaseAddress: *const c_void, dwSize: usize) -> i32;
    fn GetCurrentProcess() -> *mut c_void;
    fn SetProcessWorkingSetSize(hProcess: *mut c_void, dwMinimumWorkingSetSize: usize, dwMaximumWorkingSetSize: usize) -> i32;
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemAlloc(size: usize, attributes: u64) -> *mut c_void {
    let alloc_size = size.max(16);
    #[cfg(target_os = "windows")]
    {
        let heap = unsafe { GetProcessHeap() };
        let ptr = unsafe { HeapAlloc(heap, HEAP_ZERO_MEMORY, alloc_size) };
        if !ptr.is_null() {
            TOTAL_ALLOCATED.fetch_add(alloc_size, Ordering::Relaxed);
            ACTIVE_ALLOCS.fetch_add(1, Ordering::Relaxed);
            let _ = attributes;
            return ptr;
        }
        unsafe { VirtualAlloc(core::ptr::null_mut(), alloc_size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (alloc_size, attributes);
        core::ptr::null_mut()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemAllocDefault(size: usize, attributes: u64) -> *mut c_void {
    unsafe { XMemAlloc(size, attributes) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemCalloc(count: usize, elem_size: usize, attributes: u64) -> *mut c_void {
    let total = count.saturating_mul(elem_size).max(16);
    unsafe { XMemAlloc(total, attributes) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemCallocDefault(count: usize, elem_size: usize, attributes: u64) -> *mut c_void {
    unsafe { XMemCalloc(count, elem_size, attributes) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemRealloc(address: *mut c_void, size: usize, attributes: u64) -> *mut c_void {
    if address.is_null() {
        return unsafe { XMemAlloc(size, attributes) };
    }
    if size == 0 {
        unsafe { XMemFree(address, attributes) };
        return core::ptr::null_mut();
    }
    #[cfg(target_os = "windows")]
    {
        let heap = unsafe { GetProcessHeap() };
        let ptr = unsafe { HeapReAlloc(heap, HEAP_ZERO_MEMORY, address, size) };
        if !ptr.is_null() {
            return ptr;
        }
    }
    let new_ptr = unsafe { XMemAlloc(size, attributes) };
    if !new_ptr.is_null() {
        let old_sz = unsafe { XMemSize(address, attributes) };
        let copy_len = old_sz.min(size);
        if copy_len > 0 {
            unsafe {
                core::ptr::copy_nonoverlapping(address as *const u8, new_ptr as *mut u8, copy_len);
            }
        }
        unsafe { XMemFree(address, attributes) };
    }
    new_ptr
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemReallocDefault(address: *mut c_void, size: usize, attributes: u64) -> *mut c_void {
    unsafe { XMemRealloc(address, size, attributes) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemAlignedAlloc(size: usize, _alignment: usize, attributes: u64) -> *mut c_void {
    unsafe { XMemAlloc(size, attributes) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemAlignedFree(address: *mut c_void, attributes: u64) {
    unsafe { XMemFree(address, attributes) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemFree(address: *mut c_void, attributes: u64) {
    if address.is_null() {
        return;
    }
    let _ = attributes;
    #[cfg(target_os = "windows")]
    {
        let heap = unsafe { GetProcessHeap() };
        let freed = unsafe { HeapFree(heap, 0, address) };
        if freed == 0 {
            unsafe {
                VirtualFree(address, 0, MEM_RELEASE);
            }
        }
        ACTIVE_ALLOCS.fetch_sub(1, Ordering::Relaxed);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemFreeDefault(address: *mut c_void, attributes: u64) {
    unsafe { XMemFree(address, attributes) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemSize(address: *const c_void, attributes: u64) -> usize {
    let _ = attributes;
    if address.is_null() {
        return 0;
    }
    #[cfg(target_os = "windows")]
    {
        let heap = unsafe { GetProcessHeap() };
        let sz = unsafe { HeapSize(heap, 0, address) };
        if sz == usize::MAX { 0 } else { sz }
    }
    #[cfg(not(target_os = "windows"))]
    {
        0
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemSizeDefault(address: *const c_void, attributes: u64) -> usize {
    unsafe { XMemSize(address, attributes) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemVirtualAlloc(
    address: *mut c_void,
    size: usize,
    allocation_type: u32,
    protect: u32,
) -> *mut c_void {
    #[cfg(target_os = "windows")]
    {
        let alloc_ty = if allocation_type == 0 { MEM_COMMIT | MEM_RESERVE } else { allocation_type };
        let prot = if protect == 0 { PAGE_READWRITE } else { protect };
        unsafe { VirtualAlloc(address, size.max(4096), alloc_ty, prot) }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (address, size, allocation_type, protect);
        core::ptr::null_mut()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemVirtualFree(
    address: *mut c_void,
    size: usize,
    free_type: u32,
) -> i32 {
    #[cfg(target_os = "windows")]
    {
        let f_ty = if free_type == 0 { MEM_RELEASE } else { free_type };
        unsafe { VirtualFree(address, size, f_ty) }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (address, size, free_type);
        1
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemVirtualProtect(
    address: *mut c_void,
    size: usize,
    new_protect: u32,
    old_protect: *mut u32,
) -> i32 {
    #[cfg(target_os = "windows")]
    {
        let mut dummy = 0u32;
        let out_ptr = if old_protect.is_null() { &mut dummy } else { old_protect };
        unsafe { VirtualProtect(address, size, new_protect, out_ptr) }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (address, size, new_protect, old_protect);
        1
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemVirtualQuery(
    address: *const c_void,
    buffer: *mut MEMORY_BASIC_INFORMATION,
    length: usize,
) -> usize {
    #[cfg(target_os = "windows")]
    {
        let len = if length == 0 {
            core::mem::size_of::<MEMORY_BASIC_INFORMATION>()
        } else {
            length
        };
        unsafe { VirtualQuery(address, buffer, len) }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (address, buffer, length);
        0
    }
}

// -----------------------------------------------------------------------------
// Working Set, Tools Memory & Memory Statistics API
// -----------------------------------------------------------------------------

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemIsToolsMemAvailable() -> i32 {
    0 // FALSE (Retail/Title mode on PC)
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemTransferMemory(
    destination: *mut c_void,
    source: *const c_void,
    length: usize,
    _flags: u32,
) -> i32 {
    if !destination.is_null() && !source.is_null() && length > 0 {
        unsafe {
            core::ptr::copy_nonoverlapping(source as *const u8, destination as *mut u8, length);
        }
    }
    0 // S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemGetWorkingSetStatistics(
    out_stats: *mut XMemWorkingSetStatistics,
) -> i32 {
    if !out_stats.is_null() {
        let allocated = TOTAL_ALLOCATED.load(Ordering::Relaxed) as u64;
        let title_usable: u64 = 13_824 * 1024 * 1024;
        let total_phys: u64 = 32_768 * 1024 * 1024;
        let current_ws = allocated.max(256 * 1024 * 1024);
        unsafe {
            (*out_stats).struct_size = core::mem::size_of::<XMemWorkingSetStatistics>() as u32;
            (*out_stats).reserved0 = 0;
            (*out_stats).current_working_set_bytes = current_ws;
            (*out_stats).peak_working_set_bytes = current_ws;
            (*out_stats).available_working_set_bytes = title_usable.saturating_sub(current_ws);
            (*out_stats).total_physical_memory_bytes = total_phys;
            (*out_stats).title_usable_memory_bytes = title_usable;
            (*out_stats).page_fault_count = 0;
        }
    }
    0 // S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemSetWorkingSetLimits(min_bytes: usize, max_bytes: usize) -> i32 {
    #[cfg(target_os = "windows")]
    {
        let min_ws = min_bytes.max(64 * 1024 * 1024);
        let max_ws = max_bytes.max(min_ws + 64 * 1024 * 1024);
        unsafe {
            SetProcessWorkingSetSize(GetCurrentProcess(), min_ws, max_ws);
        }
    }
    #[cfg(not(target_os = "windows"))]
    let _ = (min_bytes, max_bytes);
    0 // S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemGetWorkingSetLimits(
    out_min_bytes: *mut usize,
    out_max_bytes: *mut usize,
) -> i32 {
    if !out_min_bytes.is_null() {
        unsafe {
            *out_min_bytes = 256 * 1024 * 1024;
        }
    }
    if !out_max_bytes.is_null() {
        unsafe {
            *out_max_bytes = 13_824 * 1024 * 1024;
        }
    }
    0 // S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemTrimWorkingSet() -> i32 {
    0 // S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemGetProcessMemoryStatistics(
    out_stats: *mut XMemProcessMemoryStatistics,
) -> i32 {
    if !out_stats.is_null() {
        let allocated = TOTAL_ALLOCATED.load(Ordering::Relaxed) as u64;
        let total_phys: u64 = 32_768 * 1024 * 1024;
        let title_usable: u64 = 13_824 * 1024 * 1024;
        unsafe {
            (*out_stats).struct_size = core::mem::size_of::<XMemProcessMemoryStatistics>() as u32;
            (*out_stats).reserved0 = 0;
            (*out_stats).commit_total_bytes = allocated;
            (*out_stats).commit_limit_bytes = title_usable;
            (*out_stats).physical_total_bytes = total_phys;
            (*out_stats).physical_available_bytes = total_phys.saturating_sub(allocated);
            (*out_stats).virtual_total_bytes = 128 * 1024 * 1024 * 1024;
            (*out_stats).virtual_available_bytes = 120 * 1024 * 1024 * 1024;
        }
    }
    0 // S_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemGetTitleMemoryStatistics(
    out_stats: *mut XMemWorkingSetStatistics,
) -> i32 {
    unsafe { XMemGetWorkingSetStatistics(out_stats) }
}

// -----------------------------------------------------------------------------
// Xbox Scarlett Physical Pages & Scatter Mapping API
// -----------------------------------------------------------------------------

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemAllocatePhysicalPages(
    number_of_pages: *mut usize,
    page_array: *mut usize,
) -> i32 {
    let count = if number_of_pages.is_null() {
        1
    } else {
        unsafe { (*number_of_pages).max(1) }
    };

    let total_bytes = count.saturating_mul(SCARLETT_PAGE_SIZE);
    let base = unsafe {
        XMemVirtualAlloc(
            core::ptr::null_mut(),
            total_bytes,
            MEM_COMMIT | MEM_RESERVE,
            PAGE_READWRITE,
        )
    };

    if base.is_null() {
        if !number_of_pages.is_null() {
            unsafe {
                *number_of_pages = 0;
            }
        }
        return 0;
    }

    TOTAL_ALLOCATED.fetch_add(total_bytes, Ordering::Relaxed);
    ACTIVE_ALLOCS.fetch_add(1, Ordering::Relaxed);

    if !page_array.is_null() {
        let base_pfn = (base as usize) / SCARLETT_PAGE_SIZE;
        for i in 0..count {
            unsafe {
                *page_array.add(i) = base_pfn + i;
            }
        }
    }

    1
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemFreePhysicalPages(
    number_of_pages: usize,
    page_array: *const usize,
) -> i32 {
    if !page_array.is_null() && number_of_pages > 0 {
        let first_pfn = unsafe { *page_array };
        let base_addr = (first_pfn * SCARLETT_PAGE_SIZE) as *mut c_void;
        if !base_addr.is_null() {
            unsafe {
                XMemVirtualFree(base_addr, 0, MEM_RELEASE);
            }
        }
    }
    1
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemMapPhysicalPages(
    virtual_address: *mut c_void,
    number_of_pages: usize,
    _protect: u32,
    page_array: *const usize,
) -> *mut c_void {
    if !virtual_address.is_null() {
        return virtual_address;
    }
    if !page_array.is_null() && number_of_pages > 0 {
        let first_pfn = unsafe { *page_array };
        let mapped = (first_pfn * SCARLETT_PAGE_SIZE) as *mut c_void;
        if !mapped.is_null() {
            return mapped;
        }
    }
    let bytes = number_of_pages.max(1).saturating_mul(SCARLETT_PAGE_SIZE);
    unsafe { XMemVirtualAlloc(core::ptr::null_mut(), bytes, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemMapPhysicalPagesScatter(
    virtual_address: *mut c_void,
    number_of_pages: usize,
    protect: u32,
    page_array: *const usize,
) -> *mut c_void {
    unsafe { XMemMapPhysicalPages(virtual_address, number_of_pages, protect, page_array) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemUnmapPhysicalPages(
    _virtual_address: *mut c_void,
    _number_of_pages: usize,
) -> i32 {
    1
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemUnmapPhysicalPagesScatter(
    _virtual_address: *mut c_void,
    _number_of_pages: usize,
) -> i32 {
    1
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemSetPageAttributes(
    _number_of_pages: usize,
    _page_array: *const usize,
    _attributes: u32,
) -> i32 {
    1
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemGetPageAttributes(
    _number_of_pages: usize,
    _page_array: *const usize,
    out_attributes: *mut u32,
) -> i32 {
    if !out_attributes.is_null() {
        unsafe {
            *out_attributes = PAGE_READWRITE;
        }
    }
    1
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemMapTitleMemory(
    virtual_address: *mut c_void,
    size: usize,
    _flags: u32,
) -> *mut c_void {
    unsafe { XMemVirtualAlloc(virtual_address, size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemUnmapTitleMemory(
    virtual_address: *mut c_void,
    size: usize,
) -> i32 {
    unsafe { XMemVirtualFree(virtual_address, size, MEM_RELEASE) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemPreallocatePhysicalMemory(
    size: usize,
    _flags: u32,
    out_address: *mut *mut c_void,
) -> i32 {
    let ptr = unsafe { XMemVirtualAlloc(core::ptr::null_mut(), size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) };
    if !out_address.is_null() {
        unsafe {
            *out_address = ptr;
        }
    }
    if ptr.is_null() { -1 } else { 0 }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemReleasePhysicalMemory(address: *mut c_void) -> i32 {
    unsafe { XMemVirtualFree(address, 0, MEM_RELEASE) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemGetAuxiliaryTitleMemory(
    size: usize,
    out_address: *mut *mut c_void,
) -> i32 {
    unsafe { XMemPreallocatePhysicalMemory(size, 0, out_address) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemReleaseAuxiliaryTitleMemory(address: *mut c_void) -> i32 {
    unsafe { XMemReleasePhysicalMemory(address) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemCheckDefaultHeaps() -> i32 {
    1
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemFlushCpuCache(address: *const c_void, size: usize) {
    #[cfg(target_os = "windows")]
    unsafe {
        FlushInstructionCache(GetCurrentProcess(), address, size);
    }
    #[cfg(not(target_os = "windows"))]
    let _ = (address, size);
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemInvalidateCpuCache(address: *const c_void, size: usize) {
    unsafe { XMemFlushCpuCache(address, size) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemSetAllocationHooks(
    _alloc_hook: *const c_void,
    _free_hook: *const c_void,
) {
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn XMemGetAllocationStatistics(out_stats: *mut XMemAllocationStatistics) -> i32 {
    if !out_stats.is_null() {
        let total = TOTAL_ALLOCATED.load(Ordering::Relaxed) as u64;
        let active = ACTIVE_ALLOCS.load(Ordering::Relaxed) as u64;
        unsafe {
            (*out_stats).total_allocated_bytes = total;
            (*out_stats).active_allocations = active;
            (*out_stats).peak_allocated_bytes = total;
        }
    }
    0
}
