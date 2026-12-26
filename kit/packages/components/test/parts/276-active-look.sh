# A window's active look follows the display server's word, on sway and under our compositor: a
# window that opens in front or behind, and one whose open menu loses the keyboard to another
# app's window (T593). Its half under our compositor is UNJUDGED without the compositor's binary.
part active-look 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry overlaySurfaces.tsx --css app.css --out dist/active_look.mjs); }
run() { timeout 180 python3 packages/components/test/active_look.py; }
