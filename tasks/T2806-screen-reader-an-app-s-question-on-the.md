---
id: T2806
title: Screen reader: an app's question on the open desktop does not lead into the locked screen's parts
status: done
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T23:24Z
---

## Goal

On image 32, while an app's question stood on an unlocked desktop, the accessible tree of the program that draws it also listed "Password for" the person, "Sign In", "Signed in" and "Power". None of these is on the screen then. A person who uses a screen reader could walk into them. The picture itself is right.

## Done when

- [x] While an app's question stands on the open desktop, the accessible tree of that program holds the question alone
- [x] The locked screen and the sign-in screen still have all their parts, and nothing of the open desktop
- [x] A check that fails without the repair

## Log

- 2026-12-30T19:20Z started
- 2026-12-30T19:23Z Cause: the lock program keeps the locked screen drawn on every display while the desktop is open, so that locking is instant; the compositor does not show it, but the program's accessibility tree still listed it.
  - Repair on kit/question-tree (eea7b9d093): that picture is aria-hidden while the desktop is open; a check reads the tree over AT-SPI. Running on hosted arm64 (gh-52822736346) and x86_64 (gh-52822763071), with a run of the same check without the repair.
- 2026-12-30T20:23Z First runs: the parts of the locked screen are gone from the open desktop's tree, but the last sentence said there stayed in it (a status object). Fixed too: a mark that nobody hears takes its place. Lock, sign-in, between, moves, arrival, lock unit tests and the screens-speak check passed on both architectures. New runs at 44f8445e34: gh-52832844714 (arm64), gh-52832855978 (x86_64).
- 2026-12-30T21:00Z Green with the repair and red without it, arm64 and x86_64, at df659be6ba (gh-52836847270, gh-52836858348): question check 25 pass, 0 fail; without aria-hidden its 3 open-desktop checks fail.
  - Lock (43), sign-in (40), between (12), moves (16), arrival (5), lock unit tests (87) and the screens-speak step passed at 44f8445e34; only the check file changed since. The full workflow is still to run.
- 2026-12-30T21:00Z checked: While an app's question stands on the open desktop, the accessible tree of that program holds the question alone
- 2026-12-30T21:00Z checked: The locked screen and the sign-in screen still have all their parts, and nothing of the open desktop
- 2026-12-30T21:00Z checked: A check that fails without the repair
- 2026-12-30T21:03Z assigned: kit-coordinator
- 2026-12-30T21:03Z Read and accepted; joined into the 82nd build's branch (802de86d82), local checks and types green. Left: the full runs, and heard once with the real screen reader on an image (nothing is said as the desktop opens).
- 2026-12-30T21:03Z checked: While an app's question stands on the open desktop, the accessible tree of that program holds the question alone
- 2026-12-30T21:03Z checked: The locked screen and the sign-in screen still have all their parts, and nothing of the open desktop
- 2026-12-30T21:03Z checked: A check that fails without the repair
- 2026-12-30T23:24Z What is built of this is on main with the desktop's 82nd build (3fe5ae3bbe), checked on both processors. It reaches a computer with the image that takes this build, which OS decides. Open for the points left under "Done when".
- 2026-12-30T23:24Z done

## Result

On main with the desktop's 82nd build (3fe5ae3bbe), checked on both processors. It reaches a computer with the image that takes this build.
