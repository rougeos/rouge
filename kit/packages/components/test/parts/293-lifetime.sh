# An app that runs without a window: the person's close leaves its process and state, the app
# opens its window again with its content, the kept process stays under its memory bound, and
# `closing` comes with quit and ended but never closed; an app that does not declare it is
# unchanged (T486). Its half under our compositor is UNJUDGED without the compositor's binary.
part lifetime 10
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry lifetime.tsx --css app.css --out dist/lifetime.mjs); }
run() { timeout 240 python3 packages/components/test/lifetime.py; }
