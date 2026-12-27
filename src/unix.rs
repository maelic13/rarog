//! The C library calls the engine makes on Unix, declared once: the
//! physical-memory query, the mapping of a tablebase file and, on Linux, the
//! huge-page advice for the page allocations. One foreign block holds every such declaration; each caller
//! of an `unsafe` one holds the block that justifies its call, and a function
//! sound for every argument is declared `safe`.

use std::ffi::{c_int, c_long, c_void};

// SAFETY: the signatures are POSIX's. `sysconf` reads one configuration
// value by its number and returns -1 for a number it does not know, so every
// argument is sound and it is declared `safe`; it takes no pointer and keeps
// no state. `mmap`, with the 64-bit file offset of every 64-bit system, can
// replace a mapping in use, `munmap` ends one, and some of `madvise`'s advice
// discards a range's contents, so those stay `unsafe`.
unsafe extern "C" {
    pub(crate) safe fn sysconf(name: c_int) -> c_long;
    pub(crate) fn mmap(
        addr: *mut c_void,
        length: usize,
        protection: c_int,
        flags: c_int,
        fd: c_int,
        offset: i64,
    ) -> *mut c_void;
    pub(crate) fn munmap(addr: *mut c_void, length: usize) -> c_int;
    pub(crate) fn madvise(addr: *mut c_void, length: usize, advice: c_int) -> c_int;
}

/// Pages that can be read and not written.
pub(crate) const PROT_READ: c_int = 1;
/// The file's own pages, which every process that maps it shares.
pub(crate) const MAP_SHARED: c_int = 1;
/// Advice that reads land anywhere in the range, so reading ahead is waste.
pub(crate) const MADV_RANDOM: c_int = 1;

#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const PAGE_SIZE: c_int = 30;
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const PHYS_PAGES: c_int = 85;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const PAGE_SIZE: c_int = 29;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const PHYS_PAGES: c_int = 200;

/// Advice that the range may be backed by transparent huge pages. It changes
/// how the kernel may back the range, never what it holds. The value is the
/// kernel's generic one, which x86-64 and AArch64 use; alpha, MIPS, PA-RISC
/// and Xtensa number advice differently, and Rarog builds for none of them.
#[cfg(target_os = "linux")]
pub(crate) const MADV_HUGEPAGE: c_int = 14;
