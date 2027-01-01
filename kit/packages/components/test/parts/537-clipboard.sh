# Files and text through the clipboard: copied in one app and read in another, and in and from a
# program that is not ours, with real keys under our compositor (T3076). UNJUDGED without its binary.
part clipboard 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry clipboard.tsx --css app.css --out dist/clipboard.mjs); }
run() { timeout 240 python3 packages/components/test/clipboard.py; }
