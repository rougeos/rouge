# The test variant: the product image plus what lets CI log in and run
# checks inside the booted system. Never shipped to users.
kind: stack

depends:
- oci/stack.bst
- test/autologin.bst
# The development door: SSH with the key given to the machine, the test
# account signed in (task T216).
- test/dev.bst
- test/sleep-evidence.bst
- test/memory-tests.bst
# Graphics test tools: anvil, the test clients, kmscube (task T069).
- test/graphics.bst

(?):
# The account service with its test hook (spec 26 section 6.8), for the
# accounts tests; only with our own service.
- accounts == "own":
    depends:
      (>):
      - test/accounts-test-hook.bst
      # A signed-in user's graphical session (spec 34, T208): needs our
      # PAM service, rouge-signin.
      - test/session.bst
# Nvidia's driver, as in rouge-nvidia, for the lab's machine (spec 28
# section 10.6): x86_64, our kernel only.
- arch == "x86_64" and kernel == "rouge":
    depends:
      (>):
      - nvidia/stack.bst
