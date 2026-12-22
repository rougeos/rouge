# What a piece holds and hands its children: no child of a piece holds its display connection or
# the compositor's feed, or the variables naming them; the piece holds both close-on-exec; only a
# piece that declares readsShellFeed gets the feed's number (T431).
part shell-feed 1
build() {
  (cd "$kit/packages/components/test/app" &&
    timeout 120 node "$cli" build --entry feedProbe.tsx --css app.css --out dist/feedProbe.mjs &&
    timeout 120 node "$cli" build --entry painterProbe.tsx --css app.css --out dist/painterProbe.mjs)
}
run() { timeout 300 python3 packages/components/test/shell_feed.py; }
