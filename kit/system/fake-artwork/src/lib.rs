//! Control groups for the checks, which cannot put a process in one of their choosing.
//! `KIT_FAKE_GROUPS` is a file with a line a process, its number, a space and its control group; one
//! not there has none.
pub fn group_of(pid: i32) -> Option<String> {
    let groups = std::fs::read_to_string(std::env::var_os("KIT_FAKE_GROUPS")?).ok()?;
    groups.lines().find_map(|l| l.split_once(' ').filter(|(p, _)| *p == pid.to_string()).map(|(_, group)| group.to_string()))
}
