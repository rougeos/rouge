# An element brought into view along both axes in the frame that adds it, a sideways area's two
# ends, the focus given to the first thing in an element (T779), and a padded area's padding kept in
# sight when its first or last row is brought into view (T1628). And a press that brings in a row
# that is partly out of view (T1953). A pressed row under the scroll fade (T372). What moves as a program brings it into view (T2842).
part scroll-into-view 1
build() {
  (cd "$kit/packages/components/test/app" &&
    timeout 120 node "$cli" build --entry scrollIntoView.tsx --css app.css --out dist/scrollIntoView.mjs &&
    timeout 120 node "$cli" build --entry revealPadding.tsx --css app.css --out dist/revealPadding.mjs &&
    timeout 120 node "$cli" build --entry pressIntoView.tsx --css app.css --out dist/pressIntoView.mjs &&
    timeout 120 node "$cli" build --entry revealChosen.tsx --css app.css --out dist/revealChosen.mjs &&
    timeout 120 node "$cli" build --entry revealMoves.tsx --css app.css --out dist/revealMoves.mjs)
}
run() {
  status=0
  timeout 120 python3 packages/components/test/scroll_into_view.py || status=1
  timeout 120 python3 packages/components/test/reveal_padding.py || status=1
  timeout 120 python3 packages/components/test/press_into_view.py || status=1
  timeout 180 python3 packages/components/test/reveal_chosen.py || status=1
  timeout 240 python3 packages/components/test/reveal_moves.py || status=1
  return $status
}
