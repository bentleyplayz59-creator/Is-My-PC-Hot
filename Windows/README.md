# Is My PC Hot? — Windows

The entire interface is one word: `YES` or `NO`.

The app refreshes its answer every two seconds and checks temperatures every five seconds. It reads Windows ACPI thermal-zone data and can also read temperature sensors exposed through LibreHardwareMonitor or OpenHardwareMonitor WMI.

It samples CPU load and the number of running processes internally, without displaying either.

## Important limitation

Windows does not expose CPU and GPU temperatures consistently on every computer. Many systems do not publish useful ACPI thermal-zone readings. Optional LibreHardwareMonitor/OpenHardwareMonitor WMI readings are supported when their WMI interface is available.

`YES` means an available sensor reported at least 95°C. `NO` means no available sensor reported that threshold. **NO is not a guarantee that every component is cool.** Missing sensors cannot be treated as proof of safe temperatures. The 95°C threshold is a simple initial heuristic, not a model-specific thermal limit.

## Build

Install Rust for Windows, then run:

```powershell
cd Windows
cargo build --release
```

The executable is `Windows/target/release/is-my-pc-hot.exe`.
