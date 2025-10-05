use nix::ioctl_readwrite;
use nix::ioctl_write_ptr;
use nix::ioctl_read;
use std::ffi::CString;
use std::os::unix::io::RawFd;
use std::ptr;
use libc::{c_void, mmap, munmap, MAP_SHARED, PROT_READ, PROT_WRITE, MAP_FAILED};

const VIDIOC_QUERYCAP: u32 = 0x80685600;
const VIDIOC_S_FMT: u32 = 0xc0d05605;
const VIDIOC_REQBUFS: u32 = 0xc0145608;
const VIDIOC_QUERYBUF: u32 = 0xc0445609;
const VIDIOC_QBUF: u32 = 0xc044560f;
const VIDIOC_DQBUF: u32 = 0xc0445611;
const VIDIOC_STREAMON: u32 = 0x40045612;
const VIDIOC_STREAMOFF: u32 = 0x40045613;

#[repr(C)]
#[derive(Debug, Clone)]
pub struct Config {
    pub interval: (u32, u32),
    pub resolution: (u32, u32),
    pub format: [u8; 4],
}

impl Default for Config {
    fn default() -> Self {
        Self {
            interval: (1, 30),
            resolution: (640, 480),
            format: *b"MJPG",
        }
    }
}

#[repr(C)]
struct v4l2_capability {
    driver: [u8; 16],
    card: [u8; 32],
    bus_info: [u8; 32],
    version: u32,
    capabilities: u32,
    device_caps: u32,
    reserved: [u32; 3],
}

#[repr(C)]
struct v4l2_format {
    type_: u32,
    fmt: v4l2_pix_format,
}

#[repr(C)]
struct v4l2_pix_format {
    width: u32,
    height: u32,
    pixelformat: u32,
    field: u32,
    bytesperline: u32,
    sizeimage: u32,
    colorspace: u32,
    priv_: u32,
}

#[repr(C)]
struct v4l2_requestbuffers {
    count: u32,
    type_: u32,
    memory: u32,
    reserved: [u32; 2],
}

#[repr(C)]
struct v4l2_buffer {
    index: u32,
    type_: u32,
    bytesused: u32,
    flags: u32,
    field: u32,
    timestamp: libc::timeval,
    timecode: v4l2_timecode,
    sequence: u32,
    memory: u32,
    m: v4l2_buffer_union,
    length: u32,
    reserved2: u32,
    reserved: u32,
}

#[repr(C)]
union v4l2_buffer_union {
    offset: u32,
    userptr: libc::c_ulong,
    planes: *mut v4l2_plane,
    fd: i32,
}

#[repr(C)]
struct v4l2_plane {
    bytesused: u32,
    length: u32,
    m: v4l2_plane_union,
    data_offset: u32,
    reserved: [u32; 11],
}

#[repr(C)]
union v4l2_plane_union {
    mem_offset: u32,
    userptr: libc::c_ulong,
    fd: i32,
}

#[repr(C)]
struct v4l2_timecode {
    type_: u32,
    flags: u32,
    frames: u8,
    seconds: u8,
    minutes: u8,
    hours: u8,
    userbits: [u8; 4],
}

pub struct Buffer {
    ptr: *mut u8,
    len: usize,
}

impl Buffer {
    pub fn as_slice(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        unsafe {
            munmap(self.ptr as *mut c_void, self.len);
        }
    }
}

pub struct Camera {
    fd: RawFd,
    buffers: Vec<Buffer>,
    width: u32,
    height: u32,
}

impl Camera {
    pub fn new(device: &str) -> Result<Self, String> {
        let fd = nix::fcntl::open(device, nix::fcntl::OFlag::O_RDWR, nix::sys::stat::Mode::empty())
            .map_err(|e| format!("Failed to open device: {:?}", e))?;

        // Query capabilities
        let mut cap = v4l2_capability {
            driver: [0; 16],
            card: [0; 32],
            bus_info: [0; 32],
            version: 0,
            capabilities: 0,
            device_caps: 0,
            reserved: [0; 3],
        };
        unsafe {
            ioctl_readwrite!(vidioc_querycap, b'V', 0, v4l2_capability);
            vidioc_querycap(fd, &mut cap as *mut _).map_err(|e| format!("Query cap failed: {:?}", e))?;
        }

        Ok(Self {
            fd,
            buffers: Vec::new(),
            width: 0,
            height: 0,
        })
    }

    pub fn start(&mut self, config: &Config) -> Result<(), String> {
        // Set format
        let pix = v4l2_pix_format {
            width: config.resolution.0,
            height: config.resolution.1,
            pixelformat: u32::from_le_bytes(config.format),
            field: 0,
            bytesperline: 0,
            sizeimage: 0,
            colorspace: 0,
            priv_: 0,
        };
        let mut fmt = v4l2_format {
            type_: 1, // V4L2_BUF_TYPE_VIDEO_CAPTURE
            fmt: pix,
        };
        unsafe {
            ioctl_write_ptr!(vidioc_s_fmt, b'V', 5, v4l2_format);
            vidioc_s_fmt(self.fd, &fmt as *const _).map_err(|e| format!("Set format failed: {:?}", e))?;
        }

        self.width = fmt.fmt.width;
        self.height = fmt.fmt.height;

        // Request buffers
        let mut req = v4l2_requestbuffers {
            count: 4,
            type_: 1,
            memory: 1, // V4L2_MEMORY_MMAP
            reserved: [0; 2],
        };
        unsafe {
            ioctl_write_ptr!(vidioc_reqbufs, b'V', 8, v4l2_requestbuffers);
            vidioc_reqbufs(self.fd, &req as *const _).map_err(|e| format!("Reqbufs failed: {:?}", e))?;
        }

        // Mmap buffers
        for i in 0..req.count {
            let mut buf = v4l2_buffer {
                index: i,
                type_: 1,
                bytesused: 0,
                flags: 0,
                field: 0,
                timestamp: libc::timeval { tv_sec: 0, tv_usec: 0 },
                timecode: v4l2_timecode {
                    type_: 0,
                    flags: 0,
                    frames: 0,
                    seconds: 0,
                    minutes: 0,
                    hours: 0,
                    userbits: [0; 4],
                },
                sequence: 0,
                memory: 1,
                m: v4l2_buffer_union { offset: 0 },
                length: 0,
                reserved2: 0,
                reserved: 0,
            };
            unsafe {
                ioctl_readwrite!(vidioc_querybuf, b'V', 9, v4l2_buffer);
                vidioc_querybuf(self.fd, &mut buf as *mut _).map_err(|e| format!("Querybuf failed: {:?}", e))?;

                let ptr = mmap(ptr::null_mut(), buf.length as usize, PROT_READ | PROT_WRITE, MAP_SHARED, self.fd, buf.m.offset as libc::off_t);
                if ptr == MAP_FAILED {
                    return Err("Mmap failed".to_string());
                }
                self.buffers.push(Buffer { ptr: ptr as *mut u8, len: buf.length as usize });

                ioctl_write_ptr!(vidioc_qbuf, b'V', 15, v4l2_buffer);
                vidioc_qbuf(self.fd, &buf as *const _).map_err(|e| format!("Qbuf failed: {:?}", e))?;
            }
        }

        // Stream on
        let type_ = 1u32;
        unsafe {
            ioctl_write_ptr!(vidioc_streamon, b'V', 18, u32);
            vidioc_streamon(self.fd, &type_ as *const _).map_err(|e| format!("Streamon failed: {:?}", e))?;
        }

        Ok(())
    }

    pub fn capture_frame(&mut self) -> Result<Frame, String> {
        let mut buf = v4l2_buffer {
            index: 0,
            type_: 1,
            bytesused: 0,
            flags: 0,
            field: 0,
            timestamp: libc::timeval { tv_sec: 0, tv_usec: 0 },
            timecode: v4l2_timecode {
                type_: 0,
                flags: 0,
                frames: 0,
                seconds: 0,
                minutes: 0,
                hours: 0,
                userbits: [0; 4],
            },
            sequence: 0,
            memory: 1,
            m: v4l2_buffer_union { offset: 0 },
            length: 0,
            reserved2: 0,
            reserved: 0,
        };
        unsafe {
            ioctl_readwrite!(vidioc_dqbuf, b'V', 17, v4l2_buffer);
            vidioc_dqbuf(self.fd, &mut buf as *mut _).map_err(|e| format!("Dqbuf failed: {:?}", e))?;
        }

        let buffer = &self.buffers[buf.index as usize];
        let data = unsafe { std::slice::from_raw_parts(buffer.ptr, buf.bytesused as usize) };

        // Requeue buffer
        unsafe {
            ioctl_write_ptr!(vidioc_qbuf, b'V', 15, v4l2_buffer);
            vidioc_qbuf(self.fd, &buf as *const _).map_err(|e| format!("Re-Qbuf failed: {:?}", e))?;
        }

        Ok(Frame {
            data,
            width: self.width,
            height: self.height,
        })
    }
}

impl Drop for Camera {
    fn drop(&mut self) {
        if !self.buffers.is_empty() {
            let type_ = 1u32;
            unsafe {
                ioctl_write_ptr!(vidioc_streamoff, b'V', 19, u32);
                let _ = vidioc_streamoff(self.fd, &type_ as *const _);
            }
        }
        nix::unistd::close(self.fd).ok();
    }
}

pub struct Frame<'a> {
    pub data: &'a [u8],
    pub width: u32,
    pub height: u32,
}