# No focus ring around a menu, a select's list or a web view's surface after a key press: the
# picture with the keyboard's focus is the one with the pointer's (T697). The apps are the
# suite's own builds.
part menu-ring 3
run() { timeout 180 python3 packages/components/test/menu_ring.py; }
