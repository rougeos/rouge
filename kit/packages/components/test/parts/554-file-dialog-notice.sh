# What the desktop says when a file dialog for another app fails (desktop/apps/shell-notices, T2804):
# the real rouge-portal and the desktop's one program under our compositor, with a stand-in for Files
# that ends, hangs and does not start. UNJUDGED without the compositor's and the portal's binaries,
# which every shard fetches.
part file-dialog-notice 3
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs) || return
  if [ -x "$kit/target/addon/kit-system-fake-helper" ] || [ -x "$kit/../desktop/system/target/release/kit-system-fake-helper" ]; then
    :
  elif command -v cargo >/dev/null; then
    (cd "$kit/../desktop/system" && timeout 600 cargo build --release --locked -q -p kit-system-fake-helper -p kit-system-fake-units -p kit-system-fake-power)
  else
    echo "file-dialog-notice: no stand-ins of the system helper and no cargo to build them"
  fi
}
run() { timeout 280 python3 ../desktop/apps/shell-notices/test/file_dialog.py; }
