# The standard motion's page: each motion of each candidate set ends exactly at rest, and those
# proposed without bounce never pass their target, read frame by frame (T291; a headless canvas).
part motion-set 3
run() { timeout 300 node apps/canvas/test/motion-set.mjs; }
