# What goes into rouge-nvidia's root filesystem: the product image's
# elements plus Nvidia's driver (D142, spec 28 section 8). x86_64 with our
# kernel only; built in the same run as the product image, from the same
# artifacts.
kind: stack

depends:
- oci/stack.bst
- nvidia/stack.bst
