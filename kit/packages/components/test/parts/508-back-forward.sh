# The mouse's back and forward buttons as the app's Back and Forward, under our compositor (T548).
# UNJUDGED without the compositor's binary.
part back-forward 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry backForward.tsx --css app.css --out dist/backForward.mjs); }
run() { timeout 120 python3 packages/components/test/back_forward.py; }
