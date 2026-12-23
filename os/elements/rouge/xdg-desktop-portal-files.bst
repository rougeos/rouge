# The files of the portal front end, as freedesktop-sdk built them, for
# rouge/xdg-desktop-portal.bst, which changes one line of one of them. In no
# image itself.
#
# A copy of freedesktop-sdk's components/xdg-desktop-portal.bst (tag
# freedesktop-sdk-26.08.6, MIT License, Copyright the Freedesktop-SDK
# Developers), a filter of the same built element, without its run-time
# dependencies: they are named by the element that uses this one.
kind: filter

build-depends:
- freedesktop-sdk.bst:components/_private/xdg-desktop-portal-base.bst

config:
  include-orphans: True
  exclude:
  - interfaces
