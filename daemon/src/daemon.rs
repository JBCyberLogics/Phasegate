use std::process::Command;
use std::thread;
use std::time::Duration;

fn main() {
    eprintln!("phasegate-daemon starting portable watcher loop");
    loop {
        let _ = Command::new("phasegate").arg("status").status();
        thread::sleep(Duration::from_secs(10));
    }
}
