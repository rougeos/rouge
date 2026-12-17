# Nvidia's driver as one unit, x86_64 with our kernel only (the modules are
# built for it and signed with its key at sealing): the open kernel
# modules, the GSP firmware, nvidia-smi and its library, Nvidia's licence
# beside them (D156), and the settings that load them. In the image
# rouge-nvidia (oci/nvidia/, D142) and in the lab's TEST image
# (oci/test/stack.bst). Spec 28.
kind: stack

depends:
- nvidia/kernel-modules.bst
- nvidia/userspace.bst
- nvidia/settings.bst
