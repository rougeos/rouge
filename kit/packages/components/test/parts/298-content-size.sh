# A window opens at the size of its document (`<Window initialContentSize>`): the first frame a
# person sees has it, none after it differs, one too big for the screen is within its room, and a
# window after another in the same process has its own (T668). FAIL on main.
part content-size 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry contentSize.tsx --css app.css --out dist/contentSize.mjs); }
run() { timeout 420 python3 packages/components/test/content_size.py; }
