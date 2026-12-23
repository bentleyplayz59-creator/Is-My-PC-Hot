mod system;
mod thermal;

use crossterm::{cursor, execute, terminal::{self, ClearType}};
use std::{env, io::{self, Write}, thread, time::{Duration, Instant}};

fn main() -> io::Result<()> {
    let mut is_hot = false;
    if env::args().any(|arg| arg == "--once") {
        let readings = thermal::read_temperatures();
        is_hot = thermal::is_hot(&readings, is_hot);
        println!("{}", if is_hot { "YES" } else { "NO" });
        return Ok(());
    }
    terminal::enable_raw_mode()?;
    loop {
        let cycle_start = Instant::now();
        let readings = thermal::read_temperatures();
        is_hot = thermal::is_hot(&readings, is_hot);
        execute!(io::stdout(), terminal::Clear(ClearType::All), cursor::MoveTo(0, 0))?;
        print!("{}", if is_hot { "YES" } else { "NO" });
        io::stdout().flush()?;
        thread::sleep(Duration::from_secs(2).saturating_sub(cycle_start.elapsed()));
    }
}
