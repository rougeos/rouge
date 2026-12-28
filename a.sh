. "$1/lib.sh"
# Zig without LLVM; zmx written out as LLVM bitcode, compiled by the system's clang.
step a1-zig2 'cp -a /w/src/zig /w/zig && cd /w/zig && cc -o bootstrap bootstrap.c && ./bootstrap && ls -l zig2 && du -sh .' || exit 1
step a2-bitcode 'cp -a /w/src/zmx /w/zmx-a && cp -a /w/pkgs /w/zmx-a/zig-pkg && python3 -I /w/patch.py /w/zmx-a/build.zig && cd /w/zmx-a && /w/zig/zig2 build bc --release=safe --summary all && ls -lR zig-out'
# This Zig writes the bitcode file and then says it cannot go on (src/codegen/llvm.zig): take the file.
step a3-take-bc 'cd /w/zmx-a; mkdir -p zig-out; f=$(find . /w/cache -name "zmx*.bc" -size +1k | head -1); echo "$f"; cp "$f" zig-out/zmx.bc; ls -l zig-out/zmx.bc'
step a3-clang 'cd /w/zmx-a && clang -O2 -o /w/out/zmx-a zig-out/zmx.bc -lc -lm && strip -o /tmp/s /w/out/zmx-a && ls -l /w/out/zmx-a /tmp/s && ldd /w/out/zmx-a' \
  || step a3-clang-rt 'cd /w/zmx-a; /w/zig/zig2 build-obj -OReleaseFast -lc -femit-llvm-bc=rt.bc -fno-emit-bin /w/zig/lib/compiler_rt.zig || true; ls -l rt.bc && clang -O2 -o /w/out/zmx-a zig-out/zmx.bc rt.bc -lc -lm && ls -l /w/out/zmx-a'
step a4-check 'bash /w/check.sh /w/out/zmx-a'
# What the same Zig makes by its own backend, without clang: does it build at all.
step a5-own-backend 'cp -a /w/src/zmx /w/zmx-o && cp -a /w/pkgs /w/zmx-o/zig-pkg && python3 -I /w/patch.py /w/zmx-o/build.zig && cd /w/zmx-o && /w/zig/zig2 build && ls -l zig-out/bin && bash /w/check.sh /w/zmx-o/zig-out/bin/zmx'
step a6-own-backend-safe 'cd /w/zmx-o && /w/zig/zig2 build --release=safe && ls -l zig-out/bin && strip -o /tmp/s zig-out/bin/zmx && ls -l /tmp/s && bash /w/check.sh /w/zmx-o/zig-out/bin/zmx'
# The library on its own, as the Terminal would use it, the same way, and one of its own examples run against it.
step a7-libvt-bc 'cp -a /w/pkgs/ghostty-* /w/vt && cp -a /w/pkgs /w/vt/zig-pkg && python3 -I /w/patch-vt.py /w/vt/build.zig && cd /w/vt && { /w/zig/zig2 build bc -Demit-lib-vt -Dsimd=false -Dvt-features=-kitty-graphics --release=fast || true; } && f=$(find . /w/cache -name "vtbc*.bc" -size +1k | head -1) && cp "$f" /w/vt.bc && ls -l /w/vt.bc'
step a8-libvt-so 'cd /w/vt && clang -shared -fPIC -O2 -o /w/out/libghostty-vt.so /w/vt.bc /w/zmx-a/rt.bc && strip -o /w/s.so /w/out/libghostty-vt.so && ls -l /w/out/libghostty-vt.so /w/s.so && nm -D --defined-only /w/s.so | grep -c " ghostty_" && clang -Iinclude -o /w/ex example/c-vt-formatter/src/main.c -L/w/out -lghostty-vt && LD_LIBRARY_PATH=/w/out /w/ex'
step a9-sizes 'clang --version | head -1; strip -o /w/z.s /w/out/zmx-a && ls -l /w/z.s'
true
