"""The font files for apps under development on macOS (kit/fonts/files/mac, D492) are in no package
or image for Linux: the image has its own.

    python3 kit/tests/ci/mac_fonts.py

Fails when an element, a launcher or a file of the image names that folder, and when the CLI passes
one of its files on Linux. Needs git and node.
"""
import os, subprocess, sys

root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
failed = []

# What an image or a package is made of: everything under os/, which names each file it installs.
found = subprocess.run(["git", "-C", root, "grep", "-n", "-E", r"fonts/(files/)?mac\b|NotoSansMono-[A-Za-z]*\.ttf|DejaVuSansMono[A-Za-z-]*\.ttf", "--", "os"],
                       capture_output=True, text=True)
if found.returncode not in (0, 1):
    sys.exit(found.stderr)
failed += [f"names a font that is for macOS alone: {line}" for line in found.stdout.splitlines()]

# What the CLI hands an app, as Linux.
code = subprocess.run(["node", "--input-type=module", "-e", """
Object.defineProperty(process, "platform", { value: "linux" });
delete process.env.KIT_FONT_CODE;
const { fontsOf } = await import("./kit/packages/cli/node/fonts.mjs");
console.log(fontsOf("KIT_FONT_CODE").join("\\n"));
"""], cwd=root, capture_output=True, text=True, check=True).stdout.split()
failed += [f"passed to an app on Linux: {path}" for path in code if "/mac/" in path]
if not code:
    failed.append("the CLI names no code font at all")

for line in failed:
    print("FAILED", line)
print("FAIL" if failed else "PASS", "mac fonts")
sys.exit(1 if failed else 0)
