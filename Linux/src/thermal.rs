use std::{fs, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Component { Cpu, Gpu, Nvme, Acpi, Other }
#[derive(Clone, Copy, Debug)]
pub struct Reading { pub component: Component, pub celsius: f64 }
impl Component {
    fn hot_at(self) -> f64 { match self { Self::Cpu => 92.0, Self::Gpu => 90.0, Self::Nvme => 70.0, Self::Acpi => 80.0, Self::Other => 85.0 } }
    fn clear_at(self) -> f64 { self.hot_at() - 5.0 }
}
pub fn read_temperatures() -> Vec<Reading> {
    let mut readings = Vec::new();
    read_hwmon(&mut readings);
    read_thermal_zones(&mut readings);
    readings
}
fn read_hwmon(out: &mut Vec<Reading>) {
    let Ok(devices) = fs::read_dir("/sys/class/hwmon") else { return; };
    for device in devices.flatten() {
        let base = device.path();
        let name = fs::read_to_string(base.join("name")).unwrap_or_default().trim().to_ascii_lowercase();
        let Ok(entries) = fs::read_dir(&base) else { continue; };
        for entry in entries.flatten() {
            let filename = entry.file_name().to_string_lossy().into_owned();
            if !filename.starts_with("temp") || !filename.ends_with("_input") { continue; }
            let Ok(raw) = fs::read_to_string(entry.path()) else { continue; };
            let Ok(milli) = raw.trim().parse::<f64>() else { continue; };
            let label_file = entry.path().with_file_name(filename.replace("_input", "_label"));
            let label = fs::read_to_string(label_file).unwrap_or_default().to_ascii_lowercase();
            let component = classify(&format!("{name} {label}"));
            let celsius = milli / 1000.0;
            if valid(celsius) { out.push(Reading { component, celsius }); }
        }
    }
}
fn read_thermal_zones(out: &mut Vec<Reading>) {
    let Ok(zones) = fs::read_dir("/sys/class/thermal") else { return; };
    for zone in zones.flatten() {
        let base = zone.path();
        if !base.file_name().is_some_and(|n| n.to_string_lossy().starts_with("thermal_zone")) { continue; }
        let kind = fs::read_to_string(base.join("type")).unwrap_or_default().to_ascii_lowercase();
        let Ok(raw) = fs::read_to_string(base.join("temp")) else { continue; };
        let Ok(value) = raw.trim().parse::<f64>() else { continue; };
        let celsius = if value.abs() > 1000.0 { value / 1000.0 } else { value };
        if valid(celsius) { out.push(Reading { component: classify(&kind), celsius }); }
    }
}
fn classify(name: &str) -> Component {
    if name.contains("nvme") || name.contains("ssd") || name.contains("drive") { Component::Nvme }
    else if name.contains("gpu") || name.contains("amdgpu") || name.contains("nouveau") || name.contains("radeon") || name.contains("i915") || name.contains("xe") { Component::Gpu }
    else if name.contains("cpu") || name.contains("coretemp") || name.contains("k10temp") || name.contains("zenpower") || name.contains("package") || name.contains("tctl") { Component::Cpu }
    else if name.contains("acpitz") || name.contains("thermal") { Component::Acpi }
    else { Component::Other }
}
fn valid(c: f64) -> bool { c.is_finite() && (0.0..=150.0).contains(&c) }
pub fn is_hot(readings: &[Reading], was_hot: bool) -> bool {
    if readings.is_empty() { return true; }
    if was_hot { readings.iter().any(|r| r.celsius >= r.component.clear_at()) }
    else { readings.iter().any(|r| r.celsius >= r.component.hot_at()) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn missing_sensors_are_not_cool() { assert!(is_hot(&[], false)); }
    #[test] fn nvme_uses_its_own_limit() { let r = [Reading { component: Component::Nvme, celsius: 71.0 }]; assert!(is_hot(&r, false)); }
    #[test] fn hysteresis_retains_yes() { let r = [Reading { component: Component::Cpu, celsius: 89.0 }]; assert!(is_hot(&r, true)); }
}
