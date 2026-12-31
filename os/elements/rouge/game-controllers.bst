# The rules that give the signed-in person their game controllers and
# headsets: freedesktop-sdk's steam-devices, all of it but one line (task
# T838).
#
# That line gives the person /dev/uinput, the file that makes virtual input
# devices. A program that opens it makes a keyboard the whole desktop
# believes in: it types into every other app and presses the buttons of a
# permission dialog. So only root opens it (spec 32, section 2.1). An app's
# own virtual controller is D199's, and is not made this way.
#
# A rule of ours that takes the tag back would not do: the line also marks
# the device for logind before udev has seen it (static_node), and logind
# gives it to the person by that mark.
#
# And one rule of ours: a device that is a controller and also a keyboard, a
# mouse or a touchpad is not the person's to read, as those are not.
#
# This element fails when the package changes in a way it does not know: a
# second line, another file, or no such line any more (then it can go).
# License texts: none. steam-devices' rules: its texts are in the image, under freedesktop-sdk/steam-devices.
kind: manual

sources:
- kind: local
  path: files/game-controllers
  directory: ours

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- freedesktop-sdk.bst:components/steam-devices.bst

depends:
- freedesktop-sdk.bst:components/systemd.bst

variables:
  strip-binaries: ''
  rules: '%{indep-libdir}/udev/rules.d'

config:
  install-commands:
  - install -Dm644 -t "%{install-root}%{rules}" ours/71-rouge-input.rules
  - |
    cd "%{rules}"
    [ "$(echo 60-steam-*.rules)" = "60-steam-input.rules 60-steam-vr.rules" ]
    [ "$(cat 60-steam-*.rules | grep -c uinput)" = 1 ]
    install -Dm644 -t "%{install-root}%{rules}" 60-steam-input.rules 60-steam-vr.rules
    grep -v '^KERNEL=="uinput"' 60-steam-input.rules > "%{install-root}%{rules}/60-steam-input.rules"
    ! grep -r uinput "%{install-root}%{rules}"
