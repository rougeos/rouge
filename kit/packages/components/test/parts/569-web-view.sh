# A web view whose engine is a program of its own, with the stand-in engine: it stops, does not answer,
# comes back, and nothing of it is left behind (T2054).
part web-view 6
build() {
  (cd "$kit/packages/web/test/app" &&
    timeout 120 node "$cli" build --entry webView.tsx --css app.css --out dist/webView.mjs &&
    timeout 120 node "$cli" build --entry webPages.tsx --css app.css --out dist/webPages.mjs &&
    timeout 120 node "$cli" build --entry webStrokes.tsx --css app.css --out dist/webStrokes.mjs &&
    timeout 120 node "$cli" build --entry webGlide.tsx --css app.css --out dist/webGlide.mjs &&
    timeout 120 node "$cli" build --entry webKeys.tsx --css app.css --out dist/webKeys.mjs)
}
run() {
  timeout 300 python3 packages/web/test/web_view.py
  local view=$?
  timeout 120 python3 packages/web/test/web_strokes.py
  local strokes=$?
  # Quit from a page and the keys' places (T2852): about half a minute.
  timeout 300 python3 packages/web/test/web_keys.py
  local keys=$?
  # A flick over a page glides as over a list (T2869): about half a minute.
  timeout 200 python3 packages/web/test/web_glide.py
  local glide=$?
  return $((view + strokes + keys + glide))
}
