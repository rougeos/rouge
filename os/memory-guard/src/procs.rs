//! What `/proc/PID/stat` says of a process: enough to know a child of a
//! person's service manager that has not run its program yet, which the
//! manager waits for. It is readable without any right.

/// The kernel's flag of a process that was forked and has not run a program.
const PF_FORKNOEXEC: u64 = 0x40;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stat {
    pub parent: u32,
    pub flags: u64,
    pub vsize: u64,
}

impl Stat {
    /// None: not a line that can be understood. The name between the
    /// brackets is whatever the process chose, brackets and all.
    pub fn parse(line: &[u8]) -> Option<Stat> {
        let after = line.iter().rposition(|b| *b == b')')? + 1;
        let fields: Vec<&str> = std::str::from_utf8(&line[after..]).ok()?.split_ascii_whitespace().collect();
        // From the third field of proc_pid_stat(5) on.
        Some(Stat { parent: fields.get(1)?.parse().ok()?, flags: fields.get(6)?.parse().ok()?, vsize: fields.get(20)?.parse().ok()? })
    }

    /// Whether this is the manager's own child before its program: its
    /// parent, the kernel's flag, and still the manager's memory.
    pub fn is_before_its_program(&self, manager_pid: u32, manager: &Stat) -> bool {
        self.parent == manager_pid && self.flags & PF_FORKNOEXEC != 0 && self.vsize == manager.vsize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(name: &str, parent: u32, flags: u64, vsize: u64) -> Vec<u8> {
        format!("7 ({name}) S {parent} 7 7 0 -1 {flags} 0 0 0 0 0 0 0 0 20 0 1 0 100 {vsize} 0\n").into_bytes()
    }

    #[test]
    fn a_name_cannot_pass_for_the_fields() {
        let s = Stat::parse(&line("x) S 5 (y", 1, 2, 3)).unwrap();
        assert_eq!(s, Stat { parent: 1, flags: 2, vsize: 3 });
        let mut odd = line("x", 1, 2, 3);
        odd[3] = 0xff;
        assert!(Stat::parse(&odd).is_some(), "a name that is not text");
        assert_eq!(Stat::parse(b"7 (x) S 1"), None);
    }

    #[test]
    fn all_three_make_a_child_before_its_program() {
        let manager = Stat { parent: 1, flags: 0x400100, vsize: 900 };
        let child = Stat { parent: 50, flags: 0x400040, vsize: 900 };
        assert!(child.is_before_its_program(50, &manager));
        for other in [Stat { parent: 51, ..child }, Stat { flags: 0x400000, ..child }, Stat { vsize: 901, ..child }] {
            assert!(!other.is_before_its_program(50, &manager), "{other:?}");
        }
    }
}
