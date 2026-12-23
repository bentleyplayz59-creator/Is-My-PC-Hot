# Is My PC Hot?

A deliberately minimal hardware-monitoring app. Its entire interface is **YES** or **NO**.

The first implementation targets Windows. All Windows-specific source and build files live in `Windows/`. Future Linux and macOS implementations can live in their own folders.

The Windows build supports available ACPI and monitoring-software WMI sensors, NVIDIA GPU temperature through `nvidia-smi`, and Windows storage reliability temperature readings. See [Windows/README.md](Windows/README.md) for thresholds and limitations.

GitHub Actions runs formatting checks, unit tests, and a Windows release build. The executable is uploaded as the `IsMyPCHot-Windows` workflow artifact.
