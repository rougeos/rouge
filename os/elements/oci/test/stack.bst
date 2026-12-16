# The test variant: the product image plus what lets CI log in and run
# checks inside the booted system. Never shipped to users.
kind: stack

depends:
- oci/stack.bst
- test/autologin.bst
- test/sleep-evidence.bst
# Crash logs in the machine area (spec 22), in the TEST image until the
# owner decides for the product image.
- rouge/crash-logs.bst

(?):
# The account service with its test hook (spec 26 section 6.8), for the
# accounts tests; only with our own service.
- accounts == "own":
    depends:
      (>):
      - test/accounts-test-hook.bst
# The lab's Nvidia proof (spec 28): x86_64, our kernel only (the modules are
# built for it and signed with its key).
- arch == "x86_64" and kernel == "rouge":
    depends:
      (>):
      - test/nvidia-lab.bst
