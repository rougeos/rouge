#!/usr/bin/env bash
# Runs as root INSIDE an OrbStack Linux machine (see tools/boot-test.sh).
#   boot-test.sh OCI_ARCHIVE IMAGE_REF TIMEOUT_SECONDS RESULT_DIR
set -euo pipefail
archive="$1" image="$2" timeout="$3" results="$4"
# bootc-image-builder, pinned by multi-arch index digest (pulled 2026-12-10).
BIB_IMAGE="quay.io/centos-bootc/bootc-image-builder@sha256:b928804ca5b4c221d420ce6c41e30874513175031a14da2226ea0f2f33ccf1e5"
work="$results/work"   # inside the repo's gitignored build/ directory
mkdir -p "$work/output" "$results"
log() { echo "[$(date -u +%H:%M:%S)] $*" | tee -a "$results/timeline.txt"; }
: > "$results/timeline.txt"

log "loading $archive"
podman load -q -i "$archive" >/dev/null
podman tag "$(podman images -q --filter reference="$image" | head -1)" "$image" 2>/dev/null || true

log "bootc-image-builder: qcow2, rootfs xfs"
t0=$(date +%s)
rm -rf "$work/output"/*
podman run --rm --privileged \
  --security-opt label=type:unconfined_t \
  -v /var/lib/containers/storage:/var/lib/containers/storage \
  -v "$work/output:/output" \
  "$BIB_IMAGE" --type qcow2 --rootfs xfs "$image" \
  > "$results/bib.log" 2>&1 || { log "bootc-image-builder FAILED (see bib.log)"; tail -30 "$results/bib.log"; exit 1; }
t1=$(date +%s)
disk="$work/output/qcow2/disk.qcow2"
log "disk image built in $((t1 - t0)) s: $(du -h "$disk" | cut -f1) ($(qemu-img info "$disk" | sed -n 's/virtual size: //p'))"

cp /usr/share/edk2/aarch64/vars-template-pflash.raw "$work/vars.fd"
log "booting under QEMU TCG (no KVM), timeout ${timeout}s"
t2=$(date +%s)
set +e
timeout "$timeout" qemu-system-aarch64 \
  -machine virt -accel tcg,thread=multi -cpu max,pauth-impdef=on -smp 2 -m 2048 \
  -drive if=pflash,format=raw,readonly=on,file=/usr/share/edk2/aarch64/QEMU_EFI-pflash.raw \
  -drive if=pflash,format=raw,file="$work/vars.fd" \
  -drive if=virtio,format=qcow2,file="$disk" \
  -netdev user,id=n0 -device virtio-net-pci,netdev=n0 \
  -nographic -serial file:"$results/serial.log" -monitor none &
qpid=$!
reached=0
while kill -0 "$qpid" 2>/dev/null; do
  if grep -qE "Reached target .*[Mm]ulti-[Uu]ser" "$results/serial.log" 2>/dev/null; then reached=1; break; fi
  sleep 5
done
t3=$(date +%s)
if [ "$reached" = 1 ]; then
  log "multi-user.target reached $((t3 - t2)) s after QEMU start"
  # Give the autologin shell a moment, then stop the VM.
  sleep 60
  kill "$qpid" 2>/dev/null; wait "$qpid" 2>/dev/null
  grep -E "login:|root@|Rouge" "$results/serial.log" | tail -5 | tee -a "$results/timeline.txt"
  exit 0
else
  wait "$qpid"; rc=$?
  log "multi-user.target NOT reached (qemu exit $rc after $((t3 - t2)) s); last console lines:"
  tail -40 "$results/serial.log" | tee -a "$results/timeline.txt"
  exit 1
fi
