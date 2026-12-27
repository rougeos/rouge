# Which key is Command (T1796): under our compositor, the logo key on our desktop and Control on
# another, in fields, a list, a command and its written shortcut. UNJUDGED without the compositor's
# binary, which every shard fetches.
part command-key 3
build() {
  (cd "$kit/packages/components/test/app" &&
    timeout 120 node "$cli" build --entry commandKey.tsx --css app.css --out dist/commandKey.mjs &&
    timeout 120 node "$cli" build --entry controlChords.tsx --css app.css --out dist/controlChords.mjs)
}
run() { timeout 240 python3 packages/components/test/command_key.py; }
