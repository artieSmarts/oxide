//! Custom dynamic library loading module for Oxide browser.
//!
//! This module provides zero-dependency dynamic library loading functionality
//! equivalent to the `libloading` crate, supporting Windows, macOS, and Linux.

use crate::libc;
use std::ffi::{CString, OsStr};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::ptr::NonNull;

/// Errors that can occur during library loading operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibraryLoadingError {
    /// The library could not be found.
    LibraryNotFound(String),
    /// The library was found but could not be loaded.
    LoadingFailed(String),
    /// The requested symbol was not found in the library.
    SymbolNotFound(String),
    /// The library format is not supported on this platform.
    UnsupportedFormat,
    /// A generic error occurred.
    Other(String),
}

impl std::fmt::Display for LibraryLoadingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LibraryLoadingError::LibraryNotFound(name) => write!(f, "library not found: {}", name),
            LibraryLoadingError::LoadingFailed(name) => {
                write!(f, "failed to load library: {}", name)
            }
            LibraryLoadingError::SymbolNotFound(name) => write!(f, "symbol not found: {}", name),
            LibraryLoadingError::UnsupportedFormat => write!(f, "unsupported library format"),
            LibraryLoadingError::Other(msg) => write!(f, "error: {}", msg),
        }
    }
}

impl std::error::Error for LibraryLoadingError {}

/// Result type for library loading operations.
pub type Result<T> = std::result::Result<T, LibraryLoadingError>;

/// A dynamically loaded library.
///
/// This type represents a library that has been loaded into the current process.
/// The library will be unloaded when this struct is dropped.
pub struct Library {
    handle: *mut libc::c_void,
    path: CString,
}

unsafe impl Send for Library {}
unsafe impl Sync for Library {}

impl Library {
    /// Load a dynamic library from the given path.
    ///
    /// # Arguments
    ///
    /// * `path` - The path to the library to load.
    ///
    /// # Returns
    ///
    /// A `Result` containing the loaded library or an error.
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path_str = path.as_ref().to_str().ok_or_else(|| {
            LibraryLoadingError::LibraryNotFound(path.as_ref().to_string_lossy().into_owned())
        })?;

        let c_path = CString::new(path_str)
            .map_err(|e| LibraryLoadingError::LoadingFailed(e.to_string()))?;

        #[cfg(target_os = "linux")]
        {
            let handle = unsafe { libc::dlopen(c_path.as_ptr(), libc::RTLD_NOW) };
            if handle.is_null() {
                let err = unsafe { libc::dlerror() };
                let err_msg = if !err.is_null() {
                    let c_str = std::ffi::CStr::from_ptr(err);
                    c_str.to_string_lossy().into_owned()
                } else {
                    "unknown error".to_string()
                };
                return Err(LibraryLoadingError::LoadingFailed(err_msg));
            }
            Ok(Library {
                handle,
                path: c_path,
            })
        }

        #[cfg(target_os = "macos")]
        {
            let handle = unsafe { libc::dlopen(c_path.as_ptr(), libc::RTLD_NOW) };
            if handle.is_null() {
                let err = unsafe { libc::dlerror() };
                let err_msg = if !err.is_null() {
                    let c_str = std::ffi::CStr::from_ptr(err);
                    c_str.to_string_lossy().into_owned()
                } else {
                    "unknown error".to_string()
                };
                return Err(LibraryLoadingError::LoadingFailed(err_msg));
            }
            Ok(Library {
                handle,
                path: c_path,
            })
        }

        #[cfg(target_os = "windows")]
        {
            use std::os::windows::ffi::OsStrExt;
            let path_wide: Vec<u16> = path
                .as_ref()
                .as_os_str()
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();
            let handle = unsafe { libc::LoadLibraryW(path_wide.as_ptr()) };
            if handle.is_null() {
                let error = unsafe { libc::GetLastError() };
                return Err(LibraryLoadingError::LoadingFailed(format!(
                    "error code: {}",
                    error
                )));
            }
            Ok(Library {
                handle: handle as *mut _,
                path: c_path,
            })
        }

        #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
        {
            Err(LibraryLoadingError::UnsupportedFormat)
        }
    }

    /// Get a pointer to a symbol in this library.
    ///
    /// # Arguments
    ///
    /// * `name` - The name of the symbol to retrieve.
    ///
    /// # Returns
    ///
    /// A `Result` containing a function pointer to the symbol or an error.
    pub fn get<T>(&self, name: &[u8]) -> Result<Symbol<T>> {
        let c_name =
            CString::new(name).map_err(|e| LibraryLoadingError::SymbolNotFound(e.to_string()))?;

        let symbol = unsafe {
            #[cfg(target_os = "linux")]
            {
                libc::dlsym(self.handle, c_name.as_ptr())
            }
            #[cfg(target_os = "macos")]
            {
                libc::dlsym(self.handle, c_name.as_ptr())
            }
            #[cfg(target_os = "windows")]
            {
                libc::GetProcAddress(
                    self.handle as *mut _,
                    c_name.as_ptr() as *const u8 as *const i8,
                )
            }
            #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
            {
                std::ptr::null_mut()
            }
        };

        if symbol.is_null() {
            let err = unsafe { libc::dlerror() };
            let err_msg = if !err.is_null() {
                let c_str = std::ffi::CStr::from_ptr(err);
                c_str.to_string_lossy().into_owned()
            } else {
                format!("symbol '{}' not found", String::from_utf8_lossy(name))
            };
            Err(LibraryLoadingError::SymbolNotFound(err_msg))
        } else {
            Ok(Symbol(NonNull::new(symbol as *mut T)))
        }
    }

    /// Get the raw handle to the library.
    pub fn handle(&self) -> *mut libc::c_void {
        self.handle
    }
}

impl Drop for Library {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            #[cfg(target_os = "linux")]
            unsafe {
                libc::dlclose(self.handle);
            }
            #[cfg(target_os = "macos")]
            unsafe {
                libc::dlclose(self.handle);
            }
            #[cfg(target_os = "windows")]
            unsafe {
                libc::FreeLibrary(self.handle as *mut _);
            }
        }
    }
}

/// A loaded symbol from a library.
///
/// This struct represents a function pointer loaded from a dynamic library.
/// The lifetime `'static` reflects that the symbol is valid for the lifetime
/// of the library it was loaded from.
pub struct Symbol<T>(Option<NonNull<T>>);

impl<T> Symbol<T> {
    /// Convert this symbol to a function pointer.
    ///
    /// # Safety
    ///
    /// The caller must ensure that the symbol is valid and is used correctly.
    pub unsafe fn into_raw(self) -> *mut T {
        self.0.map(|p| p.as_ptr()).unwrap_or(std::ptr::null_mut())
    }

    /// Get a reference to the symbol.
    pub fn as_ref(&self) -> Option<&T> {
        self.0.as_ref().map(|p| unsafe { &*p.as_ptr() })
    }
}

impl<T> std::ops::Deref for Symbol<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        unsafe { &*self.0.expect("symbol not found").as_ptr() }
    }
}

/// Platform-specific type aliases for library loading.
///
/// On Unix-like systems, this uses `dlfcn.h`.
/// On Windows, this uses `winapi`.
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "freebsd"))]
pub mod os {
    use super::*;

    /// Load a library by name, searching in the system library paths.
    ///
    /// # Arguments
    ///
    /// * `name` - The name of the library to load (e.g., "libEGL.so.1").
    ///
    /// # Returns
    ///
    /// A `Result` containing the loaded library or an error.
    pub fn library_by_name(name: &str) -> Result<Library> {
        Library::new(name)
    }
}

#[cfg(target_os = "windows")]
pub mod os {
    use super::*;

    /// Load a library by name, searching in the system library paths.
    ///
    /// # Arguments
    ///
    /// * `name` - The name of the library to load (e.g., "user32.dll").
    ///
    /// # Returns
    ///
    /// A `Result` containing the loaded library or an error.
    pub fn library_by_name(name: &str) -> Result<Library> {
        Library::new(name)
    }
}

/// Utility function to convert a library loading error to a string.
pub fn error_string() -> String {
    unsafe {
        #[cfg(any(target_os = "linux", target_os = "macos", target_os = "freebsd"))]
        {
            let err = libc::dlerror();
            if err.is_null() {
                "no error".to_string()
            } else {
                let c_str = std::ffi::CStr::from_ptr(err);
                c_str.to_string_lossy().into_owned()
            }
        }

        #[cfg(target_os = "windows")]
        {
            let error = libc::GetLastError();
            let mut buffer: [u16; 256] = [0; 256];
            let len = libc::FormatMessageW(
                libc::FORMAT_MESSAGE_FROM_SYSTEM | libc::FORMAT_MESSAGE_IGNORE_INSERTS,
                std::ptr::null(),
                error,
                0,
                buffer.as_mut_ptr(),
                buffer.len() as u32,
                std::ptr::null(),
            );
            if len > 0 {
                let slice = &buffer[..len as usize];
                String::from_utf16_lossy(slice).trim_end().to_string()
            } else {
                format!("error code: {}", error)
            }
        }

        #[cfg(not(any(
            target_os = "linux",
            target_os = "macos",
            target_os = "freebsd",
            target_os = "windows"
        )))]
        {
            "unsupported platform".to_string()
        }
    }
}
