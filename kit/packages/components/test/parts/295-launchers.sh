# The system's own launchers, gio and xdg-open, run from a script that ends at once, open an
# installed app of ours from the entry service-files writes, with what they were given; our own
# library still calls it on the bus (T1315).
part launchers 5
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry launches.tsx --css app.css --out dist/launches.mjs); }
run() { timeout 240 python3 packages/components/test/launchers.py; }
