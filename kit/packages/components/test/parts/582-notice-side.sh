# Where a notice's words stand: the app's name, the title and the body begin at one side, in Hebrew
# and Arabic as in English, and their letters run as the script's do (T1889).
part notice-side 8
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry noticeSide.tsx --css app.css --out dist/noticeSide.mjs); }
run() { timeout 180 python3 packages/components/test/notice_side.py; }
