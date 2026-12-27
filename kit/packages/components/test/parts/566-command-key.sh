# Which key is Command (T1796): under our compositor, the logo key on our desktop and Control on
# another, in fields, a list, a command and its written shortcut. UNJUDGED without the compositor's
# binary, which every shard fetches.
part command-key 14
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry commandKey.tsx --css app.css --out dist/commandKey.mjs); }
run() { timeout 400 python3 packages/components/test/command_key.py; }
