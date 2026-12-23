# Is My PC Hot? — macOS

Displays only `YES` or `NO`, refreshing every two seconds. The sensor provider opens the AppleSMC service through IOKit directly and does not request administrator privileges. It probes common Intel and Apple Silicon CPU, GPU, and SoC temperature keys; unavailable keys are skipped.

Apple does not publish a stable cross-model list of thermal SMC keys. Key names, formats, and availability vary by Mac model and OS version. If AppleSMC cannot be opened or no supported key returns a valid reading, the app displays `YES` rather than claiming the Mac is cool. This is a conservative unknown-sensor fallback, not a confirmed thermal alarm.

Thresholds: CPU 92°C, GPU 90°C, SoC 90°C, with a 5°C clearing margin. These are general heuristics, not Apple-published model-specific limits.

Build with `cargo test` and `cargo build --release` from this folder. The release workflow combines Intel and Apple Silicon builds into a universal binary using `lipo`.
