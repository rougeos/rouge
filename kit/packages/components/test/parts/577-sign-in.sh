# The sign-in screen as the same program draws it, under our compositor (desktop/apps/lock, T2398): nobody, one
# person, several and very many, each step and refusal, the arrows and a press on a person, and the program
# not there yet, stopped or killed. UNJUDGED without the compositor's binary, which every shard fetches.
part sign-in 10
build() { (cd "$kit/../desktop/apps/lock" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs); }
run() { timeout 300 python3 ../desktop/apps/lock/test/signIn.py; }
