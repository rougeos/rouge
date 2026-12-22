# Each script is drawn in the image's own face for it: the image's fonts, pulled by digest by the
# workflow (tests/ci/image_fonts.py); UNJUDGED without them (T371). The workflow fetches them only
# for the shard this file names ("Find the image's fonts from an earlier run" in kit.yml).
part image-fonts 2
run() { timeout 900 python3 packages/components/test/image_fonts.py; }
