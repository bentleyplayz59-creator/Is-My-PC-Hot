# Agent Guide — Is My PC Hot?

This file is the concise technical orientation for AI coding agents and contributors. Read it before changing source code, CI, release automation, or documentation.

## Project identity

- Repository: `bentleyplayz59-creator/Is-My-PC-Hot`
- Product: minimal cross-platform hardware temperature checker.
- Language: Rust, edition 2021.
- Current crate version: 0.3.0.
- License: MIT.
- Inspiration: mypconfire.com.
- Primary UX requirement: display only `YES` or `NO`, refreshing every two seconds.
- This is a terminal/TUI application built with crossterm, not a native desktop window or GUI.

## What the program means

The application samples supported hardware temperature sensors. It displays:

- `YES`: one or more readings meet/exceed their component hot threshold; OR no supported sensor readings are available.
- `NO`: at least one supported reading exists and none of the readings meet/exceed their hot threshold.

The no-sensor fallback is intentionally conservative. Never change it to `NO` merely because sensor discovery failed. Missing data is not proof of safe temperature.

A `NO` result is not a certification that every component is cool. Sensor coverage differs by machine and operating system. State this limitation clearly in user-facing documentation.

## User experience invariants

- Keep the interface to the single word `YES` or `NO`.
- Keep the polling interval at two seconds.
- Do not add temperature numbers, dashboards, charts, menus, settings, or unrelated output unless the product owner explicitly requests a UX change.
- Keep component-specific thresholds and the 5°C hysteresis margin unless the product owner requests a change and the rationale is documented.
- Do not infer temperature from CPU/GPU utilization.
- Do not install drivers or require elevated permissions.

## Repository structure

- `Windows/`: standalone Rust crate for Windows sensor discovery.
- `Linux/`: standalone Rust crate for Linux kernel sysfs sensor discovery.
- `macOS/`: standalone Rust crate for macOS AppleSMC / IOKit sensor discovery.
- `.github/workflows/windows.yml`: workflow name is platform-independent despite the historical filename.
- `README.md`: user-facing product and download guide.
- `AGENTS.md`: this agent-facing architecture and contribution guide.

Each platform crate has its own `Cargo.toml`, `src/main.rs`, `src/thermal.rs`, and `src/system.rs`. Keep platform-specific APIs inside the matching platform crate.

## Platform sensor implementations

### Windows

The Windows provider in `Windows/src/thermal.rs` currently checks:

- WMI sensor classes exposed by LibreHardwareMonitor or OpenHardwareMonitor.
- ACPI thermal zones through `root/WMI:MSAcpi_ThermalZoneTemperature`.
- NVIDIA GPU temperature through `nvidia-smi`, when installed and available.
- Storage Reliability Counters through PowerShell storage cmdlets.

PowerShell/WMI/NVIDIA/storage sources may be unavailable. Treat unavailable sources as absent readings, not as zero degrees.

### Linux

The Linux provider in `Linux/src/thermal.rs` reads:

- `/sys/class/hwmon/` temperature inputs and optional labels.
- `/sys/class/thermal/thermal_zone*/temp` and optional zone types.

The kernel commonly exposes millidegrees Celsius; normalize to degrees Celsius. Skip unreadable, malformed, non-finite, or implausible values. Do not assume every machine has hwmon or thermal-zone entries.

### macOS

The macOS provider in `macOS/src/thermal.rs` uses IOKit / AppleSMC interfaces and probes a set of known SMC temperature keys. It decodes supported SMC numeric formats.

AppleSMC key availability and behavior vary by Mac model, chip generation, firmware, and macOS version. A successful compile does not prove runtime sensor access on every Mac. Do not claim universal hardware coverage. Missing keys should be skipped safely; if no readings remain, the app's conservative fallback is `YES`.

## Thresholds

The current platform implementations use these approximate hot thresholds:

| Component | Threshold |
|---|---:|
| CPU | 92°C |
| GPU | 90°C |
| GPU hotspot (Windows) | 100°C |
| NVMe / storage | 70°C |
| ACPI thermal zone | 80°C |
| Other Linux sensor | 85°C |
| macOS SoC | 90°C |

The current hysteresis margin is 5°C below the hot threshold when the previous state was already `YES`. Thresholds are heuristic defaults, not hardware-vendor specifications. Keep platform differences documented.

## Build and test

Use stable Rust. Run commands from the repository root with the appropriate manifest path, or enter the platform directory.

```sh
cargo fmt --manifest-path Windows/Cargo.toml --all
cargo test --manifest-path Windows/Cargo.toml
cargo build --manifest-path Windows/Cargo.toml --release

cargo fmt --manifest-path Linux/Cargo.toml --all
cargo test --manifest-path Linux/Cargo.toml
cargo build --manifest-path Linux/Cargo.toml --release

cargo fmt --manifest-path macOS/Cargo.toml --all
cargo test --manifest-path macOS/Cargo.toml
cargo build --manifest-path macOS/Cargo.toml --release
```

For macOS universal output, build both `x86_64-apple-darwin` and `aarch64-apple-darwin` targets on a macOS runner, then combine the binaries with `lipo`.

## CI and releases

Workflow: `.github/workflows/windows.yml`.

Independent jobs and artifact names:

- `windows-10` → `IsMyPCHot-Windows-10.exe` / artifact `IsMyPCHot-Windows-10`.
- `windows-11` → `IsMyPCHot-Windows-11.exe` / artifact `IsMyPCHot-Windows-11`.
- `linux` → `IsMyPCHot-Linux-x86_64` / artifact `IsMyPCHot-Linux`.
- `macos` → `IsMyPCHot-macOS-Universal` / artifact `IsMyPCHot-macOS`.

The Windows jobs currently build the same generic Windows executable on different GitHub-hosted Windows runner images. Runner labels do not prove that the binary was run on desktop Windows 10 or Windows 11. Do not describe them as distinct OS-targeted builds unless the workflow is changed to perform genuine target-specific validation.

A version tag such as `v0.3.0` triggers all four jobs. Each successful job publishes its own release tag:

- `v0.3.0-windows10`
- `v0.3.0-windows11`
- `v0.3.0-linux`
- `v0.3.0-macos`

No aggregate release job should gate the platform releases. A slow or failing platform must not prevent other platform jobs from publishing.

CI should run rustfmt before tests/builds. The current source had formatting differences that caused `cargo fmt -- --check` to fail before compilation; the workflow now runs rustfmt to normalize the checkout before continuing. If changing this policy, format and commit the Rust source consistently across all platform crates.

## Engineering guidance for agents

1. Inspect the affected platform crate and its existing tests before editing.
2. Keep OS-specific APIs isolated to the matching platform folder.
3. Handle missing sensors and OS API failures without panicking.
4. Reject malformed, non-finite, or implausible readings.
5. Add or update unit tests for threshold, hysteresis, parsing, and missing-sensor behavior.
6. Do not silently change the two-second interval, one-word UI, thresholds, or conservative no-sensor fallback.
7. Do not claim a platform builds, passes tests, or works on real hardware until the relevant CI job or hardware test confirms it.
8. Check the actual failed CI step and logs; do not guess that a Rust compile error occurred when the failure is in formatting or runner setup.
9. Keep release jobs independent. Avoid making one platform wait on a matrix-wide or aggregate release job.
10. Update this guide and the README whenever platform support, sensor sources, thresholds, release assets, or CI behavior changes.

## Known limitations

- Temperature sensor coverage is not universal.
- AppleSMC key maps are model/firmware dependent.
- Windows WMI providers and NVIDIA/storage utilities may not be installed.
- Linux sensor exposure depends on kernel drivers and hardware.
- A conservative `YES` may mean sensor data is unavailable rather than a measured over-temperature condition.
- The application is a simple indicator, not a replacement for vendor diagnostics or hardware monitoring tools.
