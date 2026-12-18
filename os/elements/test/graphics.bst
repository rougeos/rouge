# TEST IMAGE ONLY (task T069): the graphics test tools. anvil (Smithay's
# example compositor), our test client, kmscube, and the helper that runs
# them; the image's Mesa (EGL, OpenGL ES, GBM, Vulkan drivers including
# lavapipe) and the Wayland libraries come with the product image already
# (rouge/system.bst); libseat comes with anvil (test/anvil.bst), and anvil
# gets its seat from logind (T140), so seatd's program and unit are in the
# TEST image but never enabled. Listed by oci/test/stack.bst.
kind: stack

depends:
- test/anvil.bst
- test/gfx-client.bst
- test/kmscube.bst
- test/graphics-helper.bst
