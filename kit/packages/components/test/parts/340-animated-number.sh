# The animated number: rolls up and down, clipped to its line, settled as drawn from nothing, steady
# width, bursts that leave nothing behind, reduced motion (T283).
part animated-number 10
run() { timeout 300 python3 packages/components/test/animated_number.py; }
