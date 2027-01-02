import sys

# name -> (file, what, into): each takes one thing of let_go.rs away, and a check is to fail.
MUTATIONS = {
    "size-bounded": ("src/let_go.rs", "if *moved >= TURN {\n                    return Turn::For(!is_writable(to));", "if *moved >= TURN {\n                    return Turn::Broken;"),
    "flags-set": ("src/let_go.rs", "Source::send(source, &mime, write.into());", "unsafe { libc::fcntl(to.as_raw_fd(), libc::F_SETFL, libc::O_NONBLOCK) };\n        Source::send(source, &mime, write.into());"),
    "locked-goes": ("src/let_go.rs", "&& !self.input_is_taken() ", ""),
    "release-unchecked": ("src/let_go.rs", "if !self.let_go_over(target, at) {", "if false {"),
    "waiting-unchecked": ("src/let_go.rs", "|| !self.let_go_over(&w.target, w.at) {\n            self.let_go_none();", "{\n            self.let_go_none();"),
    "first-not-told": ("src/state.rs", "self.let_go_now();", ""),
    "slow-cap": ("src/let_go.rs", "Duration::from_millis(700)", "Duration::from_millis(4000)"),
    "source-told-early": ("src/held.rs", "if !waits {\n            self.source.drop_performed();", "if true {\n            self.source.drop_performed();"),
    "no-cancel": ("src/let_go.rs", "Source::cancel(&w.source);", ""),
    "action-unchecked": ("src/held.rs", "state.is_accepted && state.action != Some(DndAction::None)", "true"),
    "dead-source": ("src/let_go.rs", "|| !w.source.alive() ", ""),
    "ping-timed": ("src/let_go.rs", "self.ping_unmarked(", "self.ping("),
    "no-wait": ("src/let_go.rs", "reads.wait();", "return false;"),
}
file, what, into = MUTATIONS[sys.argv[1]]
text = open(file).read()
assert what in text, sys.argv[1]
open(file, "w").write(text.replace(what, into, 1))
