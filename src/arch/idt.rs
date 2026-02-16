/// Interrupt Descriptor Table (IDT) management
///
/// The IDT maps interrupt vectors to handler functions.
/// Vectors 0-31 are reserved for CPU exceptions.
/// Vectors 32-47 are hardware IRQs (legacy PIC).
/// Vectors 48+ are available for software interrupts and IPC.
///
/// Each IDT entry is a "gate descriptor" that specifies:
/// - Handler address
/// - Segment selector (code segment to execute in)
/// - Gate type (interrupt gate, trap gate, task gate)
/// - DPL (descriptor privilege level)
///
/// We use interrupt gates for immediate handler invocation.

use core::mem;
use core::arch::asm;

/// Gate descriptor types
#[repr(u8)]
pub enum GateType {
    InterruptGate = 0xE,  // 1110 - clears IF when invoked
    TrapGate = 0xF,       // 1111 - doesn't clear IF
    TaskGate = 0x5,       // 0101 - task switch
}

/// IDT gate descriptor entry
#[repr(transparent)]
#[derive(Debug, Clone, Copy)]
pub struct IdtEntry {
    value: u128,  // 16 bytes required for long-mode descriptor
}

impl IdtEntry {
    /// Create an empty (not-present) gate
    pub fn empty() -> Self {
        IdtEntry { value: 0 }
    }

    /// Create an interrupt gate for a handler function
    /// 
    /// Parameters:
    /// - handler: address of handler function
    /// - selector: GDT selector for handler code segment
    /// - ist: Interrupt Stack Table index (0 = use ring stack; 1-7 = use IST)
    /// - dpl: Descriptor Privilege Level (0-3)
    pub fn interrupt_gate(handler: u64, selector: u16, ist: u8, dpl: u8) -> Self {
        Self::gate(handler, selector, ist, GateType::InterruptGate, dpl)
    }

    /// Create a trap gate (like interrupt but keeps IF set)
    pub fn trap_gate(handler: u64, selector: u16, ist: u8, dpl: u8) -> Self {
        Self::gate(handler, selector, ist, GateType::TrapGate, dpl)
    }

    /// Create a gate descriptor given all parameters
    /// 
    /// IDT entry format (16 bytes):
    /// - Bits 0-15: Handler offset [0:15]
    /// - Bits 16-31: Selector
    /// - Bits 32-34: IST index
    /// - Bits 40-47: Type and attributes (gate type, dpl, present)
    /// - Bits 48-63: Handler offset [16:31]
    /// - Bits 64-95: Handler offset [32:63]
    /// - Bits 96-127: Reserved (must be zero)
    fn gate(
        handler: u64,
        selector: u16,
        ist: u8,
        gate_type: GateType,
        dpl: u8,
    ) -> Self {
        let handler_lo = (handler & 0xFFFF) as u128;
        let handler_mid = ((handler >> 16) & 0xFFFF) as u128;
        let handler_hi = ((handler >> 32) & 0xFFFFFFFF) as u128;

        // Attributes byte: P(7) DPL(6:5) 0(4) Type(3:0)
        let attributes = 0x80 | ((dpl as u128) << 5) | (gate_type as u128);

        let value = handler_lo
            | ((selector as u128) << 16)
            | ((ist as u128 & 0x7) << 32)
            | (attributes << 40)
            | (handler_mid << 48)
            | (handler_hi << 64);

        IdtEntry { value }
    }
}

/// Interrupt Descriptor Table
/// 
/// We support 256 vectors (standard x86_64 limit).
pub struct IdtManager {
    entries: [IdtEntry; 256],
}

impl IdtManager {
    pub const fn new() -> Self {
        IdtManager {
            entries: [IdtEntry { value: 0 }; 256],
        }
    }

    /// Set a gate at a specific vector
    pub fn set_gate(&mut self, vector: usize, entry: IdtEntry) {
        if vector < 256 {
            self.entries[vector] = entry;
        }
    }

    /// Get a pointer to the IDT for LIDT
    pub fn as_ptr(&self) -> *const u128 {
        self.entries.as_ptr() as *const u128
    }

    /// Get the size in bytes minus 1 (for LIDT limit field)
    pub fn size_limit(&self) -> u16 {
        (mem::size_of_val(&self.entries) - 1) as u16
    }
}

static mut IDT: IdtManager = IdtManager::new();

// Extern declarations for interrupt handlers (implemented in interrupts module)
// These are the actual handler functions that the IDT points to
extern "C" {
    fn isr_0();
    fn isr_1();
    fn isr_2();
    fn isr_3();
    fn isr_4();
    fn isr_5();
    fn isr_6();
    fn isr_7();
    fn isr_8();
    fn isr_9();
    fn isr_10();
    fn isr_11();
    fn isr_12();
    fn isr_13();
    fn isr_14();
    fn isr_15();
    fn isr_16();
    fn isr_17();
    fn isr_18();
    fn isr_19();
    fn isr_20();
    fn isr_21();
    fn isr_22();
    fn isr_23();
    fn isr_24();
    fn isr_25();
    fn isr_26();
    fn isr_27();
    fn isr_28();
    fn isr_29();
    fn isr_30();
    fn isr_31();
}

/// Initialize the Interrupt Descriptor Table
/// 
/// Sets up all exception handlers. Hardware IRQs and syscalls are registered later.
/// 
/// # Safety
/// 
/// Must be called after GDT is loaded. Must be called exactly once.
pub unsafe fn init() {
    // Initialize all entries as empty
    IDT = IdtManager::new();

    // Register CPU exception handlers
    // Exceptions use kernel code segment (index 1 << 3 = 8)
    let code_seg: u16 = 8;

    // Exceptions that don't push error code
    IDT.set_gate(0, IdtEntry::interrupt_gate(isr_0 as u64, code_seg, 0, 0));
    IDT.set_gate(1, IdtEntry::interrupt_gate(isr_1 as u64, code_seg, 0, 0));
    IDT.set_gate(2, IdtEntry::interrupt_gate(isr_2 as u64, code_seg, 0, 0));
    IDT.set_gate(3, IdtEntry::interrupt_gate(isr_3 as u64, code_seg, 0, 0));
    IDT.set_gate(4, IdtEntry::interrupt_gate(isr_4 as u64, code_seg, 0, 0));
    IDT.set_gate(5, IdtEntry::interrupt_gate(isr_5 as u64, code_seg, 0, 0));
    IDT.set_gate(6, IdtEntry::interrupt_gate(isr_6 as u64, code_seg, 0, 0));
    IDT.set_gate(7, IdtEntry::interrupt_gate(isr_7 as u64, code_seg, 0, 0));

    // Exceptions that do push error code
    IDT.set_gate(8, IdtEntry::interrupt_gate(isr_8 as u64, code_seg, 0, 0));
    IDT.set_gate(9, IdtEntry::interrupt_gate(isr_9 as u64, code_seg, 0, 0));
    IDT.set_gate(10, IdtEntry::interrupt_gate(isr_10 as u64, code_seg, 0, 0));
    IDT.set_gate(11, IdtEntry::interrupt_gate(isr_11 as u64, code_seg, 0, 0));
    IDT.set_gate(12, IdtEntry::interrupt_gate(isr_12 as u64, code_seg, 0, 0));
    IDT.set_gate(13, IdtEntry::interrupt_gate(isr_13 as u64, code_seg, 0, 0));
    IDT.set_gate(14, IdtEntry::interrupt_gate(isr_14 as u64, code_seg, 0, 0));
    IDT.set_gate(15, IdtEntry::interrupt_gate(isr_15 as u64, code_seg, 0, 0));
    IDT.set_gate(16, IdtEntry::interrupt_gate(isr_16 as u64, code_seg, 0, 0));
    IDT.set_gate(17, IdtEntry::interrupt_gate(isr_17 as u64, code_seg, 0, 0));
    IDT.set_gate(18, IdtEntry::interrupt_gate(isr_18 as u64, code_seg, 0, 0));
    IDT.set_gate(19, IdtEntry::interrupt_gate(isr_19 as u64, code_seg, 0, 0));
    IDT.set_gate(20, IdtEntry::interrupt_gate(isr_20 as u64, code_seg, 0, 0));
    IDT.set_gate(21, IdtEntry::interrupt_gate(isr_21 as u64, code_seg, 0, 0));
    IDT.set_gate(22, IdtEntry::interrupt_gate(isr_22 as u64, code_seg, 0, 0));
    IDT.set_gate(23, IdtEntry::interrupt_gate(isr_23 as u64, code_seg, 0, 0));
    IDT.set_gate(24, IdtEntry::interrupt_gate(isr_24 as u64, code_seg, 0, 0));
    IDT.set_gate(25, IdtEntry::interrupt_gate(isr_25 as u64, code_seg, 0, 0));
    IDT.set_gate(26, IdtEntry::interrupt_gate(isr_26 as u64, code_seg, 0, 0));
    IDT.set_gate(27, IdtEntry::interrupt_gate(isr_27 as u64, code_seg, 0, 0));
    IDT.set_gate(28, IdtEntry::interrupt_gate(isr_28 as u64, code_seg, 0, 0));
    IDT.set_gate(29, IdtEntry::interrupt_gate(isr_29 as u64, code_seg, 0, 0));
    IDT.set_gate(30, IdtEntry::interrupt_gate(isr_30 as u64, code_seg, 0, 0));
    IDT.set_gate(31, IdtEntry::interrupt_gate(isr_31 as u64, code_seg, 0, 0));

    // Load IDT using LIDT instruction
    // IDTR format: [0:15] = limit, [16:79] = base
    let idtr_value: u64 = (IDT.size_limit() as u64) | ((IDT.as_ptr() as u64) << 16);

    asm!(
        "lidt [{}]",
        in(reg) &idtr_value as *const u64,
        options(nostack)
    );
}
