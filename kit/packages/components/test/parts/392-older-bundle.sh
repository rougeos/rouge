# An app built as its interface was first published, on today's framework: pressed, typed into,
# scrolled, a menu and a dialog, a launch, its window closed and opened, and quit; and the same app
# spoiled on purpose, which must fail where it is spoiled (T427).
part older-bundle 4
build() { rm -rf "$kit/tests/run/older-bundle" && timeout 120 node "$kit/packages/cli/interface/interface.mjs" app "$kit/tests/run/older-bundle/today"; }
run() { timeout 240 python3 packages/cli/test/older_bundle.py; }
