#!/bin/bash
# Measures GPUI under our compositor, and reads what a GPUI app's release has
# mapped (T2908). On a hosted runner only: it runs a downloaded program.
#   bash desktop/compositor/test/toolkits/gpui/run.sh [release|marks]   (from anywhere in the checkout;
#   "release": the released program alone, without the small windows; "marks": how long the read for
#   GPUI's marks takes, and what it says of large programs that are not GPUI's)
set -u
T=$(git rev-parse --show-toplevel); D=$T/build/compositor-libs; G=$T/build/gpui
OUT=${KIT_JOB_FILES:-$G/files}; mkdir -p "$D/rpms" "$D/root" "$G" "$OUT"
# The compositor's libraries, unpacked without root.
if [ ! -e "$D/root/done" ]; then
  dnf download -q --setopt=cachedir="$D/cache" --destdir "$D/rpms" libseat-devel libseat systemd-devel libinput-devel libinput \
    mesa-libgbm-devel mesa-libgbm libdrm-devel libevdev mtdev libwacom libgudev libxkbcommon-x11 >/dev/null
  cd "$D/root"
  for r in "$D"/rpms/*.rpm; do rpm2archive - <"$r" | tar xzf -; done
  for l in usr/lib64/*.so*; do
    if [ -L "$l" ] && [ ! -e "$l" ]; then t=$(readlink "$l"); [ -e "/usr/lib64/$t" ] && ln -sf "/usr/lib64/$t" "$l"; fi
  done
  sed -i "s|^prefix=/usr|prefix=$D/root/usr|; s|^libdir=/usr/lib64|libdir=$D/root/usr/lib64|; s|^includedir=/usr/include|includedir=$D/root/usr/include|" \
    usr/lib64/pkgconfig/*.pc usr/share/pkgconfig/*.pc 2>/dev/null || true
  touch done
fi
export PKG_CONFIG_PATH=$D/root/usr/lib64/pkgconfig:$D/root/usr/share/pkgconfig:/usr/lib64/pkgconfig:/usr/share/pkgconfig
export LIBRARY_PATH=$D/root/usr/lib64 LD_LIBRARY_PATH=$D/root/usr/lib64
cd "$T/desktop/compositor" && cargo build --profile checked --locked --features test-hooks --bins >"$OUT/compositor-build.log" 2>&1 || { tail -30 "$OUT/compositor-build.log"; exit 1; }

if [ "${1:-}" = marks ]; then
  # Large programs that are not GPUI's, from Fedora's packages, unpacked without root; Sonora's that is.
  L=$G/large; mkdir -p "$L/rpms" "$L/root" "$G/sonora"
  # (One at a time: a name that is not there stops a whole download.)
  for p in chromium firefox nodejs22 webkitgtk6.0 libreoffice-core emacs-pgtk golang-bin qt6-qtwebengine blender inkscape-libs; do
    dnf download -q --setopt=cachedir="$D/cache" --destdir "$L/rpms" "$p.$(uname -m)" >>"$OUT/large.log" 2>&1 || echo "marks: no package $p"
  done
  (cd "$L/root" && for r in "$L"/rpms/*.rpm; do rpm2archive - <"$r" | tar xzf - 2>/dev/null; done)
  a=sonora-v0.55.2-$(uname -m)-unknown-linux-gnu
  curl -sSfL -o "$G/sonora/$a" "https://github.com/sonorahq/sonora/releases/download/v0.55.2/$a"
  # 117 MB with no mark, to time a whole read of that much.
  head -c 117000000 "$(ls -S "$(rustc --print sysroot)"/lib/*.so* | head -1)" >"$G/no-marks-117MB"
  files=$( { echo "$G/no-marks-117MB"; find "$L/root" -type f -size +20M; ls -S "$(rustc --print sysroot)"/lib/*.so* "$(rustc --print sysroot)"/bin/cargo 2>/dev/null | head -3
    find /usr/bin /usr/libexec /usr/lib64 -type f -size +20M 2>/dev/null; } | head -40 | tr '\n' ':')
  cd "$T/desktop/compositor" && ROUGE_GPUI_FILES="$G/sonora/$a:$files" cargo test --release --locked --bin rouge-compositor \
    the_marks_in_the_files_named -- --ignored --nocapture 2>&1 | grep -E "^marks|test result|error" | sed "s|$G|.|g; s|$L/root||"
  exit ${PIPESTATUS[0]}
fi

probe() { # name repository revision
  local w=$G/$1
  mkdir -p "$w/src"
  sed "s|@REPO@|$2|; s|@REV@|$3|" "$T/desktop/compositor/test/toolkits/gpui/Cargo.toml" >"$w/Cargo.toml"
  cp "$T/desktop/compositor/test/toolkits/gpui/main.rs" "$w/src/main.rs"
  git init -q "$w/gpui" && git -C "$w/gpui" fetch -q --depth 1 "$2" "$3" && git -C "$w/gpui" show FETCH_HEAD:Cargo.lock >"$w/Cargo.lock"
  git -C "$w/gpui" show FETCH_HEAD:rust-toolchain.toml >"$w/rust-toolchain.toml"
  (cd "$w" && CARGO_TARGET_DIR="$G/target-$1" cargo build --release >"$OUT/$1-build.log" 2>&1) || { tail -30 "$OUT/$1-build.log"; return 1; }
  cp "$G/target-$1/release/gpui-list" "$G/$1-list"
}
if [ "${1:-}" != release ]; then
# Sonora 0.55.2's GPUI, and Zed's (Zed's main, 2026-12-29).
probe gpui https://github.com/sonorahq/gpui 6dbe4a7929853fe8487134943ef44ec88d9045dd || exit 1
probe gpui-zed https://github.com/zed-industries/gpui ae352876787d0f3ec39592b7ba8fc6186eb4700e || exit 1

cd "$T"
run() { python3 -I desktop/compositor/test/toolkits/toolkits.py --compositor "$T/desktop/compositor/target/checked/rouge-compositor" \
  --root "$G/no-root" --gpui "$G/gpui-list" --gpui-zed "$G/gpui-zed-list" --mapped --settle 6 "$@"; }
for n in gpui gpui-zed; do
  echo "=== $n, fingers"
  run --only "$n" --fingers --repeat 3 --cases distance,own,own-gentle,clicks | tee "$OUT/$n.jsonl" | python3 -I desktop/compositor/test/toolkits/gpui/short.py
done

# What it would be with Sonora's distance divided and our own glide sent: the flick, our
# glide as finger frames, its stop held back 300 ms.
echo "=== gpui, divided by 4.5, our glide sent"
run --only gpui --correct gpui=4.5 --cases distance,held-gap-300 | tee "$OUT/gpui-divided.jsonl" | python3 -I desktop/compositor/test/toolkits/gpui/short.py
fi

# The released program itself, in a folder of its own.
case $(uname -m) in aarch64) sum_of=aarch64 ;; *) sum_of=x86_64 ;; esac
a=sonora-v0.55.2-$sum_of-unknown-linux-gnu
url=https://github.com/sonorahq/sonora/releases/download/v0.55.2
mkdir -p "$G/sonora" && cd "$G/sonora" && curl -sSfLO "$url/$a" && curl -sSfLO "$url/SHA256SUMS" && grep " $a\$" SHA256SUMS | sha256sum -c - && chmod +x "$a"
echo "=== the release ($a)"
ldd "$G/sonora/$a" | awk '{print $1}' | tr '\n' ' '; echo
cd "$T" && python3 -I desktop/compositor/test/toolkits/gpui/release.py "$T/desktop/compositor/target/checked/rouge-compositor" "$G/sonora/$a" "$OUT"
