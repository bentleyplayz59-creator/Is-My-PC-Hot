# Is My PC Hot?

**One question. One answer.** A tiny hardware-temperature checker inspired by [mypconfire.com](https://mypconfire.com), but built as a native app that checks real sensors on your computer.

The entire interface is just **YES** or **NO**. No dashboard, charts, temperature numbers, or settings. It refreshes every two seconds.

[![Build](https://github.com/bentleyplayz59-creator/Is-My-PC-Hot/actions/workflows/windows.yml/badge.svg)](https://github.com/bentleyplayz59-creator/Is-My-PC-Hot/actions/workflows/windows.yml) [![Latest Release](https://img.shields.io/github/v/release/bentleyplayz59-creator/Is-My-PC-Hot?label=latest%20release)](https://github.com/bentleyplayz59-creator/Is-My-PC-Hot/releases)

## Downloads

Each platform publishes its **own GitHub Release as soon as that platform's build succeeds**. A slow macOS runner will not hold up Windows or Linux releases.

| Platform | Release | Asset |
| --- | --- | --- |
| Windows 10 | [Windows 10 release](https://github.com/bentleyplayz59-creator/Is-My-PC-Hot/releases) | `IsMyPCHot-Windows-10.exe` |
| Windows 11 | [Windows 11 release](https://github.com/bentleyplayz59-creator/Is-My-PC-Hot/releases) | `IsMyPCHot-Windows-11.exe` |
| Linux | [Linux release](https://github.com/bentleyplayz59-creator/Is-My-PC-Hot/releases) | `IsMyPCHot-Linux-x86_64` |
| macOS | [macOS release](https://github.com/bentleyplayz59-creator/Is-My-PC-Hot/releases) | `IsMyPCHot-macOS-Universal` |

Windows 10 and Windows 11 currently use the same source and build configuration, packaged under separate release names for easier selection. The Windows executable is intended to support both versions; the two CI jobs use different Windows runner generations, not desktop Windows 10/11 installations.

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
.github/workflows/windows.yml  Independent platform builds and releases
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

Push a version tag such as `v0.3.0` to start four independent jobs. They publish separate releases named `v0.3.0-windows10`, `v0.3.0-windows11`, `v0.3.0-linux`, and `v0.3.0-macos` as each build finishes. No platform waits for the others.
