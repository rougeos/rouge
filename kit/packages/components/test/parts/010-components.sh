# test/behaviour.py's own parts, in one process: the components' test app (main), the menus, the
# desktop's pieces and the tables.
# A guard against a hang, not a budget: main, menus and tables in one process take about 295 s
# on a runner (measured 2026-12-18), and all four about 375 s on a slower machine.
part main 10
part menus 10
part desktop 1
part tables 10
run() { timeout 900 python3 packages/components/test/behaviour.py; }
