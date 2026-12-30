set -euo pipefail
t() { echo "== $1 at $SECONDS s"; }
keys=$(mktemp -d /var/tmp/keys.XXXXXX)
sudo mkdir -p /var/tmp/seal-tools out
t tools; zstd -d -c "$OS_JOB_IMAGE/seal-tools-x86_64.tar.zst" | sudo tar -C /var/tmp/seal-tools -xf -
t load; sudo os/tools/load-image "$OS_JOB_IMAGE/rouge-test-x86_64.oci.tar.zst" localhost/rouge-test:unsigned >/var/tmp/load.log 2>&1 || { tail -30 /var/tmp/load.log; exit 1; }
t keys; os/tools/test-keys "$keys" >/dev/null
t seal; sudo SEAL_OUT=out/seal-test os/tools/seal-image /var/tmp/seal-tools localhost/rouge-test:unsigned localhost/rouge-test:sealed "$keys" >/var/tmp/seal.log 2>&1 || { tail -30 /var/tmp/seal.log; exit 1; }
t disk; sudo env PATH="$PATH" os/tools/make-disk-subvol localhost/rouge-test:sealed out/test.raw 12G 1G >/var/tmp/disk.log 2>&1 || { tail -30 /var/tmp/disk.log; exit 1; }
sudo chown -R "$(id -u)" out
export KEYS="$keys"
args=(--disk out/test.raw --dump out/seal-test/rootfs.dump.zst --uki-cmdline out/seal-test/uki-cmdline.txt --keys "$keys" --tools /var/tmp/seal-tools --kernel rouge)
rc=0
t fwvars; command -v virt-fw-vars >/dev/null || sudo apt-get install -y -qq python3-virt-firmware >/var/tmp/apt.log 2>&1 || { sudo apt-get update -qq && sudo apt-get install -y -qq python3-virt-firmware >/var/tmp/apt.log 2>&1; }
t nw4; sudo env PATH="$PATH" python3 -B os/tests/integrity.py "${args[@]}" --out out/nw4 --only NW4 > out/nw4.log 2>&1 || rc=$?
grep -E "^== |wrong:|right after the reply|results," out/nw4.log | cut -c1-600 || true
grep -E "^file:|^addresses:" out/nw4.log | cut -c1-300 | head -60 || true; tail -30 out/nw4.log | cut -c1-400
t trial; sudo env PATH="$PATH" python3 -B os/tests/trial33/trial.py "${args[@]}" --out out/zz --only ZZ > out/trial.log 2>&1 || rc=$?
cp out/trial.log out/nw4.log "$OS_JOB_FILES/" || true
grep -E "^ROW|another range|^== |^  |^at |^container|^\[|results,|Error|Traceback" out/trial.log | cut -c1-300 | head -700 || true; tail -15 out/trial.log | cut -c1-400
echo "nw4+trial rc=$rc"; t end; exit $rc
