# What is switched off while it has the keyboard keeps it and takes nothing: no other element, default
# button or window shortcut hears what is typed on (T1886).
part kept-focus 5
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry keptFocus.tsx --css app.css --out dist/keptFocus.mjs &&
  timeout 120 node "$cli" build --entry keptFocusNext.tsx --css app.css --out dist/keptFocusNext.mjs); }
run() { timeout 600 python3 packages/components/test/kept_focus.py; }
