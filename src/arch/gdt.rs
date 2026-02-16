/// Global Descriptor Table (GDT) management
///
/// The GDT is a critical x86_64 structure that defines memory segments and privilege levels.
/// Although x86_64 doesn't use segmentation like x86, the GDT is still required for:
/// - Privilege level definition
/// - Task State Segment (TSS) location
/// - Long-mode execution mode
///
/// Our GDT structure:
/// - NULL descriptor (required)
/// - Kernel code segment (ring 0)
/// - Kernel data segment (ring 0)
/// - User code segment (ring 3)
/// - User data segment (ring 3)
/// - TSS descriptors (one per CPU for now)

use core::mem;
use core::arch::asm;

/// Segment descriptor types
#[repr(u8)]
pub enum DescriptorType {
    /// Task State Segment (Busy)
    TssBusy = 0x0B,
    /// Task State Segment (Available)
    TssAvailable = 0x09,
    /// Code segment executable
    Code = 0x0A,
    /// Data segment writable
    Data = 0x02,
}

/// Global descriptor table entry
#[repr(transparent)]
#[derive(Debug, Clone, Copy)]
pub struct GdtEntry(u64);

impl GdtEntry {
    /// Create a NULL descriptor
    pub fn null() -> Self {
        GdtEntry(0)
    }

    /// Create a segment descriptor (for code/data)
    /// Parameters: base, limit, access_byte, flags
    pub fn segment(
        base: u64,
        limit: u32,
        access: u8,
        flags: u8,
    ) -> Self {
        // x86_64 GDT format (canonical structure)
        // Bits 0-15: limit low
        // Bits 16-39: base low
        // Bits 40-47: access byte
        // Bits 48-51: limit high
        // Bits 52-55: flags
        // Bits 56-63: base high
        
        let limit_low = (limit & 0xFFFF) as u64;
        let limit_high = ((limit >> 16) & 0x0F) as u64;
        let base_low = (base & 0xFFFFFF) as u64;
        let base_high = ((base >> 24) & 0xFF) as u64;
        let access_byte = (access as u64) << 40;
        let flags_shifted = (flags as u64) << 52;

        GdtEntry(
            limit_low | (base_low << 16) | access_byte | (limit_high << 48)
                | flags_shifted | (base_high << 56),
        )
    }

    /// Create a system descriptor (for TSS)
    /// Note: TSS descriptors are 16 bytes (two GDT entries)
    pub fn system_segment(base: u64, limit: u32, access: u8) -> Self {
        Self::segment(base, limit, access, 0)
    }
}

/// Global Descriptor Table 
/// Statically allocated and initialized
pub struct GdtManager {
    entries: [GdtEntry; 6],  // 5 standard segments + 1 TSS descriptor
}

impl GdtManager {
    pub const fn new() -> Self {
        GdtManager {
            entries: [GdtEntry(0); 6],
        }
    }

    pub fn init(&mut self) {
        // Index 0: NULL descriptor
        self.entries[0] = GdtEntry::null();

        // Index 1: Kernel code (ring 0, executable)
        // Access byte: P=1, DPL=00, S=1, Type=1010 (code/exec)
        // Flags: G=1 (granularity), L=1 (long mode), D=0
        self.entries[1] = GdtEntry::segment(
            0,      // base (doesn't matter in long mode)
            0xFFFF, // limit (doesn't matter in long mode)
            0x9A,   // P=1, DPL=00, S=1, Type=1010 (code)
            0x0A,   // G=1, L=1, DB=0, AVL=0
        );

        // Index 2: Kernel data (ring 0, writable)
        // Access byte: P=1, DPL=00, S=1, Type=0010 (data/write)
        self.entries[2] = GdtEntry::segment(
            0,
            0xFFFF,
            0x92,   // P=1, DPL=00, S=1, Type=0010 (data)
            0x00,   // standard
        );

        // Index 3: User code (ring 3, executable)
        // Access byte: P=1, DPL=11, S=1, Type=1010 (code)
        self.entries[3] = GdtEntry::segment(
            0,
            0xFFFF,
            0xFA,   // P=1, DPL=11, S=1, Type=1010 (code)
            0x0A,   // G=1, L=1, DB=0, AVL=0
        );

        // Index 4: User data (ring 3, writable)
        // Access byte: P=1, DPL=11, S=1, Type=0010 (data/write)
        self.entries[4] = GdtEntry::segment(
            0,
            0xFFFF,
            0xF2,   // P=1, DPL=11, S=1, Type=0010 (data)
            0x00,   // standard
        );

        // Index 5: TSS descriptor (we'll set this up properly later)
        self.entries[5] = GdtEntry::null();
    }

    pub fn as_ptr(&self) -> *const u64 {
        self.entries.as_ptr() as *const u64
    }

    pub fn len(&self) -> u16 {
        (mem::size_of_val(&self.entries) - 1) as u16
    }
}

static mut GDT: GdtManager = GdtManager::new();

/// Initialize the Global Descriptor Table
/// 
/// # Safety
/// 
/// Must be called exactly once at kernel startup before any segment operations.
/// The GDT is loaded via LGDT instruction which requires no interrupts during transition.
pub unsafe fn init() {
    GDT.init();
    
    // Load GDT using LGDT instruction
    // GDTR format: [0:15] = limit, [16:79] = base
    let gdtr_value: u64 = (GDT.len() as u64) | ((GDT.as_ptr() as u64) << 16);
    
    asm!(
        "lgdt [{}]",
        in(reg) &gdtr_value as *const u64,
        options(nostack)
    );
    
    // Load code segment (ring 0 kernel code = index 1 << 3 = 8)
    asm!(
        "push 0x8",                   // kernel code segment (1 << 3)
        "lea rax, [rip + 2f]",
        "push rax",
        "retfq",
        "2:",
        options(nostack)
    );
    
    // Load data segments
    // Ring 0 kernel data = index 2 << 3 = 16
    let data_seg: u16 = 16;
    asm!(
        "mov ds, {0:x}",
        "mov es, {0:x}", 
        "mov fs, {0:x}",
        "mov gs, {0:x}",
        "mov ss, {0:x}",
        in(reg) data_seg,
        options(nostack)
    );
}
