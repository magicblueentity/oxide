/// Kernel panic handler
///
/// Called when a panic occurs in the kernel.
/// Logs the panic message and halts the CPU.
///
/// In production, this would:
/// - Log to persistent storage
/// - Generate kernel dump
/// - Attempt recovery
/// - Notify debugger

use core::panic::PanicInfo;
use alloc::string::String;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    // Disable interrupts to prevent further processing
    crate::arch::cpu::disable_interrupts();

    use crate::println_kernel;
    
    println_kernel!("\n KERNEL PANIC - HALTING CPU");
    println_kernel!("═══════════════════════════════════════════");

    if let Some(location) = info.location() {
        println_kernel!(
            "panic at {}:{}:{}",
            location.file(),
            location.line(),
            location.column()
        );
    }

    if let Some(msg) = info.payload().downcast_ref::<&str>() {
        println_kernel!("message: {}", msg);
    } else if let Some(msg) = info.payload().downcast_ref::<String>() {
        println_kernel!("message: {}", msg);
    }

    println_kernel!("\nSystem halted.\n");

    // Halt forever
    loop {
        crate::arch::cpu::halt();
    }
}

/// Assert that a condition is true, panic if false
#[macro_export]
macro_rules! assert_kernel {
    ($cond:expr) => {
        if !$cond {
            panic!("assertion failed: {}", stringify!($cond));
        }
    };
    ($cond:expr, $($arg:tt)*) => {
        if !$cond {
            panic!("assertion failed: {}, {}", stringify!($cond), format_args!($($arg)*));
        }
    };
}

/// Assert equal, panic if not
#[macro_export]
macro_rules! assert_eq {
    ($left:expr, $right:expr) => {
        if $left != $right {
            panic!(
                "assertion failed: {} != {}",
                stringify!($left),
                stringify!($right)
            );
        }
    };
}
