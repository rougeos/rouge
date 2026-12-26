# A trial of T1573: ten rounds by turns, the tree before (with the check's node alone) and after.
set -e
git fetch -q --depth 1 origin 1b313a6316db181d59edbce089768fad4529a554
git worktree add -q /tmp/before 1b313a6316db181d59edbce089768fad4529a554
git diff 1b313a6316db181d59edbce089768fad4529a554 HEAD -- desktop/compositor/src/backend.rs | (cd /tmp/before && git apply)
(cd /tmp/before/desktop/compositor && cargo build --locked --profile checked --bins > /tmp/before.log 2>&1) || { tail -30 /tmp/before.log; exit 1; }
cd desktop/compositor
cargo build --locked --profile checked --bins --examples > /tmp/build.log 2>&1 || { tail -30 /tmp/build.log; exit 1; }
python3 -I test/t1573-turns.py /tmp/before/desktop/compositor/target/checked "$PWD/target/checked"
