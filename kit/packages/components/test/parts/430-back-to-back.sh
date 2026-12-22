# Two presses back to back, the first enabling the second's control: by the inspect interface the
# second lands (T440); with real pointer and keyboard input it is lost before the app's answer,
# KNOWN until T444.
part back-to-back 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry backToBack.tsx --css app.css --out dist/backToBack.mjs); }
run() { timeout 300 python3 packages/components/test/back_to_back.py; }
