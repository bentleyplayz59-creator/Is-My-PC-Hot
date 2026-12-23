# Is My PC Hot? — Linux

The Linux release includes two commands:

- `is-my-pc-hot`: dependency-free Python status monitor. It works in ordinary terminals and non-TTY environments, prints timestamped status lines, and refreshes every two seconds.
- `is-my-pc-hot-tui`: native Rust terminal interface, displaying only `YES` or `NO`. Run it in an interactive terminal.

Install the Debian/Ubuntu package:

```sh
sudo apt install ./is-my-pc-hot_0.3.0_amd64.deb
```

Then run either command:

```sh
is-my-pc-hot
is-my-pc-hot-tui
```

For a one-shot status suitable for scripts or CI, use `is-my-pc-hot --once` or `is-my-pc-hot-tui --once`.

The Python command reads `/sys/class/hwmon/` and `/sys/class/thermal/` without root privileges. Thresholds: CPU 92°C, GPU 90°C, NVMe 70°C, ACPI 80°C, other sensors 85°C. A previous `YES` remains until readings fall 5°C below the trigger. If no usable sensor is found, it reports `YES`; unavailable data is not evidence that the computer is cool.

The Rust TUI uses the same Linux sensor interfaces and conservative fallback. Sensor availability depends on hardware, firmware, kernel drivers, and container permissions. Thresholds are general heuristics, not model-specific limits.
