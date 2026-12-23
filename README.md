# Is My PC Hot?

A deliberately minimal hardware-monitoring app. It only says **YES** or **NO**.

The first implementation targets Windows. Platform-specific source and build files live in the `Windows/` folder. Future Linux and macOS implementations can live in their own folders without changing this layout.

See [Windows/README.md](Windows/README.md) for sensor support, limitations, and local build instructions.

## Releases

The Windows GitHub Actions workflow builds the executable and uploads it as an Actions artifact.
