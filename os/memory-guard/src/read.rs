//! The kernel's figures.

use crate::disk::{oomd_limit, Disk, GROWABLE_AGE};
use crate::rule::{Reading, MIB};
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

/// The names of the zram devices that are all the swap there is; None
/// without swap or with any other.
fn zram_swaps(swaps: &str) -> Option<Vec<String>> {
    let names: Option<Vec<String>> = swaps
        .lines()
        .skip(1)
        .map(|l| {
            let name = l.split_whitespace().next()?.strip_prefix("/dev/")?;
            let n = name.strip_prefix("zram")?;
            (!n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())).then(|| name.to_string())
        })
        .collect();
    names.filter(|n| !n.is_empty())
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

    /// Where a swap area is a file: the figures the room is judged by there
    /// (disk.rs), with what `growable` says the swap service can still add.
    /// None without a swap file, or where a figure cannot be read.
    pub fn disk(&self, growable: &Path, systemd: &[PathBuf]) -> Option<Disk> {
        let swaps = read(&self.proc.join("swaps")).ok()?;
        swaps.lines().skip(1).find(|l| l.split_whitespace().nth(1) == Some("file"))?;
        let m = read(&self.proc.join("meminfo")).ok()?;
        let get = |n: &str| meminfo(&m, n);
        let zswap = |n: &str| read(&self.sys.join("module/zswap/parameters").join(n)).unwrap_or_default();
        let percent: u64 = if zswap("enabled").trim() == "Y" { zswap("max_pool_percent").trim().parse().unwrap_or(0) } else { 0 };
        let fresh = fs::metadata(growable).and_then(|f| f.modified()).is_ok_and(|at| at.elapsed().is_ok_and(|age| age <= GROWABLE_AGE));
        Some(Disk {
            available: get("MemAvailable")?,
            anon: get("Active(anon)")?.saturating_add(get("Inactive(anon)")?),
            swap_total: get("SwapTotal")?,
            swap_free: get("SwapFree")?,
            pool: get("Zswap").unwrap_or(0),
            pool_most: get("MemTotal")? / 100 * percent,
            growable: if fresh { read(growable).ok().and_then(|t| t.trim().parse().ok()).unwrap_or(0) } else { 0 },
            oomd: oomd_limit(systemd),
        })
    }

    pub fn reading(&self) -> io::Result<Reading> {
        let m = read(&self.proc.join("meminfo"))?;
        let get = |n: &str| meminfo(&m, n).ok_or_else(|| bad(n));
        let mut r = Reading {
            available: get("MemAvailable")?,
            swap_total: get("SwapTotal")?,
            swap_free: get("SwapFree")?,
            zram: None,
            swapped: None,
            anon: get("Active(anon)")?.saturating_add(get("Inactive(anon)")?),
            // Without the kernel's pressure figures the rule goes by room.
            full_us: read(&self.proc.join("pressure/memory")).ok().and_then(|p| full_total(&p)),
        };
        // Figures that cannot be read make no reading: without them the room
        // would look small, and the rule would act on what it does not know.
        if let Some(names) = zram_swaps(&read(&self.proc.join("swaps"))?) {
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
            let v = read(&self.proc.join("vmstat"))?;
            let out: u64 = v.lines().find_map(|l| l.strip_prefix("pswpout ")?.trim().parse().ok()).ok_or_else(|| bad("vmstat"))?;
            // SAFETY: no pointers.
            let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as u64;
            r.swapped = Some((out * page, huge * page));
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
        fs::write(s.proc.join("swaps"), "Filename\n/dev/zram0 partition 1 0 100\n").unwrap();
        fs::remove_file(s.sys.join("block/zram0/mm_stat")).unwrap();
        assert!(s.reading().is_err(), "not a reading with no room");
        fs::write(s.proc.join("meminfo"), "MemTotal: what\n").unwrap();
        assert_eq!(s.total_memory(), None);
    }
}
