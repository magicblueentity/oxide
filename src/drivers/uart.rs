/// UART (serial port) driver
///
/// The UART is a classic serial communication interface.
/// On x86_64, we typically use:
/// - COM1: I/O port 0x3F8 (base address)
/// - Default baud rate: 115200
///
/// UART registers (relative to base address):
/// - +0: Data (RBR/THR) - receive/transmit
/// - +1: Interrupt Enable (IER)
/// - +2: Interrupt Identification (IIR)
/// - +3: Line Control (LCR)
/// - +4: Modem Control (MCR)
/// - +5: Line Status (LSR)
/// - +6: Modem Status (MSR)
/// - +7: Scratch (SPR)
///
/// We use simple polling for now (no interrupts).

use crate::drivers::DriverError;
use core::arch::asm;

const UART_PORT: u16 = 0x3F8;  // COM1

// UART register offsets
const UART_DATA: u16 = 0;
const UART_IER: u16 = 1;
const UART_LCR: u16 = 3;
const UART_LSR: u16 = 5;

// Line status flags
const LSR_TRANSMIT_EMPTY: u8 = 0x20;
const LSR_DATA_READY: u8 = 0x01;

static mut UART_INITIALIZED: bool = false;

/// Initialize UART
pub fn init() -> Result<(), DriverError> {
    unsafe {
        // Set baud rate divisor (divisor = 115200 / desired_baud)
        // For 115200 baud: divisor = 1
        
        let lcr = 0x83;  // 8-bit, no parity, 1 stop bit, DLAB enabled
        outb(UART_PORT + UART_LCR, lcr);
        
        // Set divisor to 1 (115200 baud)
        outb(UART_PORT + 0, 1);  // Low byte of divisor
        outb(UART_PORT + 1, 0);  // High byte of divisor
        
        // Configure line control: 8 bits, no parity, 1 stop bit
        let lcr = 0x03;  // 8-bit, no parity, 1 stop bit, DLAB disabled
        outb(UART_PORT + UART_LCR, lcr);
        
        // Disable all interrupts
        outb(UART_PORT + UART_IER, 0);
        
        UART_INITIALIZED = true;
    }
    
    Ok(())
}

/// Write a single byte to UART
pub fn write_byte(byte: u8) {
    unsafe {
        if !UART_INITIALIZED {
            return;
        }
        
        // Wait for transmit buffer to be empty
        while (inb(UART_PORT + UART_LSR) & LSR_TRANSMIT_EMPTY) == 0 {
            // Spin until ready
            asm!("pause");
        }
        
        // Send byte
        outb(UART_PORT + UART_DATA, byte);
    }
}

/// Write string to UART
pub fn write(s: &str) {
    for byte in s.bytes() {
        if byte == b'\n' {
            write_byte(b'\r');
            write_byte(b'\n');
        } else {
            write_byte(byte);
        }
    }
}

/// Read a single byte from UART (blocking)
pub fn read_byte() -> u8 {
    unsafe {
        while (inb(UART_PORT + UART_LSR) & LSR_DATA_READY) == 0 {
            asm!("pause");
        }
        inb(UART_PORT + UART_DATA)
    }
}

/// Input/Output port operations
/// These are x86_64 I/O instructions

unsafe fn outb(port: u16, value: u8) {
    asm!(
        "out dx, al",
        in("dx") port,
        in("al") value,
        options(nomem, nostack)
    );
}

unsafe fn inb(port: u16) -> u8 {
    let value: u8;
    asm!(
        "in al, dx",
        in("dx") port,
        out("al") value,
        options(nomem, nostack)
    );
    value
}

unsafe fn outw(port: u16, value: u16) {
    asm!(
        "out dx, ax",
        in("dx") port,
        in("ax") value,
        options(nomem, nostack)
    );
}

unsafe fn inw(port: u16) -> u16 {
    let value: u16;
    asm!(
        "in ax, dx",
        in("dx") port,
        out("ax") value,
        options(nomem, nostack)
    );
    value
}

unsafe fn outl(port: u16, value: u32) {
    asm!(
        "out dx, eax",
        in("dx") port,
        in("eax") value,
        options(nomem, nostack)
    );
}

unsafe fn inl(port: u16) -> u32 {
    let value: u32;
    asm!(
        "in eax, dx",
        in("dx") port,
        out("eax") value,
        options(nomem, nostack)
    );
    value
}
