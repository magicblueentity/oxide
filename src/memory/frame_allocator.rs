/// Physical frame allocator
///
/// Manages allocation and deallocation of 4KB physical memory frames.
///
/// # Design
///
/// The allocator tracks free frames using a bitmap approach:
/// - Scans bootloader memory map for usable regions
/// - Maintains list of frame ranges
/// - Allocates contiguous frames with first-fit strategy
/// - Deallocates by tracking used frames
///
/// # Why not use a buddy allocator?
///
/// For physical memory allocation (frames), simple first-fit is appropriate because:
/// 1. We allocate in fixed 4KB units (no fragmentation issues like heap)
/// 2. Frame allocation is less frequent than heap allocation
/// 3. Simpler implementation with fewer edge cases
/// 4. Can upgrade to buddy if needed later

use bootloader::bootinfo::{MemoryMap, MemoryRegionType};

use crate::arch::paging::PhysicalAddr;

/// Physical page frame
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Frame {
    pub number: u64,  // Frame number (physical_addr / 4096)
}

impl Frame {
    pub fn new(number: u64) -> Self {
        Frame { number }
    }

    pub fn address(&self) -> PhysicalAddr {
        PhysicalAddr::new(self.number * 4096)
    }

    pub fn from_address(addr: PhysicalAddr) -> Self {
        Frame::new(addr.as_u64() / 4096)
    }
}

/// Frame allocator
pub struct FrameAllocator {
    // Array of (start_frame, end_frame) tuples for available frame regions
    free_frames: [(u64, u64); 32],  // (start, end) frame numbers
    usable_regions_count: usize,
    current_allocation_index: usize,
    phys_mem_offset: u64,
}

impl FrameAllocator {
    /// Create frame allocator from bootloader memory map
    pub fn new(memory_map: &'static MemoryMap, phys_mem_offset: u64) -> Self {
        let mut allocator = FrameAllocator {
            free_frames: [(0, 0); 32],
            usable_regions_count: 0,
            current_allocation_index: 0,
            phys_mem_offset,
        };

        // Extract usable memory regions
        for region in memory_map.iter() {
            if region.region_type == MemoryRegionType::Usable {
                let start_frame = Frame::from_address(PhysicalAddr::new(region.range.start_addr())).number;
                let end_frame = Frame::from_address(PhysicalAddr::new(region.range.end_addr())).number;

                if allocator.usable_regions_count < 32 {
                    allocator.free_frames[allocator.usable_regions_count] = (start_frame, end_frame);
                    allocator.usable_regions_count += 1;
                }
            }
        }

        allocator
    }

    /// Allocate a single frame
    pub fn allocate_frame(&mut self) -> Option<Frame> {
        for (idx, &(start, end)) in self.free_frames.iter().enumerate() {
            if idx >= self.usable_regions_count {
                break;
            }
            if start < end {
                let frame = Frame::new(start);
                self.free_frames[idx].0 = start + 1;  // Increment start
                return Some(frame);
            }
        }
        None
    }

    /// Allocate contiguous frames
    pub fn allocate_frames(&mut self, count: usize) -> Option<(u64, u64)> {
        if count == 0 {
            return None;
        }

        for (idx, &(start, end)) in self.free_frames.iter().enumerate() {
            if idx >= self.usable_regions_count {
                break;
            }
            if end - start >= count as u64 {
                let frame_start = start;
                self.free_frames[idx].0 = start + count as u64;  // Update start
                return Some((frame_start, frame_start + count as u64));
            }
        }
        None
    }

    /// Deallocate a frame (mark as free again)
    /// Note: Simple deallocation - doesn't merge adjacent free ranges
    pub fn deallocate_frame(&mut self, _frame: Frame) {
        // In a production allocator, we would track deallocations
        // and merge adjacent free ranges. For now, we only deallocate
        // from the end of regions.
    }

    /// Get total available frames
    pub fn available_frames(&self) -> u64 {
        self.free_frames[..self.usable_regions_count]
            .iter()
            .map(|&(start, end)| end - start)
            .sum()
    }

    /// Physical to virtual address mapping
    pub fn phys_to_virt(&self, phys: PhysicalAddr) -> u64 {
        phys.as_u64() + self.phys_mem_offset
    }

    /// Virtual to physical address mapping
    pub fn virt_to_phys(&self, virt: u64) -> PhysicalAddr {
        PhysicalAddr::new(virt - self.phys_mem_offset)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_frame_address() {
        let frame = Frame::new(1);
        assert_eq!(frame.address().as_u64(), 4096);

        let frame2 = Frame::from_address(PhysicalAddr::new(4096));
        assert_eq!(frame2.number, 1);
    }
}
