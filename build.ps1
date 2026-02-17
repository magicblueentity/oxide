#!/usr/bin/env pwsh

# Build-Script für Oxide Kernel Boot-Image

Write-Host "=== Oxide Kernel Build Script ===" -ForegroundColor Green

# 1. Cleanup
Write-Host "`n[1/5] Cleanup alt e Builds..." -ForegroundColor Cyan
Remove-Item -Path "iso_files" -Recurse -ErrorAction SilentlyContinue
Remove-Item -Path "oxide.iso" -ErrorAction SilentlyContinue

# 2. Kernel kompilieren
Write-Host "[2/5] Kompiliere Kernel..." -ForegroundColor Cyan
$env:RUSTFLAGS = ""
cargo build --release --target x86_64-unknown-none 2>&1 | Select-Object -Last 5

# 3. ISO-Struktur erstellen
Write-Host "[3/5] Erstelle ISO-Struktur..." -ForegroundColor Cyan
New-Item -ItemType Directory -Path "iso_files/boot/grub" -Force | Out-Null
Copy-Item "target/x86_64-unknown-none/release/kernel" "iso_files/boot/kernel.elf" -Force

# 4. GRUB-Config erstellen
Write-Host "[4/5] Erstelle GRUB-Konfiguration..." -ForegroundColor Cyan
@"
set default=0
set timeout=0

menuentry 'Oxide Kernel' {
    multiboot /boot/kernel.elf
}
"@ | Out-File -Encoding ASCII "iso_files/boot/grub/grub.cfg" -Force

# 5. GRUB Stage1 und Stage2 (wenn xorriso vorhanden ist)
Write-Host "[5/5] Boot-Datei vorbereitet!" -ForegroundColor Green
Write-Host "`nBoot-Image ist bereit unter: iso_files/" -ForegroundColor Yellow
Write-Host "Kernel Binary: iso_files/boot/kernel.elf" -ForegroundColor Yellow

# Starten mit QEMU
Write-Host "`nDu kannst den Kernel jetzt starten mit:" -ForegroundColor Cyan
Write-Host '"C:\Program Files\qemu\qemu-system-x86_64.exe" -kernel iso_files/boot/kernel.elf -m 256M -serial stdio' -ForegroundColor DarkYellow
