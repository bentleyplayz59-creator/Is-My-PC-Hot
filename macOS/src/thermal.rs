use std::ffi::{c_char, c_void, CString};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Component { Cpu, Gpu, Soc }
#[derive(Clone, Copy, Debug)]
pub struct Reading { pub component: Component, pub celsius: f64 }
impl Component {
    fn hot_at(self) -> f64 { match self { Self::Cpu => 92.0, Self::Gpu => 90.0, Self::Soc => 90.0 } }
    fn clear_at(self) -> f64 { self.hot_at() - 5.0 }
}

type KernReturn = i32;
type MachPort = u32;
type IoObject = u32;
type IoService = u32;
type IoConnect = u32;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct KeyInfo { data_size: u32, data_type: u32, attributes: u8, padding: [u8; 3] }

#[repr(C)]
#[derive(Clone, Copy)]
struct SmcParam {
    key: u32,
    version: [u8; 8],
    power_limits: [u32; 4],
    key_info: KeyInfo,
    result: u8,
    status: u8,
    data8: u8,
    padding: u8,
    data32: u32,
    bytes: [u8; 32],
}
impl Default for SmcParam {
    fn default() -> Self {
        Self { key: 0, version: [0; 8], power_limits: [0; 4], key_info: KeyInfo::default(), result: 0, status: 0, data8: 0, padding: 0, data32: 0, bytes: [0; 32] }
    }
}

#[link(name = "IOKit", kind = "framework")]
extern "C" {
    fn IOServiceMatching(name: *const c_char) -> *mut c_void;
    fn IOServiceGetMatchingService(master: MachPort, matching: *mut c_void) -> IoService;
    fn IOServiceOpen(service: IoService, owning_task: MachPort, kind: u32, connect: *mut IoConnect) -> KernReturn;
    fn IOServiceClose(connect: IoConnect) -> KernReturn;
    fn IOObjectRelease(object: IoObject) -> KernReturn;
    fn IOConnectCallStructMethod(connect: IoConnect, selector: u32, input: *const c_void, input_size: usize, output: *mut c_void, output_size: *mut usize) -> KernReturn;
    static mach_task_self_: MachPort;
}

struct SmcConnection(IoConnect);
impl Drop for SmcConnection { fn drop(&mut self) { unsafe { IOServiceClose(self.0); } } }

fn open_smc() -> Option<SmcConnection> {
    let name = CString::new("AppleSMC").ok()?;
    unsafe {
        let matching = IOServiceMatching(name.as_ptr());
        if matching.is_null() { return None; }
        let service = IOServiceGetMatchingService(0, matching);
        if service == 0 { return None; }
        let mut connection = 0;
        let result = IOServiceOpen(service, mach_task_self_, 0, &mut connection);
        IOObjectRelease(service);
        (result == 0 && connection != 0).then_some(SmcConnection(connection))
    }
}

fn read_key(connection: IoConnect, key: &[u8; 4]) -> Option<f64> {
    let mut input = SmcParam::default();
    input.key = u32::from_be_bytes(*key);
    input.data8 = 9; // SMC read-key-info command
    let mut info = SmcParam::default();
    let mut output_size = std::mem::size_of::<SmcParam>();
    let status = unsafe { IOConnectCallStructMethod(connection, 2, &input as *const _ as *const c_void, std::mem::size_of::<SmcParam>(), &mut info as *mut _ as *mut c_void, &mut output_size) };
    if status != 0 || info.key_info.data_size < 2 || info.key_info.data_size > 32 { return None; }

    input.key_info = info.key_info;
    input.data8 = 5; // SMC read-bytes command
    let mut output = SmcParam::default();
    output_size = std::mem::size_of::<SmcParam>();
    let status = unsafe { IOConnectCallStructMethod(connection, 2, &input as *const _ as *const c_void, std::mem::size_of::<SmcParam>(), &mut output as *mut _ as *mut c_void, &mut output_size) };
    if status != 0 { return None; }

    let data_type = info.key_info.data_type;
    let celsius = if data_type == u32::from_be_bytes(*b"sp78") {
        i16::from_be_bytes([output.bytes[0], output.bytes[1]]) as f64 / 256.0
    } else if data_type == u32::from_be_bytes(*b"sp87") {
        i16::from_be_bytes([output.bytes[0], output.bytes[1]]) as f64 / 32768.0
    } else if data_type == u32::from_be_bytes(*b"fpe2") {
        u16::from_be_bytes([output.bytes[0], output.bytes[1]]) as f64 / 4.0
    } else if data_type == u32::from_be_bytes(*b"flt ") {
        f32::from_be_bytes([output.bytes[0], output.bytes[1], output.bytes[2], output.bytes[3]]) as f64
    } else {
        return None;
    };
    (celsius.is_finite() && (0.0..=150.0).contains(&celsius)).then_some(celsius)
}

pub fn read_temperatures() -> Vec<Reading> {
    let Some(connection) = open_smc() else { return Vec::new(); };
    // Key availability differs between Mac models and firmware revisions.
    // Probe common Intel and Apple Silicon temperature keys; ignore absent keys.
    let keys: [(&[u8; 4], Component); 22] = [
        (b"TC0P", Component::Cpu), (b"TC0D", Component::Cpu),
        (b"TCXC", Component::Cpu), (b"TC0E", Component::Cpu),
        (b"TC1C", Component::Cpu), (b"TC2C", Component::Cpu),
        (b"TC3C", Component::Cpu), (b"TC4C", Component::Cpu),
        (b"TG0P", Component::Gpu), (b"TG0D", Component::Gpu),
        (b"TG1P", Component::Gpu), (b"TG1D", Component::Gpu),
        (b"Tp01", Component::Cpu), (b"Tp05", Component::Cpu),
        (b"Tp09", Component::Soc), (b"Tp0D", Component::Soc),
        (b"Tp0P", Component::Soc), (b"Ts0P", Component::Soc),
        (b"Ts1P", Component::Soc), (b"Tg0P", Component::Gpu),
        (b"Tg0D", Component::Gpu), (b"Th0H", Component::Gpu),
    ];
    let mut readings = Vec::new();
    for (key, component) in keys {
        if let Some(celsius) = read_key(connection.0, key) { readings.push(Reading { component, celsius }); }
    }
    readings
}

pub fn is_hot(readings: &[Reading], was_hot: bool) -> bool {
    if readings.is_empty() { return true; }
    if was_hot { readings.iter().any(|r| r.celsius >= r.component.clear_at()) }
    else { readings.iter().any(|r| r.celsius >= r.component.hot_at()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn missing_sensors_are_not_cool() { assert!(is_hot(&[], false)); }
    #[test] fn hysteresis_is_component_aware() { let r = [Reading { component: Component::Cpu, celsius: 89.0 }]; assert!(is_hot(&r, true)); }
}
