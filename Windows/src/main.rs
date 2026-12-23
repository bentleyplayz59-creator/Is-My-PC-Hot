mod system;
mod thermal;

use crossterm::{cursor, execute, terminal::{self, ClearType}};
use std::{io::{self, Write}, thread, time::Duration};
use sysinfo::System;

fn main() -> io::Result<()> {
    let mut system = System::new_all();
    let mut last_sensor_check = std::time::Instant::now() - Duration::from_secs(10);
    let mut is_hot = false;

    terminal::enable_raw_mode()?;
    loop {
        system.refresh_all();

        // Keep lightweight system activity information available to the assessment.
        let _process_count = system.processes().len();
        let _cpu_load = system.global_cpu_usage();

        if last_sensor_check.elapsed() >= Duration::from_secs(5) {
            let readings = thermal::read_temperatures();
            is_hot = thermal::is_critically_hot(&readings);
            last_sensor_check = std::time::Instant::now();
        }

        execute!(
            io::stdout(),
            terminal::Clear(ClearType::All),
            cursor::MoveTo(0, 0)
        )?;
        print!("{}", if is_hot { "YES" } else { "NO" });
        io::stdout().flush()?;

        thread::sleep(Duration::from_secs(2));
    }
}
