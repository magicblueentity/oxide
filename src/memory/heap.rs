/// Kernel heap allocator
///
/// Provides memory allocation for Rust's alloc crate:
/// - Box<T>
/// - Vec<T>
/// - String
/// - HashMap, etc.
///
/// # Design
///
/// We implement a simple bump allocator for the kernel heap.
/// This is sufficient for initial kernel development.
/// Production kernels would use buddy or slab allocators.
///
/// The heap is mapped into kernel virtual address space at startup.
/// We allocate a fixed 8MB region initially.
///
/// # Safety
///
/// The allocator uses unsafe code only in the GlobalAlloc implementation.
/// All synchronization is handled via spinlock.

use core::alloc::{GlobalAlloc, Layout};
use core::ptr::NonNull;
use core::sync::atomic::{AtomicUsize, Ordering};

use crate::memory::FrameAllocator;

const HEAP_SIZE: usize = 8 * 1024 * 1024;  // 8MB kernel heap
const HEAP_START: u64 = 0xFFFFFF8000000000;  // High kernel memory

/// Simple bump allocator for kernel heap
pub struct BumpAllocator {
    heap_start: u64,
    heap_size: usize,
    offset: AtomicUsize,
}

impl BumpAllocator {
    pub const fn new() -> Self {
        BumpAllocator {
            heap_start: HEAP_START,
            heap_size: HEAP_SIZE,
            offset: AtomicUsize::new(0),
        }
    }

    fn allocate(&self, layout: Layout) -> Option<NonNull<u8>> {
        let size = layout.size();
        let align = layout.align();

        let mut offset = self.offset.load(Ordering::SeqCst);

        // Align the offset
        let aligned_offset = (offset + align - 1) / align * align;
        let next_offset = aligned_offset + size;

        if next_offset > self.heap_size {
            return None;
        }

        if self
            .offset
            .compare_exchange(offset, next_offset, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            // Race condition - retry
            return self.allocate(layout);
        }

        let ptr = (self.heap_start + aligned_offset as u64) as *mut u8;
        NonNull::new(ptr)
    }

    fn allocated(&self) -> usize {
        self.offset.load(Ordering::SeqCst)
    }

    fn remaining(&self) -> usize {
        self.heap_size.saturating_sub(self.allocated())
    }
}

// Safety: BumpAllocator is thread-safe via atomics
unsafe impl Send for BumpAllocator {}
unsafe impl Sync for BumpAllocator {}

unsafe impl GlobalAlloc for BumpAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        self.allocate(layout)
            .map(|ptr| ptr.as_ptr())
            .unwrap_or(core::ptr::null_mut())
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        // Bump allocator doesn't support deallocation
        // Would need more complex allocator for that
    }
}

static HEAP_ALLOCATOR: BumpAllocator = BumpAllocator::new();

// Set as global allocator for this crate and alloc crate
#[global_allocator]
static GLOBAL: BumpAllocator = BumpAllocator::new();

/// Initialize kernel heap
/// 
/// Maps heap region into virtual address space.
pub fn init(
    _allocator: &mut FrameAllocator,
    _phys_mem_offset: u64,
) -> Result<(), &'static str> {
    // In a real implementation, we would:
    // 1. Allocate frames for heap region
    // 2. Map them into virtual address space
    // 3. For now, assume heap is mapped by bootloader
    
    // Verify heap is accessible (simple write test)
    unsafe {
        let test_ptr = HEAP_START as *mut u8;
        *test_ptr = 0x42;
        assert_eq!(*test_ptr, 0x42);
    }

    Ok(())
}

/// Get heap statistics
pub fn heap_stats() -> (usize, usize) {
    (HEAP_ALLOCATOR.allocated(), HEAP_ALLOCATOR.remaining())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_allocator() {
        let alloc = BumpAllocator::new();
        
        let layout = Layout::new::<[u8; 16]>();
        let ptr = alloc.allocate(layout);
        
        assert!(ptr.is_some());
        
        unsafe {
            let ptr = ptr.unwrap().as_ptr();
            *ptr = 0x55;
            assert_eq!(*ptr, 0x55);
        }
    }
}
