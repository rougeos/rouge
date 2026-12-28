# A recovery key: read from the service's answer and drawn by the framework, never the app's, and wiped
# (D248, T1984).
part recovery-key 7
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry recoveryKey.tsx --css app.css --out dist/recoveryKey.mjs); }
run() { timeout 300 python3 packages/components/test/recovery_key.py; }
