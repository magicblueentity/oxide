/// Context switching and CPU state management
///
/// Saved CPU context for a task.
/// This is what gets saved/restored during context switches.

use core::arch::asm;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Context {
    // Callee-saved registers
    pub rbx: u64,
    pub r12: u64,
    pub r13: u64,
    pub r14: u64,
    pub r15: u64,
    pub rbp: u64,

    // Instruction pointer (where task resumes)
    pub rip: u64,

    // Stack pointer
    pub rsp: u64,

    // Other important registers
    pub rax: u64,
    pub rcx: u64,
    pub rdx: u64,
    pub rsi: u64,
    pub rdi: u64,
    pub r8: u64,
    pub r9: u64,
    pub r10: u64,
    pub r11: u64,

    // Floating point state would go here
    // (xmm0-xmm15, mxcsr, etc.)
}

impl Context {
    pub fn new(entry_point: u64, stack: u64) -> Self {
        Context {
            rbx: 0,
            r12: 0,
            r13: 0,
            r14: 0,
            r15: 0,
            rbp: 0,
            rip: entry_point,
            rsp: stack,
            rax: 0,
            rcx: 0,
            rdx: 0,
            rsi: 0,
            rdi: 0,
            r8: 0,
            r9: 0,
            r10: 0,
            r11: 0,
        }
    }
}

/// Switch from one context to another
/// 
/// # Safety
/// 
/// Must be called with valid contexts. This is low-level CPU functionality.
pub unsafe fn switch_context(from: *mut Context, to: *const Context) {
    // TODO: Implement actual context switching in assembly
    // For now, this is a placeholder
    
    // Actual implementation would:
    // 1. Save current registers to *from
    // 2. Load registers from *to
    // 3. Switch page tables if needed
    // 4. Return to new context
    asm!(
        "mov rsp, [{}]",
        in(reg) &(*to).rsp,
    );
}
