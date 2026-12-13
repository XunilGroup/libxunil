// TODO: Linux-native syscalls
pub const LINUX_READ: usize = 0;
pub const LINUX_WRITE: usize = 1;
pub const LINUX_OPEN: usize = 2;
pub const LINUX_CLOSE: usize = 3;
pub const LINUX_STAT: usize = 4;
pub const LINUX_LSEEK: usize = 8;
pub const LINUX_MMAP: usize = 9;
pub const LINUX_MUNMAP: usize = 11;
pub const LINUX_BRK: usize = 12;
pub const LINUX_GETPID: usize = 39;
pub const LINUX_FORK: usize = 57;
pub const LINUX_EXECVE: usize = 59;
pub const LINUX_EXIT: usize = 60;
pub const LINUX_WAIT4: usize = 61;
pub const LINUX_KILL: usize = 62;
pub const LINUX_GETCWD: usize = 79;
pub const LINUX_CHDIR: usize = 80;
pub const LINUX_MKDIR: usize = 83;
pub const LINUX_UNLINK: usize = 87;
pub const LINUX_GETDENTS64: usize = 217;
pub const LINUX_CLOCK_GETTIME: usize = 228;

// XunilOS-native syscalls (560 offset = 120 (x) + 117 (u) + 110 (n) + 105 (i) + 106 (l))
pub const XUNIL_READ: usize = 560 + 0;
pub const XUNIL_WRITE: usize = 560 + 1;
pub const XUNIL_OPEN: usize = 560 + 2;
pub const XUNIL_CLOSE: usize = 560 + 3;
pub const XUNIL_STAT: usize = 560 + 4;
pub const XUNIL_LSEEK: usize = 560 + 8;
pub const XUNIL_MMAP: usize = 560 + 9;
pub const XUNIL_MUNMAP: usize = 560 + 11;
pub const XUNIL_BRK: usize = 560 + 12;
pub const XUNIL_GETPID: usize = 560 + 39;
pub const XUNIL_FORK: usize = 560 + 57;
pub const XUNIL_EXECVE: usize = 560 + 59;
pub const XUNIL_EXIT: usize = 560 + 60;
pub const XUNIL_WAIT4: usize = 560 + 61;
pub const XUNIL_KILL: usize = 560 + 62;
pub const XUNIL_GETCWD: usize = 560 + 79;
pub const XUNIL_CHDIR: usize = 560 + 80;
pub const XUNIL_MKDIR: usize = 560 + 83;
pub const XUNIL_UNLINK: usize = 560 + 87;
pub const XUNIL_GETDENTS64: usize = 560 + 217;
pub const XUNIL_CLOCK_GETTIME: usize = 560 + 228;
pub const XUNIL_EXIT_GROUP: usize = 560 + 231;

// XunilOS custom syscalls
pub const XUNIL_INPUT_READ: usize = 666;
pub const XUNIL_SLEEP: usize = 909090; // zzz haha
pub const XUNIL_IPC_CREATE: usize = 560 + 220; // 220 = I(73) + P(80) + C(67)
pub const XUNIL_IPC_READ: usize = 560 + 220 + 1; // 220 = I(73) + P(80) + C(67)
pub const XUNIL_IPC_WRITE: usize = 560 + 220 + 2; // 220 = I(73) + P(80) + C(67)
pub const XUNIL_IPC_MANAGE: usize = 560 + 220 + 3; // 220 = I(73) + P(80) + C(67)
pub const XUNIL_SHM_OPEN: usize = 600;
pub const XUNIL_MAP_FRAMEBUFFER: usize = 5555;
pub const XUNIL_FRAMEBUFFER_SWAP: usize = 6666;

#[inline(always)]
pub unsafe fn syscall0(num: usize) -> isize {
    let mut ret: isize = 0;
    unsafe {
        #[cfg(target_arch = "x86_64")]
        core::arch::asm!(
            "syscall",
            inlateout("rax") num => ret,
            clobber_abi("sysv64"),
            options(nostack)
        );
        #[cfg(target_arch = "aarch64")]
        core::arch::asm!(
            "svc #0",
            in("x8") num,
            lateout("x0") ret,
            options(nostack)
        );
    }

    ret
}

#[inline(always)]
pub unsafe fn syscall1(num: usize, arg0: isize) -> isize {
    let mut ret: isize = 0;
    unsafe {
        #[cfg(target_arch = "x86_64")]
        core::arch::asm!(
            "syscall",
            inlateout("rax") num => ret,
            in("rdi") arg0,
            clobber_abi("sysv64"),
            options(nostack)
        );
        #[cfg(target_arch = "aarch64")]
        core::arch::asm!(
            "svc #0",
            in("x8") num,
            inlateout("x0") arg0 => ret,
            options(nostack)
        );
    }

    ret
}

#[inline(always)]
pub unsafe fn syscall2(num: usize, arg0: isize, arg1: isize) -> isize {
    let mut ret: isize = 0;
    unsafe {
        #[cfg(target_arch = "x86_64")]
        core::arch::asm!(
            "syscall",
            inlateout("rax") num => ret,
            in("rdi") arg0,
            in("rsi") arg1,
            clobber_abi("sysv64"),
            options(nostack)
        );
        #[cfg(target_arch = "aarch64")]
        core::arch::asm!(
            "svc #0",
            in("x8") num,
            inlateout("x0") arg0 => ret,
            in("x1") arg1,
            options(nostack)
        );
    }

    ret
}

#[inline(always)]
pub unsafe fn syscall3(num: usize, arg0: isize, arg1: isize, arg2: isize) -> isize {
    let mut ret: isize = 0;
    unsafe {
        #[cfg(target_arch = "x86_64")]
        core::arch::asm!(
            "syscall",
            inlateout("rax") num => ret,
            in("rdi") arg0,
            in("rsi") arg1,
            in("rdx") arg2,
            clobber_abi("sysv64"),
            options(nostack)
        );
        #[cfg(target_arch = "aarch64")]
        core::arch::asm!(
            "svc #0",
            in("x8") num,
            inlateout("x0") arg0 => ret,
            in("x1") arg1,
            in("x2") arg2,
            options(nostack)
        );
    }

    ret
}

#[inline(always)]
pub unsafe fn syscall4(num: usize, arg0: isize, arg1: isize, arg2: isize, arg3: isize) -> isize {
    let mut ret: isize = 0;
    unsafe {
        #[cfg(target_arch = "x86_64")]
        core::arch::asm!(
            "syscall",
            inlateout("rax") num => ret,
            in("rdi") arg0,
            in("rsi") arg1,
            in("rdx") arg2,
            in("r10") arg3,
            clobber_abi("sysv64"),
            options(nostack)
        );
        #[cfg(target_arch = "aarch64")]
        core::arch::asm!(
            "svc #0",
            in("x8") num,
            inlateout("x0") arg0 => ret,
            in("x1") arg1,
            in("x2") arg2,
            in("x3") arg3,
            options(nostack)
        );
    }

    ret
}

#[inline(always)]
pub unsafe fn syscall5(
    num: usize,
    arg0: isize,
    arg1: isize,
    arg2: isize,
    arg3: isize,
    arg4: isize,
) -> isize {
    let mut ret: isize = 0;
    unsafe {
        #[cfg(target_arch = "x86_64")]
        core::arch::asm!(
            "syscall",
            inlateout("rax") num => ret,
            in("rdi") arg0,
            in("rsi") arg1,
            in("rdx") arg2,
            in("r10") arg3,
            in("r8") arg4,
            clobber_abi("sysv64"),
            options(nostack)
        );
        #[cfg(target_arch = "aarch64")]
        core::arch::asm!(
            "svc #0",
            in("x8") num,
            inlateout("x0") arg0 => ret,
            in("x1") arg1,
            in("x2") arg2,
            in("x3") arg3,
            in("x4") arg4,
            options(nostack)
        );
    }

    ret
}
