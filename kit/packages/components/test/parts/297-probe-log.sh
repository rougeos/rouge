# The touchpad probe app and the framework's probe log: a replayed trace goes into our compositor
# and the log says what the app got (T510). Our compositor and the touchpad workspace's replay
# only: UNJUDGED without them, FAIL where the run must have them.
part probe-log 2
build() { (cd "$kit/apps/demo" && timeout 120 node "$cli" build --entry src/touchpadProbe.tsx --css src/app.css --out "$kit/packages/components/test/app/dist/touchpadProbe.mjs"); }
run() { timeout 120 python3 packages/components/test/probe_log.py; }
