# A window that loses focus with the pointer resting over it still scrolls, and cancels a held
# press (T071). Last: it takes the session's keyboard away and gives it back.
part blur 3
run() { timeout 300 python3 packages/components/test/blur.py; }
