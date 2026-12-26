# A trial of T1573: ten rounds by turns, the tree before (with the check's node alone) and after.
set -e
git fetch -q --depth 1 origin 24cf1d9b8 2>/dev/null || git fetch -q --depth 1 origin kit/joint-v
git worktree add -q /tmp/before 24cf1d9b8
git diff 24cf1d9b8 HEAD -- desktop/compositor/src/backend.rs | (cd /tmp/before && git apply)
(cd /tmp/before/desktop/compositor && cargo build --locked --profile checked --bins > /tmp/before.log 2>&1) || { tail -30 /tmp/before.log; exit 1; }
cd desktop/compositor
cargo build --locked --profile checked --bins --examples > /tmp/build.log 2>&1 || { tail -30 /tmp/build.log; exit 1; }
python3 -I test/t1573-turns.py /tmp/before/desktop/compositor/target/checked "$PWD/target/checked"
