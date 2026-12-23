# Is My PC Hot? — Linux

Displays only `YES` or `NO`, refreshing every two seconds. Reads `/sys/class/hwmon/hwmon*/temp*_input` and `/sys/class/thermal/thermal_zone*/temp` without root privileges. These interfaces expose CPU, GPU, NVMe, and other sensors when supported by the kernel and drivers.

Thresholds: CPU 92°C, GPU 90°C, NVMe 70°C, ACPI 80°C, other sensors 85°C. A previous `YES` remains until readings fall 5°C below the trigger. If no usable sensor is found, the app displays `YES` rather than claiming the PC is cool. This can be conservative on machines whose firmware or drivers expose no temperatures. Thresholds are general heuristics, not model-specific limits.

Build with `cargo test` and `cargo build --release` from this folder. Binary: `target/release/is-my-pc-hot`.
