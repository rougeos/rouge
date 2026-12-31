# How a person with several ways to type sees it in the menu bar (T1922): the desktop's program under
# our compositor, with a stand-in for the program that makes Korean of the keys; and the list of words as
# it ships (desktop/apps/shell-words). UNJUDGED without the compositor's binary (desktop/apps/shell-menubar).
part typing-item 1
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs) || return
  (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry shell.tsx --css app.css --out dist/shell.mjs)
}
run() { timeout 200 python3 ../desktop/apps/shell-menubar/test/typing_item.py; }
