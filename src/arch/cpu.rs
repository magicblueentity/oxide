/// Low-level CPU operations and state
///
/// This module provides safe wrappers around CPU-level operations:
/// - Interrupt enable/disable
/// - CPU pause operations
/// - CPUID feature detection
/// - Control register manipulation
///
/// # Design
/// 
/// Functions here are typically small and map directly to CPU instructions.
/// Safety is maintained by not exposing invalid CPU states.

use core::arch::asm;

/// CPU state snapshot for debugging
#[derive(Debug, Clone, Copy)]
pub struct CpuState {
    pub rip: u64,
    pub rsp: u64,
    pub rax: u64,
    pub rbx: u64,
    pub rcx: u64,
    pub rdx: u64,
    pub rsi: u64,
    pub rdi: u64,
    pub rbp: u64,
    pub rflags: u64,
}

/// Enable interrupts (set IF flag)
/// 
/// # Safety
/// 
/// Must only be called when the kernel is ready to handle interrupts.
/// If IDT is not initialized, this will cause undefined behavior on interrupt.
pub unsafe fn enable_interrupts() {
    asm!("sti", options(nomem, nostack));
}

/// Disable interrupts (clear IF flag)
/// 
/// This is safe to call at any time. It prevents interrupt delivery
/// for critical sections.
pub fn disable_interrupts() {
    unsafe {
        asm!("cli", options(nomem, nostack));
    }
}

/// Check if interrupts are currently enabled
pub fn interrupts_enabled() -> bool {
    let rflags: u64;
    unsafe {
        asm!(
            "pushfq; pop {}",
            out(reg) rflags,
            options(nomem)
        );
    }
    (rflags & 0x200) != 0  // IF flag is bit 9
}

/// Halt the CPU (stop executing until next interrupt)
/// 
/// This is energy-efficient and should be used in idle loops.
pub fn halt() {
    unsafe {
        asm!("hlt", options(nomem, nostack));
    }
}

/// Pause for a short time (used in spinlocks to reduce contention)
pub fn pause() {
    unsafe {
        asm!("pause", options(nomem, nostack));
    }
}

/// Execute a no-op instruction
pub fn nop() {
    unsafe {
        asm!("nop", options(nomem, nostack));
    }
}

/// Write a value to a 32-bit MSR (Model-Specific Register)
/// 
/// # Safety
/// 
/// MSRs are CPU-specific. Writing to the wrong MSR can cause undefined behavior.
/// The caller must ensure the MSR number is valid.
pub unsafe fn write_msr(msr: u32, value: u64) {
    let low = value as u32;
    let high = (value >> 32) as u32;
    asm!(
        "wrmsr",
        in("rcx") msr,
        in("rax") low,
        in("rdx") high,
        options(nomem, nostack)
    );
}

/// Read a value from a 32-bit MSR (Model-Specific Register)
/// 
/// # Safety
/// 
/// MSRs are CPU-specific. Reading from the wrong MSR can cause undefined behavior.
/// The caller must ensure the MSR number is valid.
pub unsafe fn read_msr(msr: u32) -> u64 {
    let low: u32;
    let high: u32;
    asm!(
        "rdmsr",
        in("rcx") msr,
        out("rax") low,
        out("rdx") high,
        options(nomem, nostack)
    );
    ((high as u64) << 32) | (low as u64)
}

/// Get CPUID information
/// 
/// Returns CPUID result for a given function and subfuction.
/// Used for feature detection.
/// 
/// # Safety
/// 
/// CPUID is safe to execute but should only be used for feature detection.
pub unsafe fn cpuid(function: u32, subfunc: u32) -> (u32, u32, u32, u32) {
    let mut eax = function;
    let mut ecx = subfunc;
    let mut edx = 0u32;

    asm!(
        "cpuid",
        inout("eax") eax,
        out("ecx") ecx,
        out("edx") edx,
        options(nomem, nostack)
    );

    (eax, 0, ecx, edx)
}

/// Read the RFLAGS register
pub fn read_rflags() -> u64 {
    let rflags: u64;
    unsafe {
        asm!(
            "pushfq; pop {}",
            out(reg) rflags,
            options(nomem)
        );
    }
    rflags
}

/// Read the CR2 register (page fault linear address)
pub fn read_cr2() -> u64 {
    let value: u64;
    unsafe {
        asm!(
            "mov {}, cr2",
            out(reg) value,
            options(nomem, nostack)
        );
    }
    value
}

/// Read the CR3 register (current page table base)
pub fn read_cr3() -> u64 {
    let value: u64;
    unsafe {
        asm!(
            "mov {}, cr3",
            out(reg) value,
            options(nomem, nostack)
        );
    }
    value
}

/// Write the CR3 register (switch page table)
/// 
/// # Safety
/// 
/// Must only be used when switching address spaces.
/// The new CR3 value must point to a valid PML4.
pub unsafe fn write_cr3(value: u64) {
    asm!(
        "mov cr3, {}",
        in(reg) value,
        options(nomem, nostack)
    );
}

/// Invalidate TLB entry for a virtual address
/// 
/// Used after modifying page tables to flush cached translations.
pub unsafe fn invlpg(vaddr: u64) {
    asm!(
        "invlpg [{}]",
        in(reg) vaddr,
        options(nomem, nostack)
    );
}
