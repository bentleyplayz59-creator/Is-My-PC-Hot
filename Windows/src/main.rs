mod system;
mod thermal;

use crossterm::{
    cursor,
    execute,
    terminal::{self, ClearType},
};
use std::{
    io::{self, Write},
    thread,
    time::{Duration, Instant},
};

fn main() -> io::Result<()> {
    let mut last_sensor_check = Instant::now() - Duration::from_secs(10);
    let mut readings = Vec::new();
    let mut is_hot = false;

    terminal::enable_raw_mode()?;

    loop {
        if last_sensor_check.elapsed() >= Duration::from_secs(5) {
            readings = thermal::read_temperatures();
            is_hot = thermal::is_hot(&readings, is_hot);
            last_sensor_check = Instant::now();
        }

        execute!(
            io::stdout(),
            terminal::Clear(ClearType::All),
            cursor::MoveTo(0, 0)
        )?;
        print!("{}", if is_hot { "YES" } else { "NO" });
        io::stdout().flush()?;

        thread::sleep(Duration::from_millis(500));
    }
}
