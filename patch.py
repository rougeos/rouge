# For a Zig with no LLVM and no C++ compiler: no SIMD, no image protocol, and a step that writes bitcode.
import sys
p = sys.argv[1]; s = open(p).read()
s = s.replace('.@"emit-lib-vt" = true,', '.@"emit-lib-vt" = true,\n        .simd = false,\n        .@"vt-features" = @as([]const u8, "-kitty-graphics"),')
a = "            b.installArtifact(exe);\n"
assert a in s
s = s.replace(a, a + '            const bcx = b.addExecutable(.{ .name = "zmx", .root_module = exe_mod, .use_llvm = true });\n            b.step("bc", "bitcode").dependOn(&b.addInstallFile(bcx.getEmittedLlvmBc(), "zmx.bc").step);\n', 1)
open(p, "w").write(s)
