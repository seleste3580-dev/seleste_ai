use std::fs::OpenOptions;
use std::io::Write;

pub fn log_command(cmd: &str) {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("seleste_log.txt")
        .unwrap();

    writeln!(file, "{}", cmd).unwrap();
}
