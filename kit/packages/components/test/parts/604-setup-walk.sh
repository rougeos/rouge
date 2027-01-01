# The setup with the keyboard alone (T2999), and its searches for a zone and a place (T3089), under sway
# and under our compositor, whose half is UNJUDGED without its binary. About 190 s.
part setup-walk 8
build() { (cd "$kit/../apps/onboarding" && timeout 120 node "$cli" build --entry test/focus/app.tsx --css src/app.css --out dist/focus/app.mjs); }
run() { timeout 420 python3 ../apps/onboarding/test/focus/walk.py; }
