//! The Windows API the engine calls, declared once: the timer-resolution
//! request, the large-page allocation path, the physical-memory query and the
//! mapping of a tablebase file. One
//! `unsafe extern` block holds every foreign declaration the crate makes on
//! Windows; each caller of an `unsafe` one holds the block that justifies its
//! call, and a function sound for every argument is declared `safe`.

use std::ffi::c_void;

pub(crate) type Handle = *mut c_void;

#[repr(C)]
pub(crate) struct Luid {
    pub low: u32,
    pub high: i32,
}

/// `TOKEN_PRIVILEGES` with its one `LUID_AND_ATTRIBUTES` inline.
#[repr(C)]
pub(crate) struct TokenPrivileges {
    pub count: u32,
    pub luid: Luid,
    pub attributes: u32,
}

pub(crate) const TOKEN_ADJUST_PRIVILEGES: u32 = 0x0020;
pub(crate) const TOKEN_QUERY: u32 = 0x0008;
pub(crate) const SE_PRIVILEGE_ENABLED: u32 = 0x0002;
pub(crate) const MEM_COMMIT: u32 = 0x1000;
pub(crate) const MEM_RESERVE: u32 = 0x2000;
pub(crate) const MEM_RELEASE: u32 = 0x8000;
pub(crate) const MEM_LARGE_PAGES: u32 = 0x2000_0000;
pub(crate) const PAGE_READWRITE: u32 = 0x04;
pub(crate) const PAGE_READONLY: u32 = 0x02;
pub(crate) const FILE_MAP_READ: u32 = 0x04;
pub(crate) const FILE_FLAG_RANDOM_ACCESS: u32 = 0x1000_0000;

/// `MEMORYSTATUSEX`; `length` must be the struct's size before the call.
#[repr(C)]
#[derive(Default)]
pub struct MemoryStatusEx {
    pub length: u32,
    pub memory_load: u32,
    pub total_phys: u64,
    pub avail_phys: u64,
    pub total_page_file: u64,
    pub avail_page_file: u64,
    pub total_virtual: u64,
    pub avail_virtual: u64,
    pub avail_extended_virtual: u64,
}

#[link(name = "kernel32")]
#[link(name = "advapi32")]
#[link(name = "winmm")]
unsafe extern "system" {
    /// Safe: it takes a value and changes only the process's timer
    /// resolution, which Windows reverts at exit.
    pub safe fn timeBeginPeriod(period: u32) -> u32;
    pub(crate) fn GetCurrentProcess() -> Handle;
    pub(crate) fn CloseHandle(handle: Handle) -> i32;
    pub(crate) fn GetLastError() -> u32;
    pub(crate) fn GetLargePageMinimum() -> usize;
    /// Safe: it writes only into the struct it is given, which a reference
    /// guarantees is valid, and fails without writing if `length` is wrong.
    pub safe fn GlobalMemoryStatusEx(buffer: &mut MemoryStatusEx) -> i32;
    pub(crate) fn VirtualAlloc(
        address: *mut c_void,
        size: usize,
        kind: u32,
        protect: u32,
    ) -> *mut c_void;
    pub(crate) fn VirtualFree(address: *mut c_void, size: usize, kind: u32) -> i32;
    pub(crate) fn CreateFileMappingW(
        file: Handle,
        attributes: *const c_void,
        protect: u32,
        size_high: u32,
        size_low: u32,
        name: *const u16,
    ) -> Handle;
    pub(crate) fn MapViewOfFile(
        mapping: Handle,
        access: u32,
        offset_high: u32,
        offset_low: u32,
        length: usize,
    ) -> *mut c_void;
    pub(crate) fn UnmapViewOfFile(start: *const c_void) -> i32;
    pub(crate) fn OpenProcessToken(process: Handle, access: u32, token: *mut Handle) -> i32;
    pub(crate) fn LookupPrivilegeValueW(
        system: *const u16,
        name: *const u16,
        luid: *mut Luid,
    ) -> i32;
    pub(crate) fn AdjustTokenPrivileges(
        token: Handle,
        disable_all: i32,
        new_state: *const TokenPrivileges,
        length: u32,
        previous: *mut TokenPrivileges,
        return_length: *mut u32,
    ) -> i32;
}
