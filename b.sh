. "$1/lib.sh"
# LLVM 22 with every target, then Zig, then zmx and libghostty-vt.
step b1-llvm 'cmake -G Ninja -S /w/src/llvm/llvm -B /w/llvm-build -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX=/w/llvm -DLLVM_ENABLE_PROJECTS="clang;lld" -DLLVM_BUILD_LLVM_DYLIB=ON -DLLVM_LINK_LLVM_DYLIB=ON -DLLVM_INCLUDE_TESTS=OFF -DLLVM_INCLUDE_EXAMPLES=OFF -DLLVM_INCLUDE_BENCHMARKS=OFF -DLLVM_INCLUDE_DOCS=OFF -DLLVM_ENABLE_BINDINGS=OFF -DCLANG_ENABLE_STATIC_ANALYZER=OFF -DCLANG_ENABLE_ARCMT=OFF -DLLVM_PARALLEL_LINK_JOBS=2 -DLLVM_ENABLE_ZSTD=ON && ninja -C /w/llvm-build install > /tmp/ninja.log || { tail -40 /tmp/ninja.log; exit 1; }; du -sh /w/llvm /w/llvm-build; /w/llvm/bin/llvm-config --targets-built; rm -rf /w/llvm-build' || exit 1
step b2-zig 'cmake -G Ninja -S /w/src/zig -B /w/zig-build -DCMAKE_BUILD_TYPE=Release -DCMAKE_PREFIX_PATH=/w/llvm -DZIG_SHARED_LLVM=ON -DZIG_TARGET_MCPU=baseline -DCMAKE_INSTALL_PREFIX=/w/zig && ninja -C /w/zig-build install && du -sh /w/zig /w/zig-build && /w/zig/bin/zig version' || exit 1
tar -C "$W" -cf - llvm zig | zstd -T0 -q > "$W/out/toolchain.tar.zst"; ls -l "$W/out/toolchain.tar.zst"
export_lib='export LD_LIBRARY_PATH=/w/llvm/lib64:/w/llvm/lib'
step b3-zmx "$export_lib; cp -a /w/src/zmx /w/zmx-b && cp -a /w/pkgs /w/zmx-b/zig-pkg && cd /w/zmx-b && /w/zig/bin/zig build --release=safe --summary all && cp zig-out/bin/zmx /w/out/zmx-b && ls -l /w/out/zmx-b && ldd /w/out/zmx-b || true; test -x /w/out/zmx-b"
step b4-check "$export_lib; bash /w/check.sh /w/out/zmx-b"
step b5-libghostty-vt "$export_lib; "'cp -a /w/pkgs/ghostty-* /w/ghostty && cp -a /w/pkgs /w/ghostty/zig-pkg && cd /w/ghostty && /w/zig/bin/zig build -Demit-lib-vt --release=fast && ls -l zig-out/lib zig-out/include'
true
