//! The kernel's figures.

use crate::rule::{Disk, Reading, MIB};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub struct Sources {
    pub proc: PathBuf,
    pub sys: PathBuf,
}

impl Default for Sources {
    fn default() -> Self {
        Sources { proc: "/proc".into(), sys: "/sys".into() }
    }
}

/// A `Name:  123 kB` line of meminfo, in bytes.
fn meminfo(text: &str, name: &str) -> Option<u64> {
    let line = text.lines().find_map(|l| l.strip_prefix(name)?.strip_prefix(':'))?;
    line.split_whitespace().next()?.parse::<u64>().ok().map(|k| k * 1024)
}

/// The total of the `full` line of a pressure file, in microseconds.
pub(crate) fn full_total(text: &str) -> Option<u64> {
    let line = text.lines().find(|l| l.starts_with("full "))?;
    line.rsplit_once("total=")?.1.trim().parse().ok()
}

/// The mapping rouge-disk-swap makes (files/memory).
const DISK_NAME: &str = "rouge-swap";

/// The zram devices that are swap, and our swap on the disk's size and free
/// part where it is; None without swap or with any other.
fn swaps(text: &str, sys: &Path) -> Option<(Vec<String>, Option<(u64, u64)>)> {
    let (mut zram, mut disk) = (Vec::new(), None);
    for l in text.lines().skip(1) {
        let f: Vec<&str> = l.split_whitespace().collect();
        let name = f.first()?.strip_prefix("/dev/")?;
        if name.strip_prefix("zram").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) {
            zram.push(name.to_string());
        } else if fs::read_to_string(sys.join("block").join(name).join("dm/name")).is_ok_and(|n| n.trim() == DISK_NAME) {
            let kib = |i: usize| f.get(i)?.parse::<u64>().ok();
            let (size, used) = (kib(2)?, kib(3)?);
            disk = Some((size * 1024, size.saturating_sub(used) * 1024));
        } else {
            return None;
        }
    }
    (!zram.is_empty() || disk.is_some()).then_some((zram, disk))
}

fn read(path: &Path) -> io::Result<String> {
    fs::read_to_string(path)
}

fn bad(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("cannot read {what}"))
}

impl Sources {
    /// MemTotal; None when it cannot be read.
    pub fn total_memory(&self) -> Option<u64> {
        meminfo(&read(&self.proc.join("meminfo")).ok()?, "MemTotal")
    }

    pub fn reading(&self) -> io::Result<Reading> {
        let m = read(&self.proc.join("meminfo"))?;
        let get = |n: &str| meminfo(&m, n).ok_or_else(|| bad(n));
        let mut r = Reading {
            available: get("MemAvailable")?,
            swap_total: get("SwapTotal")?,
            swap_free: get("SwapFree")?,
            zram: None,
            disk: None,
            swapped: None,
            anon: get("Active(anon)")?.saturating_add(get("Inactive(anon)")?),
            // Without the kernel's pressure figures the rule goes by room.
            full_us: read(&self.proc.join("pressure/memory")).ok().and_then(|p| full_total(&p)),
        };
        // Figures that cannot be read make no reading: without them the room
        // would look small, and the rule would act on what it does not know.
        let Some((names, disk)) = swaps(&read(&self.proc.join("swaps"))?, &self.sys) else { return Ok(r) };
        // SAFETY: no pointers.
        let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as u64;
        let v = read(&self.proc.join("vmstat"))?;
        let count = |n: &str| v.lines().find_map(|l| l.strip_prefix(n)?.strip_prefix(' ')?.trim().parse::<u64>().ok()).ok_or_else(|| bad("vmstat"));
        if let Some((total, free)) = disk {
            let param = |n: &str| read(&self.sys.join("module/zswap/parameters").join(n));
            let percent: u64 = param("max_pool_percent")?.trim().parse().map_err(|_| bad("max_pool_percent"))?;
            let limit = if param("enabled")?.trim() == "Y" { get("MemTotal")? / 100 * percent } else { 0 };
            r.disk = Some(Disk { total, free, stored: get("Zswapped")?, pool: get("Zswap")?, limit });
        }
        if names.is_empty() {
            r.swapped = Some((count("zswpout")? * page, 0));
        } else {
            let mut sum = (0, 0);
            let mut huge = 0;
            for n in names {
                let stat = read(&self.sys.join("block").join(n).join("mm_stat"))?;
                let f: Vec<u64> = stat.split_whitespace().filter_map(|w| w.parse().ok()).collect();
                // The ninth: pages stored whole, since the start (zram.rst).
                let [orig, _, used, _, _, _, _, _, since, ..] = f[..] else { return Err(bad("mm_stat")) };
                sum = (sum.0 + orig, sum.1 + used);
                huge += since;
            }
            r.zram = Some(sum);
            r.swapped = Some((count("pswpout")? * page, huge * page));
        }
        Ok(r)
    }
}

pub fn mib(bytes: u64) -> u64 {
    bytes / MIB
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reading_from_the_kernels_files() {
        let d = crate::cgroups::test_dir("read");
        let s = Sources { proc: d.join("proc"), sys: d.join("sys") };
        fs::create_dir_all(s.proc.join("pressure")).unwrap();
        fs::create_dir_all(s.sys.join("block/zram0")).unwrap();
        fs::write(s.proc.join("meminfo"), "MemTotal: 4000000 kB\nMemAvailable:    100 kB\nSwapTotal: 2000 kB\nSwapFree: 1000 kB\nActive(anon): 30 kB\nInactive(anon): 12 kB\n").unwrap();
        fs::write(s.proc.join("pressure/memory"), "some avg10=0.00 total=9\nfull avg10=0.00 avg60=0.00 avg300=0.00 total=1234\n").unwrap();
        fs::write(s.proc.join("swaps"), "Filename Type Size Used Priority\n/dev/zram0 partition 2000 1000 100\n").unwrap();
        fs::write(s.proc.join("vmstat"), "pgpgin 1\npswpout 100\n").unwrap();
        fs::write(s.sys.join("block/zram0/mm_stat"), "900 300 400 0 0 0 0 0 5\n").unwrap();
        let r = s.reading().unwrap();
        assert_eq!((r.available, r.swap_total, r.swap_free, r.zram, r.full_us), (102400, 2048000, 1024000, Some((900, 400)), Some(1234)));
        assert_eq!(r.anon, 42 * 1024);
        // No sample, not a sample of zero.
        assert_eq!(s.total_memory(), Some(4_096_000_000));
        fs::remove_file(s.proc.join("pressure/memory")).unwrap();
        assert_eq!(s.reading().unwrap().full_us, None);
        fs::write(s.proc.join("swaps"), "Filename\n/dev/zram0 partition 1 0 100\n/dev/sda2 partition 1 0 1\n").unwrap();
        assert_eq!(s.reading().unwrap().zram, None);
        fs::write(s.proc.join("swaps"), "Filename\n").unwrap();
        assert_eq!(s.reading().unwrap().zram, None);
        // Ours on the disk, told by the mapping's name, with zswap's figures.
        fs::create_dir_all(s.sys.join("block/dm-3/dm")).unwrap();
        fs::create_dir_all(s.sys.join("module/zswap/parameters")).unwrap();
        fs::write(s.sys.join("block/dm-3/dm/name"), "rouge-swap\n").unwrap();
        fs::write(s.sys.join("module/zswap/parameters/max_pool_percent"), "40\n").unwrap();
        fs::write(s.sys.join("module/zswap/parameters/enabled"), "Y\n").unwrap();
        fs::write(s.proc.join("meminfo"), "MemTotal: 1000 kB\nMemAvailable: 100 kB\nSwapTotal: 2000 kB\nSwapFree: 1500 kB\nActive(anon): 30 kB\nInactive(anon): 12 kB\nZswap: 7 kB\nZswapped: 21 kB\n").unwrap();
        fs::write(s.proc.join("vmstat"), "pswpout 100\nzswpout 3\n").unwrap();
        fs::write(s.proc.join("swaps"), "Filename\n/dev/dm-3 partition 2000 500 100\n").unwrap();
        let r = s.reading().unwrap();
        let disk = Disk { total: 2000 * 1024, free: 1500 * 1024, stored: 21 * 1024, pool: 7 * 1024, limit: 400 * 1024 };
        assert_eq!((r.zram, r.disk), (None, Some(disk)));
        assert_eq!(r.swapped.unwrap().1, 0);
        // Another mapping is another's swap.
        fs::write(s.sys.join("block/dm-3/dm/name"), "cryptswap\n").unwrap();
        assert_eq!(s.reading().unwrap().disk, None);

        fs::write(s.proc.join("swaps"), "Filename\n/dev/zram0 partition 1 0 100\n").unwrap();
        fs::remove_file(s.sys.join("block/zram0/mm_stat")).unwrap();
        assert!(s.reading().is_err(), "not a reading with no room");
        fs::write(s.proc.join("meminfo"), "MemTotal: what\n").unwrap();
        assert_eq!(s.total_memory(), None);
    }
}
