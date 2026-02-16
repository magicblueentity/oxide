/// System call interface
///
/// Syscalls are the boundary between user-space and kernel-space.
///
/// # Calling Convention (x86_64 System V AMD64 ABI)
///
/// Arguments in registers:
/// - rax: Syscall number (also receives return value)
/// - rdi: 1st argument
/// - rsi: 2nd argument
/// - rdx: 3rd argument
/// - rcx: RESERVED (caller's return address, clobbered)
/// - r8: 4th argument
/// - r9: 5th argument
///
/// Syscall execution:
/// - SYSCALL instruction: transitions to ring 0, jumps to IA32_LSTAR MSR
/// - Kernel handler: processes request
/// - SYSRETQ instruction: transitions back to ring 3, returns to rcx
///
/// Return values:
/// - rax: Result (or error code if negative)
/// - rdx: Secondary result (if needed)

/// Syscall numbers
#[repr(u64)]
#[derive(Debug, Clone, Copy)]
pub enum Syscall {
    // Process control
    Exit = 60,
    Getpid = 39,
    Getppid = 110,
    Fork = 57,
    Execve = 59,
    Wait4 = 114,

    // File I/O
    Read = 0,
    Write = 1,
    Open = 2,
    Close = 3,
    Stat = 4,
    Fstat = 5,
    Lstat = 6,
    Poll = 7,
    Lseek = 8,

    // Memory
    Mmap = 9,
    Mprotect = 10,
    Munmap = 11,
    Brk = 12,

    // Communication
    Pipe = 22,
    Dup = 32,
    Dup2 = 33,
    Pause = 34,
    Nanosleep = 35,

    // Info
    Time = 201,
    Uname = 63,
}

impl Syscall {
    pub fn from_u64(n: u64) -> Option<Self> {
        match n {
            60 => Some(Syscall::Exit),
            39 => Some(Syscall::Getpid),
            110 => Some(Syscall::Getppid),
            57 => Some(Syscall::Fork),
            59 => Some(Syscall::Execve),
            114 => Some(Syscall::Wait4),
            0 => Some(Syscall::Read),
            1 => Some(Syscall::Write),
            2 => Some(Syscall::Open),
            3 => Some(Syscall::Close),
            4 => Some(Syscall::Stat),
            5 => Some(Syscall::Fstat),
            6 => Some(Syscall::Lstat),
            7 => Some(Syscall::Poll),
            8 => Some(Syscall::Lseek),
            9 => Some(Syscall::Mmap),
            10 => Some(Syscall::Mprotect),
            11 => Some(Syscall::Munmap),
            12 => Some(Syscall::Brk),
            22 => Some(Syscall::Pipe),
            32 => Some(Syscall::Dup),
            33 => Some(Syscall::Dup2),
            34 => Some(Syscall::Pause),
            35 => Some(Syscall::Nanosleep),
            201 => Some(Syscall::Time),
            63 => Some(Syscall::Uname),
            _ => None,
        }
    }
}

/// Process a syscall
/// Called from syscall handler in ring 0
/// 
/// Parameters are in registers as per AMD64 ABI
pub extern "C" fn handle_syscall(
    syscall_num: u64,
    arg1: u64,
    arg2: u64,
    arg3: u64,
    arg4: u64,
    arg5: u64,
) -> i64 {
    match Syscall::from_u64(syscall_num) {
        Some(Syscall::Exit) => {
            // Exit process
            exit(arg1 as i32)
        }
        Some(Syscall::Write) => {
            // Write to file descriptor
            write(arg1, arg2, arg3) as i64
        }
        Some(Syscall::Read) => {
            // Read from file descriptor
            read(arg1, arg2, arg3) as i64
        }
        Some(Syscall::Getpid) => {
            // Get current PID
            1 as i64  // TODO: return actual PID
        }
        _ => {
            // Unknown syscall
            -1i64
        }
    }
}

fn exit(code: i32) -> i64 {
    panic!("Process exit with code {}", code);
}

fn write(fd: u64, buf: u64, count: u64) -> u64 {
    // fd=1 is stdout
    if fd == 1 {
        // Write to kernel console
        let s = unsafe {
            core::str::from_utf8_unchecked(core::slice::from_raw_parts(
                buf as *const u8,
                count as usize,
            ))
        };        use crate::print_kernel;        print_kernel!("{}", s);
        count
    } else {
        0  // All other FDs return 0 for now
    }
}

fn read(_fd: u64, _buf: u64, _count: u64) -> u64 {
    // Not implemented yet
    0
}
