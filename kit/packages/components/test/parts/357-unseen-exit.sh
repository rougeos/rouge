# What was not seen before it was removed: a digit that a stalled frame carried past its blank start
# still leaves, and an element with no ink goes at once (T442).
part unseen-exit 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry unseenExit.tsx --css app.css --out dist/unseenExit.mjs); }
run() { timeout 180 python3 packages/components/test/unseen_exit.py; }
