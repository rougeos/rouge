# A few screens drawn by the GPU painter (lavapipe here) against the CPU painter, which nearly
# every other check uses (T042).
part gpu-pictures 3
run() { timeout 300 python3 packages/components/test/gpu_pictures.py; }
