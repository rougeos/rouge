# A press that confirms, on a shell surface: the window's rules on one that takes the keyboard, and no on
# one that never does (T2956). Its half under our compositor is UNJUDGED without the binary.
# It adds and removes displays in the session, which numbers them on: not in the shard of a part that guesses
# the next one's name (several-surfaces, menubar).
part may-confirm-surfaces 5
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry confirmSurfaces.tsx --css app.css --out dist/confirmSurfaces.mjs); }
run() { timeout 280 python3 packages/components/test/may_confirm_surfaces.py; }
