# A question for an administrator over the open desktop, as the same program draws it, under our compositor
# (apps/lock, T2380): what it says and draws, the service's words, its keys, buttons and menu. UNJUDGED without
# the compositor's binary, which every shard fetches.
part question 5
build() { (cd "$kit/apps/lock" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs); }
run() { timeout 240 python3 apps/lock/test/question.py; }
