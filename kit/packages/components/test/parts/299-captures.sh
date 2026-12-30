# What of an app stays out of captures, told to our compositor (T1139): a window hidden from its first
# frame, and a password field's place as it scrolls, moves and goes. UNJUDGED without the compositor's
# binary, FAIL on main.
part captures 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry captures.tsx --css app.css --out dist/captures.mjs); }
run() { timeout 240 python3 packages/components/test/captures.py; }
