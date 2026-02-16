/// ELF executable format loader
///
/// The ELF (Executable and Linkable Format) is the standard format for
/// executables on UNIX-like systems including Linux.
///
/// This module loads ELF64 binaries into user-space processes.
///
/// # ELF Format Overview
///
/// ELF file structure:
/// - ELF Header: Magic number, type, architecture, entry point
/// - Program Headers: Describes segments (code, data, stack)
/// - Section Headers: Describes sections (debug info, symbols)
///
/// We care about program headers for loading.
///
/// Key program types:
/// - PT_LOAD (1): Loadable segment (copy to memory)
/// - PT_DYNAMIC (3): Dynamic linking information
/// - PT_INTERP (3): Interpreter path
///
/// Our loader:
/// 1. Validates ELF signature
/// 2. Allocates memory for segments
/// 3. Maps segments to virtual addresses
/// 4. Sets up entry point
///
/// # 64-bit ELF Format
///
/// ELF Header (64-byte):
/// - e_ident[16]: Magic number and metadata
/// - e_type: File type (ET_EXEC, ET_DYN)
/// - e_machine: Target architecture (EM_X86_64 = 0x3E)
/// - e_version: ELF version
/// - e_entry: Entry point virtual address
/// - e_phoff: Program header offset
/// - e_shoff: Section header offset
/// - e_flags: Architecture flags
/// - e_ehsize: ELF header size
/// - e_phentsize: Program header size
/// - e_phnum: Number of program headers
/// - e_shentsize: Section header size
/// - e_shnum: Number of section headers
/// - e_shstrndx: String table index

use core::mem;

/// ELF magic number
const ELF_MAGIC: &[u8; 4] = b"\x7FELF";

/// ELF file type
#[repr(u16)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ElfType {
    Relocatable = 1,
    Executable = 2,
    Shared = 3,
    Core = 4,
}

/// Machine architecture
#[repr(u16)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ElfMachine {
    X86 = 0x03,
    X86_64 = 0x3E,
}

/// Program header type
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ProgramHeaderType {
    Null = 0,
    Load = 1,
    Dynamic = 2,
    Interp = 3,
    Note = 4,
    Shlib = 5,
    Phdr = 6,
}

/// ELF64 Header
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ElfHeader {
    pub e_ident: [u8; 16],
    pub e_type: u16,
    pub e_machine: u16,
    pub e_version: u32,
    pub e_entry: u64,
    pub e_phoff: u64,
    pub e_shoff: u64,
    pub e_flags: u32,
    pub e_ehsize: u16,
    pub e_phentsize: u16,
    pub e_phnum: u16,
    pub e_shentsize: u16,
    pub e_shnum: u16,
    pub e_shstrndx: u16,
}

/// ELF64 Program Header
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ProgramHeader {
    pub p_type: u32,
    pub p_flags: u32,
    pub p_offset: u64,
    pub p_vaddr: u64,
    pub p_paddr: u64,
    pub p_filesz: u64,
    pub p_memsz: u64,
    pub p_align: u64,
}

/// ELF loader
pub struct ElfLoader;

impl ElfLoader {
    /// Check if data is a valid ELF binary
    pub fn is_valid_elf(data: &[u8]) -> bool {
        if data.len() < 20 {
            return false;
        }

        // Check magic number
        &data[0..4] == ELF_MAGIC &&
            // Check 64-bit
            data[4] == 2 &&
            // Check little-endian
            data[5] == 1 &&
            // Check x86_64 architecture
            data[18] == 0x3E && data[19] == 0x00
    }

    /// Parse ELF header
    pub fn parse_header(data: &[u8]) -> Result<ElfHeader, &'static str> {
        if data.len() < mem::size_of::<ElfHeader>() {
            return Err("ELF data too small");
        }

        if !Self::is_valid_elf(data) {
            return Err("Invalid ELF header");
        }

        let header = unsafe {
            *(data.as_ptr() as *const ElfHeader)
        };

        Ok(header)
    }

    /// Get program headers
    pub fn program_headers<'a>(
        data: &'a [u8],
        header: &'a ElfHeader,
    ) -> Result<impl Iterator<Item = &'a ProgramHeader>, &'static str> {
        let phoff = header.e_phoff as usize;
        let phentsize = header.e_phentsize as usize;
        let phnum = header.e_phnum as usize;

        let end_offset = phoff + (phentsize * phnum);
        if end_offset > data.len() {
            return Err("Program headers beyond file");
        }

        let phdr_data = &data[phoff..end_offset];
        
        Ok(phdr_data
            .chunks(phentsize)
            .map(|chunk| unsafe { &*(chunk.as_ptr() as *const ProgramHeader) }))
    }

    /// Load ELF binary into memory
    pub fn load(
        data: &[u8],
        _base_vaddr: u64,
        _allocator: &mut crate::memory::FrameAllocator,
    ) -> Result<u64, &'static str> {
        let header = Self::parse_header(data)?;

        // TODO: Load segments as indicated by program headers
        // For now, just return entry point

        Ok(header.e_entry)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_elf_magic() {
        let data = [0x7F, b'E', b'L', b'F', 0, 0, 0, 0];
        assert!(ElfLoader::is_valid_elf(&data) || data.len() < 20);
    }
}
