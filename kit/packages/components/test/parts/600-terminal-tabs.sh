# A terminal that no view shows keeps its screen and its place, and tells its title: two tabs, drawn
# (T2819). With the terminal's engine where the module has it, else with its stand-in.
part terminal-tabs 9
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry terminalTabs.tsx --css app.css --out dist/terminalTabs.mjs); }
run() { timeout 180 python3 packages/components/test/terminal_tabs.py; }
