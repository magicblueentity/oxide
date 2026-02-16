/// Interrupt and exception handling
///
/// Manages:
/// - CPU exception dispatch
/// - Hardware interrupt handling
/// - Syscall interface
///
/// # Design
///
/// Interrupts are low-level and handled in assembly.
/// We provide Rust wrappers for handler registration and common code paths.
///
/// Exception handlers (ISRs) are defined in assembly and push a uniform
/// stack frame that C-style exception handlers can process.

pub mod handlers;

use core::fmt;

/// Exception context (saved CPU state during exception/interrupt)
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ExceptionContext {
    pub rax: u64,
    pub rbx: u64,
    pub rcx: u64,
    pub rdx: u64,
    pub rsi: u64,
    pub rdi: u64,
    pub rbp: u64,
    pub r8: u64,
    pub r9: u64,
    pub r10: u64,
    pub r11: u64,
    pub r12: u64,
    pub r13: u64,
    pub r14: u64,
    pub r15: u64,

    pub error_code: u64,
    pub rip: u64,
    pub cs: u64,
    pub rflags: u64,
    pub rsp: u64,
    pub ss: u64,
}

impl ExceptionContext {
    pub fn is_from_userspace(&self) -> bool {
        (self.cs & 3) == 3  // CPL = ring 3
    }

    pub fn is_from_kernel(&self) -> bool {
        (self.cs & 3) == 0  // CPL = ring 0
    }
}

impl fmt::Display for ExceptionContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "ExceptionContext {{\n  rip: 0x{:x}\n  rsp: 0x{:x}\n  cs: 0x{:x}\n  rflags: 0x{:x}\n}}",
            self.rip, self.rsp, self.cs, self.rflags
        )
    }
}

/// Initialize interrupt system
/// 
/// # Safety
/// Must be called after IDT is set up.
pub unsafe fn init() {
    // Nothing needed here right now - handlers are defined in handlers module
}

/// CPU exception names for debugging
pub fn exception_name(vector: u8) -> &'static str {
    match vector {
        0 => "Divide Error",
        1 => "Debug",
        2 => "NMI Interrupt",
        3 => "Breakpoint",
        4 => "Overflow",
        5 => "Bound Range Exceeded",
        6 => "Invalid Opcode",
        7 => "Device Not Available",
        8 => "Double Fault",
        9 => "Coprocessor Segment Overrun",
        10 => "Invalid TSS",
        11 => "Segment Not Present",
        12 => "Stack-Segment Fault",
        13 => "General Protection Fault",
        14 => "Page Fault",
        15 => "Reserved",
        16 => "x87 Floating-Point Exception",
        17 => "Alignment Check",
        18 => "Machine Check",
        19 => "SIMD Floating-Point Exception",
        20 => "Virtualization Exception",
        21..=31 => "Reserved",
        _ => "Unknown",
    }
}
