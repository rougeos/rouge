# A press or a key meant for something else confirms nothing: `mayConfirm()` and `<Window onShown>`, by the
# keyboard, the pointer and assistive technology, with a window that comes late and one that closes over
# another (T949). Its half under our compositor is UNJUDGED without the binary. It uses the several
# windows' app.
part may-confirm 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry severalWindows.tsx --css app.css --out dist/severalWindows.mjs); }
run() { timeout 240 python3 packages/components/test/may_confirm.py; }
