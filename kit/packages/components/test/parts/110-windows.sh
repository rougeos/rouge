# The window animations' page opens, closes, holds the expected geometry, turns back without a
# jump, and only fades with reduced motion (T146; a headless canvas of its own).
part windows 1
run() { timeout 300 node apps/prototypes/test/window-motion.mjs "$kit/tests/results/window-motion"; }
