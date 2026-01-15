//! Minimal libc wrapper for Oxide zero-dependency project
//! Provides only the types and constants needed by Oxide modules

pub type c_char = i8;
pub type c_int = i32;
pub type c_uint = u32;
pub type c_long = isize;
pub type c_ulong = usize;
pub type socklen_t = u32;
pub type sa_family_t = u16;
pub type SOCKET = usize;
pub type c_void = ();
pub type DWORD = u32;
pub type LPCWSTR = *const u16;

pub const IPPROTO_IP: c_int = 0;
pub const IPPROTO_IPV6: c_int = 41;
pub const IP_MULTICAST_LOOP: c_int = 19;
pub const IP_MULTICAST_TTL: c_int = 21;
pub const IP_ADD_MEMBERSHIP: c_int = 12;

pub const INADDR_ANY: u32 = 0;

// dlopen/dlsym/dlclose constants
pub const RTLD_NOW: c_int = 2;
pub const RTLD_LAZY: c_int = 1;

// FormatMessage flags
pub const FORMAT_MESSAGE_FROM_SYSTEM: DWORD = 0x00001000;
pub const FORMAT_MESSAGE_IGNORE_INSERTS: DWORD = 0x00000200;

#[derive(Clone, Copy)]
pub struct in_addr {
    pub s_addr: u32,
}

#[derive(Clone, Copy)]
pub struct ip_mreq {
    pub imr_multiaddr: in_addr,
    pub imr_interface: in_addr,
}

pub fn setsockopt(
    _sockfd: c_int,
    _level: c_int,
    _optname: c_int,
    _optval: *const c_char,
    _optlen: socklen_t,
) -> c_int {
    0 // Success (stubbed for non-Unix platforms)
}

// Dynamic library loading functions (stubbed implementations)
#[cfg(unix)]
pub unsafe fn dlopen(_filename: *const c_char, _flags: c_int) -> *mut c_void {
    std::ptr::null_mut()
}

#[cfg(unix)]
pub unsafe fn dlsym(_handle: *mut c_void, _symbol: *const c_char) -> *mut c_void {
    std::ptr::null_mut()
}

#[cfg(unix)]
pub unsafe fn dlclose(_handle: *mut c_void) -> c_int {
    0
}

#[cfg(unix)]
pub unsafe fn dlerror() -> *const c_char {
    std::ptr::null()
}

// Windows-specific functions (stubbed)
#[cfg(windows)]
pub unsafe fn LoadLibraryW(_path: *const u16) -> *mut c_void {
    std::ptr::null_mut()
}

#[cfg(windows)]
pub unsafe fn GetLastError() -> DWORD {
    0
}

#[cfg(windows)]
pub unsafe fn FreeLibrary(_module: *mut c_void) -> c_int {
    0
}

#[cfg(windows)]
pub unsafe fn GetProcAddress(_module: *mut c_void, _proc_name: *const c_char) -> *mut c_void {
    std::ptr::null_mut()
}

#[cfg(windows)]
pub unsafe fn FormatMessageW(
    _flags: DWORD,
    _source: *mut c_void,
    _message_id: DWORD,
    _language_id: DWORD,
    _buffer: *mut u16,
    _size: DWORD,
    _arguments: *mut c_void,
) -> DWORD {
    0
}
