use std::process::{Command, Stdio};

const CRITICAL_TEMPERATURE_C: f64 = 95.0;

/// Reads temperatures exposed by Windows ACPI thermal zones and, when installed,
/// LibreHardwareMonitor/OpenHardwareMonitor's WMI interface.
pub fn read_temperatures() -> Vec<f64> {
    let script = r#"
$values = @()
try {
  Get-CimInstance -Namespace 'root/WMI' -ClassName 'MSAcpi_ThermalZoneTemperature' -ErrorAction Stop |
    ForEach-Object { $values += (($_.CurrentTemperature / 10.0) - 273.15) }
} catch {}
foreach ($ns in @('root/LibreHardwareMonitor', 'root/OpenHardwareMonitor')) {
  try {
    Get-CimInstance -Namespace $ns -ClassName 'Sensor' -ErrorAction Stop |
      Where-Object { $_.SensorType -eq 'Temperature' -and $null -ne $_.Value } |
      ForEach-Object { $values += [double]$_.Value }
  } catch {}
}
$values | ForEach-Object { [Console]::WriteLine([string]::Format([Globalization.CultureInfo]::InvariantCulture, '{0:F2}', $_)) }
"#;

    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();

    let Ok(output) = output else {
        return Vec::new();
    };

    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.trim().parse::<f64>().ok())
        .filter(|value| value.is_finite() && (0.0..=150.0).contains(value))
        .collect()
}

/// YES means at least one reported sensor reached the conservative critical threshold.
/// NO means no available sensor reported that condition; it is not a guarantee of safety.
pub fn is_critically_hot(readings: &[f64]) -> bool {
    readings.iter().any(|temperature| *temperature >= CRITICAL_TEMPERATURE_C)
}
