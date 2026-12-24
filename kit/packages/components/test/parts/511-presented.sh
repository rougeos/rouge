# A frame somebody waits on is drawn once, and the change made as the word comes is on the screen a refresh
# later, not two; a change made meanwhile is drawn all the same (T1377; a shell surface: T1492). UNJUDGED without the compositor's
# binary.
part presented 1
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry presented.tsx --css app.css --out dist/presented.mjs); }
run() { timeout 180 python3 packages/components/test/presented.py; }
