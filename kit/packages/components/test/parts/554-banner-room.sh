# What scrolls under a Banner leaves it room: each control's keys and presses, the banner coming and
# going at the end, a resized window, and the banner's action (T2784).
part banner-room 6
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry bannerRoom.tsx --css app.css --out dist/bannerRoom.mjs); }
run() { timeout 600 python3 packages/components/test/banner_room.py; }
