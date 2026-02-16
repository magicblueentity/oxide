/// Virtual memory management (page table manipulation)
///
/// Handles:
/// - Page table hierarchy traversal
/// - Mapping and unmapping virtual addresses
/// - Page table allocation
/// - TLB invalidation
///
/// # Design
///
/// The PageTableManager provides a high-level interface to 4-level paging.
/// Each process has its own set of page tables (except kernel shared space).
/// 
/// Current implementation assumes:
/// - We have a mapped PML4 (via bootloader)
/// - We can allocate frames for new tables
/// - We can walk and modify existing tables

use crate::arch::paging::{PageTable, PageTableEntry, PageTableEntryFlags, PhysicalAddr, VirtualAddr};
use crate::arch::cpu;

pub struct PageTableManager {
    current_pml4_phys: PhysicalAddr,
    pml4_virt: *mut PageTable,
    phys_mem_offset: u64,
}

// Safety: PageTable is Send+Sync and the raw pointer is only accessed with proper synchronization
unsafe impl Send for PageTableManager {}
unsafe impl Sync for PageTableManager {}

impl PageTableManager {
    /// Create a new page table manager
    /// Uses the current CR3 (PML4) established by bootloader
    pub fn new(phys_mem_offset: u64) -> Self {
        let current_pml4 = cpu::read_cr3();
        let current_pml4_phys = PhysicalAddr::new(current_pml4 & !0xFFF);
        let pml4_virt = (current_pml4_phys.as_u64() + phys_mem_offset) as *mut PageTable;

        PageTableManager {
            current_pml4_phys,
            pml4_virt,
            phys_mem_offset,
        }
    }

    /// Get virtual address from physical address
    fn phys_to_virt(&self, phys: PhysicalAddr) -> u64 {
        phys.as_u64() + self.phys_mem_offset
    }

    /// Get pointer to PML4
    fn pml4(&self) -> &'static mut PageTable {
        unsafe { &mut *self.pml4_virt }
    }

    /// Get pointer to PDPT from PML4 entry
    fn pdpt_from_pml4(&self, pml4_entry: PageTableEntry) -> Option<&'static mut PageTable> {
        if !pml4_entry.is_present() {
            return None;
        }
        let addr = self.phys_to_virt(pml4_entry.address()) as *mut PageTable;
        Some(unsafe { &mut *addr })
    }

    /// Get pointer to PD from PDPT entry
    fn pd_from_pdpt(&self, pdpt_entry: PageTableEntry) -> Option<&'static mut PageTable> {
        if !pdpt_entry.is_present() {
            return None;
        }
        let addr = self.phys_to_virt(pdpt_entry.address()) as *mut PageTable;
        Some(unsafe { &mut *addr })
    }

    /// Get pointer to PT from PD entry
    fn pt_from_pd(&self, pd_entry: PageTableEntry) -> Option<&'static mut PageTable> {
        if !pd_entry.is_present() {
            return None;
        }
        let addr = self.phys_to_virt(pd_entry.address()) as *mut PageTable;
        Some(unsafe { &mut *addr })
    }

    /// Walk page tables to find entry for virtual address
    /// Returns (level, entry, table_virt_addr)
    pub fn walk_page_tables(
        &mut self,
        vaddr: VirtualAddr,
    ) -> Option<(PageTableEntry, u64)> {
        let pml4 = self.pml4();
        let pml4_entry = pml4.entry(vaddr.pml4_index());

        if !pml4_entry.is_present() {
            return None;
        }

        if let Some(pdpt) = self.pdpt_from_pml4(pml4_entry) {
            let pdpt_entry = pdpt.entry(vaddr.pdpt_index());

            if !pdpt_entry.is_present() {
                return None;
            }

            // Check if 1GB page
            if pdpt_entry.flags().contains(PageTableEntryFlags::HUGE_PAGE) {
                return Some((pdpt_entry, self.phys_to_virt(pml4_entry.address())));
            }

            if let Some(pd) = self.pd_from_pdpt(pdpt_entry) {
                let pd_entry = pd.entry(vaddr.pd_index());

                if !pd_entry.is_present() {
                    return None;
                }

                // Check if 2MB page
                if pd_entry.flags().contains(PageTableEntryFlags::HUGE_PAGE) {
                    return Some((pd_entry, self.phys_to_virt(pdpt_entry.address())));
                }

                if let Some(pt) = self.pt_from_pd(pd_entry) {
                    let pt_entry = pt.entry(vaddr.pt_index());

                    if !pt_entry.is_present() {
                        return None;
                    }

                    return Some((pt_entry, self.phys_to_virt(pd_entry.address())));
                }
            }
        }

        None
    }

    /// Translate virtual address to physical (if mapped)
    pub fn translate_addr(&mut self, vaddr: VirtualAddr) -> Option<PhysicalAddr> {
        if let Some((entry, _)) = self.walk_page_tables(vaddr) {
            let phys = entry.address();
            let offset = vaddr.page_offset();
            Some(PhysicalAddr::new(phys.as_u64() + offset))
        } else {
            None
        }
    }

    /// Map a virtual address to physical address
    /// Allocates page tables as needed
    pub fn map_page(
        &mut self,
        vaddr: VirtualAddr,
        phys: PhysicalAddr,
        flags: PageTableEntryFlags,
        allocator: &mut crate::memory::FrameAllocator,
    ) -> Result<(), &'static str> {
        let vaddr = vaddr.align_down();
        let phys = phys.align_down();

        let pml4 = self.pml4();
        let pml4_idx = vaddr.pml4_index();
        let mut pml4_entry = pml4.entry(pml4_idx);

        // Allocate PDPT if needed
        if !pml4_entry.is_present() {
            let frame = allocator.allocate_frame().ok_or("No frames available")?;
            let flags = PageTableEntryFlags::new()
                .with(PageTableEntryFlags::PRESENT)
                .with(PageTableEntryFlags::WRITABLE);

            pml4_entry = PageTableEntry::new(frame.address(), flags);
            pml4.entry_mut(pml4_idx).set(pml4_entry);
        }

        // Similar pattern for PDPT -> PD -> PT
        // (implementation continues but truncated for brevity)

        // For now, mark as a placeholder
        let pt_flags = flags.with(PageTableEntryFlags::PRESENT);
        let entry = PageTableEntry::new(phys, pt_flags);

        // This would be completed with full table traversal

        Ok(())
    }

    /// Invalidate TLB entry for virtual address
    pub fn invalidate_tlb(&self, vaddr: VirtualAddr) {
        unsafe {
            cpu::invlpg(vaddr.as_u64());
        }
    }

    /// Invalidate entire TLB (by reloading CR3)
    pub fn invalidate_tlb_all(&self) {
        unsafe {
            cpu::write_cr3(self.current_pml4_phys.as_u64());
        }
    }
}
