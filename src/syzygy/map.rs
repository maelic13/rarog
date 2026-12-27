//! A read-only memory mapping of a file, through the system's own calls. The
//! only unsafe code of the tablebases.

use std::io;
use std::ops::Deref;
use std::path::Path;
use std::ptr::NonNull;

// The declarations below are written for such a system.
const _: () = assert!(cfg!(all(
    target_pointer_width = "64",
    target_endian = "little"
)));

/// A whole file, read as a slice and unmapped on drop.
///
/// The system shows the file as it is on disk: one that is overwritten or cut
/// short while it is mapped changes under the slice, or faults when it is
/// read. The engine asks for table files that nobody edits meanwhile.
pub(super) struct Mapping {
    start: NonNull<u8>,
    len: usize,
}

// SAFETY: the mapping is read-only and is this value's own until the drop, so
// any thread may read it, and any thread may be the one that unmaps it.
unsafe impl Send for Mapping {}
// SAFETY: as above.
unsafe impl Sync for Mapping {}

impl Mapping {
    pub(super) fn open(path: &Path) -> io::Result<Self> {
        let file = system::open(path)?;
        let len = usize::try_from(file.metadata()?.len()).map_err(io::Error::other)?;
        if len == 0 {
            return Err(io::Error::other("the file is empty"));
        }
        let start = system::map(&file, len)?;
        Ok(Self { start, len })
    }
}

impl Deref for Mapping {
    type Target = [u8];

    #[inline(always)]
    fn deref(&self) -> &[u8] {
        // SAFETY: `start` is the beginning of a live mapping of `len` readable
        // bytes, which ends only with this value.
        unsafe { std::slice::from_raw_parts(self.start.as_ptr(), self.len) }
    }
}

impl Drop for Mapping {
    fn drop(&mut self) {
        // SAFETY: the range is the one `map` returned, no slice of it outlives
        // this value, and nothing unmaps it twice.
        unsafe { system::unmap(self.start, self.len) }
    }
}

#[cfg(unix)]
mod system {
    use std::ffi::{c_int, c_void};
    use std::fs::File;
    use std::io;
    use std::os::fd::AsRawFd;
    use std::path::Path;
    use std::ptr::{NonNull, null_mut};

    // SAFETY: the signatures are POSIX's, with the 64-bit file offset that
    // every 64-bit system has.
    unsafe extern "C" {
        fn mmap(
            addr: *mut c_void,
            length: usize,
            protection: c_int,
            flags: c_int,
            fd: c_int,
            offset: i64,
        ) -> *mut c_void;
        fn munmap(addr: *mut c_void, length: usize) -> c_int;
        fn madvise(addr: *mut c_void, length: usize, advice: c_int) -> c_int;
    }

    const PROT_READ: c_int = 1;
    const MAP_SHARED: c_int = 1;
    const MADV_RANDOM: c_int = 1;

    pub(super) fn open(path: &Path) -> io::Result<File> {
        File::open(path)
    }

    pub(super) fn map(file: &File, len: usize) -> io::Result<NonNull<u8>> {
        // SAFETY: a new read-only mapping at an address the system chooses, of
        // a file that is open; it stays valid after the file is closed.
        let start = unsafe { mmap(null_mut(), len, PROT_READ, MAP_SHARED, file.as_raw_fd(), 0) };
        // A failure is the address -1.
        if start.addr() == usize::MAX {
            return Err(io::Error::last_os_error());
        }
        // Probes land anywhere, so reading ahead would be wasted. The advice
        // changes no contents, and nothing is lost when it is refused.
        // SAFETY: the range is the mapping just made.
        unsafe { madvise(start, len, MADV_RANDOM) };
        NonNull::new(start.cast()).ok_or_else(|| io::Error::other("a mapping at address zero"))
    }

    /// # Safety
    /// The range is one that `map` returned, with nothing using it any more.
    pub(super) unsafe fn unmap(start: NonNull<u8>, len: usize) {
        // SAFETY: the caller's promise.
        unsafe { munmap(start.as_ptr().cast(), len) };
    }
}

#[cfg(windows)]
mod system {
    use std::ffi::c_void;
    use std::fs::{File, OpenOptions};
    use std::io;
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use std::path::Path;
    use std::ptr::{NonNull, null};

    use crate::win32::{CloseHandle, Handle};

    #[link(name = "kernel32")]
    // SAFETY: the signatures are the Windows API's.
    unsafe extern "system" {
        fn CreateFileMappingW(
            file: Handle,
            attributes: *const c_void,
            protect: u32,
            size_high: u32,
            size_low: u32,
            name: *const u16,
        ) -> Handle;
        fn MapViewOfFile(
            mapping: Handle,
            access: u32,
            offset_high: u32,
            offset_low: u32,
            length: usize,
        ) -> *mut c_void;
        fn UnmapViewOfFile(start: *const c_void) -> i32;
    }

    const FILE_FLAG_RANDOM_ACCESS: u32 = 0x1000_0000;
    const PAGE_READONLY: u32 = 0x02;
    const FILE_MAP_READ: u32 = 0x04;

    pub(super) fn open(path: &Path) -> io::Result<File> {
        OpenOptions::new()
            .read(true)
            .custom_flags(FILE_FLAG_RANDOM_ACCESS)
            .open(path)
    }

    pub(super) fn map(file: &File, len: usize) -> io::Result<NonNull<u8>> {
        // SAFETY: a read-only, unnamed mapping object of the whole open file.
        let mapping = unsafe {
            CreateFileMappingW(file.as_raw_handle(), null(), PAGE_READONLY, 0, 0, null())
        };
        if mapping.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: a view of `len` bytes, the file's length, of the object just
        // made. The view keeps the object alive, so its handle can be closed.
        let (start, error) = unsafe {
            let start = MapViewOfFile(mapping, FILE_MAP_READ, 0, 0, len);
            let error = io::Error::last_os_error();
            CloseHandle(mapping);
            (start, error)
        };
        NonNull::new(start.cast()).ok_or(error)
    }

    /// # Safety
    /// The range is one that `map` returned, with nothing using it any more.
    pub(super) unsafe fn unmap(start: NonNull<u8>, _len: usize) {
        // SAFETY: the caller's promise.
        unsafe { UnmapViewOfFile(start.as_ptr().cast()) };
    }
}
