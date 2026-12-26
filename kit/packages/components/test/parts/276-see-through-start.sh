# A see-through window (every app's window on our compositor) shows its first frame from the CPU
# painter, as an opaque one does, and not after the GPU is made. UNJUDGED without the compositor's
# binary.
part see-through-start 2
run() { timeout 240 python3 packages/components/test/see_through_start.py; }
