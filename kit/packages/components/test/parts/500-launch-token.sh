# Under our compositor, a press in a bar on an app that is already open brings its window forward
# with the keyboard, and the same start without the press's token does not (T511). UNJUDGED without
# the compositor's binary.
part launch-token 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry lifetime.tsx --css app.css --out dist/lifetime.mjs); }
run() { timeout 300 python3 packages/components/test/launch_token.py; }
