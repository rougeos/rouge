# The Files and Messages prototypes as windows of their own: started as they ship, made their
# minimum size, a middle size and full screen, re-laid out without a fault (T304).
part prototype-windows 3
run() { timeout 300 python3 apps/prototypes/test/windows.py; }
