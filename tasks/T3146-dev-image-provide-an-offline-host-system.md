---
id: T3146
title: Dev image: provide an offline host/system debug terminal
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-02T03:28Z
---

## Goal

Allow opening a local host/system debug terminal on TEST/dev images (strictly absent from product images via product-absent), usable completely offline without needing a downloaded dev environment container or internet access.

The owner, 2027-01-01 (after Wi-Fi failed to probe on the M1 Air and Terminal couldn't create a dev env offline to run uname -r):
"Which makes me thing: dev images should allow a system terminal for debugging.
I can't create a dev env because I don't have internet. So I can't access the command."

Scope (coordinate OS + Apps/Kit):
- Only present on TEST/dev images (never on product images; enforced by product-absent / image checks).
- Accessible offline from the desktop (e.g., a 'Host Shell (Dev)' entry in Terminal's picker / launcher / dev strip) with zero network or container image download required, so a developer debugging broken Wi-Fi, kernel boot, or services can immediately run uname, dmesg, journalctl, ip, etc.

## Done when

- [ ] TEST/dev images provide an offline host/system debug terminal accessible from the desktop (Terminal or dev launcher) with zero network or container download needed
- [ ] Strictly absent from product images (verified by product-absent / base image checks)
- [ ] Verified offline on both architectures

## Log

- 2027-01-01T23:47Z Scope simplified (owner, 2027-01-01): 'Yeah actually, we might not need the terminal app to support the dev terminal, we might just need to support that key combination on dev image.' No Terminal app UI or Environments service changes needed — instead ensure VT switching (Ctrl+Alt/Option+F3, including Fn+Ctrl+Option+F3 on Apple keyboards) and a working text console getty work reliably on TEST/dev images (absent on product images), verified on both Apple Silicon and x86_64.
- 2027-01-01T23:48Z Read by Kit: the desktop passes the key combination on, but the image lets only the test account 'dev' change consoles, and no sign-in stands on consoles 2 to 6. Both are in the base system; with OS. To be proven by the desktop's log on the Air
- 2027-01-01T23:49Z Proven on the M1 Air: its log shows both presses arriving at the desktop, and the system refusing the change of console. The repair is the base system's alone
- 2027-01-01T23:50Z started
- 2027-01-01T23:55Z Built, and tried on image 44 in a virtual Mac (arm64): an ordinary person presses Ctrl-Alt-F3 and has a root shell of the computer, with no network and no environment; Ctrl-Alt-F8 goes back to the desktop. With the new rule taken out the press is refused, as on the Air.
  - It is on TEST/dev images alone, and only on a machine that was given a developer key. A product image must not have it, and the image's own check says so.
  - It asks for no password, also over a locked screen: whoever is at the keyboard of such a machine has all of it, as with the published password of the test account.
  - On the Air the keys are Fn-Control-Option-F3, and F8 for the way back. It goes into image 45, whose full run starts now.
- 2027-01-02T01:09Z The image for computers with 16 KiB pages is built (run 53219446382); its checks in a virtual Mac run now.
- 2027-01-02T02:36Z Tried on image 45 on the virtual Mac: Ctrl-Alt-F3 opens the root console with its three lines of help, and Ctrl-Alt-F8 goes back to the desktop.
- 2027-01-02T03:28Z On main with image 45. What is left: the same keys on the test PC and on the M1 Air.
