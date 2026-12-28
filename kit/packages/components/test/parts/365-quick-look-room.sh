# The Quick Look panel in short and narrow windows, and at its own place where there is room (T2324).
part quick-look-room 4
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry quickLook.tsx --css app.css --out dist/quick_look_room.mjs); }
run() { timeout 180 python3 packages/components/test/quick_look_room.py; }
