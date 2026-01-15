//! Custom platform abstraction layer
//! Replaces direct libc usage with cross-platform implementations

// Common types for cross-platform compatibility
pub type CInt = std::os::raw::c_int;
pub type CULong = std::os::raw::c_ulong;
pub type CVoid = std::os::raw::c_void;

/// Alias for CVoid to match expected imports
pub type c_void = CVoid;
pub type CChar = std::os::raw::c_char;
// V4L2 structures for camera support
#[derive(repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct v4l2_capability {
    pub driver: [std::os::raw::c_char; 16],
    pub card: [std::os::raw::c_char; 32],
    pub bus_info: [std::os::raw::c_char; 32],
    pub version: u32,
    pub capabilities: u32,
    pub device_caps: u32,
    pub reserved: [u32; 3],
}

#[derive(repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct v4l2_format {
    pub type_: u32,
    pub fmt: v4l2_format_fmt,
}

#[derive(repr(C)]
pub union v4l2_format_fmt {
    pub pix: v4l2_pix_format,
    pub pix_mp: v4l2_pix_format_mplane,
    pub win: v4l2_window,
    pub vbi: v4l2_vbi_format,
    pub sliced: v4l2_sliced_vbi_format,
    pub sdr: v4l2_sdr_format,
    pub meta: v4l2_meta_format,
    pub raw_data: [u8; 200],
}

impl std::fmt::Debug for v4l2_format_fmt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("v4l2_format_fmt").finish()
    }
}

impl Copy for v4l2_format_fmt {}
impl Clone for v4l2_format_fmt {
    fn clone(&self) -> Self {
        // SAFETY: All union fields are Copy types
        *self
    }
}

#[derive(repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct v4l2_pix_format {
    pub width: u32,
    pub height: u32,
    pub pixelformat: u32,
    pub field: u32,
    pub bytesperline: u32,
    pub sizeimage: u32,
    pub colorspace: u32,
    pub priv_: u32,
    pub flags: u32,
    pub ycbcr_enc: u32,
    pub quantization: u32,
    pub xfer_func: u32,
}

#[derive(repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct v4l2_pix_format_mplane {
    pub width: u32,
    pub height: u32,
    pub pixelformat: u32,
    pub field: u32,
    pub colorspace: u32,
    pub plane_fmt: [v4l2_plane_pix_format; 8],
    pub num_planes: u8,
    pub flags: u32,
    pub ycbcr_enc: u32,
    pub quantization: u32,
    pub xfer_func: u32,
}

#[derive(repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct v4l2_plane_pix_format {
    pub sizeimage: u32,
    pub bytesperline: u32,
    pub reserved: [u16; 6],
}

#[derive(repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct v4l2_window {
    pub w: v4l2_rect,
    pub field: u32,
    pub chromakey: u32,
    pub clips: *mut v4l2_clip,
    pub clipcount: u32,
    pub bitmap: *mut std::os::raw::c_void,
    pub global_alpha: u8,
}

#[derive(repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct v4l2_rect {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct v4l2_clip {
    pub c: v4l2_rect,
    pub next: *mut v4l2_clip,
}

#[derive(repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct v4l2_vbi_format {
    pub sampling_rate: u32,
    pub offset: u32,
    pub samples_per_line: u32,
    pub sample_format: u32,
    pub start: [i32; 2],
    pub count: [u32; 2],
    pub flags: u32,
    pub reserved: [u32; 2],
}

#[derive(repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct v4l2_sliced_vbi_format {
    pub service_set: u16,
    pub service_lines: [[u16; 24]; 2],
    pub io_size: u32,
    pub reserved: [u32; 2],
}

#[derive(repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct v4l2_sdr_format {
    pub pixelformat: u32,
    pub buffersize: u32,
    pub reserved: [u32; 24],
}

#[derive(repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct v4l2_meta_format {
    pub dataformat: u32,
    pub buffersize: u32,
}

#[derive(repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct v4l2_requestbuffers {
    pub count: u32,
    pub type_: u32,
    pub memory: u32,
    pub capabilities: u32,
    pub flags: u32,
    pub reserved: [u32; 1],
}

#[derive(repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct v4l2_buffer {
    pub index: u32,
    pub type_: u32,
    pub bytesused: u32,
    pub flags: u32,
    pub field: u32,
    pub timestamp: v4l2_timeval,
    pub timecode: v4l2_timecode,
    pub sequence: u32,
    pub memory: u32,
    pub m: v4l2_buffer_m,
    pub length: u32,
    pub reserved2: u32,
    pub request_fd: i32,
}

#[derive(repr(C)]
pub union v4l2_buffer_m {
    pub offset: u32,
    pub userptr: *mut std::os::raw::c_ulong,
    pub planes: *mut v4l2_plane,
    pub fd: i32,
}

impl Copy for v4l2_buffer_m {}
impl Clone for v4l2_buffer_m {
    fn clone(&self) -> Self {
        *self
    }
}

impl std::fmt::Debug for v4l2_buffer_m {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("v4l2_buffer_m").finish()
    }
}

#[derive(repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct v4l2_plane {
    pub bytesused: u32,
    pub length: u32,
    pub m: v4l2_plane_m,
    pub data_offset: u32,
    pub reserved: [u32; 11],
}

#[derive(repr(C)]
pub union v4l2_plane_m {
    pub mem_offset: u32,
    pub userptr: *mut std::os::raw::c_ulong,
    pub fd: i32,
}

impl Copy for v4l2_plane_m {}
impl Clone for v4l2_plane_m {
    fn clone(&self) -> Self {
        *self
    }
}

impl std::fmt::Debug for v4l2_plane_m {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("v4l2_plane_m").finish()
    }
}

#[derive(repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct v4l2_timeval {
    pub tv_sec: i64,
    pub tv_usec: i64,
}

#[derive(repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct v4l2_timecode {
    pub type_: u32,
    pub flags: u32,
    pub frames: u8,
    pub seconds: u8,
    pub minutes: u8,
    pub hours: u8,
    pub userbits: [u8; 4],
}
pub type CLong = std::os::raw::c_long;

/// Time-related types (equivalent to libc::timeval)
#[derive(repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct Timeval {
    pub tv_sec: CLong,
    pub tv_usec: CLong,
}

// Memory mapping constants (simplified)
pub const MAP_SHARED: CInt = 1;
pub const MAP_ANONYMOUS: CInt = 0x20;
pub const PROT_READ: CInt = 1;
pub const PROT_WRITE: CInt = 2;
pub const MAP_FAILED: *mut CVoid = (-1isize) as *mut CVoid;

/// Result type for platform operations
pub type PlatformResult<T> = Result<T, PlatformError>;

/// Platform abstraction
#[derive(Debug)]
pub struct Platform {
    _private: (),
}

impl Platform {
    pub fn new() -> Self {
        Self { _private: () }
    }

    pub fn detect() -> PlatformResult<Self> {
        Ok(Self::new())
    }

    pub fn name(&self) -> &str {
        "Custom Platform"
    }
}

/// Platform-specific error
#[derive(Debug)]
pub enum PlatformError {
    SyscallFailed(String),
    MemoryMappingFailed(String),
    UnsupportedOperation(String),
}

impl std::fmt::Display for PlatformError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PlatformError::SyscallFailed(msg) => write!(f, "Syscall failed: {}", msg),
            PlatformError::MemoryMappingFailed(msg) => write!(f, "Memory mapping failed: {}", msg),
            PlatformError::UnsupportedOperation(msg) => write!(f, "Unsupported operation: {}", msg),
        }
    }
}

/// Platform events for UI handling
#[derive(Debug, Clone)]
pub enum PlatformEvent {
    WindowClose,
    MouseMove(f32, f32),
    MouseClick(u32, f32, f32), // button, x, y
    KeyPress(u32),             // key code
    WindowResize(u32, u32),    // width, height
}
impl std::error::Error for PlatformError {}

// ioctl macros (equivalent to nix macros)
#[macro_export]
macro_rules! ioctl_readwrite {
    ($name:ident, $type_char:expr, $nr:expr, $data_type:ty) => {
        unsafe fn $name(
            fd: std::os::unix::io::RawFd,
            data: *mut $data_type,
        ) -> std::io::Result<()> {
            let ioctl_num = (($type_char as u32) << 8) | ($nr as u32) | (2 << 30); // IOC_READ | IOC_WRITE
            let res = unsafe {
                $crate::custom_platform::platform_ioctl(
                    fd as $crate::custom_platform::CInt,
                    ioctl_num as $crate::custom_platform::CULong,
                    data as *mut $crate::custom_platform::CVoid,
                )
            };
            if res == -1 {
                Err(std::io::Error::last_os_error())
            } else {
                Ok(())
            }
        }
    };
}

#[macro_export]
macro_rules! ioctl_write_ptr {
    ($name:ident, $type_char:expr, $nr:expr, $data_type:ty) => {
        unsafe fn $name(
            fd: std::os::unix::io::RawFd,
            data: *const $data_type,
        ) -> std::io::Result<()> {
            let ioctl_num = (($type_char as u32) << 8) | ($nr as u32) | (1 << 30); // IOC_WRITE
            let res = unsafe {
                $crate::custom_platform::platform_ioctl(
                    fd as $crate::custom_platform::CInt,
                    ioctl_num as $crate::custom_platform::CULong,
                    data as *mut $crate::custom_platform::CVoid,
                )
            };
            if res == -1 {
                Err(std::io::Error::last_os_error())
            } else {
                Ok(())
            }
        }
    };
}

// File operation constants (equivalent to nix::fcntl)
pub const O_RDWR: CInt = 0x2;
pub const O_CREAT: CInt = 0x40;
pub const O_TRUNC: CInt = 0x200;

// File mode constants (equivalent to nix::sys::stat)
pub const S_IRUSR: std::os::raw::c_uint = 0o400;
pub const S_IWUSR: std::os::raw::c_uint = 0o200;
pub const S_IRGRP: std::os::raw::c_uint = 0o040;
pub const S_IROTH: std::os::raw::c_uint = 0o004;

// Clone flags (equivalent to nix::sched::CloneFlags)
pub const CLONE_NEWUSER: CInt = 0x10000000;
pub const CLONE_NEWNS: CInt = 0x20000;
pub const CLONE_NEWPID: CInt = 0x20000000;
pub const CLONE_NEWNET: CInt = 0x40000000;

// Mount flags (equivalent to nix::mount::MsFlags)
pub const MS_PRIVATE: CULong = 1 << 18;
pub const MS_REC: CULong = 1 << 19;
pub const MS_BIND: CULong = 1 << 12;
pub const MS_RDONLY: CULong = 1 << 0;
pub const MS_NOSUID: CULong = 1 << 1;
pub const MS_NODEV: CULong = 1 << 2;

// Process types (equivalent to nix types)
#[derive(Debug, Clone, Copy)]
pub enum ForkResult {
    Parent { child: Pid },
    Child,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pid(pub i32);

impl Pid {
    pub unsafe fn as_raw(&self) -> i32 {
        self.0
    }

    pub unsafe fn from_raw(pid: i32) -> Self {
        Self(pid)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Uid(pub u32);

impl Uid {
    pub unsafe fn current() -> Self {
        unsafe {
            let uid = platform_getuid();
            Self(uid as u32)
        }
    }

    pub unsafe fn as_raw(&self) -> u32 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gid(pub u32);

impl Gid {
    pub unsafe fn current() -> Self {
        unsafe {
            let gid = platform_getgid();
            Self(gid as u32)
        }
    }

    pub unsafe fn as_raw(&self) -> u32 {
        self.0
    }
}

// CloneFlags equivalent
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CloneFlags(pub CInt);

impl CloneFlags {
    pub const CLONE_NEWUSER: CloneFlags = CloneFlags(0x10000000);
    pub const CLONE_NEWNS: CloneFlags = CloneFlags(0x20000);
    pub const CLONE_NEWPID: CloneFlags = CloneFlags(0x20000000);
    pub const CLONE_NEWNET: CloneFlags = CloneFlags(0x40000000);

    pub unsafe fn empty() -> Self {
        Self(0)
    }

    pub unsafe fn bits(&self) -> CInt {
        self.0
    }
}

impl std::ops::BitOr for CloneFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl CloneFlags {
    pub unsafe fn is_empty(&self) -> bool {
        self.0 == 0
    }
}

// MsFlags equivalent
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MsFlags(pub CULong);

impl MsFlags {
    pub const MS_PRIVATE: MsFlags = MsFlags(1 << 18);
    pub const MS_REC: MsFlags = MsFlags(1 << 19);
    pub const MS_BIND: MsFlags = MsFlags(1 << 12);
    pub const MS_RDONLY: MsFlags = MsFlags(1 << 0);
    pub const MS_NOSUID: MsFlags = MsFlags(1 << 1);
    pub const MS_NODEV: MsFlags = MsFlags(1 << 2);

    pub unsafe fn bits(&self) -> CULong {
        self.0
    }
}

impl std::ops::BitOr for MsFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl MsFlags {
    pub unsafe fn is_empty(&self) -> bool {
        self.0 == 0
    }
}

// OFlag equivalent
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OFlag(pub CInt);

impl OFlag {
    pub const O_RDWR: OFlag = OFlag(0x2);
    pub const O_CREAT: OFlag = OFlag(0x40);
    pub const O_TRUNC: OFlag = OFlag(0x200);

    pub unsafe fn bits(&self) -> CInt {
        self.0
    }
}

impl std::ops::BitOr for OFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

// Mode equivalent
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mode(pub std::os::raw::c_uint);

impl Mode {
    pub unsafe fn empty() -> Self {
        Self(0)
    }

    pub unsafe fn bits(&self) -> std::os::raw::c_uint {
        self.0
    }
}

// Cross-platform memory management utilities
pub struct MemoryMappedRegion {
    ptr: *mut CVoid,
    size: usize,
}

impl MemoryMappedRegion {
    pub unsafe fn new(size: usize) -> PlatformResult<Self> {
        let ptr = unsafe {
            platform_mmap(
                std::ptr::null_mut(),
                size,
                PROT_READ | PROT_WRITE,
                MAP_SHARED | MAP_ANONYMOUS,
                -1,
                0,
            )
        };

        if ptr == MAP_FAILED {
            return Err(PlatformError::MemoryMappingFailed(
                "Failed to map memory".to_string(),
            ));
        }

        Ok(Self { ptr, size })
    }

    pub unsafe fn as_ptr(&self) -> *mut CVoid {
        self.ptr
    }

    pub unsafe fn size(&self) -> usize {
        self.size
    }

    pub unsafe fn lock(&self) -> PlatformResult<()> {
        let result = unsafe { platform_mlock(self.ptr, self.size) };
        if result != 0 {
            return Err(PlatformError::MemoryMappingFailed(
                "Failed to lock memory".to_string(),
            ));
        }
        Ok(())
    }

    pub unsafe fn unlock(&self) -> PlatformResult<()> {
        let result = unsafe { platform_munlock(self.ptr, self.size) };
        if result != 0 {
            return Err(PlatformError::MemoryMappingFailed(
                "Failed to unlock memory".to_string(),
            ));
        }
        Ok(())
    }
}

impl Drop for MemoryMappedRegion {
    fn drop(&mut self) {
        unsafe {
            platform_munmap(self.ptr, self.size);
        }
    }
}

// Platform-specific implementations

#[cfg(unix)]
mod unix_impl {
    use super::*;

    pub unsafe fn platform_mmap(
        addr: *mut CVoid,
        length: usize,
        prot: CInt,
        flags: CInt,
        fd: CInt,
        offset: i64,
    ) -> *mut CVoid {
        unsafe extern "C" {
            unsafe fn mmap(
                addr: *mut CVoid,
                length: usize,
                prot: CInt,
                flags: CInt,
                fd: CInt,
                offset: i64,
            ) -> *mut CVoid;
        }
        unsafe { mmap(addr, length, prot, flags, fd, offset) }
    }

    pub unsafe fn platform_munmap(addr: *mut CVoid, length: usize) -> CInt {
        unsafe extern "C" {
            unsafe fn munmap(addr: *mut CVoid, length: usize) -> CInt;
        }
        unsafe { munmap(addr, length) }
    }

    pub unsafe fn platform_mlock(addr: *const CVoid, length: usize) -> CInt {
        unsafe extern "C" {
            unsafe fn mlock(addr: *const CVoid, length: usize) -> CInt;
        }
        unsafe { mlock(addr, length) }
    }

    pub unsafe fn platform_munlock(addr: *const CVoid, length: usize) -> CInt {
        unsafe extern "C" {
            unsafe fn munlock(addr: *const CVoid, length: usize) -> CInt;
        }
        unsafe { munlock(addr, length) }
    }

    pub unsafe fn platform_prctl(
        option: CInt,
        arg1: CULong,
        arg2: CULong,
        arg3: CULong,
        arg4: CULong,
    ) -> CInt {
        unsafe extern "C" {
            unsafe fn prctl(
                option: CInt,
                arg1: CULong,
                arg2: CULong,
                arg3: CULong,
                arg4: CULong,
            ) -> CInt;
        }
        unsafe { prctl(option, arg1, arg2, arg3, arg4) }
    }

    pub unsafe fn platform_seccomp(operation: CInt, flags: CInt, args: *const CVoid) -> CInt {
        unsafe extern "C" {
            unsafe fn seccomp(operation: CInt, flags: CInt, args: *const CVoid) -> CInt;
        }
        unsafe { seccomp(operation, flags, args) }
    }

    // ioctl support
    pub unsafe fn platform_ioctl(fd: CInt, request: CULong, arg: *mut CVoid) -> CInt {
        unsafe extern "C" {
            unsafe fn ioctl(fd: CInt, request: CULong, arg: *mut CVoid) -> CInt;
        }
        unsafe { ioctl(fd, request, arg) }
    }

    // fcntl/open support
    pub unsafe fn platform_open(
        path: *const std::os::raw::c_char,
        flags: CInt,
        mode: std::os::raw::c_uint,
    ) -> CInt {
        unsafe extern "C" {
            unsafe fn open(
                path: *const std::os::raw::c_char,
                flags: CInt,
                mode: std::os::raw::c_uint,
            ) -> CInt;
        }
        unsafe { open(path, flags, mode) }
    }

    pub unsafe fn platform_close(fd: CInt) -> CInt {
        unsafe extern "C" {
            unsafe fn close(fd: CInt) -> CInt;
        }
        unsafe { close(fd) }
    }

    // Process management functions
    pub unsafe fn platform_fork() -> CInt {
        unsafe extern "C" {
            unsafe fn fork() -> CInt;
        }
        unsafe { fork() }
    }

    pub unsafe fn platform_getpid() -> CInt {
        unsafe extern "C" {
            unsafe fn getpid() -> CInt;
        }
        unsafe { getpid() }
    }

    pub unsafe fn platform_getuid() -> CInt {
        unsafe extern "C" {
            unsafe fn getuid() -> CInt;
        }
        unsafe { getuid() }
    }

    pub unsafe fn platform_getgid() -> CInt {
        unsafe extern "C" {
            unsafe fn getgid() -> CInt;
        }
        unsafe { getgid() }
    }

    pub unsafe fn platform_setresuid(
        ruid: std::os::raw::c_uint,
        euid: std::os::raw::c_uint,
        suid: std::os::raw::c_uint,
    ) -> CInt {
        unsafe extern "C" {
            unsafe fn setresuid(
                ruid: std::os::raw::c_uint,
                euid: std::os::raw::c_uint,
                suid: std::os::raw::c_uint,
            ) -> CInt;
        }
        unsafe { setresuid(ruid, euid, suid) }
    }

    pub unsafe fn platform_setresgid(
        rgid: std::os::raw::c_uint,
        egid: std::os::raw::c_uint,
        sgid: std::os::raw::c_uint,
    ) -> CInt {
        unsafe extern "C" {
            unsafe fn setresgid(
                rgid: std::os::raw::c_uint,
                egid: std::os::raw::c_uint,
                sgid: std::os::raw::c_uint,
            ) -> CInt;
        }
        unsafe { setresgid(rgid, egid, sgid) }
    }

    // Namespace functions
    pub unsafe fn platform_unshare(flags: CInt) -> CInt {
        unsafe extern "C" {
            unsafe fn unshare(flags: CInt) -> CInt;
        }
        unsafe { unshare(flags) }
    }

    // Mount functions
    pub unsafe fn platform_mount(
        source: *const std::os::raw::c_char,
        target: *const std::os::raw::c_char,
        filesystemtype: *const std::os::raw::c_char,
        flags: CULong,
        data: *const std::os::raw::c_void,
    ) -> CInt {
        unsafe extern "C" {
            unsafe fn mount(
                source: *const std::os::raw::c_char,
                target: *const std::os::raw::c_char,
                filesystemtype: *const std::os::raw::c_char,
                flags: CULong,
                data: *const std::os::raw::c_void,
            ) -> CInt;
        }
        unsafe { mount(source, target, filesystemtype, flags, data) }
    }

    #[cfg(target_os = "macos")]
    pub unsafe fn platform_sandbox_init(
        profile: *const std::os::raw::c_char,
        flags: u32,
        errorbuf: *mut std::os::raw::c_char,
    ) -> CInt {
        unsafe extern "C" {
            unsafe fn sandbox_init(
                profile: *const std::os::raw::c_char,
                flags: u32,
                errorbuf: *mut std::os::raw::c_char,
            ) -> CInt;
        }
        unsafe { sandbox_init(profile, flags, errorbuf) }
    }
}

#[cfg(windows)]
mod windows_impl {
    use super::*;

    pub unsafe fn platform_mmap(
        _addr: *mut CVoid,
        length: usize,
        _prot: CInt,
        _flags: CInt,
        _fd: CInt,
        _offset: i64,
    ) -> *mut CVoid {
        unsafe extern "C" {
            unsafe fn VirtualAlloc(
                lpAddress: *mut CVoid,
                dwSize: usize,
                flAllocationType: u32,
                flProtect: u32,
            ) -> *mut CVoid;
        }
        const MEM_COMMIT: u32 = 0x1000;
        const MEM_RESERVE: u32 = 0x2000;
        const PAGE_READWRITE: u32 = 0x04;
        VirtualAlloc(
            std::ptr::null_mut(),
            length,
            MEM_COMMIT | MEM_RESERVE,
            PAGE_READWRITE,
        )
    }

    pub unsafe fn platform_munmap(addr: *mut CVoid, _length: usize) -> CInt {
        unsafe extern "C" {
            unsafe fn VirtualFree(lpAddress: *mut CVoid, dwSize: usize, dwFreeType: u32) -> i32;
        }
        const MEM_RELEASE: u32 = 0x8000;
        if VirtualFree(addr, 0, MEM_RELEASE) != 0 {
            0
        } else {
            -1
        }
    }

    pub unsafe fn platform_mlock(_addr: *const CVoid, _length: usize) -> CInt {
        0 // Not supported on Windows user space
    }

    pub unsafe fn platform_munlock(_addr: *const CVoid, _length: usize) -> CInt {
        0 // Not supported on Windows user space
    }

    pub unsafe fn platform_prctl(
        _option: CInt,
        _arg1: CULong,
        _arg2: CULong,
        _arg3: CULong,
        _arg4: CULong,
    ) -> CInt {
        -1 // Not supported on Windows
    }

    pub unsafe fn platform_seccomp(_operation: CInt, _flags: CInt, _args: *const CVoid) -> CInt {
        -1 // Not supported on Windows
    }

    pub unsafe fn platform_ioctl(_fd: CInt, _request: CULong, _arg: *mut CVoid) -> CInt {
        -1 // Not supported on Windows
    }

    pub unsafe fn platform_open(
        path: *const std::os::raw::c_char,
        flags: CInt,
        mode: std::os::raw::c_uint,
    ) -> CInt {
        use winapi::um::fileapi::{CreateFileA, GENERIC_READ, GENERIC_WRITE, OPEN_EXISTING, CREATE_ALWAYS};
        use winapi::um::winbase::FILE_FLAG_BACKUP_SEMANTICS;
        use winapi::um::winnt::{FILE_SHARE_READ, FILE_SHARE_WRITE, FILE_ATTRIBUTE_NORMAL};
        
        if path.is_null() {
            return -1;
        }
        
        let path_str = std::ffi::CStr::from_ptr(path).to_string_lossy();
        let desired_access = if (flags & crate::custom_platform::O_RDWR) != 0 {
            GENERIC_READ | GENERIC_WRITE
        } else if (flags & crate::custom_platform::O_CREAT) != 0 {
            GENERIC_WRITE
        } else {
            GENERIC_READ
        };
        
        let creation_disposition = if (flags & crate::custom_platform::O_CREAT) != 0 {
            CREATE_ALWAYS
        } else {
            OPEN_EXISTING
        };
        
        let file_handle = unsafe {
            CreateFileA(
                path_str.as_ptr(),
                desired_access,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null_mut(),
                creation_disposition,
                FILE_ATTRIBUTE_NORMAL,
                std::ptr::null_mut(),
            )
        };
        
        if file_handle.is_null() {
            -1
        } else {
            file_handle as CInt
        }
    }

    pub unsafe fn platform_close(_fd: CInt) -> CInt {
        -1 // Simplified
    }

    pub unsafe fn platform_fork() -> CInt {
        -1 // Not supported on Windows
    }

    pub unsafe fn platform_getpid() -> CInt {
        unsafe extern "C" {
            unsafe fn GetCurrentProcessId() -> u32;
        }
        GetCurrentProcessId() as CInt
    }

    pub unsafe fn platform_getuid() -> CInt {
        0 // Not applicable on Windows
    }

    pub unsafe fn platform_getgid() -> CInt {
        0 // Not applicable on Windows
    }

    pub unsafe fn platform_setresuid(
        _ruid: std::os::raw::c_uint,
        _euid: std::os::raw::c_uint,
        _suid: std::os::raw::c_uint,
    ) -> CInt {
        -1 // Not supported on Windows
    }

    pub unsafe fn platform_setresgid(
        _rgid: std::os::raw::c_uint,
        _egid: std::os::raw::c_uint,
        _sgid: std::os::raw::c_uint,
    ) -> CInt {
        -1 // Not supported on Windows
    }

    pub unsafe fn platform_unshare(_flags: CInt) -> CInt {
        -1 // Not supported on Windows
    }

    pub unsafe fn platform_mount(
        _source: *const std::os::raw::c_char,
        _target: *const std::os::raw::c_char,
        _filesystemtype: *const std::os::raw::c_char,
        _flags: CULong,
        _data: *const std::os::raw::c_void,
    ) -> CInt {
        -1 // Not supported on Windows
    }
}

// Re-export platform functions based on target OS
#[cfg(unix)]
pub use unix_impl::*;
#[cfg(windows)]
pub use windows_impl::*;

// Platform constants (simplified)
pub const PR_SET_SECCOMP: CInt = 22;
pub const PR_SET_NO_NEW_PRIVS: CInt = 38;
pub const SECCOMP_SET_MODE_STRICT: CInt = 0;
pub const SECCOMP_SET_MODE_FILTER: CInt = 1;

// Convenience functions for nix compatibility
pub mod fcntl {
    use super::*;

    pub fn open<P: AsRef<std::path::Path>>(
        path: P,
        oflag: super::OFlag,
        mode: super::Mode,
    ) -> std::io::Result<std::os::unix::io::RawFd> {
        let path_str = std::ffi::CString::new(path.as_ref().to_string_lossy().as_bytes())?;
        let fd = unsafe { platform_open(path_str.as_ptr(), oflag.bits(), mode.bits()) };
        if fd == -1 {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(fd as std::os::unix::io::RawFd)
        }
    }

    pub mod OFlag {
        use super::super::*;
        pub const O_RDWR: OFlag = OFlag(0x2);
    }
}

pub mod sys {
    pub mod stat {
        use super::super::*;
        pub mod Mode {
            use super::super::super::*;
            pub fn empty() -> Mode {
                unsafe { Mode::empty() }
            }
        }
    }
}

pub mod unistd {
    use super::*;

    pub unsafe fn close(fd: std::os::unix::io::RawFd) -> std::io::Result<()> {
        let res = unsafe { platform_close(fd as CInt) };
        if res == -1 {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    pub unsafe fn fork() -> std::io::Result<ForkResult> {
        let pid = unsafe { platform_fork() };
        if pid == -1 {
            Err(std::io::Error::last_os_error())
        } else if pid == 0 {
            Ok(ForkResult::Child)
        } else {
            Ok(ForkResult::Parent { child: Pid(pid) })
        }
    }

    pub unsafe fn getpid() -> Pid {
        Pid(platform_getpid())
    }

    pub unsafe fn setresuid(ruid: Uid, euid: Uid, suid: Uid) -> std::io::Result<()> {
        let res = unsafe { platform_setresuid(ruid.as_raw(), euid.as_raw(), suid.as_raw()) };
        if res == -1 {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    pub unsafe fn setresgid(rgid: Gid, egid: Gid, sgid: Gid) -> std::io::Result<()> {
        let res = unsafe { platform_setresgid(rgid.as_raw(), egid.as_raw(), sgid.as_raw()) };
        if res == -1 {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(())
        }
    }
}

pub mod sched {
    use super::*;

    pub unsafe fn unshare(flags: super::CloneFlags) -> std::io::Result<()> {
        let res = unsafe { platform_unshare(flags.bits()) };
        if res == -1 {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    pub mod CloneFlags {
        use super::super::*;
        // Use literal values instead of calling bits() in const context
        pub const CLONE_NEWUSER: CloneFlags = CloneFlags(0x10000000);
        pub const CLONE_NEWNS: CloneFlags = CloneFlags(0x00020000);
        pub const CLONE_NEWPID: CloneFlags = CloneFlags(0x20000000);
        pub const CLONE_NEWNET: CloneFlags = CloneFlags(0x40000000);
    }
}

pub mod mount {
    use super::*;

    pub fn mount<
        P1: AsRef<std::path::Path>,
        P2: AsRef<std::path::Path>,
        P3: AsRef<std::path::Path>,
    >(
        source: Option<P1>,
        target: P2,
        filesystemtype: Option<P3>,
        flags: super::MsFlags,
        data: Option<&str>,
    ) -> std::io::Result<()> {
        let source_cstr = source
            .map(|p| std::ffi::CString::new(p.as_ref().to_string_lossy().as_bytes()).unwrap());
        let target_cstr = std::ffi::CString::new(target.as_ref().to_string_lossy().as_bytes())?;
        let fstype_cstr = filesystemtype
            .map(|p| std::ffi::CString::new(p.as_ref().to_string_lossy().as_bytes()).unwrap());
        let data_cstr = data.map(|d| std::ffi::CString::new(d).unwrap());

        let source_ptr = source_cstr
            .as_ref()
            .map(|c| c.as_ptr())
            .unwrap_or(std::ptr::null());
        let fstype_ptr = fstype_cstr
            .as_ref()
            .map(|c| c.as_ptr())
            .unwrap_or(std::ptr::null());
        let data_ptr = data_cstr
            .as_ref()
            .map(|c| c.as_ptr())
            .unwrap_or(std::ptr::null());

        let res = unsafe {
            platform_mount(
                source_ptr,
                target_cstr.as_ptr(),
                fstype_ptr,
                flags.bits(),
                data_ptr as *const CVoid,
            )
        };

        if res == -1 {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    pub mod MsFlags {
        use super::super::*;
        // Use literal values instead of calling bits() in const context
        pub const MS_PRIVATE: MsFlags = MsFlags(1 << 18);
        pub const MS_REC: MsFlags = MsFlags(16384);
        pub const MS_BIND: MsFlags = MsFlags(4096);
        pub const MS_RDONLY: MsFlags = MsFlags(1);
        pub const MS_NOSUID: MsFlags = MsFlags(2);
        pub const MS_NODEV: MsFlags = MsFlags(4);
    }
}
// Public memory mapping functions (equivalent to libc mmap/munmap)
pub unsafe fn mmap(
    addr: *mut CVoid,
    length: usize,
    prot: CInt,
    flags: CInt,
    fd: CInt,
    offset: i64,
) -> *mut CVoid {
    platform_mmap(addr, length, prot, flags, fd, offset)
}

pub unsafe fn munmap(addr: *mut CVoid, length: usize) -> CInt {
    unsafe { platform_munmap(addr, length) }
}
// V4L2 ioctl functions for camera support
ioctl_readwrite!(vidioc_querycap, b'V', 0, v4l2_capability);
ioctl_write_ptr!(vidioc_s_fmt, b'V', 5, v4l2_format);
ioctl_write_ptr!(vidioc_reqbufs, b'V', 8, v4l2_requestbuffers);
ioctl_readwrite!(vidioc_querybuf, b'V', 9, v4l2_buffer);
ioctl_write_ptr!(vidioc_qbuf, b'V', 15, v4l2_buffer);
ioctl_write_ptr!(vidioc_streamon, b'V', 18, u32);
ioctl_readwrite!(vidioc_dqbuf, b'V', 17, v4l2_buffer);
ioctl_write_ptr!(vidioc_streamoff, b'V', 19, u32);
