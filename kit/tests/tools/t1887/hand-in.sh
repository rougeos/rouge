# T1887, a trial, run from kit/ before handing in: clippy, the parts that start programs, Tasks'
# behaviour, and for the performance review what opening every driver takes against one.
set -u
w=/tmp/t1887; mkdir -p $w; failed=0
step() { echo "=== $1"; bash -c "$2" >$w/step.log 2>&1; s=$?; grep -E '^(error|warning: unused|FAIL|UNJUDGED|KNOWN|COUNT)|^ *--> |behaviour.sh: part|passed|failed' $w/step.log | cut -c1-300 | head -80; echo "=== $1: exit $s, $(grep -c '^PASS' $w/step.log) passed, $(grep -c '^FAIL' $w/step.log) failed"; [ $s = 0 ] || { failed=1; tail -30 $w/step.log | cut -c1-300; }; }
step clippy "rustup component add clippy && cargo clippy --locked --workspace --exclude kit-web-cef --exclude web-probe --all-targets -- -D warnings"
step build "KIT_ADDON_FEATURES=test-hooks crates/node-host/build-addon.sh && cargo build --release -p vinput && gcc -shared -fPIC -Wall -o target/addon/kit-refusing-driver.so tests/tools/refusing-driver.c"
step compositor "cd ../desktop/compositor && cargo build --locked --profile checked --features test-hooks --bin rouge-compositor --example probe-client && mkdir -p ../../kit/target/compositor && cp target/checked/rouge-compositor target/checked/examples/probe-client ../../kit/target/compositor/"
step components "bash packages/components/test/behaviour.sh --only desktop,desktop-program,desktop-look,launches,launchers,launcher,launcher-pools,launch-token,apps-again,show-in-files,may-confirm,painter,several-windows,shell,shell-feed,graphics-drivers"
step tasks "bash apps/tasks/test/behaviour.sh"
echo "=== drivers opened at a start"
cat > $w/time.py <<'PY'
import ctypes, statistics, time
vk = ctypes.CDLL("libvulkan.so.1")
n = ctypes.c_uint(0)
t = time.perf_counter()
vk.vkEnumerateInstanceExtensionProperties(None, ctypes.byref(n), None)
print(f"{(time.perf_counter() - t) * 1000:.1f}")
PY
one=$(ls /usr/share/vulkan/icd.d/lvp_icd*.json | head -1)
echo "drivers listed: $(ls /usr/share/vulkan/icd.d/*.json | wc -l)"
for v in all one; do
  for i in $(seq 1 20); do if [ $v = all ]; then python3 $w/time.py; else VK_DRIVER_FILES=$one python3 $w/time.py; fi; done | python3 -c "import statistics,sys;x=[float(l) for l in sys.stdin];print('TIME $v: first question median', statistics.median(x), 'ms of', len(x))"
done
exit $failed
