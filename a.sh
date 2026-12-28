. "$1/lib.sh"
# Zig without LLVM; zmx written out as LLVM bitcode, compiled by the system's clang.
step a1-zig2 'cp -a /w/src/zig /w/zig && cd /w/zig && cc -o bootstrap bootstrap.c && ./bootstrap && ls -l zig2 && du -sh . && ./zig2 version' || exit 1
step a2-bitcode 'cp -a /w/src/zmx /w/zmx-a && python3 -I /w/patch.py /w/zmx-a/build.zig && cd /w/zmx-a && /w/zig/zig2 build bc --release=safe --system /w/pkgs -fno-sys=simdutf -fno-sys=highway --summary all && ls -lR zig-out'
step a3-clang 'cd /w/zmx-a && clang -O2 -o /w/out/zmx-a zig-out/zmx.bc -lc -lm && strip -o /tmp/s /w/out/zmx-a && ls -l /w/out/zmx-a /tmp/s && ldd /w/out/zmx-a' \
  || step a3-clang-rt 'cd /w/zmx-a && /w/zig/zig2 build-obj -fllvm -OReleaseFast -lc -femit-llvm-bc=rt.bc -fno-emit-bin /w/zig/lib/compiler_rt.zig && clang -O2 -o /w/out/zmx-a zig-out/zmx.bc rt.bc -lc -lm && ls -l /w/out/zmx-a'
step a4-check 'bash /w/check.sh /w/out/zmx-a'
# What the same Zig makes by its own backend, without clang: does it build at all.
step a5-own-backend 'cp -a /w/src/zmx /w/zmx-o && python3 -I /w/patch.py /w/zmx-o/build.zig && cd /w/zmx-o && /w/zig/zig2 build --system /w/pkgs -fno-sys=simdutf -fno-sys=highway && ls -l zig-out/bin && bash /w/check.sh /w/zmx-o/zig-out/bin/zmx'
true
