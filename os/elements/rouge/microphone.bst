# The microphone stays shut until the person said yes to an app (T2299): the
# rule in the session manager, the small plugin that it speaks with our
# services through, the silent stand-in, and a sound socket of their own for
# sandboxed apps (os/files/microphone/README.md). In the TEST/dev image only
# until the sound server's next version (os/files/product-absent, and
# os/tools/product-absent asks a product image for it). Integrity test G39.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/microphone

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- freedesktop-sdk.bst:components/pkg-config.bst

depends:
- freedesktop-sdk.bst:components/wireplumber.bst

# Its settings are the sound servers', and it asks both services.
runtime-depends:
- rouge/sound.bst
- services/answers/answers.bst
- services/permissions/permissions.bst

config:
  build-commands:
  - |
    gcc -shared -fPIC -Wall -Wextra -Werror -Wno-unused-parameter %{target_flags} \
      $(pkg-config --cflags wireplumber-0.5 gio-unix-2.0) rouge-local-call.c -o librouge-local-call.so \
      %{ldflags_defaults} $(pkg-config --libs wireplumber-0.5 gio-unix-2.0)
  install-commands:
  - install -Dm755 -t "%{install-root}%{libdir}/wireplumber-0.5" librouge-local-call.so
  - install -Dm644 -t "%{install-root}%{datadir}/wireplumber/scripts/client" rouge-microphone.lua
  - install -Dm644 -t "%{install-root}%{datadir}/wireplumber/wireplumber.conf.d" 60-rouge-microphone.conf
  - install -Dm644 -t "%{install-root}%{datadir}/pipewire/pipewire.conf.d" 60-rouge-stand-in.conf
  - install -Dm644 -t "%{install-root}%{datadir}/pipewire/pipewire-pulse.conf.d" 60-rouge-apps-socket.conf
  - install -Dm644 60-rouge-apps-socket.socket.conf "%{install-root}%{indep-libdir}/systemd/user/pipewire-pulse.socket.d/60-rouge-apps-socket.conf"
