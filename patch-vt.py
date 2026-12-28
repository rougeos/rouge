# libghostty-vt as bitcode: an object of the C interface's module, for the system's clang.
import sys
p = sys.argv[1]; s = open(p).read()
a = "    if (config.emit_lib_vt) _ = try buildpkg.LibVtPackages.init(b, mod.vt_c);\n"
assert a in s
s = s.replace(a, a + '''    if (config.emit_lib_vt) {
        mod.vt_c.pic = true;
        const bco = b.addObject(.{ .name = "vtbc", .root_module = mod.vt_c, .use_llvm = true });
        b.step("bc", "bitcode").dependOn(&b.addInstallFile(bco.getEmittedLlvmBc(), "vt.bc").step);
    }
''')
open(p, "w").write(s)
# the two packages' table generators
import glob, os
root = os.path.dirname(os.path.abspath(p))
for f in glob.glob(root + "/zig-pkg/uucode-*/build.zig") + [root + "/src/build/UnicodeTables.zig"]:
    t = open(f).read().replace("const use_llvm = true;", "const use_llvm = false;").replace(".use_llvm = true,", ".use_llvm = false,")
    open(f, "w").write(t)
    print("patched", f)
