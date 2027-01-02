# Sound: the outputs there are, their names, and which one is taken

For the desktop and apps that show an output or an input (tasks T2477, T2478). The settings are in `os/files/sound/`, the element is `os/elements/rouge/sound.bst`, and integrity G24 checks what is said here.

## The speakers and the screens of one card

A card's outputs come from its active setting (profile). PipeWire's own settings offer one output of a card at a time, so on a computer whose speakers and screen sockets are one card, a connected screen was not listed. `rouge-outputs-together.conf` adds settings with the analog output, up to four screens and the digital output together, and the session manager takes the largest one that the card can open. PCI cards get it (`50-rouge-outputs.conf`). A card with a UCM description already offers its outputs together and does not read it.

**A screen socket with nothing connected is an output too.** Its route says `available: no`. It is not taken by itself. Whoever shows a list leaves out an output whose routes all say so.

## Names

A node's `node.description` is a short name, the same for every app.

- A screen has its own name, and so has what is connected by USB or Bluetooth.
- A socket of the computer is called by its kind: Headphones, Line Out, Speakers, Digital Output, Microphone, Headset Microphone, Line In, Digital Input. Where one output has sockets of several kinds, or of a kind with no name here, it is Built-in Audio.
- Two that would read the same get a number.
- The identifier (`node.name`) does not change. It is what an app keeps.

**Translating.** `rouge.sound.kind` names the kind and `rouge.sound.number` the number, where there is one. Translate by those two. A node without a kind has the thing's own name, which is not translated.

**The active socket.** The name is given when the node is made. Which of an output's sockets is in use is known to the sound server and follows at once. A node has `device.id` and `card.profile.device`. In that device's `Route` parameter, the entry whose `device` is the same number has `description`, `available` and, in `info`, `port.type` and for a screen `device.product.name`. All are in `pw-dump -m`; in PulseAudio's words it is the sink's active port.

**A screen changed while the socket never looks empty** (behind a KVM switch, for example) keeps the old name until it is unplugged; the route's `device.product.name` has the new one.

## Which output is taken by itself

What a person chose is kept. Otherwise the session manager's own order stands, but a digital output of which nobody knows whether anything is connected comes after every other real output.

## Volume

A slider's position is macOS's curve over the output's range, not the sound server's cubic figure ([desktop/system/README.md](../../desktop/system/README.md), "What a position means"). The server keeps a gain, and `wpctl` shows its cube root. So the same loudness has one figure on the desktop's sliders and another in `wpctl`.

## The changed copy of one script

The names need a place in WirePlumber's script for sound cards. The image holds a copy of it with `os/files/sound/patches/0001-names-of-outputs.patch`, in `/usr/share/rouge/wireplumber`, which is looked at first. A patch that does not fit without fuzz ends the build, so a move of WirePlumber's version is seen there.
