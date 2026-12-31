# Typing under strict order (T444): how long each key would be held, in the Tasks app's answer
# field (none may be) and in a field whose change handler takes 30 ms, idle and with every core
# busy; two clicks through a stall counted by when they were made; keys through a stall and past
# its type-ahead; an input method's text in its place between held keys; a key's repeats.
part held-typing 6
build() {
  (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry backToBack.tsx --css app.css --out dist/backToBack.mjs)
  (cd "$kit/../tools/tasks" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 300 python3 packages/components/test/held_typing.py; }
