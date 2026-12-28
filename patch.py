# For a Zig with no LLVM and no C++ compiler: no SIMD, no image protocol, and a step that writes bitcode.
import sys
p = sys.argv[1]; s = open(p).read()
s = s.replace('.@"emit-lib-vt" = true,', '.@"emit-lib-vt" = true,\n        .simd = false,\n        .@"vt-features" = @as([]const u8, "-kitty-graphics"),')
a = "            b.installArtifact(exe);\n"
assert a in s
s = s.replace(a, a + '            const bcx = b.addExecutable(.{ .name = "zmx", .root_module = exe_mod, .use_llvm = true });\n            b.step("bc", "bitcode").dependOn(&b.addInstallFile(bcx.getEmittedLlvmBc(), "zmx.bc").step);\n', 1)
open(p, "w").write(s)
# The two packages' table generators ask for LLVM; they run on the builder and need none.
import glob, os
root = os.path.dirname(os.path.abspath(p))
for f in glob.glob(root + "/zig-pkg/uucode-*/build.zig") + glob.glob(root + "/zig-pkg/ghostty-*/src/build/UnicodeTables.zig"):
    t = open(f).read().replace("const use_llvm = true;", "const use_llvm = false;").replace(".use_llvm = true,", ".use_llvm = false,")
    open(f, "w").write(t)
    print("patched", f)
