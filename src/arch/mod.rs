/// x86_64 architecture support module
///
/// This module contains all x86_64-specific implementations:
/// - Global Descriptor Table (GDT)
/// - Interrupt Descriptor Table (IDT)
/// - CPU feature detection and control
/// - Low-level CPU operations
///
/// # Design Notes
///
/// **GDT Architecture:**
/// The GDT is statically initialized with the following segments:
/// - Segment 0: Null descriptor (required)
/// - Segment 1: Kernel code (DPL=0, can exec)
/// - Segment 2: Kernel data (DPL=0, can write)
/// - Segment 3: User code (DPL=3, can exec, set via sysretq)
/// - Segment 4: User data (DPL=3, can write)
/// - Segment 5+: Task State Segments (TSS) for privilege transitions
///
/// We use long-mode GDT format since x86_64 requires it.
/// **Why we ignore segment limits:** x86_64 completely ignores segment limits.
/// Only base and privilege level matter.
///
/// **IDT Architecture:**
/// The IDT is loaded at kernel boot and contains gate descriptors for:
/// - Exceptions (0-31): CPU exceptions (divide by zero, page fault, etc.)
/// - Hardware IRQs (32-47): PIC/APIC hardware interrupts
/// - Software interrupts (48+): Syscalls and IPC
///
/// All gates use interrupt stacks to prevent ring transitions from corrupting stack.

pub mod gdt;
pub mod idt;
pub mod cpu;
pub mod paging;

