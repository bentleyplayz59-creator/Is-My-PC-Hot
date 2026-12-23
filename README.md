# Is My PC Hot?

**One question. One answer.** A tiny hardware-temperature checker inspired by [mypconfire.com](https://mypconfire.com), but built as a native app that checks real sensors on your computer.

The entire interface is just **YES** or **NO**. No dashboard, charts, temperature numbers, or settings. It refreshes every two seconds.

[![Build](https://github.com/bentleyplayz59-creator/Is-My-PC-Hot/actions/workflows/windows.yml/badge.svg)](https://github.com/bentleyplayz59-creator/Is-My-PC-Hot/actions/workflows/windows.yml) [![Latest Release](https://img.shields.io/github/v/release/bentleyplayz59-creator/Is-My-PC-Hot?label=download)](https://github.com/bentleyplayz59-creator/Is-My-PC-Hot/releases/latest)

## Downloads

Download the latest version from **[GitHub Releases](https://github.com/bentleyplayz59-creator/Is-My-PC-Hot/releases/latest)**. Each release contains separate assets:

| Platform | Asset | Notes |
| --- | --- | --- |
| Windows | `IsMyPCHot-Windows.exe` | 64-bit Windows executable |
| Linux | `IsMyPCHot-Linux-x86_64` | x86-64 ELF; run `chmod +x IsMyPCHot-Linux-x86_64` if needed |
| macOS | `IsMyPCHot-macOS-Universal` | Universal Intel and Apple Silicon binary |

Run the program from a terminal. The screen intentionally contains only the single-word result.

## How It Works

The app samples supported hardware sensors and redraws its display every **2 seconds**. Component-specific thresholds and a 5°C clearing margin reduce rapid YES/NO flicker.

- **Windows:** ACPI thermal zones, LibreHardwareMonitor/OpenHardwareMonitor WMI sensors, NVIDIA `nvidia-smi`, and Windows Storage Reliability Counters where available.
- **Linux:** kernel hwmon sensors under `/sys/class/hwmon/` and thermal zones under `/sys/class/thermal/`, including sensors exposed by CPU, GPU, and NVMe drivers.
- **macOS:** AppleSMC temperature keys accessed through IOKit for supported Intel and Apple Silicon systems.

**Missing sensors are not treated as proof that the computer is cool.** If no supported sensor can be read, the app displays `YES` as a conservative unknown state. `NO` means the sensors successfully read did not cross the configured thresholds; it cannot certify components for which the operating system exposes no sensor. Availability varies by hardware, firmware, drivers, and OS version.

Thresholds are general heuristics, not manufacturer-specific limits. The app does not install drivers, require root/admin privileges, or use CPU load alone as a substitute for temperature.

## Repository Structure

```text
Windows/       Windows source, Cargo manifest, and platform guide
Linux/         Linux source, Cargo manifest, and platform guide
macOS/         macOS source, Cargo manifest, and platform guide
.github/workflows/windows.yml  Parallel builds and tagged releases
```

Each platform folder is an independent Rust crate with its own platform-specific sensor provider.

## Build From Source

Install a current stable Rust toolchain, then run the following in the matching folder:

**Windows (PowerShell)**
```powershell
cd Windows
cargo test
cargo build --release
```

**Linux**
```sh
cd Linux
cargo test
cargo build --release
```

**macOS**
```sh
cd macOS
cargo test
cargo build --release
```

GitHub Actions builds Windows, Linux x86-64, and a universal Intel/Apple Silicon macOS binary in parallel. Push a version tag such as `v0.3.0` to create a GitHub Release containing all three assets.