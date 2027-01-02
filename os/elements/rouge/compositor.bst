# Our own Wayland compositor, rouge-compositor (desktop/compositor, task
# T236; this element, T240). The build for people: without the feature
# `test-hooks`, so it has none of the checks' options and variables, nor the
# control socket. In no image yet (os/files/product-absent): the TEST and
# development images carry test/compositor-hooks.bst in its place, at the same
# path. The session (spec 34) runs the compositor by default (T301), and anvil only when
# `rouge-session start USER --compositor anvil` asks for it, for that user's
# session. The lint job checks that no product image has
# /usr/libexec/rouge-compositor.
#
# The pin (e1bc2480) is the commit the desktop's elements are pinned
# to too (kit/node-host.bst, launcher, play, painter), so that the painter
# and the compositor speak the same protocol. Over the fullscreen work of
# 54089050 (T263, T120: maximize and restore, fullscreen, and one way out
# of it that no client can undo: a press with Control and the logo key
# held) it brings: a window that stops answering darkened with a spinner,
# a new window placed at once and fitted when it is too big (T120, D202);
# the outside readings' lesser findings (T303); the first click on an
# inactive window reaching its app (T275, D213); and a shadow under every
# window (T329); our cursor set under the pointer, drawn by the painter
# (T312, D83); a display scale per output, set at run time, with its
# follow-ups (T292, T352, D208); and the session reported ready only once
# the shell's processes are in, where a piece that reserves space (its
# piece file says `reserves = yes`, as the strip's does: kit/play.bst) is
# in only once its exclusive zone counts in the layout, so that the first
# windows are placed above the strip, and a window placed before that zone
# came is placed again when it does (T351, T361); a finger's scrolling
# distance taken as sent (T369); touchpad settings, a tap a click (T370); and a
# program's cursor sent as pixels of our theme drawn as our vector cursor,
# from the theme named by --cursor-theme (the session's leader names
# /usr/share/icons/rouge), its hot spot following its buffer (T106, T382). At
# start the compositor reads
# /usr/share/rouge/shell.d/ and /etc/rouge/shell.d/ (a missing folder
# starts no piece; T253). It also installs our cursors as an Xcursor
# theme, the default one, named in the session's environment
# (/usr/share/icons/rouge, icons/default/index.theme and
# /usr/lib/environment.d/60-rouge-cursor.conf; T106, D218). It draws the
# wallpaper itself, with no program for it (T810), and a window's chrome,
# tinted by the wallpaper's color (T816, D238). At Command-Space it shows the
# launcher's panel, which the desktop's program keeps ready (T972,
# kit/launcher.bst); while an app started from the shell opens, no window has
# the keyboard (T455). It offers
# every app xdg-session-management, and keeps where each named window was in
# windows.json in a folder of its own in the person's state folder, which it
# makes itself (no unit sets StateDirectory for it; T426, G19). Its
# Cargo.lock vendors the same crates as 54089050's, with Smithay seven
# commits on (ffdc374; T796, T683), and zbus with what it needs, for what the
# login service says and is told (T426, T1552). Two crates come by path and are not
# vendored: the glide after a flick (desktop/touchpad/glide, T755), which is ours, and
# wayland-backend with a change of ours (crates/wayland-backend, T109).
#
# Sources: desktop/compositor/ lives outside os/, which is all that
# os/tools/bst sees, so the element takes our repository at a pinned commit
# of main, then the cargo-vendor source (docs/cargo-source.md), which
# vendors every crate of desktop/compositor/Cargo.lock at fetch time and
# pins the tree by a digest. Smithay is a git dependency of that lock file,
# at the commit that include/graphics-test-sources.yml pins for anvil
# (ffdc374): the two pins must move together. Moving the commit:
# `os/tools/bst source track rouge/compositor.bst`. No patch of Smithay.
#
# Licences: every vendored crate's licence files are installed under
# %{licensedir}/crates/NAME-VERSION/, with an index (crate, the licence
# field of its Cargo.toml, the files). The build fails if the vendored
# folders are not exactly the lock file's packages (all but our own), or
# if a crate has neither a licence file nor a licence field. It is a
# superset of what the binary links: cargo vendor takes every platform's
# crates and the dev-dependencies too.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: 3674a48aaea75f1dc356ee71e2d730432e979653
- kind: cargo-vendor
  manifest: desktop/compositor/Cargo.toml
  ref: 8c7bf537263eee115ae53e792722161020110658aca5a604a11c8502255051cd

# As test/anvil.bst, without its patch tool.
variables:
  cargo-features: ''

(@):
- include/compositor.yml
