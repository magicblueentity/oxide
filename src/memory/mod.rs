/// Memory management module
///
/// Provides abstractions for:
/// - Physical frame allocation and deallocation
/// - Virtual address space management
/// - Heap allocation (kernel memory allocator)
/// - Page table creation and modification
///
/// # Architecture
///
/// The memory system is organized in layers:
///
/// 1. **Frame Allocator** (frame_allocator.rs)
///    - Tracks free/used physical frames
///    - Allocates and deallocates physical pages
///    - Uses bitmap for fast allocation
///
/// 2. **Virtual Memory Manager** (vm.rs)
///    - Manages page table hierarchy
///    - Maps virtual to physical addresses
///    - Handles page faults (when implemented)
///
/// 3. **Heap Allocator** (heap.rs)
///    - Kernel memory allocator (alloc::vec!, alloc::boxed, etc.)
///    - Uses frame allocator as backing store
///    - Implements alloc::alloc::GlobalAlloc trait
///
/// 4. **Memory Manager** (mod.rs)
///    - Coordinates frame and heap allocation
///    - Bootstraps from bootloader memory map
///    - Main entry point for memory subsystem

pub mod frame_allocator;
pub mod vm;
pub mod heap;

use bootloader::bootinfo::MemoryMap;

pub use frame_allocator::FrameAllocator;
pub use vm::PageTableManager;

use crate::arch::paging::{PhysicalAddr, VirtualAddr};

/// Memory management system
pub struct MemoryManager {
    frame_allocator: FrameAllocator,
    vm: PageTableManager,
    phys_mem_offset: u64,
}

impl MemoryManager {
    /// Create a new memory manager from bootloader info
    /// 
    /// # Parameters
    /// - memory_map: Information about available physical memory
    /// - phys_mem_offset: Virtual address offset for physical memory mapping
    pub fn new(memory_map: &'static MemoryMap, phys_mem_offset: u64) -> Self {
        let frame_allocator = FrameAllocator::new(memory_map, phys_mem_offset);
        let vm = PageTableManager::new(phys_mem_offset);
        
        MemoryManager {
            frame_allocator,
            vm,
            phys_mem_offset,
        }
    }

    /// Initialize memory managers
    /// Sets up heap and validates memory layout
    pub fn init(&mut self) -> Result<(), &'static str> {
        // Initialize heap allocator
        heap::init(&mut self.frame_allocator, self.phys_mem_offset)?;
        
        Ok(())
    }

    pub fn frame_allocator(&mut self) -> &mut FrameAllocator {
        &mut self.frame_allocator
    }

    pub fn vm(&mut self) -> &mut PageTableManager {
        &mut self.vm
    }

    pub fn phys_mem_offset(&self) -> u64 {
        self.phys_mem_offset
    }

    /// Convert physical address to virtual address (via mapping)
    pub fn phys_to_virt(&self, phys: PhysicalAddr) -> VirtualAddr {
        VirtualAddr::new(phys.as_u64() + self.phys_mem_offset)
    }

    /// Convert virtual address to physical address (via mapping)
    pub fn virt_to_phys(&self, virt: VirtualAddr) -> Option<PhysicalAddr> {
        // This would use page table traversal to find physical address
        // For now, simple offset calculation
        if virt.as_u64() >= self.phys_mem_offset {
            Some(PhysicalAddr::new(virt.as_u64() - self.phys_mem_offset))
        } else {
            None
        }
    }
}
