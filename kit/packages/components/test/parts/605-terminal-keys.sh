# Terminal's own keys, pressed for real on our desktop: Command-W closes the pane, its tab, then the
# window, Command with an arrow goes between panes and tabs, and Control-W and the other arrows stay
# the shell's
# (T3156, T3158; apps/terminal/test/window.py). UNJUDGED without the compositor's binary, which
# every shard fetches.
part terminal-keys 10
build() { (cd "$kit/../apps/terminal" && timeout 120 node "$cli" build --entry test/window/app.tsx --css src/app.css --out dist/windowCheck.mjs); }
run() { timeout 400 python3 ../apps/terminal/test/window.py; }
