use serde::Serialize;
use std::env;
use std::fs;

#[derive(Debug, Serialize)]
struct Inventory {
    os: String,
    arch: String,
    ram_bytes: Option<u64>,
    cpu_count: Option<usize>,
}

fn read_linux_meminfo() -> Option<u64> {
    let text = fs::read_to_string("/proc/meminfo").ok()?;
    let line = text.lines().find(|line| line.starts_with("MemTotal:"))?;
    let kib = line.split_whitespace().nth(1)?.parse::<u64>().ok()?;
    Some(kib.saturating_mul(1024))
}

fn inventory() -> Inventory {
    Inventory {
        os: env::consts::OS.to_string(),
        arch: env::consts::ARCH.to_string(),
        ram_bytes: read_linux_meminfo(),
        cpu_count: std::thread::available_parallelism()
            .ok()
            .map(|count| count.get()),
    }
}

fn main() {
    let output =
        serde_json::to_string_pretty(&inventory()).expect("inventory serialization should succeed");
    println!("{output}");
}

#[cfg(test)]
mod tests {
    use super::read_linux_meminfo;

    #[test]
    fn meminfo_parser_is_not_required_outside_linux() {
        let _ = read_linux_meminfo();
    }
}
