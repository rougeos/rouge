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
