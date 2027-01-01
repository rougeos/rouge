# The test variant: the product image plus what lets CI log in and run
# checks inside the booted system. Never shipped to users.
kind: stack

depends:
- oci/stack.bst
- test/autologin.bst
# The signature the TEST/dev image asks of its own published updates, with
# TEST keys (task T1546).
- rouge/image-policy.bst
- test/flatpak-ceiling.bst
# The development door: SSH with the key given to the machine, the test
# account signed in (task T216).
- test/dev.bst
- test/machine-secret-none.bst
# The install command (task T214): this image from a USB stick onto a disk.
- test/install.bst
- test/sleep-evidence.bst
- test/memory-tests.bst
# A made-up sound card, for integrity G24 (task T2477).
- test/sound-card.bst
# Virtual Bluetooth controllers, to pair with (task T896).
- test/btvirt.bst
# Graphics test tools: anvil, the test clients, kmscube (task T069).
- test/graphics.bst
# Node, built from source, with the native module and script of its test
# (task T231); the desktop's shell and apps run on it. Not in the product
# images: whether the product carries Node is the desktop's question.
- rouge/nodejs.bst
- test/node-addon.bst
# The system's emoji, Noto 3D at the Mac's size (task T131), in the place of
# freedesktop-sdk's flat ones.
- rouge/emoji-font.bst
# Inter and Commit Mono, the desktop's own fonts, in the folder that every
# program and every sandboxed app reads (tasks T341, T381).
- rouge/desktop-fonts.bst
# fcitx5 and its Korean engine (task T2308), which the compositor will start:
# TEST/dev image only, with the compositor (os/files/product-absent).
- rouge/typing.bst
# The screen reader's voice (task T2423, D478): speech-dispatcher with eSpeak
# NG, started when the reader asks for it. TEST/dev image only until both
# outside readings are done (os/files/product-absent).
- reader/speech-dispatcher.bst
# Our own compositor, rouge-compositor (task T240): the build with the checks'
# hooks (T1915, T1995), at the path of the one for people. In no product image
# (the lint job checks).
- test/compositor-hooks.bst
# The skeleton of a service (task T213, os/docs/service.md): in the
# TEST/dev image only; never in a product image (os/files/product-absent).
- services/example/example.bst
# The App Store's service (task T807, os/docs/apps-service.md): TEST/dev
# image only until both outside readings are done (os/files/product-absent).
- services/apps/apps.bst
# The system's decoder of H.264, H.265 and AAC (task T2628, D479), with its
# FFmpeg and the bound on its streams: TEST/dev image only until both outside
# readings are done (os/files/product-absent).
- services/media/media.bst
# Hardware-agnostic speaker protection service (T316, T324 stage C1a):
# TEST/dev image only until reviewed and binary size is weighed
# (os/files/product-absent).
- services/audio-dsp/audio-dsp.bst
# Confined on-device dictation service (T2621): TEST/dev image only until
# both outside security readings and unprivileged refusal tests pass
# (os/files/product-absent).
- services/dictation/dictation.bst
# The desktop's portal backend (tasks T340, T341): what an app is told of
# light or dark, the accent and the fonts. TEST/dev image only, with the
# desktop (os/files/product-absent).
- services/portal/portal.bst
# An app's own secret, through the Secret portal (task T1536): TEST/dev image
# only, where the desktop's backend is (os/files/product-absent).
- services/secrets/secrets.bst
# One call to sign out, restart or shut down (task T878), with what the base
# lets it do (rouge/leave-rights.bst): TEST/dev image only until both outside
# readings are done and the desktop calls it (os/files/product-absent).
- services/leave/leave.bst
# Each person's answers to what an app may do (task T1733), with what the base
# gives it (rouge/answers-rights.bst): TEST/dev image only until both outside
# readings are done and the desktop asks (os/files/product-absent).
- services/answers/answers.bst
# The questions about it, and the starts that wait for them (the same task):
# TEST/dev image only until the desktop draws them (os/files/product-absent).
- services/permissions/permissions.bst
# The microphone stays shut until the person said yes to an app (task T2299),
# with those two: TEST/dev image only until the sound server's next version
# (os/files/product-absent).
- rouge/microphone.bst
# The screen reader (task T2423, D478), its accessibility library laid over
# freedesktop-sdk's, and the unit that nothing starts yet: TEST/dev image only
# until the desktop takes its keys (os/files/product-absent).
- reader/orca.bst
# The computer's networks for the person at the screen (task T898), with what
# the base gives it (rouge/network-rights.bst): TEST/dev image only until both
# outside readings are done (os/files/product-absent).
- services/network/network.bst
# The computer's Bluetooth (T2252), with what the base gives it
# (rouge/bluetooth-rights.bst): TEST/dev image only until both outside
# readings are done.
- services/bluetooth/bluetooth.bst
# Whether a network wants a sign-in page, for that service (task T751).
- services/online/online.bst
# External disks for the person at the screen (task T2034), with what the base
# gives it (rouge/disks-rights.bst): TEST/dev image only until both outside
# readings are done (os/files/product-absent).
- services/disks/disks.bst
# Unprivileged per-user power and brightness session service (task T601, D300):
# TEST/dev image only for now (os/files/product-absent).
- services/power/power.bst
# The framework's native module and fonts (task T257, stage 1), built
# without the renderer's spell checking (the owner's open licence question):
# TEST/dev image only, never in a product image (the lint job checks).
- kit/node-host.bst
# The framework's launcher, /usr/bin/kit-react, and the desktop's program
# installed under /usr/lib/rouge/apps (task T257, stage 3): TEST/dev image
# only, never in a product image (the lint job checks).
- kit/launcher.bst
# The memory guard may pause apps here (task T1622): the desktop's program
# above asks what to end. TEST/dev image only, with the desktop.
- rouge/memory-pausing.bst
# The play set (task T299): apps to open windows with, the development
# strip, and Tasks and the demo opened at the start of a session. dev/TEST
# image only, never in a product image (the lint job checks).
- kit/play.bst
# The desktop's painter (tasks T258, T299): the frames of windows, drawn
# by the framework. dev/TEST image only, never in a product image.
- kit/painter.bst
# The program that draws the locked screen over the compositor's cover
# (tasks T2218, T2296). dev/TEST image only, never in a product image.
- kit/lock.bst
# The framework's helper for system values, kit-system (task T571, D228),
# beside the native module: what an app reads the battery and the sound
# output through; and rouge-menus (T2454), the desktop's reader of the apps'
# menus. dev/TEST image only, with the framework.
- kit/system.bst
# The picture helper (task T675, os/docs/picture-helper.md): how the
# framework, Files and Quick Look get the pixels of a picture or a PDF page
# they do not trust. dev/TEST image only, with them.
- rouge/picture-helper.bst
# The picture of the song that plays (task T882, os/services/now-playing):
# the socket and the unit of the framework's kit-artwork, which kit/system.bst
# builds. dev/TEST image only, with the framework.
- services/now-playing/now-playing.bst
# An X server of its own for each X11 app (task T919, os/docs/x11-apps.md):
# templates that nothing in the image starts. TEST/dev image only until both
# outside readings are done.
- services/x11/x11.bst
# The power modes of the battery menu (task T899, os/docs/power-modes.md).
# TEST/dev image only until a mode has been seen to reach a real processor.
- rouge/power-modes.bst
# Files, the first app of ours in the image (task T519, D203, D225), started
# at sign-in with no window, and the list of our own system apps that may
# run with no window (Files alone). TEST/dev image only for now, as the
# framework it runs on (os/files/product-absent).
- apps/files.bst
# The image's own app installation (task T515): the apps that come with it,
# sandboxed, and what they run on. In no product image while the framework is
# not (os/files/product-absent).
- delivery/core.bst
- apps/system-apps.bst
# Settings (T2387), made as Files is; it runs only while it has a window.
- apps/settings.bst
# The towns that Settings and the setup pick from with no network (task T2948,
# os/docs/cities.md).
- rouge/cities.bst
# Task Manager (T853), as Settings.
- apps/task-manager.bst
# The first start's setup program (T2944), as Settings; nothing starts it yet
# but the image test G52.
- apps/onboarding.bst
# The account service with its test hook (spec 26 section 6.8), for the
# accounts tests.
- test/accounts-test-hook.bst
# A signed-in user's graphical session (spec 34, T208): needs our PAM
# service, rouge-signin.
- test/session.bst
- test/setup-standin.bst
# The stick's screens until Kit's program is there (T2512).
- test/installer-screen-standin.bst

(?):
# Nvidia's driver, as in rouge-nvidia, for the lab's machine (spec 28
# section 10.6): x86_64, our kernel only.
- arch == "x86_64" and kernel == "rouge":
    depends:
      (>):
      - nvidia/stack.bst
# The translator for 32-bit programs (task T2408), which nothing starts:
# TEST image only (os/files/product-absent).
- arch == "x86_64":
    depends:
      (>):
      - rouge/translate-32.bst
# Our VA-API driver for a Mac's video decoder (task T2078): the dev image for
# Macs only; product images wait until the decoder's driver is made ready for
# apps (os/files/product-absent).
- variant == "apple":
    depends:
      (>):
      - variants/apple/video-driver.bst
