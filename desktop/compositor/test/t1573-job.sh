# A trial of T1573, not for landing: build, clippy, the step, and each fault put back.
cd desktop/compositor
build() { cargo build --locked --profile checked --bins --examples > /tmp/build.log 2>&1 || { grep -E '^error' -A12 /tmp/build.log | head -80; return 1; }; }
run() { timeout 600 python3 -I test/headless-check.py --renderer "${2:-all}" --only "$1" --target target/checked > /tmp/run.log 2>&1; echo "exit $?"; }
show() { grep -E '^(PASS|FAIL|UNJUDGED)|Traceback|Error' /tmp/run.log | cut -c1-260; }
build || exit 1
cargo clippy --locked --release --all-targets -- -D warnings > /tmp/clippy.log 2>&1 || { grep -E '^(error|warning)' -A12 /tmp/clippy.log | head -60; exit 1; }
cargo clippy --locked --release --all-targets --features scanout-check -- -D warnings > /tmp/clippy.log 2>&1 || { grep -E '^(error|warning)' -A12 /tmp/clippy.log | head -60; exit 1; }
echo "CLIPPY clean, both"
cargo test --locked --profile checked > /tmp/test.log 2>&1 || { grep -E '^(error|test .*FAILED|failures)|panicked' -A8 /tmp/test.log | head -60; exit 1; }
grep -E '^test result' /tmp/test.log
echo "=== CLEAN"
run held_pictures
show
sed -n '/--- step times/,$p' /tmp/run.log | head -8
if ! tail -1 /tmp/run.log | grep -qx 'PASS: 0 failed'; then
  echo "THE CLEAN RUN IS NOT GREEN: no fault is run"
  grep -vE '^(PASS|FAIL)' /tmp/run.log | tail -30 | cut -c1-260
  exit 1
fi
fault() { # name, file, old, new
  echo "=== FAULT $1"
  python3 -I -c 'import sys; p, o, n = sys.argv[1:]; s = open(p).read(); assert o in s, o; open(p, "w").write(s.replace(o, n, 1))' "$2" "$3" "$4" || { echo "fault not put in"; return; }
  if build; then
    for r in pixman gles; do
      echo "--- $r"; run held_pictures "$r"; grep -E '^(FAIL|signal:)|Traceback' /tmp/run.log | cut -c1-220 | head -24; tail -1 /tmp/run.log
    done
  fi
  git checkout -q -- src
}
fault no-end src/ready.rs 'self.end_for_holding(&client);' ''
fault not-let-go-with-its-client src/clients.rs 'self.let_go_of_the_gone();' ''
echo "job done"
