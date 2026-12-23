# Checks that exist only to prove a patch we carry on the renderer that nothing else sees: a
# frame's presentation confirmed by the compositor (T042; patches/rune/README.md, "What proves
# each patch").
part patches 2
run() { timeout 300 python3 packages/components/test/patches.py; }
