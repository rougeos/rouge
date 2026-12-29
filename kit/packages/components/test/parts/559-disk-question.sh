# The dialog of a disk that cannot be ejected, in the desktop's one program under our compositor
# (apps/shell-questions, T111), over a stand-in of the disk service and of the look at who holds it.
# UNJUDGED without the compositor's binary, which every shard fetches.
part disk-question 6
build() {
  (cd "$kit/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 200 python3 apps/shell-questions/test/disk_question.py; }
