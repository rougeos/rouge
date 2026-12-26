# A trial of T1573, not for landing: build, clippy, the step, and each fault put back.
set -o pipefail
cd desktop/compositor
build() { cargo build --locked --profile checked --bins --examples > /tmp/build.log 2>&1 || { grep -E '^error' -A12 /tmp/build.log | head -80; return 1; }; }
run() { timeout 600 python3 -I test/headless-check.py --renderer "${2:-all}" --only "$1" --target target/checked > /tmp/run.log 2>&1; echo "exit $?"; }
build || exit 1
cargo clippy --locked --release --all-targets -- -D warnings > /tmp/clippy.log 2>&1 || { grep -E '^(error|warning)' -A12 /tmp/clippy.log | head -60; exit 1; }
echo "CLIPPY clean"
for i in 1 2 3; do
  echo "=== CLEAN $i"
  run held_pictures
  grep -E '^(PASS|FAIL|UNJUDGED)|Traceback|Error' /tmp/run.log | { if [ $i = 1 ]; then cat; else grep -E '^(FAIL|UNJUDGED)|Traceback|Error'; fi; } | cut -c1-260
  echo "PASS lines: $(grep -c '^PASS' /tmp/run.log), FAIL lines: $(grep -c '^FAIL' /tmp/run.log)"
  sed -n '/--- step times/,$p' /tmp/run.log | head -8
  if ! tail -1 /tmp/run.log | grep -qx 'PASS: 0 failed'; then
    echo "THE CLEAN RUN IS NOT GREEN: no fault is run"
    grep -vE '^(PASS|FAIL)' /tmp/run.log | tail -30 | cut -c1-260
    exit 1
  fi
done
fault() { # name, role
  echo "=== FAULT $1"
  python3 -I -c 'import sys; p, o, n = sys.argv[1:]; s = open(p).read(); assert o in s, o; open(p, "w").write(s.replace(o, n, 1))' src/state.rs \
    'state.hold_unfinished(surface));' "if get_role(surface) != Some(\"$2\") { state.hold_unfinished(surface) });" || { echo "fault not put in"; return 1; }
  if build; then
    for r in pixman gles; do
      echo "--- $r"; run held_pictures "$r"; grep -E '^(FAIL|signal:)|Traceback' /tmp/run.log | cut -c1-220 | head -30; tail -1 /tmp/run.log
    done
  fi
  git checkout -q -- src
}
fault pointer-not-held cursor_image
fault drag-icon-not-held dnd_icon
echo "job done"
