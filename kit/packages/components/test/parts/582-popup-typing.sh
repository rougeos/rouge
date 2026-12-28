# What is typed in a popover's field is drawn, read from our compositor's picture (T2465).
# UNJUDGED without the compositor's binary, which every shard fetches.
part popup-typing 3
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry popupTyping.tsx --css app.css --out dist/popupTyping.mjs); }
run() { timeout 200 python3 packages/components/test/popup_typing.py; }
