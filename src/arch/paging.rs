/// x86_64 Paging structures (4-level hierarchical page tables)
///
/// x86_64 uses 4-level hierarchical paging:
/// - PML4 (Page Map Level 4) - selects upper-level descriptor
/// - PDPT (Page Directory Pointer Table) - selects directory
/// - PD (Page Directory) - selects table or 2MB page
/// - PT (Page Table) - selects 4KB page
///
/// Virtual address format:
/// - Bits 0-11: Page offset within 4KB page
/// - Bits 12-20: Page table index
/// - Bits 21-29: Page directory index
/// - Bits 30-38: PDPT index
/// - Bits 39-47: PML4 index
/// - Bits 48-63: Sign extension (must match bit 47)
///
/// Page table entry format (all levels have same structure):
/// - Bit 0: Present (P)
/// - Bit 1: Write (W) - writable
/// - Bit 2: User (U) - accessible from ring 3
/// - Bit 3: Write-through (WT)
/// - Bit 4: Cache-disable (CD)
/// - Bit 5: Accessed (A) - set by CPU on access
/// - Bit 6: Dirty (D) - set by CPU on write
/// - Bit 7: Page size (PS) - 1 = 2MB/1GB, 0 = 4KB
/// - Bits 8-62: Physical address >> 12
/// - Bit 63: Execution-disabled (NX) - if EFER.NXE set

use core::fmt;

const PAGE_SIZE: usize = 4096;
const PAGE_SHIFT: usize = 12;

/// Virtual address for paging
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct VirtualAddr(pub u64);

impl VirtualAddr {
    pub fn new(addr: u64) -> Self {
        VirtualAddr(addr & 0x0000_FFFF_FFFF_FFFF)  // 48-bit canonical address
    }

    pub fn as_u64(&self) -> u64 {
        self.0
    }

    pub fn page_offset(&self) -> u64 {
        self.0 & 0xFFF
    }

    pub fn pt_index(&self) -> usize {
        ((self.0 >> 12) & 0x1FF) as usize
    }

    pub fn pd_index(&self) -> usize {
        ((self.0 >> 21) & 0x1FF) as usize
    }

    pub fn pdpt_index(&self) -> usize {
        ((self.0 >> 30) & 0x1FF) as usize
    }

    pub fn pml4_index(&self) -> usize {
        ((self.0 >> 39) & 0x1FF) as usize
    }

    pub fn align_down(&self) -> VirtualAddr {
        VirtualAddr(self.0 & !0xFFF)
    }

    pub fn align_up(&self) -> VirtualAddr {
        if self.page_offset() == 0 {
            *self
        } else {
            VirtualAddr((self.0 + PAGE_SIZE as u64) & !0xFFF)
        }
    }
}

impl fmt::Debug for VirtualAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_fmt(format_args!("VirtAddr(0x{:x})", self.0))
    }
}

impl fmt::Display for VirtualAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_fmt(format_args!("0x{:x}", self.0))
    }
}

/// Physical address (only lower 52 bits are used in x86_64)
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PhysicalAddr(pub u64);

impl PhysicalAddr {
    pub fn new(addr: u64) -> Self {
        PhysicalAddr(addr & 0x000F_FFFF_FFFF_FFFF)
    }

    pub fn as_u64(&self) -> u64 {
        self.0
    }

    pub fn align_down(&self) -> PhysicalAddr {
        PhysicalAddr(self.0 & !0xFFF)
    }

    pub fn align_up(&self) -> PhysicalAddr {
        if self.0 & 0xFFF == 0 {
            *self
        } else {
            PhysicalAddr((self.0 + PAGE_SIZE as u64) & !0xFFF)
        }
    }
}

impl fmt::Debug for PhysicalAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_fmt(format_args!("PhysAddr(0x{:x})", self.0))
    }
}

impl fmt::Display for PhysicalAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_fmt(format_args!("0x{:x}", self.0))
    }
}

/// Page table entry flags
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct PageTableEntryFlags(pub u64);

impl PageTableEntryFlags {
    pub const PRESENT: u64 = 1 << 0;
    pub const WRITABLE: u64 = 1 << 1;
    pub const USER_ACCESSIBLE: u64 = 1 << 2;
    pub const WRITE_THROUGH: u64 = 1 << 3;
    pub const CACHE_DISABLED: u64 = 1 << 4;
    pub const ACCESSED: u64 = 1 << 5;
    pub const DIRTY: u64 = 1 << 6;
    pub const HUGE_PAGE: u64 = 1 << 7;
    pub const GLOBAL: u64 = 1 << 8;
    pub const NO_EXECUTE: u64 = 1 << 63;

    pub fn new() -> Self {
        PageTableEntryFlags(0)
    }

    pub fn with(mut self, flag: u64) -> Self {
        self.0 |= flag;
        self
    }

    pub fn without(mut self, flag: u64) -> Self {
        self.0 &= !flag;
        self
    }

    pub fn contains(&self, flag: u64) -> bool {
        (self.0 & flag) != 0
    }

    pub fn is_present(&self) -> bool {
        self.contains(Self::PRESENT)
    }

    pub fn is_writable(&self) -> bool {
        self.contains(Self::WRITABLE)
    }

    pub fn is_user_accessible(&self) -> bool {
        self.contains(Self::USER_ACCESSIBLE)
    }

    pub fn flags_value(&self) -> u64 {
        self.0
    }
}

/// Page table entry
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct PageTableEntry(pub u64);

impl PageTableEntry {
    pub const fn empty() -> Self {
        PageTableEntry(0)
    }

    pub fn new(phys_addr: PhysicalAddr, flags: PageTableEntryFlags) -> Self {
        PageTableEntry((phys_addr.0 & !0xFFF) | flags.flags_value())
    }

    pub fn address(&self) -> PhysicalAddr {
        PhysicalAddr(self.0 & 0x000F_FFFF_FFFF_F000)
    }

    pub fn flags(&self) -> PageTableEntryFlags {
        PageTableEntryFlags(self.0 & 0xFFF)
    }

    pub fn is_present(&self) -> bool {
        self.flags().is_present()
    }

    pub fn is_writable(&self) -> bool {
        self.flags().is_writable()
    }

    pub fn is_user_accessible(&self) -> bool {
        self.flags().is_user_accessible()
    }

    pub fn set(&mut self, entry: PageTableEntry) {
        self.0 = entry.0;
    }
}

/// Page table (contains 512 entries)
#[repr(align(4096))]
pub struct PageTable {
    entries: [PageTableEntry; 512],
}

// Safety: PageTable contains only Copy types and is accessed with proper synchronization
unsafe impl Send for PageTable {}
unsafe impl Sync for PageTable {}

impl PageTable {
    pub const fn new() -> Self {
        PageTable {
            entries: [PageTableEntry::empty(); 512],
        }
    }

    pub fn entry(&self, index: usize) -> PageTableEntry {
        if index >= 512 {
            PageTableEntry::empty()
        } else {
            self.entries[index]
        }
    }

    pub fn entry_mut(&mut self, index: usize) -> &mut PageTableEntry {
        &mut self.entries[index]
    }

    pub fn entries(&self) -> &[PageTableEntry; 512] {
        &self.entries
    }

    pub fn entries_mut(&mut self) -> &mut [PageTableEntry; 512] {
        &mut self.entries
    }

    pub fn iter(&self) -> impl Iterator<Item = &PageTableEntry> {
        self.entries.iter()
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut PageTableEntry> {
        self.entries.iter_mut()
    }
}

impl fmt::Debug for PageTable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PageTable")
            .field("entries", &self.entries.len())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_virtual_addr() {
        let va = VirtualAddr::new(0x0000_1234_5678_9ABC);
        assert_eq!(va.page_offset(), 0xABC);
        assert_eq!(va.pt_index(), 0xFE);
        assert_eq!(va.pd_index(), 0x159);
        assert_eq!(va.pdpt_index(), 0x2B5);
        assert_eq!(va.pml4_index(), 0x34);
    }

    #[test]
    fn test_page_flags() {
        let flags = PageTableEntryFlags::new()
            .with(PageTableEntryFlags::PRESENT)
            .with(PageTableEntryFlags::WRITABLE);
        
        assert!(flags.is_present());
        assert!(flags.is_writable());
        assert!(!flags.is_user_accessible());
    }
}
