/// Device driver framework
///
/// Provides abstraction for hardware drivers:
/// - Unit testing abstraction (trait-based)
/// - Common driver patterns
/// - Hardware-specific drivers
///
/// Drivers communicate with hardware through:
/// - Memory-mapped I/O (MMIO)
/// - Port I/O (x86_64 IN/OUT instructions)
/// - Interrupts

pub mod uart;

use core::fmt;

/// Driver trait - all drivers implement this
pub trait Driver {
    fn name(&self) -> &'static str;
    fn init(&mut self) -> Result<(), DriverError>;
    fn shutdown(&mut self);
}

/// Driver error type
#[derive(Debug, Clone, Copy)]
pub enum DriverError {
    NotFound,
    AlreadyInitialized,
    HardwareError,
    Unsupported,
}

impl fmt::Display for DriverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DriverError::NotFound => write!(f, "Driver not found"),
            DriverError::AlreadyInitialized => write!(f, "Driver already initialized"),
            DriverError::HardwareError => write!(f, "Hardware error"),
            DriverError::Unsupported => write!(f, "Unsupported operation"),
        }
    }
}

/// Console driver for kernel output
pub struct ConsoleDriver {
    initialized: bool,
}

impl ConsoleDriver {
    pub fn new() -> Self {
        ConsoleDriver {
            initialized: false,
        }
    }

    pub fn write(&mut self, s: &str) {
        if self.initialized {
            // Dispatch to appropriate driver
            uart::write(s);
        }
    }
}

impl Driver for ConsoleDriver {
    fn name(&self) -> &'static str {
        "console"
    }

    fn init(&mut self) -> Result<(), DriverError> {
        if self.initialized {
            return Err(DriverError::AlreadyInitialized);
        }

        uart::init()?;
        self.initialized = true;
        Ok(())
    }

    fn shutdown(&mut self) {
        self.initialized = false;
    }
}
