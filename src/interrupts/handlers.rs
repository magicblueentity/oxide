/// Interrupt service routine (ISR) handlers  
///
/// These provide exception handling for CPU exceptions (vectors 0-31).
/// In a production kernel, these would implement full exception dispatching.
///
/// Note: ISR entry points require assembly stubs (in src/arch/exception_stubs.s)
/// that save registers and call these handlers with proper argument passing.

/// Generic exception handler - target of ISR stubs
/// 
/// Called with:
/// - vector (ESI/RDI): Exception vector number (0-31)
/// - error_code (RDX/RSI): Error code from CPU (or 0)
pub extern "C" fn handle_exception(vector: u8, error_code: u64) -> ! {
    panic!(
        "Unhandled exception {}: {} (error code: 0x{:x})",
        vector,
        crate::interrupts::exception_name(vector),
        error_code
    );
}

/// Page fault (#PF) handler - exception vector 14
pub extern "C" fn handle_page_fault(vector: u8, error_code: u64) -> ! {
    let cr2 = crate::arch::cpu::read_cr2();
    let p = (error_code &1) != 0;      // Present bit
    let w = (error_code & 2) != 0;      // Write bit
    let u = (error_code & 4) != 0;      // User bit
    
    panic!(
        "Page fault at 0x{:x}\n\
         Error: {} {} {}\n\
         Exception {}: {}\n\
         Code: 0x{:x}",
        cr2,
        if p { "P" } else { "NP" },
        if w { "W" } else { "R" },
        if u { "U" } else { "K" },
        vector,
        crate::interrupts::exception_name(vector),
        error_code
    );
}

// Simple ISR stubs - these are registered with the IDT
// In production, these would be full assembly stubs with register saving.
// For now, we just provide simple function pointers that can be loaded into the IDT.

use core::arch::asm;

// ISR functions - simple stubs that just halt the CPU for now
// A real kernel would implement proper register save/restore and context creation here

#[no_mangle]
pub extern "C" fn isr_0() -> ! {
    panic!("Divide by zero exception");
}

#[no_mangle]
pub extern "C" fn isr_1() -> ! {
    panic!("Debug exception");
}

#[no_mangle]
pub extern "C" fn isr_2() -> ! {
    panic!("Non-maskable interrupt");
}

#[no_mangle]
pub extern "C" fn isr_3() -> ! {
    panic!("Breakpoint exception");
}

#[no_mangle]
pub extern "C" fn isr_4() -> ! {
    panic!("Overflow exception");
}

#[no_mangle]
pub extern "C" fn isr_5() -> ! {
    panic!("BOUND range exceeded");
}

#[no_mangle]
pub extern "C" fn isr_6() -> ! {
    panic!("Invalid opcode");
}

#[no_mangle]
pub extern "C" fn isr_7() -> ! {
    panic!("Device not available (FPU)");
}

#[no_mangle]
pub extern "C" fn isr_8() -> ! {
    panic!("Double fault");
}

#[no_mangle]
pub extern "C" fn isr_9() -> ! {
    panic!("Coprocessor segment overrun");
}

#[no_mangle]
pub extern "C" fn isr_10() -> ! {
    panic!("Invalid TSS");
}

#[no_mangle]
pub extern "C" fn isr_11() -> ! {
    panic!("Segment not present");
}

#[no_mangle]
pub extern "C" fn isr_12() -> ! {
    panic!("Stack fault");
}

#[no_mangle]
pub extern "C" fn isr_13() -> ! {
    panic!("General protection fault");
}

#[no_mangle]
pub extern "C" fn isr_14() -> ! {
    panic!("Page fault");
}

#[no_mangle]
pub extern "C" fn isr_15() -> ! {
    panic!("Reserved exception (15)");
}

#[no_mangle]
pub extern "C" fn isr_16() -> ! {
    panic!("Floating point exception");
}

#[no_mangle]
pub extern "C" fn isr_17() -> ! {
    panic!("Alignment check");
}

#[no_mangle]
pub extern "C" fn isr_18() -> ! {
    panic!("Machine check");
}

#[no_mangle]
pub extern "C" fn isr_19() -> ! {
    panic!("SIMD floating point exception");
}

#[no_mangle]
pub extern "C" fn isr_20() -> ! {
    panic!("Virtualization exception");
}

#[no_mangle]
pub extern "C" fn isr_21() -> ! {
    panic!("Control protection exception");
}

#[no_mangle]
pub extern "C" fn isr_22() -> ! {
    panic!("Reserved exception (22)");
}

#[no_mangle]
pub extern "C" fn isr_23() -> ! {
    panic!("Reserved exception (23)");
}

#[no_mangle]
pub extern "C" fn isr_24() -> ! {
    panic!("Reserved exception (24)");
}

#[no_mangle]
pub extern "C" fn isr_25() -> ! {
    panic!("Reserved exception (25)");
}

#[no_mangle]
pub extern "C" fn isr_26() -> ! {
    panic!("Reserved exception (26)");
}

#[no_mangle]
pub extern "C" fn isr_27() -> ! {
    panic!("Reserved exception (27)");
}

#[no_mangle]
pub extern "C" fn isr_28() -> ! {
    panic!("Hypervisor injection exception");
}

#[no_mangle]
pub extern "C" fn isr_29() -> ! {
    panic!("VMM communication exception");
}

#[no_mangle]
pub extern "C" fn isr_30() -> ! {
    panic!("Security exception");
}

#[no_mangle]
pub extern "C" fn isr_31() -> ! {
    panic!("Reserved exception (31)");
}
