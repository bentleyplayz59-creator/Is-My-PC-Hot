<!--
  Is My PC Hot? — project landing page
  Agent-facing technical instructions live in AGENTS.md.
-->

<div align="center">

# 🌡️ Is My PC Hot?

### One question. One answer.

**A tiny, cross-platform hardware temperature checker.**

[![Build](https://img.shields.io/github/actions/workflow/status/bentleyplayz59-creator/Is-My-PC-Hot/windows.yml?branch=main&style=for-the-badge&label=build)](https://github.com/bentleyplayz59-creator/Is-My-PC-Hot/actions)
[![Latest Release](https://img.shields.io/github/v/release/bentleyplayz59-creator/Is-My-PC-Hot?style=for-the-badge&label=release)](https://github.com/bentleyplayz59-creator/Is-My-PC-Hot/releases)
[![License](https://img.shields.io/badge/license-MIT-blue?style=for-the-badge)](LICENSE)
[![Rust](https://img.shields.io/badge/built%20with-Rust-orange?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)

[![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?style=flat-square&logo=windows)](#-downloads)
[![Linux](https://img.shields.io/badge/Linux-supported-FCC624?style=flat-square&logo=linux&logoColor=black)](#-downloads)
[![macOS](https://img.shields.io/badge/macOS-Intel%20%7C%20Apple%20Silicon-111111?style=flat-square&logo=apple)](#-downloads)

[**Downloads**](https://github.com/bentleyplayz59-creator/Is-My-PC-Hot/releases) · [**Actions**](https://github.com/bentleyplayz59-creator/Is-My-PC-Hot/actions) · [**Agent Guide**](AGENTS.md)

</div>

---

## ✨ What is it?

Is My PC Hot? answers one simple question: **is supported hardware reporting a temperature above its configured threshold?**

The interface is deliberately minimal. It displays one large, plain result:

- <span style="color:#e5534b"><strong>YES</strong></span> — a monitored sensor crossed its hot threshold, or no supported sensor data could be read.
- <span style="color:#2da44e"><strong>NO</strong></span> — at least one supported sensor was read and none of the readings crossed its threshold.

The result refreshes every **2 seconds**. There are no charts, dashboards, temperature readouts, menus, or configuration screens.

> Inspired by the simplicity of [mypconfire.com](https://mypconfire.com), implemented as a native Rust terminal application using operating-system sensor interfaces.

## 📦 Downloads

Each platform has an independent build job. One platform's queue or failure does not block another platform's artifact.

| Platform | Download asset | Build environment |
|:--|:--|:--|
| 🪟 **Windows 10** | `IsMyPCHot-Windows-10.exe` | Windows Server 2022 runner |
| 🪟 **Windows 11** | `IsMyPCHot-Windows-11.exe` | Windows Server 2025 runner |
| 🐧 **Linux x86_64** | `is-my-pc-hot_0.3.0_amd64.deb` + `IsMyPCHot-Linux-x86_64` | Ubuntu runner |
| 🍎 **macOS Universal** | `IsMyPCHot-macOS-Universal` | Intel + Apple Silicon |

**[⬇️ Browse all GitHub Releases](https://github.com/bentleyplayz59-creator/Is-My-PC-Hot/releases)**

The Windows 10 and Windows 11 jobs currently compile the same Windows executable from the same source. They are separate release channels, not separate OS-specific binaries or proof of testing on desktop Windows 10/11. The executable is intended for both Windows versions.

The macOS universal executable is intended to contain both x86_64 (Intel) and arm64 (Apple Silicon) slices.

### Running the app

On Debian/Ubuntu, install the `.deb` with `sudo apt install ./is-my-pc-hot_0.3.0_amd64.deb`. This installs `is-my-pc-hot` (portable plain-text Python monitor) and `is-my-pc-hot-tui` (native Rust terminal UI). Run either command from a terminal. The Python command also works without an interactive TTY; use `is-my-pc-hot --once` for one-shot/script use. Use your terminal's normal interrupt shortcut to stop continuous monitoring.

On Linux and macOS, you may need to mark the downloaded file as executable if your download method did not preserve its executable permission.

## 🔍 Sensor support

| Platform | Sensor sources |
|:--|:--|
| Windows | ACPI thermal zones, LibreHardwareMonitor / OpenHardwareMonitor WMI sensors, NVIDIA `nvidia-smi`, Windows Storage Reliability Counters |
| Linux | Kernel hwmon interfaces in `/sys/class/hwmon/` and thermal zones in `/sys/class/thermal/` |
| macOS | AppleSMC temperature keys accessed through IOKit |

Sensor availability depends on hardware, firmware, drivers, permissions, and operating-system support. Some computers expose few or no usable temperature readings.

## 🧠 Result logic and important limitations

- Polling interval: **2 seconds**.
- Component thresholds are heuristic defaults, not manufacturer-certified limits.
- A **5°C hysteresis margin** is used when clearing a previously hot state to reduce rapid YES/NO flicker.
- If no supported readings are available, the app returns **YES**. Missing sensor data is unknown, not evidence that the computer is cool.
- **NO is not a guarantee** that every component is cool. It only means the readings successfully obtained did not cross the configured thresholds.
- CPU/GPU utilization is not treated as a temperature measurement.
- The app does not install drivers or request administrator/root access.

Thresholds currently used by the platform implementations:

| Component | Hot threshold |
|:--|--:|
| CPU | 92°C |
| GPU | 90°C |
| GPU hotspot (Windows sensor classification) | 100°C |
| NVMe / storage | 70°C |
| ACPI thermal zone | 80°C |
| Other Linux hwmon sensor | 85°C |

These values are broad safety heuristics. They should not replace device-manufacturer guidance or hardware monitoring utilities.

## 🏗️ Project layout

```text
.
├── Windows/                 # Windows Rust crate and sensor provider
├── Linux/                   # Linux Rust crate and sysfs sensor provider
├── macOS/                   # macOS Rust crate and AppleSMC / IOKit provider
├── .github/workflows/
│   └── windows.yml          # Independent build and release jobs
├── AGENTS.md                # AI-agent project and engineering guide
└── README.md
```

Each operating-system directory is a standalone Rust crate. The small shared user experience is intentionally kept consistent across platforms.

## 🛠️ Build from source

Install the current stable Rust toolchain, then build the platform crate.

**Windows (PowerShell)**

```powershell
cd Windows
cargo fmt --all
cargo test
cargo build --release
```

**Linux**

```sh
cd Linux
cargo fmt --all
cargo test
cargo build --release
```

**macOS**

```sh
cd macOS
cargo fmt --all
cargo test
cargo build --release
```

## 🚀 CI and release process

The workflow at `.github/workflows/windows.yml` runs four independent jobs:

1. Windows 10 release channel
2. Windows 11 release channel
3. Linux release
4. Universal macOS release

Each job formats, tests, builds, performs a non-interactive `--once` smoke test, and uploads its own artifact. Windows, Linux, and macOS jobs also save an SVG terminal-style UI preview generated from the executable's actual one-shot status. When a version tag matching `v*` is pushed, each successful job publishes its own GitHub Release without waiting for the other platforms.

For example, pushing `v0.3.0` creates these release tags:

- `windows10-v0.3.0`
- `windows11-v0.3.0`
- `linux-v0.3.0`
- `macos-v0.3.0`

See [AGENTS.md](AGENTS.md) before making code or workflow changes. It documents architecture, sensor behavior, constraints, and validation expectations for AI coding agents.

## 📄 License

MIT. See [LICENSE](LICENSE).
