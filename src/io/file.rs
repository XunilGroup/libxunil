use core::ptr::null_mut;

use bitflags::bitflags;

use crate::syscall::{
    LINUX_CLOSE, LINUX_GETCWD, LINUX_GETDENTS64, LINUX_LSEEK, LINUX_OPEN, LINUX_READ, LINUX_WRITE,
    syscall1, syscall2, syscall3,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FILE {
    pub fd: i64,
}

impl FILE {
    pub const fn zeroed() -> FILE {
        FILE { fd: -1 }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct DirEnt {
    pub d_ino: u64,
    pub d_off: i64,
    pub d_reclen: u16,
    pub d_type: u8,
}

pub struct DirEntIter<'a> {
    buf: &'a [u8],
    offset: usize,
}

impl<'a> Iterator for DirEntIter<'a> {
    type Item = (DirEnt, &'a str);

    fn next(&mut self) -> Option<Self::Item> {
        let header = core::mem::size_of::<DirEnt>();
        if self.offset + header > self.buf.len() {
            return None;
        }

        let mut dirent = unsafe { core::mem::zeroed::<DirEnt>() };
        unsafe {
            core::ptr::copy_nonoverlapping(
                self.buf.as_ptr().add(self.offset),
                &mut dirent as *mut DirEnt as *mut u8,
                header,
            );
        }

        let reclen = dirent.d_reclen as usize;
        if reclen < header + 1 || self.offset + reclen > self.buf.len() {
            self.offset = self.buf.len();
            return None;
        }

        let name_bytes = &self.buf[self.offset + header..self.offset + reclen - 1];
        self.offset += reclen;

        Some((
            dirent,
            core::str::from_utf8(name_bytes).unwrap_or("ERROR"),
        ))
    }
}

pub fn iter_dirents(buf: &[u8]) -> DirEntIter<'_> {
    DirEntIter { buf, offset: 0 }
}

pub type Fd = i64;
const MAX_FD: usize = 1024;

fn fd_ok(fd: Fd) -> bool {
    fd >= 0 && (fd as usize) < MAX_FD
}

pub const SEEK_SET: i32 = 0;
pub const SEEK_CUR: i32 = 1;
pub const SEEK_END: i32 = 2;

static mut STDERR_FILE: FILE = FILE::zeroed();
static mut STDOUT_FILE: FILE = FILE::zeroed();
static mut STDIN_FILE: FILE = FILE::zeroed();

#[unsafe(no_mangle)]
pub static mut stderr: *mut FILE = &raw mut STDERR_FILE;
#[unsafe(no_mangle)]
pub static mut stdin: *mut FILE = &raw mut STDIN_FILE;
#[unsafe(no_mangle)]
pub static mut stdout: *mut FILE = &raw mut STDOUT_FILE;

bitflags! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct OpenFlags: u32 {
        const O_WRONLY   = 0x1;
        const O_RDWR     = 0x2;
        const O_CREAT    = 0x40;
        const O_EXCL     = 0x80;
        const O_TRUNC    = 0x200;
        const O_APPEND   = 0x400;
        const O_NONBLOCK = 0x800;
        const O_CLOEXEC  = 0x80000;
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn fopen(path: *const i8, flags: u32) -> *mut FILE {
    if path.is_null() {
        return null_mut();
    }

    let fd = unsafe { syscall2(LINUX_OPEN, path as isize, flags as isize) };
    if fd < 0 {
        return null_mut();
    }

    let mut new_file = FILE::zeroed();
    new_file.fd = fd as i64;

    let boxed = alloc::boxed::Box::new(new_file);
    alloc::boxed::Box::into_raw(boxed)
}

#[unsafe(no_mangle)]
pub extern "C" fn fclose(file_ptr: *mut FILE) -> i32 {
    if file_ptr.is_null() || !fd_ok(unsafe { (*file_ptr).fd }) {
        return -1;
    }

    return unsafe { syscall1(LINUX_CLOSE, (*file_ptr).fd as isize) } as i32;
}

#[unsafe(no_mangle)]
#[allow(unused_variables)]
pub unsafe extern "C" fn fprintf(file_ptr: *mut FILE, fmt: *const u8, args: ...) -> i32 {
    if fmt.is_null() || file_ptr.is_null() || !fd_ok(unsafe { (*file_ptr).fd }) {
        return -1;
    }

    0
}

#[unsafe(no_mangle)]
pub extern "C" fn fread(ptr: *mut u8, size: usize, nmemb: usize, fp: *mut FILE) -> usize {
    if size == 0 || nmemb == 0 || ptr.is_null() || fp.is_null() || !fd_ok(unsafe { (*fp).fd }) {
        return 0;
    }

    let total = size * nmemb;
    let ret = unsafe { syscall3(LINUX_READ, (*fp).fd as isize, ptr as isize, total as isize) };

    if ret < 0 { 0 } else { ret as usize }
}

#[unsafe(no_mangle)]
pub extern "C" fn fseek(stream: *mut FILE, offset: i64, whence: i32) -> i32 {
    if stream.is_null() || !fd_ok(unsafe { (*stream).fd }) {
        return -1;
    }

    return unsafe {
        syscall3(
            LINUX_LSEEK,
            (*stream).fd as isize,
            offset as isize,
            whence as isize,
        )
    } as i32;
}

#[unsafe(no_mangle)]
pub extern "C" fn fwrite(ptr: *mut u8, size: usize, count: usize, fp: *mut FILE) -> usize {
    if ptr.is_null() || fp.is_null() || !fd_ok(unsafe { (*fp).fd }) {
        return 0;
    }

    let total = size * count;
    let ret = unsafe { syscall3(LINUX_WRITE, (*fp).fd as isize, ptr as isize, total as isize) };

    if ret < 0 { 0 } else { ret as usize }
}

#[unsafe(no_mangle)]
pub extern "C" fn ftell(stream: *mut FILE) -> i64 {
    if stream.is_null() || unsafe { (*stream).fd < 0 || (*stream).fd >= 16 } {
        return -1;
    }
    return unsafe { syscall3(LINUX_LSEEK, (*stream).fd as isize, 0, SEEK_CUR as isize) } as i64;
}

#[unsafe(no_mangle)]
pub extern "C" fn getdents64(fd: i64, buf: *mut i8, size: u64) -> i64 {
    return unsafe { syscall3(LINUX_GETDENTS64, fd as isize, buf as isize, size as isize) } as i64;
}

#[unsafe(no_mangle)]
pub extern "C" fn getcwd(buf: *mut i8, size: usize) -> i64 {
    if buf.is_null() || size == 0 {
        return -1;
    }

    return unsafe { syscall2(LINUX_GETCWD, buf as isize, size as isize) } as i64;
}

// TODO

#[unsafe(no_mangle)]
#[allow(unused_variables)]
pub extern "C" fn fflush(file_ptr: *mut FILE) -> i32 {
    0
}

#[unsafe(no_mangle)]
#[allow(unused_variables)]
pub extern "C" fn mkdir(path: *const u8, mode: *const u8) -> i32 {
    0
}

#[unsafe(no_mangle)]
#[allow(unused_variables)]
pub extern "C" fn remove(path: *const i8) -> i32 {
    0
}

#[unsafe(no_mangle)]
#[allow(unused_variables)]
pub extern "C" fn rename(path: *const u8, new_path: *const u8) -> i32 {
    0
}

#[unsafe(no_mangle)]
#[allow(unused_variables)]
pub unsafe extern "C" fn vfprintf(stream: *const u8, format: *const u8, args: ...) -> i32 {
    0
}
