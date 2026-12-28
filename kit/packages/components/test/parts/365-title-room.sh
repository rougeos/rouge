# A window frame's title uses the free room of a narrow window before it is cut (T2024).
part title-room 5
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry titleRoom.tsx --css app.css --out dist/titleRoom.mjs); }
run() { timeout 120 python3 packages/components/test/title_room.py; }
