# Is My PC Hot? — Windows

Displays only `YES` or `NO`, refreshing every two seconds. Reads Windows ACPI thermal zones, LibreHardwareMonitor/OpenHardwareMonitor WMI sensors, NVIDIA `nvidia-smi`, and Windows Storage Reliability Counters where available.

Thresholds: CPU 92°C, GPU 90°C, GPU hotspot 100°C, NVMe 70°C, ACPI 80°C. A previous `YES` remains until readings fall 5°C below their thresholds. If no supported sensor can be read, the app displays `YES` rather than claiming the PC is cool. This conservative unknown-sensor fallback may show `YES` on systems without exposed temperature sensors.

Build with `cargo test` and `cargo build --release` from this folder. See the root README for release downloads and limitations.