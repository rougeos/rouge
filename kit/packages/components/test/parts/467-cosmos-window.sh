# Cosmos's keys under our compositor, over the stand-in engine (apps/cosmos/test/window.py, T3165).
part cosmos-window 6
build() { (cd "$kit/../apps/cosmos" && timeout 120 "$kit/../tools/yarn" run build); }
run() { timeout 200 python3 ../apps/cosmos/test/window.py; }
