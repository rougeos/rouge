# TEST IMAGE ONLY (task T069): our Wayland test client, rouge-gfx-client
# (os/graphics-test/client): one window in one known colour, drawn through
# shared memory, OpenGL ES (EGL), Vulkan or wgpu, with its frame rate and
# what it ran on. Never in the product image.
kind: manual

(@):
- include/graphics-test-sources.yml

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst
- freedesktop-sdk.bst:components/patch.bst
- freedesktop-sdk.bst:components/pkg-config.bst

# libwayland-client and libwayland-egl are linked; libEGL.so.1 (glvnd) and
# libvulkan.so.1 are loaded at run time.
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/libglvnd.bst
- freedesktop-sdk.bst:components/vulkan-icd-loader.bst
- freedesktop-sdk.bst:components/wayland.bst

variables:
  testdir: '%{libexecdir}/rouge-test/graphics'

config:
  build-commands:
  # The workspace's Cargo.lock is made with our patches to anvil applied
  # (one changes its dependencies), so they are applied here as well.
  - |
    for p in patches/*.patch; do
      patch -d smithay -p1 --no-backup-if-mismatch -i "$(pwd)/${p}"
    done
  - cargo build --release --frozen -p rouge-gfx-client --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 target/release/rouge-gfx-client "%{install-root}%{testdir}/rouge-gfx-client"
