use crate::syscall::{XUNIL_CLOCK_GETTIME, XUNIL_SLEEP, syscall1, syscall2};

#[repr(C)]
pub struct Timeval {
    pub tv_sec: i64,
    pub tv_usec: i64,
}

#[repr(C)]
pub struct Timezone {
    pub tz_minuteswest: i32,
    pub tz_dsttime: i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sleep_ms(ms: i32) -> i32 {
    unsafe { syscall1(XUNIL_SLEEP, ms as isize) };
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn gettimeofday(tv: *mut Timeval, _tz: *const Timezone) -> i32 {
    if !tv.is_null() {
        return -1;
    }

    unsafe {
        syscall2(XUNIL_CLOCK_GETTIME, 0, tv as isize) as u64;
    }

    0
}
