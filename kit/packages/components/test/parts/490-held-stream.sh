# Keys and clicks while the app is sent a stream of events that are not input (a view it scrolls
# every 16 ms, 10 ms of work on each): each reaches the app within 50 ms, as with no stream (T444).
part held-stream 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry heldStream.tsx --css app.css --out dist/heldStream.mjs); }
run() { timeout 300 python3 packages/components/test/held_stream.py; }
