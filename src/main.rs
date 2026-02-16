#![no_std]
#![no_main]

extern crate alloc;

use bootloader::{BootInfo, entry_point};

mod arch;
mod memory;
mod interrupts;
mod scheduler;
mod process;
mod syscalls;
mod drivers;
mod sync;
mod panic;
mod logger;
mod util;

use memory::MemoryManager;
use logger::Logger;
use sync::Mutex;

// Static kernel state - initialized at startup
pub static LOGGER: Logger = Logger::new();
pub static MEMORY: Mutex<Option<MemoryManager>> = Mutex::new(None);

entry_point!(kernel_main);

/// Main kernel entry point
/// Called by bootloader after basic setup (paging, stack)
fn kernel_main(boot_info: &'static BootInfo) -> ! {
    // Initialize logging first for diagnostics
    LOGGER.init();
    
    println_kernel!("═══════════════════════════════════════════");
    println_kernel!("          OXIDE KERNEL BOOTING");
    println_kernel!("═══════════════════════════════════════════");
    
    println_kernel!("[*] Initializing CPU structures...");
    
    // Initialize GDT and IDT
    unsafe {
        arch::gdt::init();
        arch::idt::init();
    }
    
    println_kernel!("[+] GDT initialized");
    println_kernel!("[+] IDT initialized");
    
    // Initialize memory management
    println_kernel!("[*] Initializing memory management...");
    
    let phys_mem_offset = boot_info.physical_memory_offset;
    let mut mem_manager = MemoryManager::new(
        &boot_info.memory_map,
        phys_mem_offset,
    );
    
    mem_manager.init().expect("Failed to initialize memory management");
    *MEMORY.lock() = Some(mem_manager);
    
    println_kernel!("[+] Memory management initialized");
    println_kernel!("    Physical offset: 0x{:x}", phys_mem_offset);
    
    // Initialize interrupt handlers
    println_kernel!("[*] Setting up interrupt handlers...");
    unsafe {
        interrupts::init();
    }
    println_kernel!("[+] Interrupts initialized");
    
    // Enable interrupts
    println_kernel!("[*] Enabling interrupts...");
    unsafe {
        arch::cpu::enable_interrupts();
    }
    println_kernel!("[+] Interrupts enabled");
    
    println_kernel!("[*] Initializing scheduler...");
    scheduler::init();
    println_kernel!("[+] Scheduler initialized");
    
    println_kernel!("═══════════════════════════════════════════");
    println_kernel!("        KERNEL READY - STARTING SCHEDULER");
    println_kernel!("═══════════════════════════════════════════\n");
    
    // Start multitasking - never returns
    scheduler::run();
}
