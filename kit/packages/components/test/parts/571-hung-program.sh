# The desktop's program when it stops answering (T2211; apps/shell/test/hung.py): each thread held,
# ended and back under our compositor; nothing that works ended, a stopped process or compositor
# neither. Cases side by side, nearly all of them waiting (UNJUDGED without the compositor's binary).
part hung-program 10
build() {
  (cd "$kit/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
}
run() { timeout 300 python3 apps/shell/test/hung.py; }
