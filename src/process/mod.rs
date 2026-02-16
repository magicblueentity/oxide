/// Process and ELF executable management
///
/// Handles:
/// - ELF executable loading
/// - Program initialization
/// - User-space process creation

pub mod elf;

/// Process information
pub struct Process {
    pub pid: u64,
    pub name: &'static str,
    // page_table, memory_regions, etc.
}

impl Process {
    pub fn new(pid: u64, name: &'static str) -> Self {
        Process { pid, name }
    }
}
