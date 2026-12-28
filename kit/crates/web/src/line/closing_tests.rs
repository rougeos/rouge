use super::super::message::tests::alone_with;
use super::*;

/// Not a test of its own: in its process no thread can be made.
#[test]
#[ignore = "started by what_cannot_be_closed_is_not_counted"]
fn a_process_without_threads() {
    assert!(Builder::new().spawn(|| {}).is_err());
    for _ in 0..=MOST {
        let_go(());
        let all = under_way();
        assert!(all.len() == 1 && all[0].strong_count() == 0, "nobody will ever close it, and the list does not grow");
    }
}

#[test]
fn what_cannot_be_closed_is_not_counted() {
    // More than there is room for, to each thread.
    alone_with("line::closing::tests::a_process_without_threads", &[("RUST_MIN_STACK", &(1u64 << 46).to_string())]);
}
