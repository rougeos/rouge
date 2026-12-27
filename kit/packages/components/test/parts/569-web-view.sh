# A web view whose engine is a program of its own, with the stand-in engine: it stops, does not answer,
# comes back, and nothing of it is left behind (T2054).
part web-view 8
build() { (cd "$kit/packages/web/test/app" && timeout 120 node "$cli" build --entry webView.tsx --css app.css --out dist/webView.mjs); }
run() { timeout 300 python3 packages/web/test/web_view.py; }
