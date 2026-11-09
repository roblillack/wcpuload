//! CPU usage from `/proc/stat`, computed as wmcpuload's `cpu_linux.c` does.

use std::fs;

pub struct Cpu {
    /// `cpu` for all CPUs, `cpuN` for one.
    name: String,
    ignore_nice: bool,
    /// Used and total jiffies at the previous reading; zero at first, so the
    /// first usage is the average since boot.
    prev: (u64, u64),
}

impl Cpu {
    /// Monitors CPU `number`, or all of them.
    pub fn new(number: Option<usize>, ignore_nice: bool) -> Result<Cpu, String> {
        let name = number.map_or_else(|| "cpu".to_owned(), |n| format!("cpu{n}"));
        let stat = read_stat()?;
        if jiffies(&stat, &name, ignore_nice).is_none() {
            return Err(format!("could not find {name} in /proc/stat"));
        }
        Ok(Cpu {
            name,
            ignore_nice,
            prev: (0, 0),
        })
    }

    /// Percentage of time busy since the previous call, 0..=100.
    pub fn usage(&mut self) -> u32 {
        // A CPU that went offline drops out of /proc/stat; show it idle.
        let Some((used, total)) = read_stat()
            .ok()
            .and_then(|stat| jiffies(&stat, &self.name, self.ignore_nice))
        else {
            return 0;
        };
        let (d_used, d_total) = (
            used.saturating_sub(self.prev.0),
            total.saturating_sub(self.prev.1),
        );
        self.prev = (used, total);
        if d_total == 0 {
            return 0;
        }
        (100 * d_used / d_total).min(100) as u32
    }
}

fn read_stat() -> Result<String, String> {
    fs::read_to_string("/proc/stat").map_err(|e| format!("/proc/stat: {e}"))
}

/// (used, total) jiffies of the `name` line of `/proc/stat`.
fn jiffies(stat: &str, name: &str, ignore_nice: bool) -> Option<(u64, u64)> {
    let line = stat
        .lines()
        .find(|l| l.split_whitespace().next() == Some(name))?;
    let mut fields = line
        .split_whitespace()
        .skip(1)
        .map(|f| f.parse::<u64>().unwrap_or(0));
    // user nice system idle iowait irq softirq; older kernels lack the last 3.
    let mut next = || fields.next().unwrap_or(0);
    let (user, nice, system, idle) = (next(), next(), next(), next());
    let (iowait, irq, softirq) = (next(), next(), next());
    let used = user + system + if ignore_nice { 0 } else { nice };
    let total = user + nice + system + idle + iowait + irq + softirq;
    Some((used, total))
}

#[cfg(test)]
mod tests {
    use super::*;

    const STAT: &str = "\
cpu  100 10 50 800 20 5 15 0 0 0
cpu0 60 10 30 380 10 5 5 0 0 0
cpu1 40 0 20 420 10 0 10 0 0 0
cpu10 1 2 3 4
intr 12345
";

    #[test]
    fn parses_lines() {
        assert_eq!(jiffies(STAT, "cpu", false), Some((160, 1000)));
        assert_eq!(jiffies(STAT, "cpu", true), Some((150, 1000)));
        assert_eq!(jiffies(STAT, "cpu1", false), Some((60, 500)));
        assert_eq!(jiffies(STAT, "cpu10", false), Some((6, 10)));
        assert_eq!(jiffies(STAT, "cpu2", false), None);
    }

    #[test]
    fn reads_the_real_thing() {
        let mut cpu = Cpu::new(None, false).unwrap();
        assert!(cpu.usage() <= 100);
        assert!(Cpu::new(Some(9999), false).is_err());
    }
}
