# Image elements: the fits, an alignment, a missing file, bytes, one decode for one source (T252).
part images 3
run() { timeout 300 python3 packages/components/test/images.py; }
