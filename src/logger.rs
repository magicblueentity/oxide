/// Kernel logging system
///
/// Provides println! macro for kernel output.
/// Uses UART driver for serial output.

use core::fmt;

pub struct Logger {
    initialized: bool,
}

impl Logger {
    pub const fn new() -> Self {
        Logger {
            initialized: false,
        }
    }

    pub fn init(&self) {
        unsafe {
            // Initialize UART driver
            let _ = crate::drivers::uart::init();
        }
    }

    pub fn write_fmt(&self, args: fmt::Arguments<'_>) {
        use core::fmt::Write;
        let mut writer = LogWriter;
        let _ = writer.write_fmt(args);
    }
}

struct LogWriter;

impl fmt::Write for LogWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        crate::drivers::uart::write(s);
        Ok(())
    }
}

/// Print to kernel log
#[macro_export]
macro_rules! print_kernel {
    ($($arg:tt)*) => {{
        $crate::LOGGER.write_fmt(format_args!($($arg)*));
    }};
}

/// Print line to kernel log
#[macro_export]
macro_rules! println_kernel {
    () => {
        $crate::print_kernel!("\n");
    };
    ($($arg:tt)*) => {{
        $crate::print_kernel!("{}\n", format_args!($($arg)*));
    }};
}
