/// Utility functions and helpers
///
/// Miscellaneous helpers that don't fit elsewhere.
/// Keep this lightweight.

/// Delay for a certain number of CPU cycles
pub fn delay_cycles(cycles: u64) {
    for _ in 0..cycles {
        crate::arch::cpu::nop();
    }
}

/// Delay for milliseconds (approximate)
pub fn delay_ms(ms: u64) {
    // Very rough approximation
    // Actual timing depends on CPU frequency
    // For 2.4 GHz: 2,400,000 cycles per ms
    // This is inaccurate but okay for early boot
    let cycles = ms * 2_400_000 / 10;  // Very loose estimate
    delay_cycles(cycles);
}

/// Align value up to power of 2
pub const fn align_up(value: u64, align: u64) -> u64 {
    (value + align - 1) / align * align
}

/// Align value down to power of 2
pub const fn align_down(value: u64, align: u64) -> u64 {
    value / align * align
}

/// Check if value is aligned
pub const fn is_aligned(value: u64, align: u64) -> bool {
    value % align == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_align_up() {
        assert_eq!(align_up(10, 4), 12);
        assert_eq!(align_up(8, 4), 8);
        assert_eq!(align_up(1, 4096), 4096);
    }

    #[test]
    fn test_align_down() {
        assert_eq!(align_down(15, 4), 12);
        assert_eq!(align_down(8, 4), 8);
    }

    #[test]
    fn test_is_aligned() {
        assert!(is_aligned(4096, 4096));
        assert!(!is_aligned(4097, 4096));
    }
}
