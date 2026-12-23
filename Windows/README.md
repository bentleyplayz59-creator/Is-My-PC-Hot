# Is My PC Hot? — Windows

The app interface contains exactly one word: `YES` or `NO`. It refreshes its display twice per second and samples available sensors every five seconds.

## Sensor sources

- LibreHardwareMonitor or OpenHardwareMonitor WMI sensors, when either application exposes its WMI namespace.
- Windows ACPI thermal-zone readings through `MSAcpi_ThermalZoneTemperature`.
- NVIDIA GPU core temperature through `nvidia-smi`, when the NVIDIA utility is installed and available on PATH.
- Drive temperature through the Windows Storage Reliability Counter interface, when the drive and driver expose it.

No extra driver is installed, no kernel driver is bundled, and administrator elevation is not requested. Unsupported or unavailable sources are skipped.

## Decision rules

The initial component triggers are CPU 92°C, GPU 90°C, GPU hotspot 100°C, NVMe 70°C, and ACPI zone 80°C. Once the app reports `YES`, it stays there until the currently available readings fall at least 5°C below their respective trigger. These are conservative general-purpose heuristics, not model-specific manufacturer limits.

CPU utilization is deliberately not used as a temperature substitute. High workload alone does not establish that a component is hot.

## Important limitations

Windows does not expose every CPU, GPU, or storage sensor consistently. Some systems provide no usable sensor data unless compatible monitoring software or vendor utilities are installed. ACPI thermal zones can be absent, static, or represent a different part of the system.

The display is intentionally restricted to `YES` and `NO`. `YES` means an available supported sensor crossed its trigger. `NO` means no available supported sensor currently indicates that condition; it is **not** a guarantee that every component is cool. If no sensor is available at startup, the app displays `NO` because the requested interface has only two states. That limitation should be kept in mind.

AMD-specific ADL and Intel-specific vendor sensor integrations, direct NVMe IOCTL support, and Windows thermal-throttling signals are not included in this first rebuild. They can be added as separate, tested providers.

## Build

Install Rust for Windows, then run:

```powershell
cd Windows
cargo test
cargo build --release
```

The executable is `Windows/target/release/is-my-pc-hot.exe`.
