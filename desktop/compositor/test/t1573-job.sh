# A trial of T1573, not for landing: build, clippy, the step, and each fault put back.
cd desktop/compositor
build() { cargo build --locked --profile checked --bins --examples > /tmp/build.log 2>&1 || { grep -E '^error' -A12 /tmp/build.log | head -80; return 1; }; }
run() { timeout 600 python3 -I test/headless-check.py --renderer "${2:-all}" --only "$1" --target target/checked > /tmp/run.log 2>&1; echo "exit $?"; }
show() { grep -E '^(PASS|FAIL|UNJUDGED)|Traceback|Error' /tmp/run.log | cut -c1-260; }
build || exit 1
cargo clippy --locked --release --all-targets -- -D warnings > /tmp/clippy.log 2>&1 && echo "CLIPPY clean" || grep -E '^(error|warning)' -A12 /tmp/clippy.log | head -60
echo "=== CLEAN"
run held_pictures
show
sed -n '/--- step times/,$p' /tmp/run.log | head -8
if ! tail -1 /tmp/run.log | grep -qx 'PASS: 0 failed'; then
  echo "THE CLEAN RUN IS NOT GREEN: no fault is run"
  grep -vE '^(PASS|FAIL)' /tmp/run.log | tail -30 | cut -c1-260
  exit 1
fi
echo "=== OTHER STEPS WITH VGEM LOADED"
run run,protocol,stage1,buffer_format
grep -E '^(FAIL|UNJUDGED|PASS:)|Traceback|dmabuf' /tmp/run.log | head -30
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
fault no-blocker src/ready.rs 'add_blocker(surface, self.held.all[at].ready.clone());' ''
fault never-cleared src/ready.rs 'o.ready.signal();' ''
fault subsurface-not-held src/ready.rs 'let Some(client) = surface.client() else { return };' 'if smithay::wayland::compositor::is_sync_subsurface(surface) { return }; let Some(client) = surface.client() else { return };'
fault no-look-at-the-pass src/render.rs 'self.take_finished_for_pass();' ''
fault ack-read-from-role src/mode.rs 'let acked = drawn_serial(tl);' 'let acked = with_states(tl.wl_surface(), |s| s.data_map.get::<XdgToplevelSurfaceData>().and_then(|d| d.lock().ok().and_then(|d| d.last_acked.as_ref().map(|c| c.serial))));'
fault not-let-go-with-its-client src/clients.rs 'self.let_go_of_the_gone();' ''
fault no-end src/ready.rs 'self.end_for_holding(&client);' ''
echo "=== TURNS"
cd ../.. && bash desktop/compositor/test/t1573-turns.sh || { echo "THE TURNS FAILED"; exit 1; }
echo "job done"
