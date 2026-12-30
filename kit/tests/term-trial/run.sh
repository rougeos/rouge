#!/bin/bash
# One engine on a hosted runner: run.sh ENGINE [vm]. Everything it fetches is pinned by a sum.
set -euo pipefail
engine=$1
here=$(cd "$(dirname "$0")" && pwd)
work=$(git -C "$here" rev-parse --show-toplevel)/build/term-trial
arch=$(uname -m)
mkdir -p "$work"
export CARGO_TARGET_DIR=$work/target
say() { echo "== $*"; }

fetch() { # url sha256 file
  [ -f "$3" ] || curl -fsSL --retry 3 -o "$3" "$1"
  echo "$2  $3" | sha256sum -c - >/dev/null
}

say "machine $arch, page $(getconf PAGESIZE), $(nproc) processors"
rustc --version
feature=()
[ "$engine" = none ] || feature=(--features "$engine")

if [ "$engine" = ghostty ]; then
  case $arch in
    aarch64) zsum=a1546d5646eb184437918d6635ca6b762a0e889eac09cef720ee7a1ed3fe7795 ;;
    x86_64) zsum=3581863e3cbcfd0fce0efc682ce7e9e93da96668a977791d356a26d2a7e9b17a ;;
  esac
  z=zig-$arch-linux-0.17.1
  fetch https://ziglang.org/download/0.17.1/$z.tar.xz $zsum "$work/$z.tar.xz"
  rel=https://release.files.ghostty.org/libghostty-vt/1.1.0
  fetch $rel/libghostty-vt-1.1.0.tar.gz e6bc7f1299b57c74c61fbf8d8a05cc102974d0a848731dae568bb7a362eee570 "$work/vt.tar.gz"
  fetch $rel/libghostty-vt-1.1.0-deps.tar.gz a4165a3ad16193a0740eb77d1b1379d43cfd90f42d42a89bf74ce21794eb5ac8 "$work/vt-deps.tar.gz"
  for f in $z.tar.xz vt.tar.gz vt-deps.tar.gz; do tar -C "$work" -xf "$work/$f"; done
  say "download sizes: $(du -sh "$work/$z.tar.xz" "$work/vt.tar.gz" "$work/vt-deps.tar.gz" | cut -f1 | tr '\n' ' ')"
  t=$(date +%s%N)
  (cd "$work/libghostty-vt-1.1.0" && ZIG_GLOBAL_CACHE_DIR=$work/zig-cache "$work/$z/zig" build --prefix "$work/vt" \
    --system "$work/libghostty-vt-1.1.0-deps" -Doptimize=${VT_OPTIMIZE:-ReleaseFast} -Dcpu=baseline)
  echo "BUILD ghostty | zig build ${VT_OPTIMIZE:-ReleaseFast} | $(( ($(date +%s%N) - t) / 1000000 )) ms"
  export GHOSTTY_PREFIX=$work/vt
fi

cd "$here"
[ -f Cargo.lock ] || cargo generate-lockfile -q
cargo fetch -q
t=$(date +%s%N)
cargo build --release -q "${feature[@]}"
echo "BUILD $engine | cargo build from clean | $(( ($(date +%s%N) - t) / 1000000 )) ms"
bin=$CARGO_TARGET_DIR/release/term-trial
echo "SIZE $engine | stripped | $(stat -c %s "$bin") bytes"
echo "DEPS $engine | $(cargo tree "${feature[@]}" -e normal --prefix none | sed 's/ (.*//' | sort -u | wc -l) crates with the harness"
cargo tree "${feature[@]}" -e normal --prefix none -f '{p} | {l}' | sed 's/ (.*)//' | sort -u | grep -iv 'MIT\|Apache' || true
ldd "$bin"
[ "$engine" = none ] && exit 0

if [ "${2:-}" != vm ]; then
  # Bounded: a hang or a runaway allocation is a result, not the end of the job.
  (ulimit -v 4000000; timeout 120 "$bin" check) || { echo "CHECK $engine | did not end"; (ulimit -v 4000000; TRACE=1 timeout 120 "$bin" check) | grep -a '^RUN' | tail -1 || true; }
  (ulimit -v 2000000; timeout 20 "$bin" tiny) || echo "TINY $engine | failed with status $?"
  for l in 10000 100000; do for k in plain color; do "$bin" memory $l $k; done; done
  "$bin" reflow
  "$bin" history
  "$bin" throughput 16 5
  exit 0
fi

# The same program as the only one of a virtual machine whose kernel has 16 KiB pages (emulated).
say "a 16 KiB kernel"
# No root in the container: the emulator's packages are downloaded and unpacked in the work folder.
q=$work/qemu
mkdir -p "$q/rpms" "$q/root"
dnf download -q --resolve --setopt=cachedir="$q/cache" --destdir "$q/rpms" qemu-system-aarch64-core cpio >/dev/null
for r in "$q"/rpms/*.rpm; do rpm2archive - <"$r" | tar -xzf - -C "$q/root"; done
qemu() { LD_LIBRARY_PATH=$q/root/usr/lib64:$q/root/usr/lib64/pulseaudio "$q/root/usr/bin/qemu-system-aarch64" -L "$q/root/usr/share/qemu" "$@"; }
qemu --version | head -1
mirror=https://deb.debian.org/debian
curl -fsSL --retry 3 $mirror/dists/trixie/main/binary-arm64/Packages.xz | xz -dc > "$work/Packages"
pkg=$(awk '$1=="Package:"{p=$2} $1=="Depends:"&&p=="linux-image-arm64-16k"{print $2; exit}' "$work/Packages")
read -r file sum < <(awk -v want="$pkg" '$1=="Package:"{p=$2} p==want&&$1=="Filename:"{f=$2} p==want&&$1=="SHA256:"{print f, $2; exit}' "$work/Packages")
fetch $mirror/"$file" "$sum" "$work/kernel.deb"
mkdir -p "$work/kernel" "$work/root/proc" "$work/root/dev"
(cd "$work/kernel" && ar x "$work/kernel.deb" && tar -xf data.tar.*)
vmlinuz=$(find "$work/kernel" -name 'vmlinuz-*' | head -1)
echo "kernel $(basename "$vmlinuz")"
cp "$bin" "$work/root/init"
ldd "$bin" | grep -o '/[^ ]*' | while read -r l; do mkdir -p "$work/root$(dirname "$l")"; cp -L "$l" "$work/root$l"; done
(cd "$work/root" && find . | "$q/root/usr/bin/cpio" -o -H newc --quiet | gzip -1) > "$work/initrd.gz"
export -f qemu; export q
timeout 900 bash -c 'qemu "$@"' _ -M virt -cpu max -m 2048 -smp 2 -nographic -nic none -no-reboot -kernel "$vmlinuz" \
  -initrd "$work/initrd.gz" -append "console=ttyAMA0 quiet panic=-1" </dev/null | tee "$work/vm.log" | grep -a 'PAGESIZE\|CHECK\|WRONG\|MEMORY\|STRESS\|VM-DONE\|panic\|Kernel\|rror' || true
grep -aq "VM-DONE" "$work/vm.log" || { tail -30 "$work/vm.log"; exit 1; }
