use std::process::{Command, Stdio};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Component { Cpu, Gpu, GpuHotspot, Nvme, Acpi }
#[derive(Clone, Copy, Debug)]
pub struct Reading { pub component: Component, pub celsius: f64 }
impl Component {
    fn hot_at(self) -> f64 { match self { Self::Cpu => 92.0, Self::Gpu => 90.0, Self::GpuHotspot => 100.0, Self::Nvme => 70.0, Self::Acpi => 80.0 } }
    fn clear_at(self) -> f64 { self.hot_at() - 5.0 }
}
pub fn read_temperatures() -> Vec<Reading> {
    let mut readings = read_wmi_sensors();
    readings.extend(read_nvidia_smi());
    readings.extend(read_storage_reliability());
    readings
}
fn run_powershell(script: &str) -> Option<String> {
    let output = Command::new("powershell.exe")
        .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script])
        .stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).into_owned())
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
    parse_readings(&run_powershell(script).unwrap_or_default())
}
fn read_nvidia_smi() -> Vec<Reading> {
    let Ok(output) = Command::new("nvidia-smi").args(["--query-gpu=temperature.gpu", "--format=csv,noheader,nounits"])
        .stdin(Stdio::null()).stderr(Stdio::null()).output() else { return Vec::new(); };
    if !output.status.success() { return Vec::new(); }
    String::from_utf8_lossy(&output.stdout).lines().filter_map(|line| line.trim().parse::<f64>().ok())
        .filter_map(|celsius| valid_reading(Component::Gpu, celsius)).collect()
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
    parse_readings(&run_powershell(script).unwrap_or_default())
}
fn parse_readings(output: &str) -> Vec<Reading> {
    output.lines().filter_map(|line| {
        let (kind, value) = line.trim().split_once('|')?;
        let component = match kind { "CPU" => Component::Cpu, "GPU" => Component::Gpu, "GPUHOTSPOT" => Component::GpuHotspot, "NVME" => Component::Nvme, "ACPI" => Component::Acpi, _ => return None };
        valid_reading(component, value.parse().ok()?)
    }).collect()
}
fn valid_reading(component: Component, celsius: f64) -> Option<Reading> {
    (celsius.is_finite() && (0.0..=150.0).contains(&celsius)).then_some(Reading { component, celsius })
}
pub fn is_hot(readings: &[Reading], was_hot: bool) -> bool {
    if readings.is_empty() { return true; }
    if was_hot { readings.iter().any(|r| r.celsius >= r.component.clear_at()) }
    else { readings.iter().any(|r| r.celsius >= r.component.hot_at()) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn missing_sensors_are_not_cool() { assert!(is_hot(&[], false)); assert!(is_hot(&[], true)); }
    #[test] fn component_thresholds_are_independent() {
        let cpu = [Reading { component: Component::Cpu, celsius: 91.0 }];
        let nvme = [Reading { component: Component::Nvme, celsius: 71.0 }];
        assert!(!is_hot(&cpu, false)); assert!(is_hot(&nvme, false));
    }
    #[test] fn hysteresis_retains_yes() {
        let warm = [Reading { component: Component::Cpu, celsius: 89.0 }];
        let cool = [Reading { component: Component::Cpu, celsius: 86.0 }];
        assert!(is_hot(&warm, true)); assert!(!is_hot(&cool, true));
    }
}
