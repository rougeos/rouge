# Where a notice's words stand: the app's name, the title and the body begin at one side, in Hebrew
# and Arabic as in English, and their letters run as the script's do (T1889).
part notice-side 8
# The card is the desktop's, so the check is beside it (D477: nothing of kit/ imports a desktop part).
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry ../shell-notices/test/app/noticeSide.tsx --css src/app.css \
    --out ../shell-notices/test/app/dist/noticeSide.mjs)
}
run() { timeout 180 python3 ../desktop/apps/shell-notices/test/card_side.py; }
