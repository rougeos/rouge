# A press beside an open menu in an app that is slow to answer (T1553): held presses are judged in
# their turn, in the window, in a surface of its own and out of a shell surface's bar. UNJUDGED
# without the compositor's binary.
part slow-press 5
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry slowPress.tsx --css app.css --out dist/slow_press.mjs); }
run() { OS_PART=1 timeout 300 python3 packages/components/test/slow_press.py; }
