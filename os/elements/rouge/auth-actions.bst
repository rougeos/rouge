# The names under which an app may ask "is it really you?" (T2530;
# os/docs/apps.md): the list, and the polkit actions made from it, each
# answered only by the person's own password. Nothing answers the question
# yet: polkit says no to every caller of these names but root.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/auth-actions
- kind: local
  path: tools/auth-actions-lint

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- freedesktop-sdk.bst:components/python3.bst

depends:
- freedesktop-sdk.bst:components/polkit.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - python3 -I -B auth-actions-lint policy auth-actions.list > com.rougeos.auth.policy
  - install -Dm644 -t "%{install-root}%{datadir}/rouge/auth-actions" auth-actions.list
  - install -Dm644 -t "%{install-root}%{datadir}/polkit-1/actions" com.rougeos.auth.policy
  - python3 -I -B auth-actions-lint check "%{install-root}"
