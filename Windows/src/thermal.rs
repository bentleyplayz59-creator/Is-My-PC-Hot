use std::process::{Command, Stdio};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Component {
    Cpu,
    Gpu,
    GpuHotspot,
    Nvme,
    Acpi,
}

#[derive(Clone, Copy, Debug)]
pub struct Reading {
    pub component: Component,
    pub celsius: f64,
}

impl Component {
    fn hot_at(self) -> f64 {
        match self {
            Component::Cpu => 92.0,
            Component::Gpu => 90.0,
            Component::GpuHotspot => 100.0,
            Component::Nvme => 70.0,
            Component::Acpi => 80.0,
        }
    }

    fn clear_at(self) -> f64 {
        self.hot_at() - 5.0
    }
}

/// Collects supported sensor sources without requiring administrator elevation.
/// Optional monitoring software and NVIDIA's command-line utility are used only
/// when already installed; this app does not install drivers or services.
pub fn read_temperatures() -> Vec<Reading> {
    let mut readings = read_wmi_sensors();
    readings.extend(read_nvidia_smi());
    readings.extend(read_storage_reliability());
    readings
}

fn run_powershell(script: &str) -> Option<String> {
    let output = Command::new("powershell.exe")
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            script,
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn read_wmi_sensors() -> Vec<Reading> {
    let script = r#"
$culture = [Globalization.CultureInfo]::InvariantCulture
foreach ($ns in @('root/LibreHardwareMonitor', 'root/OpenHardwareMonitor')) {
  try {
    Get-CimInstance -Namespace $ns -ClassName Sensor -ErrorAction Stop |
      Where-Object { $_.SensorType -eq 'Temperature' -and $null -ne $_.Value } |
      ForEach-Object {
        $name = [string]$_.Name
        $kind = 'OTHER'
        if ($name -match 'Hot.?Spot|Junction') { $kind = 'GPUHOTSPOT' }
        elseif ($name -match 'GPU|Graphics|Video') { $kind = 'GPU' }
        elseif ($name -match 'NVMe|SSD|Drive|Storage') { $kind = 'NVME' }
        elseif ($name -match 'CPU|Core|Package|Tctl|Tdie') { $kind = 'CPU' }
        if ($kind -ne 'OTHER') {
          [Console]::WriteLine($kind + '|' + ([double]$_.Value).ToString('F2', $culture))
        }
      }
  } catch {}
}
try {
  Get-CimInstance -Namespace 'root/WMI' -ClassName 'MSAcpi_ThermalZoneTemperature' -ErrorAction Stop |
    ForEach-Object {
      $c = ($_.CurrentTemperature / 10.0) - 273.15
      if ($c -gt 0 -and $c -lt 120) {
        [Console]::WriteLine('ACPI|' + $c.ToString('F2', $culture))
      }
    }
} catch {}
"#;

    parse_readings(&run_powershell(script)?)
}

fn read_nvidia_smi() -> Vec<Reading> {
    let output = Command::new("nvidia-smi")
        .args(["--query-gpu=temperature.gpu", "--format=csv,noheader,nounits"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok();

    let Some(output) = output else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }

    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.trim().parse::<f64>().ok())
        .filter_map(|celsius| valid_reading(Component::Gpu, celsius))
        .collect()
}

fn read_storage_reliability() -> Vec<Reading> {
    let script = r#"
$culture = [Globalization.CultureInfo]::InvariantCulture
try {
  Get-PhysicalDisk | ForEach-Object {
    try {
      $r = $_ | Get-StorageReliabilityCounter -ErrorAction Stop
      if ($null -ne $r.Temperature) {
        [Console]::WriteLine('NVME|' + ([double]$r.Temperature).ToString('F2', $culture))
      }
    } catch {}
  }
} catch {}
"#;
    run_powershell(script)
        .map(|output| parse_readings(&output))
        .unwrap_or_default()
}

fn parse_readings(output: &str) -> Vec<Reading> {
    output
        .lines()
        .filter_map(|line| {
            let (kind, value) = line.trim().split_once('|')?;
            let component = match kind {
                "CPU" => Component::Cpu,
                "GPU" => Component::Gpu,
                "GPUHOTSPOT" => Component::GpuHotspot,
                "NVME" => Component::Nvme,
                "ACPI" => Component::Acpi,
                _ => return None,
            };
            let celsius = value.parse::<f64>().ok()?;
            valid_reading(component, celsius)
        })
        .collect()
}

fn valid_reading(component: Component, celsius: f64) -> Option<Reading> {
    (celsius.is_finite() && (0.0..=150.0).contains(&celsius))
        .then_some(Reading { component, celsius })
}

/// YES is latched until every currently available sensor is at least 5°C
/// below its component-specific trigger. Missing sensors never count as
/// evidence that hardware is cool.
pub fn is_hot(readings: &[Reading], was_hot: bool) -> bool {
    if readings.is_empty() {
        return was_hot;
    }

    if was_hot {
        readings
            .iter()
            .any(|reading| reading.celsius >= reading.component.clear_at())
    } else {
        readings
            .iter()
            .any(|reading| reading.celsius >= reading.component.hot_at())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn component_thresholds_are_independent() {
        let cpu = [Reading {
            component: Component::Cpu,
            celsius: 91.0,
        }];
        let nvme = [Reading {
            component: Component::Nvme,
            celsius: 71.0,
        }];
        assert!(!is_hot(&cpu, false));
        assert!(is_hot(&nvme, false));
    }

    #[test]
    fn hysteresis_keeps_yes_until_cooler_threshold() {
        let reading = [Reading {
            component: Component::Cpu,
            celsius: 89.0,
        }];
        assert!(is_hot(&reading, true));
        let cool = [Reading {
            component: Component::Cpu,
            celsius: 86.0,
        }];
        assert!(!is_hot(&cool, true));
    }

    #[test]
    fn missing_sensors_do_not_clear_a_hot_state() {
        assert!(is_hot(&[], true));
        assert!(!is_hot(&[], false));
    }

    #[test]
    fn parser_ignores_unknown_and_invalid_values() {
        let readings = parse_readings("CPU|93.5\nGPU|bad\nUNKNOWN|120\nNVME|72\n");
        assert_eq!(readings.len(), 2);
    }
}
