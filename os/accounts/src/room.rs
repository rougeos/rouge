//! Whether there is room for one more password check (task T1305), and for one
//! more person's desktop (task T1940).
//!
//! Room is what `/proc/meminfo` calls available and, where all swap is zram,
//! what moving memory into the free part of it would still free: idle programs
//! fill memory on a small machine, and their memory compresses. No more is
//! counted than there is memory that could move (the anonymous lists: what is
//! locked in place is on neither). The service's
//! own control group is looked at too. The files are read under a root, so
//! that tests give recorded ones.

use std::path::Path;

/// ROOM = MemAvailable + MOVED x (1 - 1 / ratio), in KiB, where MOVED is
/// SwapFree - SwapTotal / 10, at most Active(anon) + Inactive(anon). `ratio`
/// is zram's own once this much is stored in it.
const MEASURED_FROM: u64 = 64 << 20;
/// The ratio before that, and the bounds of a measured one.
const ASSUMED: f64 = 2.0;
const LEAST: f64 = 1.0;
const MOST: f64 = 3.0;

/// What has to be available, in KiB, before somebody signs in beside a person who
/// has a desktop: 1.5 GiB, a first limit, to be corrected by what a real computer
/// shows. The reckoning, in MiB:
///   464  the most that a second desktop took, with the program of its locked
///        screen, in five trials of G45 (373 to 464; a virtual machine, aarch64);
///   576  kept free for one password check (turns.rs), or nobody could unlock;
///   387  kept free for the sign-in screen that comes when somebody asks for it
///        (320 the program that draws it, 67 the compositor; x86_64);
///   109  the rest: a change, and an administrator who signs somebody out.
/// (The sign-in screen that asks is still there meanwhile, and goes after.)
const DESKTOP_KIB: u64 = 1536 * 1024;

/// A field of /proc/meminfo, in KiB.
fn field(meminfo: &str, name: &str) -> Option<u64> {
    meminfo.lines().find_map(|l| l.strip_prefix(name)?.strip_prefix(':')?.trim().strip_suffix("kB")?.trim().parse().ok())
}

/// What free swap adds, in KiB; None where there is no swap, some of it is not
/// zram, or a line of it cannot be read.
fn from_zram(root: &Path, meminfo: &str) -> Option<u64> {
    let swaps = std::fs::read_to_string(root.join("proc/swaps")).ok()?;
    let (mut stored, mut used, mut devices) = (0u64, 0u64, 0);
    for line in swaps.lines().skip(1) {
        let name = line.split_whitespace().next()?.strip_prefix("/dev/")?;
        if !name.strip_prefix("zram").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) {
            return None;
        }
        let stat = std::fs::read_to_string(root.join("sys/block").join(name).join("mm_stat")).ok()?;
        // orig_data_size, compr_data_size, mem_used_total, ...
        let mut n = stat.split_whitespace().map(|f| f.parse::<u64>().ok());
        let (orig, _, total) = (n.next()??, n.next()??, n.next()??);
        stored = stored.checked_add(orig)?;
        used = used.checked_add(total)?;
        devices += 1;
    }
    if devices == 0 {
        return None;
    }
    let free = field(meminfo, "SwapFree")?.saturating_sub(field(meminfo, "SwapTotal")? / 10);
    let movable = field(meminfo, "Active(anon)")?.saturating_add(field(meminfo, "Inactive(anon)")?);
    let free = free.min(movable);
    // Pages of one repeated byte take nothing: the ratio is then the most.
    let ratio = if stored < MEASURED_FROM { ASSUMED } else { (stored as f64 / used.max(1) as f64).clamp(LEAST, MOST) };
    Some((free as f64 * (1.0 - 1.0 / ratio)) as u64)
}

/// The room, in KiB; None where what is available cannot be read.
fn room(root: &Path) -> Option<u64> {
    let meminfo = std::fs::read_to_string(root.join("proc/meminfo")).ok()?;
    Some(field(&meminfo, "MemAvailable")?.saturating_add(from_zram(root, &meminfo).unwrap_or(0)))
}

/// What this process's control group still allows, in KiB; None where it sets
/// no limit.
fn group_allows(root: &Path) -> Option<u64> {
    let own = std::fs::read_to_string(root.join("proc/self/cgroup")).ok()?;
    let group = root.join("sys/fs/cgroup").join(own.lines().find_map(|l| l.strip_prefix("0::/"))?);
    let bytes = |name: &str| std::fs::read_to_string(group.join(name)).ok()?.trim().parse::<u64>().ok();
    Some(bytes("memory.max")?.saturating_sub(bytes("memory.current")?) / 1024)
}

/// Whether `kib` can be taken: there is room for it, and the service's group
/// allows it. What cannot be read is not there; a limit that is none allows.
pub fn enough(root: &Path, kib: u64) -> bool {
    room(root).is_some_and(|r| r >= kib) && group_allows(root).is_none_or(|a| a >= kib)
}

/// Whether another desktop can be opened beside somebody's. By what is available
/// now, without what zram would still free: a desktop is not idle.
pub fn enough_for_a_desktop(root: &Path) -> bool {
    let meminfo = std::fs::read_to_string(root.join("proc/meminfo")).unwrap_or_default();
    field(&meminfo, "MemAvailable").is_some_and(|kib| kib >= DESKTOP_KIB)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const KIB: u64 = 576 * 1024;

    struct Root(PathBuf);

    impl Root {
        fn new(name: &str, files: &[(&str, String)]) -> Root {
            let top = std::env::temp_dir().join(format!("room-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&top);
            for (path, text) in files {
                let at = top.join(path);
                std::fs::create_dir_all(at.parent().unwrap()).unwrap();
                std::fs::write(at, text).unwrap();
            }
            Root(top)
        }
    }

    impl Drop for Root {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    // A 4 GiB machine with three idle apps (T1308's trial).
    fn meminfo(available: u64, total: u64, free: u64) -> String {
        format!("MemTotal:        3987000 kB\nMemAvailable:    {available} kB\nActive(anon):    1800000 kB\n\
                 Inactive(anon):  1200000 kB\nSwapTotal:       {total} kB\nSwapFree:        {free} kB\n")
    }
    const ZRAM: &str = "Filename\tType\tSize\tUsed\tPriority\n/dev/zram0  partition  4000000  0  100\n";

    fn swapping(name: &str, swaps: &str, mm_stat: &str, meminfo: String) -> Option<u64> {
        let r = Root::new(name, &[("proc/meminfo", meminfo), ("proc/swaps", swaps.into()), ("sys/block/zram0/mm_stat", mm_stat.into())]);
        room(&r.0)
    }

    #[test]
    fn room_counts_free_zram_at_its_own_ratio() {
        let full = |avail| meminfo(avail, 1_000_000, 1_000_000);
        // No swap.
        let r = Root::new("none", &[("proc/meminfo", meminfo(100_000, 0, 0)), ("proc/swaps", "Filename Type Size Used Priority\n".into())]);
        assert_eq!(room(&r.0), Some(100_000));
        // Empty zram: ratio 2, of what is free beyond a tenth.
        assert_eq!(swapping("empty", ZRAM, "0 0 0 0 0 0 0 0", full(100_000)), Some(100_000 + 450_000));
        // Under 64 MiB stored, its ratio says nothing yet.
        assert_eq!(swapping("little", ZRAM, "67108863 100 200 0 0 0 0 0", full(0)), Some(450_000));
        // Measured: 2.5, then more than 3, then less than 1.
        assert_eq!(swapping("own", ZRAM, "250000000 1 100000000 0 0 0 0 0", full(0)), Some(540_000));
        assert_eq!(swapping("most", ZRAM, "900000000 1 100000000 0 0 0 0 0", full(0)), Some(600_000));
        assert_eq!(swapping("same", ZRAM, "900000000 0 0 0 0 0 0 0", full(0)), Some(600_000));
        assert_eq!(swapping("poor", ZRAM, "100000000 100000000 101000000 0 0 0 0 0", full(7)), Some(7), "data that does not compress");
        // A full one has nothing to add, not less than nothing.
        assert_eq!(swapping("full", ZRAM, "900000000 1 300000000 0 0 0 0 0", meminfo(5, 1_000_000, 40_000)), Some(5));
        // Swap that is not zram, alone or beside it; a broken line.
        let other = format!("{ZRAM}/dev/nvme0n1p3 partition 4000000 0 -2\n");
        assert_eq!(swapping("other", &other, "0 0 0", full(9)), Some(9));
        assert_eq!(swapping("file", "Filename\n/swapfile file 1 0 -2\n", "0 0 0", full(9)), Some(9));
        assert_eq!(swapping("broken", ZRAM, "250000000 x 100000000", full(9)), Some(9));
        assert_eq!(swapping("short", ZRAM, "250000000", full(9)), Some(9));
        assert_eq!(swapping("nofree", ZRAM, "0 0 0", "MemAvailable: 9 kB\nSwapTotal: 100 kB\n".into()), Some(9));
        // What cannot be read is not there.
        assert_eq!(swapping("noavail", ZRAM, "0 0 0", "MemFree: 8000000 kB\nSwapFree: 8000000 kB\n".into()), None);
    }

    #[test]
    fn free_zram_counts_only_as_far_as_memory_could_move_there() {
        // Almost all memory locked in place, the swap empty.
        let locked = "MemAvailable: 102400 kB\nActive(anon): 12000 kB\nInactive(anon): 8000 kB\n\
                      Unevictable: 3000000 kB\nSwapTotal: 4000000 kB\nSwapFree: 4000000 kB\n";
        assert_eq!(swapping("locked", ZRAM, "0 0 0", locked.into()), Some(102400 + 10000));
        let r = Root::new("locked2", &[("proc/meminfo", locked.into()), ("proc/swaps", ZRAM.into()), ("sys/block/zram0/mm_stat", "0 0 0".into())]);
        assert!(!enough(&r.0, KIB));
        // How much could move is not said: what is available alone.
        assert_eq!(swapping("noanon", ZRAM, "0 0 0", "MemAvailable: 9 kB\nSwapTotal: 100 kB\nSwapFree: 100 kB\n".into()), Some(9));
    }

    #[test]
    fn a_check_needs_its_room_and_its_groups_leave() {
        let of = |name: &str, available: u64, max: &str, current: u64| {
            let r = Root::new(name, &[
                ("proc/meminfo", meminfo(available, 0, 0)),
                ("proc/self/cgroup", "0::/system.slice/a.service\n".into()),
                ("sys/fs/cgroup/system.slice/a.service/memory.max", format!("{max}\n")),
                ("sys/fs/cgroup/system.slice/a.service/memory.current", format!("{current}\n")),
            ]);
            enough(&r.0, KIB)
        };
        assert!(of("there", KIB, "max", 0));
        assert!(!of("short", KIB - 1, "max", 0));
        let limit = (KIB + 100) * 1024;
        assert!(of("allowed", KIB, &limit.to_string(), 100 * 1024));
        assert!(!of("held", KIB, &limit.to_string(), 101 * 1024));
        // No group files: no limit.
        let r = Root::new("nogroup", &[("proc/meminfo", meminfo(KIB, 0, 0))]);
        assert!(enough(&r.0, KIB));
        assert!(!enough(&r.0.join("nothing"), KIB));
    }

    #[test]
    fn a_desktop_beside_somebodys_needs_the_limit_and_not_a_page_less() {
        let has = |name: &str, text: String| {
            let files = [("proc/meminfo", text), ("proc/swaps", ZRAM.into()), ("sys/block/zram0/mm_stat", "0 0 0".into())];
            enough_for_a_desktop(&Root::new(name, &files).0)
        };
        assert!(has("desktop", meminfo(DESKTOP_KIB, 0, 0)));
        assert!(!has("nodesktop", meminfo(DESKTOP_KIB - 4, 0, 0)));
        // What zram would free is not counted, and what cannot be read is not there.
        assert!(!has("zramdesktop", meminfo(DESKTOP_KIB - 4, 8 << 20, 8 << 20)));
        assert!(!has("unread", "MemTotal: 9 kB\n".into()));
    }
}
