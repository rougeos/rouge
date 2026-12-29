# A video in a window: fitted whole, played, sought, begun again after its end, and let go with its
# file and its window; nothing of GStreamer in an app that shows none (T2632).
part video 6
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry video.tsx --css app.css --out dist/video.mjs); }
run() { timeout 300 python3 packages/components/test/video.py; }
