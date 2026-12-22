# The middle of the black bar as one system (T194): the system overlay's pill and the now-playing
# indicator's panel never out together, a change in place, in the panel's lower row, the pointer
# sending the pill back, and the title change recorded frame by frame (no first-frame jump of the
# artist, no clipped title). Its test app is built with the prototypes' (apps/prototypes/test/
# behaviour.sh). In shard 1 (docs/ci.md, "The behaviour shards").
part bar-center 1
run() { timeout 300 python3 apps/prototypes/test/bar_center.py; }
