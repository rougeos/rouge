# The test variant: the product image plus what lets CI log in and run
# checks inside the booted system. Never shipped to users.
kind: stack

depends:
- oci/stack.bst
- test/autologin.bst
