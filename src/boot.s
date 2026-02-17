.section .multiboot
.align 4

.long 0x1BADB002           # Multiboot magic
.long 0x00000000           # Flags
.long -(0x1BADB002 + 0x00000000)  # Checksum

.section .text
.extern kernel_main
.global _start

_start:
    call kernel_main
    hlt
    jmp _start
