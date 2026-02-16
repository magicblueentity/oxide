#![no_std]
#![allow(dead_code)]

extern crate alloc;

// Oxide x86_64 Kernel Library
//
// This is the core kernel library providing:
// - Architecture abstractions (x86_64 ABI)
// - Memory management (paging, allocation)
// - Interrupt handling and exception dispatch
// - Process and task scheduling
// - Syscall interface
// - Device drivers framework
//
// # Safety
//
// The kernel uses minimal unsafe code, constrained to specific modules:
// - `arch/`: CPU-specific operations (GDT, IDT, page tables)
// - `memory/paging`: Virtual address translation
// - `interrupts/handlers`: Exception/interrupt entry points
// - `sync/`: Atomic operations for IPC
//
// All unsafe blocks are documented with their safety invariants.
